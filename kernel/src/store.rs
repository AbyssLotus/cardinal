//! The Reality Store contract and a reference in-memory implementation — Vol. V Ch. 2 §2.1.
//!
//! The store is the single source of committed truth. Its defining law: `apply` is the only
//! mutation path in the engine (Vol. V Ch. 2 §2.1, clause 1). Systems read committed state
//! and propose; only a committed tick calls `apply`. A failed apply leaves reality exactly
//! at N-1 (Vol. V Ch. 3 §3.5.5).
//!
//! [`MemoryStore`] is the reference profile: the literal fact/triple model
//! (Vol. V Ch. 2 §2.2). It holds a set of `(entity, fact_type, value)` triples, so a fact
//! type may be cardinality-one (at most one value per entity) or cardinality-many
//! (set-valued) without changing the contract — the same store represents a region's one
//! temperature and its several neighbours. Alongside the triples it maintains, per commit:
//! a fact-type index serving [`CommittedView::entities_with`] (queries are the product,
//! Vol. V Ch. 2 §2.1, clause 5), and a running [`StateHasher`] so the per-tick digest is
//! O(changes), not a rescan of all reality (Vol. V Ch. 4 §4.2).

use crate::fact::{Fact, FactKey, FactType, Provenance};
use crate::hash::{StateHash, StateHasher};
use crate::identity::EntityId;
use crate::spatial::{SpatialIndex, SpatialProjector, SpatialQuery};
use crate::system::CommittedView;
use crate::value::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

/// One resolved outcome for a single fact key, ready to commit (Vol. V Ch. 3 §3.1,
/// stages 3-5). Produced by resolution; consumed only by [`RealityStore::apply`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Resolution {
    /// Replace the single value at this key (a cardinality-one fact).
    One {
        /// The fact key being written.
        key: FactKey,
        /// The resolved value and its provenance.
        fact: Fact,
    },
    /// Replace the entire value set at this key (a cardinality-many fact). An empty set
    /// removes the fact.
    Many {
        /// The fact key being written.
        key: FactKey,
        /// The resolved set of values, each with provenance.
        facts: Vec<Fact>,
    },
    /// Remove all values at this key (tombstone the fact).
    Clear {
        /// The fact key being removed.
        key: FactKey,
    },
}

/// A batch of resolved, validated outcomes — the only thing [`RealityStore::apply`] accepts
/// (Vol. V Ch. 3 §3.1, stages 3-5).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CommitBatch {
    /// The tick this batch commits (reality becomes N once applied).
    pub tick: u64,
    /// The per-key resolutions to apply, in deterministic key order.
    pub resolutions: Vec<Resolution>,
}

impl CommitBatch {
    /// An empty batch for `tick`.
    pub fn new(tick: u64) -> Self {
        Self {
            tick,
            resolutions: Vec::new(),
        }
    }
}

/// The committed reality store, behind its contract (Vol. V Ch. 2 §2.1).
///
/// [`CommittedView`] (its supertrait) supplies the read surface systems get; this trait adds
/// the query slice, the single mutation path, and the state digest.
pub trait RealityStore: CommittedView {
    /// Every committed fact whose entity matches, in deterministic order — a minimal slice
    /// of the query surface (Vol. V Ch. 2 §2.1, clause 5). Cardinality-many facts contribute
    /// one entry per value.
    fn facts_of(&self, entity: EntityId) -> Vec<(FactKey, Fact)>;

    /// Apply a resolved, validated batch — the ONLY mutation path (Vol. V Ch. 2 §2.1,
    /// clause 1). Atomic; callers must not invoke it except from the commit stage
    /// (Vol. V Ch. 3 §3.1).
    fn apply(&mut self, batch: CommitBatch);

    /// The canonical, order-independent digest of committed reality (Vol. V Ch. 4 §4.2).
    fn state_hash(&self) -> StateHash;
}

/// How many recent ticks a [`MemoryStore`] remembers what changed in, unless told otherwise
/// (Amendment A-21): a bound on memory, never on correctness — older questions are answered
/// "unknown".
pub const CHANGE_WINDOW: usize = 64;

/// What was written in one tick: per fact type, the entities whose facts of it were written.
type Written = BTreeMap<FactType, BTreeSet<EntityId>>;

/// The committed values at one key: the single value most facts hold, kept inline, or the sorted
/// set a cardinality-many fact holds once it has more than one. Either way it reads as one sorted
/// sequence of values with their provenance; keeping the single value inline spares every
/// ordinary fact a map of its own.
#[derive(Clone, Debug)]
enum Values {
    One(Value, Provenance),
    Many(BTreeMap<Value, Provenance>),
}

impl Values {
    /// Add `value`, or refresh its provenance if it is already held; the provenance it replaced,
    /// if it was.
    fn insert(&mut self, value: Value, provenance: Provenance) -> Option<Provenance> {
        match self {
            Values::One(v, p) if *v == value => Some(std::mem::replace(p, provenance)),
            Values::One(v, p) => {
                let mut many = BTreeMap::new();
                many.insert(*v, *p);
                many.insert(value, provenance);
                *self = Values::Many(many);
                None
            }
            Values::Many(many) => many.insert(value, provenance),
        }
    }

    /// The values in ascending order, each with its provenance.
    fn iter(&self) -> ValuesIter<'_> {
        match self {
            Values::One(v, p) => ValuesIter::One(Some((v, p))),
            Values::Many(many) => ValuesIter::Many(many.iter()),
        }
    }

    fn len(&self) -> usize {
        match self {
            Values::One(..) => 1,
            Values::Many(many) => many.len(),
        }
    }
}

/// [`Values::iter`].
enum ValuesIter<'a> {
    One(Option<(&'a Value, &'a Provenance)>),
    Many(std::collections::btree_map::Iter<'a, Value, Provenance>),
}

impl<'a> Iterator for ValuesIter<'a> {
    type Item = (&'a Value, &'a Provenance);
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            ValuesIter::One(one) => one.take(),
            ValuesIter::Many(many) => many.next(),
        }
    }
}

/// The reference store: the fact/triple model as a sorted map of value sets
/// (Vol. V Ch. 2 §2.2), with a fact-type index and an incrementally-maintained digest.
#[derive(Clone, Debug)]
pub struct MemoryStore {
    // Per fact key, the committed values (each with provenance). A cardinality-one fact holds
    // at most one; a cardinality-many fact holds a set. Sorted throughout for determinism.
    facts: BTreeMap<FactKey, Values>,
    // Which entities bear each fact type — the index behind `entities_with`
    // (Vol. V Ch. 2 §2.1, clause 5). Maintained on every seed and apply; an entity is present
    // exactly when it holds at least one value of that type.
    by_type: BTreeMap<FactType, BTreeSet<EntityId>>,
    // Running digest of committed state, updated per change so `state_hash` is O(1)
    // (Vol. V Ch. 4 §4.2). Provenance is excluded — the digest summarises committed values.
    hasher: StateHasher,
    // The derived spatial index, when the domain that owns space has registered one
    // (Amendment A-2). Re-placed for exactly the entities whose watched facts each seed or
    // commit touched; never part of the digest, because it is a mirror, not reality.
    spatial: Option<SpatialIndex>,
    // The tick the committed state represents: 0 for the initial world, N after tick N's
    // `apply`. Read through `CommittedView::tick` (Vol. V Ch. 2 §2.1, clause 3).
    tick: u64,
    // What each of the most recent ticks wrote, oldest first (Amendment A-21), at most
    // `change_window` of them. Never part of the digest: it is memory of commits, not reality.
    changes: VecDeque<(u64, Written)>,
    change_window: usize,
    // For each agenda fact type installed (Amendment A-22), who is due when: `(tick, entity)`,
    // so who is due by a tick is one range walk; and who names which entity: `(named, entity)`
    // (Amendment A-24), so who is at a place is one too. Never part of the digest: indexes.
    agenda: BTreeMap<FactType, BTreeSet<(i64, EntityId)>>,
    naming: BTreeMap<FactType, BTreeSet<(EntityId, EntityId)>>,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self {
            facts: BTreeMap::new(),
            by_type: BTreeMap::new(),
            hasher: StateHasher::default(),
            spatial: None,
            tick: 0,
            changes: VecDeque::new(),
            change_window: CHANGE_WINDOW,
            agenda: BTreeMap::new(),
            naming: BTreeMap::new(),
        }
    }
}

/// The canonical triple encoding fed to the state hasher: entity id (8 bytes LE), fact-type
/// name, value (a tag byte and a fixed width per type). The fixed-width head and the tagged
/// tail make the variable-width name unambiguous (Vol. V Ch. 4 §4.2, canonicalisation). A fact
/// about a pair (Amendment A-7) puts a `0xFF` marker and the second entity's id between name and
/// value: `0xFF` occurs in no UTF-8 name and is no value's tag, so the two shapes never collide,
/// and a fact of one entity encodes exactly as it always has.
fn triple_bytes(key: FactKey, value: &Value) -> Vec<u8> {
    let name = key.fact_type.name().as_bytes();
    let mut buf = Vec::with_capacity(8 + name.len() + 9 + 25);
    buf.extend_from_slice(&key.entity.raw().to_le_bytes());
    buf.extend_from_slice(name);
    if let Some(about) = key.about {
        buf.push(PAIR_MARKER);
        buf.extend_from_slice(&about.raw().to_le_bytes());
    }
    value.write_canonical(&mut buf);
    buf
}

/// Marks a fact about a pair in the canonical encoding (see [`triple_bytes`]).
const PAIR_MARKER: u8 = 0xFF;

/// The first and last keys of `holder`'s facts of `fact_type` about a second entity: a closed
/// range in key order, which sorts them by what they are about (Amendment A-7).
fn pair_range(holder: EntityId, fact_type: FactType) -> std::ops::RangeInclusive<FactKey> {
    FactKey::pair(holder, fact_type, EntityId::from_raw(0))
        ..=FactKey::pair(holder, fact_type, EntityId::from_raw(u64::MAX))
}

impl MemoryStore {
    /// An empty world.
    pub fn new() -> Self {
        Self::default()
    }

    /// Remember what changed in the last `ticks` ticks (Amendment A-21); 0 remembers nothing, so
    /// every question about changes is answered "unknown". The answer may never change what is
    /// committed, only what it costs to compute — which is how that is tested.
    pub fn set_change_window(&mut self, ticks: usize) {
        self.change_window = ticks;
        while self.changes.len() > ticks {
            self.changes.pop_front();
        }
    }

    /// Index `fact_types` as agenda facts (Amendment A-22): each one's value is the tick an entity
    /// is next due — or, for a fact whose value is an entity, the entity it names (Amendment
    /// A-24), so who holds it is one range walk too. Indexes what is already held and keeps up
    /// with every seed and commit after.
    pub fn install_agenda(&mut self, fact_types: &[FactType]) {
        for &ft in fact_types {
            self.agenda.insert(ft, BTreeSet::new());
            self.naming.insert(ft, BTreeSet::new());
            let held: Vec<(FactKey, Value)> = self
                .by_type
                .get(&ft)
                .into_iter()
                .flatten()
                .map(|e| FactKey::new(*e, ft))
                .flat_map(|key| {
                    self.facts
                        .get(&key)
                        .into_iter()
                        .flat_map(move |values| values.iter().map(move |(v, _)| (key, *v)))
                })
                .collect();
            for (key, value) in held {
                self.index_value(key, &value, true);
            }
        }
    }

    /// File `value` at `key` in the agenda indexes, or take it out — a number by itself, an
    /// entity by the entity it names. Facts of types not installed, and facts about a pair, are
    /// not indexed.
    fn index_value(&mut self, key: FactKey, value: &Value, add: bool) {
        if key.about.is_some() {
            return;
        }
        match value {
            Value::Int(t) => {
                if let Some(due) = self.agenda.get_mut(&key.fact_type) {
                    if add {
                        due.insert((*t, key.entity));
                    } else {
                        due.remove(&(*t, key.entity));
                    }
                }
            }
            Value::Entity(named) => {
                if let Some(naming) = self.naming.get_mut(&key.fact_type) {
                    if add {
                        naming.insert((*named, key.entity));
                    } else {
                        naming.remove(&(*named, key.entity));
                    }
                }
            }
            _ => {}
        }
    }

    /// Seed a value at world construction, before tick 1.
    ///
    /// This is world-package loading, not simulation: it builds the initial committed state
    /// rather than running the world, so it is not a system write through the tick's mutation
    /// path (Vol. V Ch. 2 §2.1). Values accumulate, so seeding a cardinality-many fact means
    /// calling this once per value.
    pub fn seed(&mut self, key: FactKey, fact: Fact) {
        self.insert_value(key, fact);
        if self.watched(key.fact_type) {
            self.reproject([key.entity]);
        }
    }

    /// Register the spatial index (Amendment A-2): build it from every entity that bears a
    /// fact `projector` watches, and keep it current through every later seed and commit.
    /// Called once at bootstrap, by whatever assembles the world, with the projector of the
    /// domain that owns space. Installing again replaces the index.
    pub fn install_spatial_index(&mut self, projector: Arc<dyn SpatialProjector>) {
        let mut placed: BTreeSet<EntityId> = BTreeSet::new();
        for fact_type in projector.watches() {
            if let Some(entities) = self.by_type.get(fact_type) {
                placed.extend(entities.iter().copied());
            }
        }
        self.spatial = Some(SpatialIndex::new(projector));
        self.reproject(placed);
    }

    /// Whether the installed spatial index (if any) mirrors `fact_type`.
    fn watched(&self, fact_type: FactType) -> bool {
        self.spatial
            .as_ref()
            .is_some_and(|ix| ix.projector().watches().contains(&fact_type))
    }

    /// Re-place `entities` in the spatial index from committed facts. The index is moved out
    /// while the projector reads `self`, so the projector sees committed facts only — never the
    /// half-updated index.
    fn reproject(&mut self, entities: impl IntoIterator<Item = EntityId>) {
        if let Some(mut index) = self.spatial.take() {
            let projector = Arc::clone(index.projector());
            for entity in entities {
                index.update(entity, projector.place(self, entity));
            }
            self.spatial = Some(index);
        }
    }

    /// Add one value at `key` — the shared insertion path of seeding and commit. Does not touch
    /// the spatial index; callers re-place what they changed.
    fn insert_value(&mut self, key: FactKey, fact: Fact) {
        self.index_value(key, &fact.value, true);
        let fresh = match self.facts.get_mut(&key) {
            Some(values) => values.insert(fact.value, fact.provenance).is_none(),
            None => {
                self.facts
                    .insert(key, Values::One(fact.value, fact.provenance));
                true
            }
        };
        if fresh {
            // A genuinely new triple: fold it into the digest and the type index. Re-seeding
            // an existing value only refreshes provenance, which the digest excludes.
            self.hasher.add_fact(&triple_bytes(key, &fact.value));
            self.by_type
                .entry(key.fact_type)
                .or_default()
                .insert(key.entity);
        }
    }

    /// The total number of committed values (triples) across all facts.
    pub fn len(&self) -> usize {
        self.facts.values().map(Values::len).sum()
    }

    /// How many committed values there are of each fact type, the most first — what a world's memory
    /// is spent on. It reads everything: for measuring, not for systems.
    pub fn census(&self) -> Vec<(&'static str, usize)> {
        let mut count: BTreeMap<&'static str, usize> = BTreeMap::new();
        for (key, values) in &self.facts {
            *count.entry(key.fact_type.name()).or_default() += values.len();
        }
        let mut rows: Vec<_> = count.into_iter().collect();
        rows.sort_by_key(|(name, n)| (std::cmp::Reverse(*n), *name));
        rows
    }

    /// Whether the world holds no committed values.
    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    /// Drop every value at `key`, unfolding each from the digest and index. The shared
    /// removal path for tombstones and whole-set replacement.
    fn clear_key(&mut self, key: FactKey) {
        if let Some(values) = self.facts.remove(&key) {
            for (value, _) in values.iter() {
                self.hasher.remove_fact(&triple_bytes(key, value));
                self.index_value(key, value, false);
            }
            if !self.holds_any(key.entity, key.fact_type) {
                if let Some(entities) = self.by_type.get_mut(&key.fact_type) {
                    entities.remove(&key.entity);
                    if entities.is_empty() {
                        self.by_type.remove(&key.fact_type);
                    }
                }
            }
        }
    }

    /// Whether `entity` still holds any value of `fact_type` — of its own, or about a second
    /// entity. Clearing Erin's belief about Bob leaves her in the type index while she still
    /// believes something about the cat.
    fn holds_any(&self, entity: EntityId, fact_type: FactType) -> bool {
        self.facts.contains_key(&FactKey::new(entity, fact_type))
            || self
                .facts
                .range(pair_range(entity, fact_type))
                .next()
                .is_some()
    }
}

impl CommittedView for MemoryStore {
    fn read(&self, key: FactKey) -> Option<Fact> {
        self.facts
            .get(&key)
            .and_then(|m| m.iter().next())
            .map(|(v, p)| Fact::new(*v, *p))
    }

    fn read_all(&self, key: FactKey) -> Vec<Fact> {
        self.facts
            .get(&key)
            .map(|m| m.iter().map(|(v, p)| Fact::new(*v, *p)).collect())
            .unwrap_or_default()
    }

    fn entities_with(&self, fact_type: FactType) -> Vec<EntityId> {
        self.by_type
            .get(&fact_type)
            .map(|entities| entities.iter().copied().collect())
            .unwrap_or_default()
    }

    fn read_about(&self, holder: EntityId, fact_type: FactType) -> Vec<(EntityId, Fact)> {
        // One range walk: a holder's paired facts of one type are contiguous, ordered by what
        // they are about.
        let mut out = Vec::new();
        for (key, values) in self.facts.range(pair_range(holder, fact_type)) {
            if let Some(about) = key.about {
                out.extend(values.iter().map(|(v, p)| (about, Fact::new(*v, *p))));
            }
        }
        out
    }

    fn read_range(&self, key: FactKey, lo: &Value, hi: &Value) -> Vec<Fact> {
        if lo > hi {
            return Vec::new();
        }
        self.facts
            .get(&key)
            .map(|m| {
                m.iter()
                    .filter(|(v, _)| *v >= lo && *v <= hi)
                    .map(|(v, p)| Fact::new(*v, *p))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn tick(&self) -> u64 {
        self.tick
    }

    fn spatial(&self) -> Option<&dyn SpatialQuery> {
        self.spatial.as_ref().map(|ix| ix as &dyn SpatialQuery)
    }

    fn due(&self, fact_type: FactType, upto: u64) -> Vec<EntityId> {
        let Some(due) = self.agenda.get(&fact_type) else {
            return crate::system::due_by_scan(self, fact_type, upto);
        };
        let upto = upto.min(i64::MAX as u64) as i64;
        let mut out: Vec<EntityId> = due
            .range(..=(upto, EntityId::from_raw(u64::MAX)))
            .map(|(_, e)| *e)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn holding(&self, fact_type: FactType, value: Value) -> Vec<EntityId> {
        let (lo, hi) = (EntityId::from_raw(0), EntityId::from_raw(u64::MAX));
        match (
            value,
            self.agenda.get(&fact_type),
            self.naming.get(&fact_type),
        ) {
            (Value::Int(t), Some(due), _) => {
                due.range((t, lo)..=(t, hi)).map(|(_, e)| *e).collect()
            }
            (Value::Entity(named), _, Some(naming)) => naming
                .range((named, lo)..=(named, hi))
                .map(|(_, e)| *e)
                .collect(),
            _ => crate::system::holding_by_scan(self, fact_type, value),
        }
    }

    fn changed_since(&self, fact_type: FactType, since: u64) -> Option<Vec<EntityId>> {
        if since >= self.tick {
            return Some(Vec::new());
        }
        // Every tick from `since + 1` to now must still be remembered.
        let oldest = self.changes.front().map(|(t, _)| *t)?;
        if oldest > since + 1 {
            return None;
        }
        let mut out: BTreeSet<EntityId> = BTreeSet::new();
        for (tick, written) in self.changes.iter().rev() {
            if *tick <= since {
                break;
            }
            if let Some(entities) = written.get(&fact_type) {
                out.extend(entities.iter().copied());
            }
        }
        Some(out.into_iter().collect())
    }
}

impl RealityStore for MemoryStore {
    fn facts_of(&self, entity: EntityId) -> Vec<(FactKey, Fact)> {
        // Keys sort entity-first, so one range walk visits exactly this entity's facts
        // (Vol. V Ch. 2 §2.1, clause 5) — no scan of the rest of reality.
        let mut out = Vec::new();
        let start = FactKey::new(entity, FactType::MIN);
        for (key, values) in self.facts.range(start..) {
            if key.entity != entity {
                break;
            }
            for (v, p) in values.iter() {
                out.push((*key, Fact::new(*v, *p)));
            }
        }
        out
    }

    fn apply(&mut self, batch: CommitBatch) {
        // Entities whose watched facts this batch touches, re-placed once after the whole batch
        // lands — so an entity whose three position axes all change is placed once, from its
        // final facts.
        let mut moved: BTreeSet<EntityId> = BTreeSet::new();
        let mut written: Written = BTreeMap::new();
        for resolution in batch.resolutions {
            let key = match &resolution {
                Resolution::One { key, .. }
                | Resolution::Many { key, .. }
                | Resolution::Clear { key } => *key,
            };
            if self.change_window > 0 {
                written.entry(key.fact_type).or_default().insert(key.entity);
            }
            if self.watched(key.fact_type) {
                moved.insert(key.entity);
            }
            match resolution {
                Resolution::One { key, fact } => {
                    self.clear_key(key);
                    self.insert_value(key, fact);
                }
                Resolution::Many { key, facts } => {
                    self.clear_key(key);
                    for fact in facts {
                        self.insert_value(key, fact);
                    }
                }
                Resolution::Clear { key } => {
                    self.clear_key(key);
                }
            }
        }
        self.tick = batch.tick;
        self.reproject(moved);
        if self.change_window > 0 {
            self.changes.push_back((batch.tick, written));
            while self.changes.len() > self.change_window {
                self.changes.pop_front();
            }
        }
    }

    fn state_hash(&self) -> StateHash {
        // O(1): the running hasher was maintained by every seed and apply; the contract test
        // below holds it equal to a full rescan (Vol. V Ch. 4 §4.2).
        self.hasher.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::{CommitBatch, MemoryStore, RealityStore, Resolution};
    use crate::fact::{Cause, Fact, FactKey, FactType, Provenance, SystemId};
    use crate::hash::StateHasher;
    use crate::identity::EntityId;
    use crate::system::CommittedView;
    use crate::value::Value;

    const HEAT: FactType = FactType::new("test.heat");
    const NEIGHBOUR: FactType = FactType::new("test.neighbour");

    fn fact(v: i64) -> Fact {
        Fact::new(
            Value::Int(v),
            Provenance::new(SystemId::new("t"), 0, Cause::new("seed")),
        )
    }

    /// The digest a fresh rescan of `store` would produce — the reference the incremental
    /// hasher is held to.
    fn rescan_hash(store: &MemoryStore) -> crate::hash::StateHash {
        let mut hasher = StateHasher::new();
        for e in 0..100u64 {
            for (key, f) in store.facts_of(EntityId::from_raw(e)) {
                hasher.add_fact(&super::triple_bytes(key, &f.value));
            }
        }
        hasher.finish()
    }

    #[test]
    fn incremental_hash_matches_full_rescan() {
        // Seed, overwrite, accumulate a set, tombstone — after each commit the running
        // digest must equal a from-scratch rescan (Vol. V Ch. 4 §4.2).
        let e1 = EntityId::from_raw(1);
        let e2 = EntityId::from_raw(2);
        let mut store = MemoryStore::new();
        store.seed(FactKey::new(e1, HEAT), fact(10));
        store.seed(FactKey::new(e2, NEIGHBOUR), fact(1));
        store.seed(FactKey::new(e2, NEIGHBOUR), fact(3));
        assert_eq!(store.state_hash(), rescan_hash(&store));

        let mut batch = CommitBatch::new(1);
        batch.resolutions.push(Resolution::One {
            key: FactKey::new(e1, HEAT),
            fact: fact(11),
        });
        batch.resolutions.push(Resolution::Many {
            key: FactKey::new(e2, NEIGHBOUR),
            facts: vec![fact(3), fact(5)],
        });
        store.apply(batch);
        assert_eq!(store.state_hash(), rescan_hash(&store));

        let mut clear = CommitBatch::new(2);
        clear.resolutions.push(Resolution::Clear {
            key: FactKey::new(e1, HEAT),
        });
        store.apply(clear);
        assert_eq!(store.state_hash(), rescan_hash(&store));
    }

    #[test]
    fn entities_with_tracks_commits() {
        let e1 = EntityId::from_raw(1);
        let e2 = EntityId::from_raw(2);
        let mut store = MemoryStore::new();
        store.seed(FactKey::new(e2, HEAT), fact(20));
        store.seed(FactKey::new(e1, HEAT), fact(10));
        // Deterministic ascending order regardless of seed order.
        assert_eq!(store.entities_with(HEAT), vec![e1, e2]);
        assert!(store.entities_with(NEIGHBOUR).is_empty());

        // A tombstone removes the entity from the index.
        let mut batch = CommitBatch::new(1);
        batch.resolutions.push(Resolution::Clear {
            key: FactKey::new(e1, HEAT),
        });
        store.apply(batch);
        assert_eq!(store.entities_with(HEAT), vec![e2]);
    }

    #[test]
    fn read_range_returns_the_slice_in_order() {
        let e1 = EntityId::from_raw(1);
        let mut store = MemoryStore::new();
        for v in [5, 1, 9, 3, 7] {
            store.seed(FactKey::new(e1, NEIGHBOUR), fact(v));
        }
        let got: Vec<i64> = store
            .read_range(FactKey::new(e1, NEIGHBOUR), &Value::Int(3), &Value::Int(7))
            .into_iter()
            .map(|f| f.value.as_int().unwrap())
            .collect();
        assert_eq!(got, vec![3, 5, 7]);
        assert!(store
            .read_range(FactKey::new(e1, NEIGHBOUR), &Value::Int(8), &Value::Int(2))
            .is_empty());
    }

    #[test]
    fn a_fact_about_a_pair_is_its_own_fact() {
        // Erin's beliefs about where Bob and the cat are: two facts of one type, each about a
        // different entity, neither the same fact as Erin's own value of that type.
        let (erin, bob, cat) = (
            EntityId::from_raw(1),
            EntityId::from_raw(2),
            EntityId::from_raw(3),
        );
        let mut store = MemoryStore::new();
        store.seed(FactKey::pair(erin, HEAT, cat), fact(30));
        store.seed(FactKey::pair(erin, HEAT, bob), fact(20));
        store.seed(FactKey::new(erin, HEAT), fact(10));
        assert_eq!(
            store.read(FactKey::pair(erin, HEAT, bob)).unwrap(),
            fact(20)
        );
        assert_eq!(store.read(FactKey::new(erin, HEAT)).unwrap(), fact(10));
        assert!(
            store.read(FactKey::pair(bob, HEAT, erin)).is_none(),
            "pairs are directed"
        );
        // All of Erin's, ordered by what they are about; her own value is not among them.
        assert_eq!(
            store.read_about(erin, HEAT),
            vec![(bob, fact(20)), (cat, fact(30))]
        );
        assert!(store.read_about(erin, NEIGHBOUR).is_empty());
        assert_eq!(store.facts_of(erin).len(), 3);
        assert_eq!(store.state_hash(), rescan_hash(&store));
    }

    #[test]
    fn clearing_one_pair_leaves_the_holder_indexed_while_it_holds_another() {
        let (erin, bob, cat) = (
            EntityId::from_raw(1),
            EntityId::from_raw(2),
            EntityId::from_raw(3),
        );
        let mut store = MemoryStore::new();
        store.seed(FactKey::pair(erin, HEAT, bob), fact(20));
        store.seed(FactKey::pair(erin, HEAT, cat), fact(30));
        assert_eq!(store.entities_with(HEAT), vec![erin]);
        let mut batch = CommitBatch::new(1);
        batch.resolutions.push(Resolution::Clear {
            key: FactKey::pair(erin, HEAT, bob),
        });
        store.apply(batch);
        assert_eq!(
            store.entities_with(HEAT),
            vec![erin],
            "she still believes in the cat"
        );
        assert_eq!(store.read_about(erin, HEAT), vec![(cat, fact(30))]);
        assert_eq!(store.state_hash(), rescan_hash(&store));
        let mut batch = CommitBatch::new(2);
        batch.resolutions.push(Resolution::Clear {
            key: FactKey::pair(erin, HEAT, cat),
        });
        store.apply(batch);
        assert!(store.entities_with(HEAT).is_empty());
        assert!(store.is_empty());
    }

    #[test]
    fn a_pair_never_hashes_like_a_single() {
        // The same holder, type, and value — once of her own, once about entity 0 — are
        // different facts, and the digest must tell them apart.
        let erin = EntityId::from_raw(1);
        let mut own = MemoryStore::new();
        own.seed(FactKey::new(erin, HEAT), fact(10));
        let mut paired = MemoryStore::new();
        paired.seed(FactKey::pair(erin, HEAT, EntityId::from_raw(0)), fact(10));
        assert_ne!(own.state_hash(), paired.state_hash());
    }

    #[test]
    fn facts_of_returns_only_that_entity() {
        let e1 = EntityId::from_raw(1);
        let e2 = EntityId::from_raw(2);
        let mut store = MemoryStore::new();
        store.seed(FactKey::new(e1, HEAT), fact(10));
        store.seed(FactKey::new(e1, NEIGHBOUR), fact(2));
        store.seed(FactKey::new(e2, HEAT), fact(20));
        let of_e1 = store.facts_of(e1);
        assert_eq!(of_e1.len(), 2);
        assert!(of_e1.iter().all(|(k, _)| k.entity == e1));
    }
}
