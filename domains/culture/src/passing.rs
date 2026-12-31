//! How customs pass from one to another, change, begin and die out (Amendment A-135).
//!
//! Nobody decides what a town holds to. Each of its people holds what they do for what they were brought
//! up to, whom they live among, and what they have known people do; and what the town holds is what
//! enough of them do.

use crate::schema::{
    AFFECTION, CUSTOM, HEALTH, KEEPS, MEMBER, MOTIVE, PARENT, TALE, TALE_AMID, TALE_BY, TALE_KIND,
    YOUTH,
};
use crate::ALWAYS;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use std::collections::BTreeMap;

const READS: &[FactType] = &[
    AFFECTION, CUSTOM, HEALTH, KEEPS, MEMBER, MOTIVE, PARENT, TALE, TALE_AMID, TALE_BY, TALE_KIND,
    YOUTH,
];
const WRITES: &[FactType] = &[CUSTOM, KEEPS];
/// As strongly as anything can be held.
const FULL: i64 = 10_000;
const DAY_MS: u64 = 86_400_000;
/// `mind.motive`: going one's own way — Minds'; and how much of it most have.
const INDEPENDENCE: i64 = 17;
const ORDINARY: i64 = 50;

kernel::world_rules! {
    /// How customs pass from one to another (Amendment A-135). Without these, people hold for good to what
    /// they held at the start.
    pub struct PassingRules in "rules.passing" {
        /// How much of what a deed is worth goes into what one holds of such deeds, on learning of it, in
        /// percent.
        learn_percent,
        /// How much of the way to what those they live among hold the grown go in a day, in thousandths.
        settle_per_thousand,
        /// And children to what their parents do.
        upbringing_per_thousand,
        /// How much less strongly each holds to everything, each day.
        fade_per_day,
        /// How strongly one must hold to something for one to be counted as holding to it.
        counts_above,
        /// How many in a hundred of a town's grown people must, for it to be a custom of the town.
        common_percent,
    }
}

/// What someone holds, by the deed and the occasion.
type Held = BTreeMap<(i64, i64), i64>;

/// Everyone, learning what is done and what is not.
pub struct Passing {
    clock: SimClock,
    rules: PassingRules,
    /// What each kind of deed there may be a custom about is worth to whoever it is done to: `(the kind of
    /// tale, the deed, its worth)`.
    worth: Vec<(i64, i64, i64)>,
}

fn held(view: &dyn CommittedView, who: EntityId) -> Held {
    let all = view.read_all(FactKey::new(who, KEEPS)).into_iter();
    all.filter_map(|f| f.value.as_vec3())
        .map(|[deed, when, much]| ((deed, when), much))
        .collect()
}

impl Passing {
    /// By `rules`, on `clock`, where deeds are worth what `worth` says.
    pub const fn new(clock: SimClock, rules: PassingRules, worth: Vec<(i64, i64, i64)>) -> Self {
        Self {
            clock,
            rules,
            worth,
        }
    }

    /// What `me` makes of what it has just learned was done: that it is not to be done, the more so the
    /// worse it is; or, if those it is fond of do it, or it does so itself, that there is not so much in
    /// it. What is good, it sees done by those it is fond of, and comes to think that it is what one does.
    fn learn(&self, view: &dyn CommittedView, me: EntityId, tale: EntityId, holds: &mut Held) {
        let int = |fact| {
            let known = view.read(FactKey::new(tale, fact));
            known.and_then(|f| f.value.as_int())
        };
        let kind = int(TALE_KIND);
        let Some(&(_, deed, worth)) = self.worth.iter().find(|(k, _, _)| Some(*k) == kind) else {
            return;
        };
        let by = match view.read(FactKey::new(tale, TALE_BY)).map(|f| f.value) {
            Some(Value::Entity(by)) => by,
            _ => return,
        };
        let fond = match by == me {
            true => FULL,
            false => view
                .read(FactKey::pair(me, AFFECTION, by))
                .and_then(|f| f.value.as_int())
                .unwrap_or(0)
                .clamp(0, FULL),
        };
        let amid = int(TALE_AMID).unwrap_or(0);
        let when: Vec<i64> = match amid {
            0 => vec![ALWAYS],
            _ => crate::OCCASIONS
                .iter()
                .map(|(_, when)| *when)
                .filter(|when| amid & when != 0)
                .collect(),
        };
        let much = worth * self.rules.learn_percent / 100;
        for when in when {
            let slot = holds.entry((deed, when)).or_insert(0);
            let was = *slot;
            // What one holds already, one hardly needs telling.
            let room = |by: i64| by * (FULL - was.abs()) / FULL;
            *slot = if much > 0 {
                (was + room(much * (FULL + fond) / (2 * FULL))).min(FULL)
            } else if 2 * fond <= FULL {
                (was + room(much * (FULL - 2 * fond) / FULL)).max(-FULL)
            } else if was < 0 {
                (was - much * (2 * fond - FULL) / FULL).min(0)
            } else {
                was
            };
        }
    }

    /// A day's worth of living among others, for `town`'s `people`: `(who, what they hold, whether they are
    /// a child)`.
    fn settle(&self, view: &dyn CommittedView, people: &mut [(EntityId, Held, bool)]) {
        let r = self.rules;
        let mut all: Vec<(i64, i64)> = people.iter().flat_map(|p| p.1.keys().copied()).collect();
        all.sort_unstable();
        all.dedup();
        let before: BTreeMap<EntityId, Held> = people.iter().map(|p| (p.0, p.1.clone())).collect();
        let grown = people.iter().filter(|p| !p.2).count().max(1) as i64;
        for of in all {
            let holds = |who: &EntityId| before[who].get(&of).copied().unwrap_or(0);
            let sum: i64 = people.iter().filter(|p| !p.2).map(|p| holds(&p.0)).sum();
            let town = sum / grown;
            for (who, held, child) in people.iter_mut() {
                let mine = holds(who);
                let (toward, pace) = if *child {
                    let parents: Vec<i64> = view
                        .read_about(*who, PARENT)
                        .iter()
                        .filter(|(p, _)| before.contains_key(p))
                        .map(|(p, _)| holds(p))
                        .collect();
                    let theirs = match parents.len() as i64 {
                        0 => town,
                        n => parents.iter().sum::<i64>() / n,
                    };
                    (theirs, r.upbringing_per_thousand)
                } else {
                    // Those who go their own way go less by what others do.
                    let dials = view.read_all(FactKey::new(*who, MOTIVE));
                    let mut dials = dials.into_iter().filter_map(|f| f.value.as_vec3());
                    let own_way = dials
                        .find(|[which, _, _]| *which == INDEPENDENCE)
                        .map_or(ORDINARY, |[_, dial, _]| dial.clamp(0, 2 * ORDINARY));
                    let pace = r.settle_per_thousand * (2 * ORDINARY - own_way) / ORDINARY;
                    (town, pace)
                };
                let now = mine + (toward - mine) * pace.clamp(0, 1_000) / 1_000;
                let now = now.signum() * (now.abs() - r.fade_per_day).max(0);
                held.insert(of, now);
            }
        }
    }

    /// What `town` holds to, by what its grown `people` do: `[deed, occasion, -1 or 1]`.
    fn common(&self, people: &[(EntityId, Held, bool)]) -> Vec<Value> {
        let grown = people.iter().filter(|p| !p.2);
        let mut count: BTreeMap<(i64, i64, i64), i64> = BTreeMap::new();
        let mut of = 0;
        for (_, holds, _) in grown {
            of += 1;
            for ((deed, when), much) in holds {
                if much.abs() >= self.rules.counts_above.max(1) {
                    *count.entry((*deed, *when, much.signum())).or_insert(0) += 1;
                }
            }
        }
        let enough = count
            .into_iter()
            .filter(|(_, n)| n * 100 >= of * self.rules.common_percent);
        enough
            .map(|((deed, when, sign), _)| Value::Vec3([deed, when, sign]))
            .collect()
    }
}

impl System for Passing {
    fn id(&self) -> SystemId {
        SystemId::new("culture.passing")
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
        let mut now: BTreeMap<EntityId, (Held, Option<FactKey>)> = BTreeMap::new();
        let lately = match basis {
            0 => Some(Vec::new()),
            b => view.changed_since(TALE, b - 1),
        };
        let lately = lately.unwrap_or_else(|| view.entities_with(TALE));
        let alive = |who| {
            let health = view.read(FactKey::new(who, HEALTH));
            health.is_some_and(|f| f.value.as_int() > Some(0))
        };
        let town_of = |who| match view.read(FactKey::new(who, MEMBER)).map(|f| f.value) {
            Some(Value::Entity(town)) => Some(town),
            _ => None,
        };
        for me in lately.into_iter().filter(|me| alive(*me)) {
            for (tale, f) in view.read_about(me, TALE) {
                // As sure as it is, and was before it last heard of it: what it knew, it has made what it
                // will of.
                let news = f
                    .value
                    .as_vec3()
                    .is_some_and(|[sure, _, was]| sure > was && was == 0);
                if f.provenance.tick != basis || !news {
                    continue;
                }
                let slot = now.entry(me).or_insert_with(|| (held(view, me), None));
                self.learn(view, me, tale, &mut slot.0);
                slot.1 = slot.1.or(Some(FactKey::pair(me, TALE, tale)));
            }
        }
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            let cause = Cause::new(why);
            out.push(Proposal::new(self.id(), key, basis, change, cause).because_of(from));
        };
        let day = |tick| self.clock.ms_at(tick) / DAY_MS;
        let dawn = day(ctx.tick()) != day(basis);
        if dawn {
            let mut towns: BTreeMap<EntityId, Vec<(EntityId, Held, bool)>> = BTreeMap::new();
            for who in view.entities_with(MEMBER) {
                if let (Some(town), true) = (town_of(who), alive(who)) {
                    let holds = now.get(&who).map(|(h, _)| h.clone());
                    let holds = holds.unwrap_or_else(|| held(view, who));
                    let child = view.read(FactKey::new(who, YOUTH)).is_some();
                    towns.entry(town).or_default().push((who, holds, child));
                }
            }
            for (town, mut people) in towns {
                self.settle(view, &mut people);
                let key = FactKey::new(town, CUSTOM);
                let (theirs, were) = (self.common(&people), view.read_all(key));
                for f in were.iter().filter(|f| !theirs.contains(&f.value)) {
                    push(key, Change::Remove(f.value), "died_out", None);
                }
                for v in theirs
                    .iter()
                    .filter(|v| were.iter().all(|f| f.value != **v))
                {
                    push(key, Change::Add(*v), "took_hold", None);
                }
                for (who, holds, _) in people {
                    let from = now.get(&who).and_then(|(_, from)| *from);
                    now.insert(who, (holds, from));
                }
            }
        }
        for (who, (holds, from)) in now {
            let key = FactKey::new(who, KEEPS);
            let were = held(view, who);
            let why = if from.is_some() {
                "came_to_know"
            } else {
                "lived_among_them"
            };
            for (&(deed, when), &much) in &were {
                if holds.get(&(deed, when)) != Some(&much) {
                    push(
                        key,
                        Change::Remove(Value::Vec3([deed, when, much])),
                        why,
                        from,
                    );
                }
            }
            for (&(deed, when), &much) in &holds {
                if much != 0 && were.get(&(deed, when)) != Some(&much) {
                    push(key, Change::Add(Value::Vec3([deed, when, much])), why, from);
                }
            }
        }
        out
    }
}
