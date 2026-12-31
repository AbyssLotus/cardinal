//! Gatherings (Vol. III Ch. 5; Amendment A-133): a town comes together every so many days, and when
//! someone marries, dies, is born, or comes to head it.
//!
//! Society only says that there is one, what for, and where. Who goes is for each to decide, and what
//! comes of it is whatever people do when they are all in one place.

use crate::schema::{
    BIRTH, BOND, CALLED, GATHERING, GATHERS_AT, HEAD, HEALTH, MEMBER, MOURNS, SPOUSES, TEMPERAMENT,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use std::collections::BTreeSet;

/// [`GATHERING`]: a day the town keeps, every so many.
pub const FEAST: i64 = 1;
/// [`GATHERING`]: two of them are married.
pub const WEDDING: i64 = 2;
/// [`GATHERING`]: one of them has died.
pub const WAKE: i64 = 3;
/// [`GATHERING`]: a child is born to one of them.
pub const NAMING: i64 = 4;
/// [`GATHERING`]: someone new heads the town.
pub const WELCOME: i64 = 5;

const DAY_MS: u64 = 86_400_000;

kernel::world_rules! {
    /// When towns come together (Amendment A-133). Without these, they never do.
    pub struct GatheringRules in "rules.gatherings" {
        /// From when in the day, in seconds.
        from_seconds,
        /// Until when.
        to_seconds,
        /// How many days a town mourns whoever of it has died (Amendment A-134).
        mourn_days,
    }
}

const READS: &[FactType] = &[
    BIRTH,
    BOND,
    CALLED,
    GATHERING,
    GATHERS_AT,
    HEAD,
    HEALTH,
    MEMBER,
    MOURNS,
    TEMPERAMENT,
];
const WRITES: &[FactType] = &[CALLED, GATHERING, MOURNS];

/// Calls towns together.
pub struct Gatherings {
    clock: SimClock,
    rules: GatheringRules,
}

impl Gatherings {
    /// By `rules`, on `clock`.
    pub const fn new(clock: SimClock, rules: GatheringRules) -> Self {
        Self { clock, rules }
    }

    /// What has happened since `since` that a town comes together for: `(the town, [what, whom it is
    /// about, whom else], what it follows from)`.
    fn occasions(view: &dyn CommittedView, since: u64) -> Vec<(EntityId, [i64; 3], FactKey)> {
        let changed = |fact| {
            let all = view.changed_since(fact, since);
            all.unwrap_or_else(|| view.entities_with(fact))
        };
        let new = |tick: u64| tick > since;
        let town = |who| match view.read(FactKey::new(who, MEMBER)).map(|f| f.value) {
            Some(Value::Entity(town)) => Some(town),
            _ => None,
        };
        let raw = |who: EntityId| who.raw() as i64;
        let mut out = Vec::new();
        for a in changed(BOND) {
            for (b, f) in view.read_about(a, BOND) {
                if a < b && f.value == Value::Int(SPOUSES) && new(f.provenance.tick) {
                    let both: BTreeSet<EntityId> =
                        [town(a), town(b)].into_iter().flatten().collect();
                    let from = FactKey::pair(a, BOND, b);
                    out.extend(
                        both.into_iter()
                            .map(|t| (t, [WEDDING, raw(a), raw(b)], from)),
                    );
                }
            }
        }
        for who in changed(HEALTH) {
            let key = FactKey::new(who, HEALTH);
            let died = view.read(key);
            let died = died.is_some_and(|f| f.value == Value::Int(0) && new(f.provenance.tick));
            let person = view.read(FactKey::new(who, TEMPERAMENT)).is_some();
            if let (true, Some(town)) = (died && person, town(who)) {
                out.push((town, [WAKE, raw(who), raw(who)], key));
            }
        }
        for child in changed(BIRTH) {
            let key = FactKey::new(child, BIRTH);
            let born = view.read(key).filter(|f| new(f.provenance.tick));
            if let Some(Value::Entity(bore)) = born.map(|f| f.value) {
                out.extend(town(bore).map(|t| (t, [NAMING, raw(child), raw(bore)], key)));
            }
        }
        for town in changed(HEAD) {
            let key = FactKey::new(town, HEAD);
            let head = view.read(key).filter(|f| new(f.provenance.tick));
            if let Some(Value::Entity(head)) = head.map(|f| f.value) {
                out.push((town, [WELCOME, raw(head), raw(head)], key));
            }
        }
        out
    }
}

/// What a gathering of `kind` is called, for the record.
const fn named(kind: i64) -> &'static str {
    match kind {
        WEDDING => "wedding",
        WAKE => "wake",
        NAMING => "naming",
        WELCOME => "welcome",
        _ => "feast",
    }
}

impl System for Gatherings {
    fn id(&self) -> SystemId {
        SystemId::new("society.gatherings")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            let cause = Cause::new(why);
            out.push(Proposal::new(self.id(), key, basis, change, cause).because_of(from));
        };
        let mut called = BTreeSet::new();
        let mut mourned = BTreeSet::new();
        if basis > 0 {
            for (town, what, from) in Self::occasions(view, basis - 1) {
                if what[0] == WAKE && self.rules.mourn_days > 0 {
                    let mourns = FactKey::new(town, MOURNS);
                    if mourned.insert(town) {
                        let dead = Value::Entity(EntityId::from_raw(what[1] as u64));
                        push(mourns, Change::Set(dead), "a_death", Some(from));
                    }
                }
                let gathers = view.read(FactKey::new(town, GATHERS_AT)).is_some();
                let key = FactKey::pair(town, CALLED, EntityId::from_raw(what[1] as u64));
                // Once over any one person: whatever else there is to say of them is said there too. But a
                // death is not to be passed over.
                let already = view.read(key).is_some() && what[0] != WAKE;
                if gathers && !already && called.insert(key) {
                    push(
                        key,
                        Change::Set(Value::Vec3(what)),
                        named(what[0]),
                        Some(from),
                    );
                }
            }
        }
        let now = self.clock.ms_at(ctx.tick());
        for town in view.entities_with(MOURNS) {
            let key = FactKey::new(town, MOURNS);
            let since = view.read(key).map_or(0, |f| f.provenance.tick);
            let over = self.rules.mourn_days.max(0) as u64 * DAY_MS;
            if now.saturating_sub(self.clock.ms_at(since)) >= over && !mourned.contains(&town) {
                push(key, Change::Tombstone, "over", None);
            }
        }
        let (today, time) = (now / DAY_MS, (now % DAY_MS / 1000) as i64);
        let on = (self.rules.from_seconds..self.rules.to_seconds).contains(&time);
        let opens = today * DAY_MS + self.rules.from_seconds.max(0) as u64 * 1000;
        for town in view.entities_with(GATHERS_AT) {
            let key = FactKey::new(town, GATHERING);
            let is_on = view.read(key).is_some();
            if !on {
                if is_on {
                    push(key, Change::Tombstone, "over", None);
                }
                continue;
            }
            if is_on {
                continue;
            }
            // The first thing they were called for before the hour came; else, the day they keep. Nobody
            // makes merry over the dead.
            let dead = |who: i64| {
                let health = view.read(FactKey::new(EntityId::from_raw(who as u64), HEALTH));
                health.is_some_and(|f| f.value == Value::Int(0))
            };
            let first = view
                .read_about(town, CALLED)
                .into_iter()
                .filter(|(_, f)| self.clock.ms_at(f.provenance.tick) < opens)
                .min_by_key(|(about, f)| (f.provenance.tick, *about));
            if let Some((about, f)) = first {
                let Some(what) = f.value.as_vec3() else {
                    continue;
                };
                let call = FactKey::pair(town, CALLED, about);
                if what[0] != WAKE && (dead(what[1]) || dead(what[2])) {
                    if !called.contains(&call) {
                        push(call, Change::Tombstone, "called_off", None);
                    }
                    continue; // and there is the next, a moment later
                }
                push(key, Change::Set(f.value), named(what[0]), Some(call));
                if !called.contains(&call) {
                    push(call, Change::Tombstone, "held", None);
                }
                continue;
            }
            let place = view.read(FactKey::new(town, GATHERS_AT));
            let every = place
                .and_then(|f| f.value.as_vec3())
                .map_or(0, |[_, n, _]| n);
            if every > 0 && (today + 1) % every as u64 == 0 {
                let feast = Value::Vec3([FEAST, 0, 0]);
                push(key, Change::Set(feast), "feast", None);
            }
        }
        out
    }
}
