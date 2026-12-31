//! What a town knows someone for (Amendment A-136): their name in it.
//!
//! One hears of a theft, and in a month one has forgotten it. But what enough of a town knew of someone
//! at one time stays with their name for longer than anyone remembers why. Nobody gives anyone a name:
//! it is made of what people believe, true or not. It is known to everyone there, and nowhere else.

use crate::schema::{HEALTH, MEMBER, NAME, TALE, TALE_BY, TALE_KIND, TALE_TO, YOUTH};
use crate::CAST_OUT;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

const READS: &[FactType] = &[
    HEALTH, MEMBER, NAME, TALE, TALE_BY, TALE_KIND, TALE_TO, YOUTH,
];
const WRITES: &[FactType] = &[NAME];
const FULL: i64 = 10_000;

kernel::world_rules! {
    /// What it takes to have a name in a town (Amendment A-136). Without these, nobody has one.
    pub struct NameRules in "rules.names" {
        /// How many in a hundred of its grown people must know of a deed for it to count.
        known_percent,
        /// How much of a name is gone in a day, once there is less to it than there was.
        fade_per_day,
        /// How much there must be to it for it to be one.
        least,
    }
}

/// Each town, once a day, making up its mind about people.
pub struct Names {
    daily: Step,
    rules: NameRules,
    /// What each kind of deed one may be known for is worth.
    worth: Vec<(i64, i64)>,
}

impl Names {
    /// By `rules`, on `clock`, where deeds are worth what `worth` says.
    pub fn new(clock: SimClock, rules: NameRules, worth: Vec<(i64, i64)>) -> Self {
        let daily = clock.step(86_400_000);
        Self {
            daily,
            rules,
            worth,
        }
    }

    /// What `tale` tells of, and whom it is to anyone's credit, or not: whoever did it; or, of being cast
    /// out, whoever was.
    fn of(view: &dyn CommittedView, tale: EntityId) -> Option<(i64, EntityId)> {
        let kind = view.read(FactKey::new(tale, TALE_KIND))?.value.as_int()?;
        let whose = if kind == CAST_OUT { TALE_TO } else { TALE_BY };
        match view.read(FactKey::new(tale, whose))?.value {
            Value::Entity(who) => Some((kind, who)),
            _ => None,
        }
    }

    /// What `people`, the grown of a town, know of each person, all in all: `[how much for them, or against,
    /// what for most of all, how many know of that]`.
    fn known_for(
        &self,
        view: &dyn CommittedView,
        people: &[EntityId],
    ) -> BTreeMap<EntityId, [i64; 3]> {
        let mut know: BTreeMap<EntityId, i64> = BTreeMap::new();
        for me in people {
            for (tale, f) in view.read_about(*me, TALE) {
                // What one says of oneself is no name, whether it is to oneself or to others.
                let of = Self::of(view, tale);
                let from = f.value.as_vec3().map(|[_, from, _]| from);
                if of.is_some_and(|(_, who)| who != *me && from != Some(who.raw() as i64)) {
                    *know.entry(tale).or_insert(0) += 1;
                }
            }
        }
        let of = people.len().max(1) as i64;
        let mut sums: BTreeMap<EntityId, (i64, BTreeMap<i64, (i64, i64)>)> = BTreeMap::new();
        for (tale, n) in know {
            if n * 100 < of * self.rules.known_percent {
                continue;
            }
            let Some((kind, by)) = Self::of(view, tale) else {
                continue;
            };
            let Some(&(_, worth)) = self.worth.iter().find(|(k, _)| *k == kind) else {
                continue;
            };
            let much = worth * n / of;
            let (sum, kinds) = sums.entry(by).or_default();
            *sum += much;
            let slot = kinds.entry(kind).or_insert((0, 0));
            *slot = (slot.0 + much.abs(), slot.1.max(n));
        }
        sums.into_iter()
            .map(|(who, (sum, kinds))| {
                // For what counts most, of what goes the way the whole does.
                let same = |kind: i64| {
                    let worth = self.worth.iter().find(|(k, _)| *k == kind);
                    worth.is_some_and(|(_, w)| w.signum() == sum.signum())
                };
                let most = kinds.into_iter().filter(|(k, _)| same(*k));
                let most = most.max_by_key(|(k, (much, _))| (*much, std::cmp::Reverse(*k)));
                let (kind, (_, n)) = most.unwrap_or((0, (0, 0)));
                (who, [sum.clamp(-FULL, FULL), kind, n])
            })
            .collect()
    }
}

impl System for Names {
    fn id(&self) -> SystemId {
        SystemId::new("culture.names")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        self.daily.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let mut towns: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
        for who in view.entities_with(MEMBER) {
            let health = view.read(FactKey::new(who, HEALTH));
            let alive = health.is_some_and(|f| f.value.as_int() > Some(0));
            let grown = view.read(FactKey::new(who, YOUTH)).is_none();
            let town = view.read(FactKey::new(who, MEMBER)).map(|f| f.value);
            if let (true, true, Some(Value::Entity(town))) = (alive, grown, town) {
                towns.entry(town).or_default().push(who);
            }
        }
        let mut out = Vec::new();
        let named = view.entities_with(NAME).into_iter();
        let all: BTreeSet<EntityId> = towns.keys().copied().chain(named).collect();
        for town in all {
            let people = towns.remove(&town).unwrap_or_default();
            let known = self.known_for(view, &people);
            let had: BTreeMap<EntityId, [i64; 3]> = view
                .read_about(town, NAME)
                .into_iter()
                .filter_map(|(who, f)| Some((who, f.value.as_vec3()?)))
                .collect();
            let whom: BTreeSet<EntityId> = known.keys().chain(had.keys()).copied().collect();
            for who in whom {
                let [due, for_what, n] = known.get(&who).copied().unwrap_or([0; 3]);
                let was = had.get(&who).copied();
                let [now, what, of] = was.unwrap_or([0; 3]);
                // More of the same is taken up at once, and so is whatever changes a town's mind; but what
                // people no longer speak of goes slowly.
                let more = due.abs() > now.abs() && due.signum() * now.signum() >= 0;
                let next = if more {
                    [due, for_what, n]
                } else {
                    // Its own fading, and all there is to be said the other way.
                    let against = if due.signum() * now.signum() < 0 {
                        due.abs()
                    } else {
                        0
                    };
                    let least = if against > 0 { 0 } else { due.abs() };
                    let left = now.abs() - self.rules.fade_per_day - against / 10;
                    [now.signum() * left.max(least), what, of]
                };
                let key = FactKey::pair(town, NAME, who);
                let (change, why) = match (next[0].abs() >= self.rules.least.max(1), was) {
                    (true, Some(was)) if was == next => continue,
                    (true, _) if more && next[0] < 0 => {
                        (Change::Set(Value::Vec3(next)), "ill_famed")
                    }
                    (true, _) if more => (Change::Set(Value::Vec3(next)), "well_known"),
                    (true, _) => (Change::Set(Value::Vec3(next)), "less_spoken_of"),
                    (false, Some(_)) => (Change::Tombstone, "lived_down"),
                    (false, None) => continue,
                };
                let cause = Cause::new(why);
                out.push(Proposal::new(
                    self.id(),
                    key,
                    ctx.basis_tick(),
                    change,
                    cause,
                ));
            }
        }
        out
    }
}
