//! Posts and offices (Vol. III Ch. 5 *Role*, Ch. 9 *Succession*; Amendment A-65): what someone's
//! death leaves undone. A job whose holder is gone falls open, and whoever of a town goes to take it
//! up has it, and belongs there if they belonged nowhere (Amendment A-68);
//! a town whose head is gone has the one its people think best of.

use crate::judgement::BANISHED;
use crate::schema::{
    ACT_TAKE_POST, AFFECTION, ANGER, HEAD, HEALTH, IMPRESSION, JOB_LAST, JOB_OPEN, JOB_TO, MEMBER,
    MOTIVE, OWNER, RESPECT, ROLE, SENTENCE, SWORN, TEMPERAMENT, YOUTH,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The dials that make a person want to lead (**Minds'**, Amendment A-51), and a dial's middle.
const STATUS: i64 = 10;
const POWER: i64 = 11;
const ORDINARY: i64 = 50;
/// How much a point of ambition counts for in a choice of head, in hundredths of a percent of
/// one person's fondness.
const AMBITION: i64 = 40;

/// The dials that make people think someone fit to lead them: honour, kindness, firmness, and minding
/// the rules — Minds'.
const FIT_TO_LEAD: [i64; 4] = [12, 14, 108, 109];

const POSTS_READS: &[FactType] = &[
    IMPRESSION,
    ACT_TAKE_POST,
    AFFECTION,
    ANGER,
    HEAD,
    HEALTH,
    JOB_LAST,
    JOB_OPEN,
    JOB_TO,
    MEMBER,
    MOTIVE,
    OWNER,
    RESPECT,
    ROLE,
    SENTENCE,
    SWORN,
    TEMPERAMENT,
    YOUTH,
];
const POSTS_WRITES: &[FactType] = &[ACT_TAKE_POST, HEAD, JOB_LAST, JOB_OPEN, MEMBER, ROLE];

kernel::world_rules! {
    /// When a town will have its head no longer (Amendment A-85). Without these, one is head for life.
    pub struct HeadRules in "rules.heads" {
        /// How many of a town's people must be against its head, in percent.
        against_percent,
        /// How angry with them one must be, to be against them, in hundredths of a percent.
        anger_above,
        /// How many days a town gives whoever it has put in its head's place, before it turns against them
        /// in turn (Amendment A-120).
        settle_days,
        /// How much each point counts for, by which someone takes another to be honest, kind, firm or a
        /// keeper of the rules more than most, when a town chooses its head (Amendment A-125); in
        /// hundredths of a percent of one person's fondness.
        fit_points,
        /// How many each of those counts for who are in a plot against them together (Amendment A-98).
        sworn_weight,
    }
}

/// Who holds what, as people die and others come forward.
pub struct Posts {
    clock: SimClock,
    step: Step,
    heads: Option<HeadRules>,
}

impl Posts {
    /// Look for what has fallen open as often as `step` says; a town turns against its head by `heads`,
    /// if ever.
    pub const fn new(clock: SimClock, step: Step, heads: Option<HeadRules>) -> Self {
        Self { clock, step, heads }
    }

    /// Whether the people of `town` will have `head` no longer (Amendment A-85); and if there is a plot
    /// among them, whose it is (Amendment A-98).
    fn against(
        &self,
        view: &dyn CommittedView,
        town: EntityId,
        head: EntityId,
    ) -> (bool, Option<EntityId>) {
        let Some(r) = self.heads else {
            return (false, None);
        };
        let people = view.holding(MEMBER, Value::Entity(town)).into_iter();
        let people: Vec<EntityId> = people
            .filter(|p| *p != head && person(view, *p) && !young(view, *p))
            .collect();
        // Whom each is in it with. One alone is no plot.
        let with = |p: &EntityId| {
            entity(view, FactKey::pair(*p, SWORN, head)).filter(|l| people.contains(l))
        };
        let mut plots: BTreeMap<EntityId, i64> = BTreeMap::new();
        for leader in people.iter().filter_map(with) {
            *plots.entry(leader).or_default() += 1;
        }
        plots.retain(|_, sworn| *sworn > 1);
        let against: i64 = people
            .iter()
            .map(|p| {
                let angry = view
                    .read(FactKey::pair(*p, ANGER, head))
                    .and_then(|f| Level::from_value(f.value))
                    .is_some_and(|l| l.at(self.clock, view.tick(), 0, 10_000) >= r.anger_above);
                match with(p).is_some_and(|l| plots.contains_key(&l)) {
                    true => r.sworn_weight,
                    false => i64::from(angry),
                }
            })
            .sum();
        let plots = plots.into_iter().map(|(l, n)| (n, std::cmp::Reverse(l)));
        let leader = plots.max().map(|(_, l)| l.0);
        let enough = against > 0 && against * 100 >= people.len() as i64 * r.against_percent;
        (enough, leader)
    }

    /// The town whose `job` it is: the one that owns the job's store, or that its owner is of.
    fn town_of(view: &dyn CommittedView, job: EntityId) -> Option<EntityId> {
        let store = entity(view, FactKey::new(job, JOB_TO))?;
        let owner = entity(view, FactKey::new(store, OWNER)).unwrap_or(store);
        entity(view, FactKey::new(owner, MEMBER)).or_else(|| {
            let town = !view.holding(MEMBER, Value::Entity(owner)).is_empty();
            town.then_some(owner)
        })
    }

    /// The town `who` would come to belong to by taking up `job` (Amendment A-68): a person of no
    /// town, and not one cast out of it.
    fn joins(view: &dyn CommittedView, who: EntityId, job: EntityId) -> Option<EntityId> {
        let person = view.read(FactKey::new(who, TEMPERAMENT)).is_some();
        let town = Self::town_of(view, job).filter(|_| person)?;
        let sentence = view.read(FactKey::pair(town, SENTENCE, who));
        let out = sentence.and_then(|f| f.value.as_vec3());
        (out.map(|[kind, _, _]| kind) != Some(BANISHED)).then_some(town)
    }

    /// Whom the people of `town` would have for their head: of those living, whoever the others
    /// together are fondest of, and think most of (Amendment A-105), and who is not unwilling; the lowest id among equals. Never `but`.
    fn choice(
        &self,
        view: &dyn CommittedView,
        town: EntityId,
        but: Option<EntityId>,
    ) -> Option<EntityId> {
        let clock = self.clock;
        let people: Vec<EntityId> = view
            .holding(MEMBER, Value::Entity(town))
            .into_iter()
            .filter(|p| lives(view, *p) && !young(view, *p))
            .collect();
        let worth = |who: EntityId| {
            // And how angry with them (Amendment A-120).
            let angry: i64 = people
                .iter()
                .filter_map(|p| view.read(FactKey::pair(*p, ANGER, who)))
                .filter_map(|f| Level::from_value(f.value))
                .map(|l| l.at(clock, view.tick(), 0, 10_000))
                .sum();
            let fond: i64 = people
                .iter()
                .filter(|p| **p != who)
                .flat_map(|p| [AFFECTION, RESPECT].map(|fact| FactKey::pair(*p, fact, who)))
                .filter_map(|key| view.read(key))
                .filter_map(|f| f.value.as_int())
                .sum();
            let dials = view.read_all(FactKey::new(who, MOTIVE));
            let dials = dials.into_iter().filter_map(|f| f.value.as_vec3());
            let ambition: i64 = dials
                .filter(|[which, _, _]| [STATUS, POWER].contains(which))
                .map(|[_, dial, _]| dial - ORDINARY)
                .sum();
            // And what they take them to be like: a town wants someone honest, kind and firm, who keeps
            // to the rules (Amendment A-125).
            let fit: i64 = people
                .iter()
                .filter(|p| **p != who)
                .flat_map(|p| view.read_all(FactKey::pair(*p, IMPRESSION, who)))
                .filter_map(|f| f.value.as_vec3())
                .filter(|[which, _, _]| FIT_TO_LEAD.contains(which))
                .map(|[_, dial, _]| dial - ORDINARY)
                .sum();
            fond - angry + ambition * AMBITION + fit * self.heads.map_or(0, |r| r.fit_points)
        };
        people
            .iter()
            .copied()
            .filter(|p| Some(*p) != but)
            .max_by_key(|p| (worth(*p), std::cmp::Reverse(*p)))
    }
}

/// Whether `who` is someone living, and not a household or a beast.
fn person(view: &dyn CommittedView, who: EntityId) -> bool {
    view.read(FactKey::new(who, TEMPERAMENT)).is_some() && lives(view, who)
}

/// Whether `who` is a child (Amendment A-117): no child has a post, nor a say in who heads a town.
fn young(view: &dyn CommittedView, who: EntityId) -> bool {
    view.read(FactKey::new(who, YOUTH)).is_some()
}

/// Whether `who` is a person, and alive.
fn lives(view: &dyn CommittedView, who: EntityId) -> bool {
    let health = view.read(FactKey::new(who, HEALTH));
    health.is_some_and(|f| f.value != Value::Int(0))
}

fn entity(view: &dyn CommittedView, key: FactKey) -> Option<EntityId> {
    match view.read(key)?.value {
        Value::Entity(e) => Some(e),
        _ => None,
    }
}

impl System for Posts {
    fn id(&self) -> SystemId {
        SystemId::new("society.posts")
    }
    fn reads(&self) -> &'static [FactType] {
        POSTS_READS
    }
    fn writes(&self) -> &'static [FactType] {
        POSTS_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let asking = view.entities_with(ACT_TAKE_POST);
        let look = ctx.tick() % self.step.period_ticks.max(1) == 0;
        if asking.is_empty() && !look {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            let cause = Cause::new(why);
            out.push(
                Proposal::new(self.id(), key, ctx.basis_tick(), change, cause).because_of(from),
            );
        };
        // Who holds each job now, living or not.
        let mut held: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        for who in view.entities_with(ROLE) {
            if let Some(job) = entity(view, FactKey::new(who, ROLE)) {
                let one = held.entry(job).or_insert(who);
                if !lives(view, *one) {
                    *one = who;
                }
            }
        }
        // Whoever comes forward first for a post nobody living holds has it, and leaves their own.
        let mut left: Vec<(EntityId, EntityId)> = Vec::new();
        for who in asking {
            let ask = FactKey::new(who, ACT_TAKE_POST);
            push(ask, Change::Tombstone, "considered", None);
            // One post in a day: what one has just been given, one tries first.
            let day = 24 * self.step.period_ticks;
            let just_given = view
                .read(FactKey::new(who, ROLE))
                .map(|f| f.provenance.tick)
                .is_some_and(|since| since > 0 && ctx.basis_tick() < since + day);
            let member = view.read(FactKey::new(who, MEMBER)).is_some();
            let Some(job) = entity(view, ask).filter(|j| {
                lives(view, who)
                    && !young(view, who)
                    && !just_given
                    && (member || Self::joins(view, who, *j).is_some())
                    && view.read(FactKey::new(*j, JOB_TO)).is_some()
                    && !held.get(j).is_some_and(|h| lives(view, *h))
            }) else {
                continue;
            };
            let mine = Change::Set(Value::Entity(job));
            push(FactKey::new(who, ROLE), mine, "took_up", Some(ask));
            if let (false, Some(town)) = (member, Self::joins(view, who, job)) {
                let one_of_them = Change::Set(Value::Entity(town));
                push(FactKey::new(who, MEMBER), one_of_them, "joined", Some(ask));
            }
            if view.read(FactKey::new(job, JOB_OPEN)).is_some() {
                push(
                    FactKey::new(job, JOB_OPEN),
                    Change::Tombstone,
                    "taken_up",
                    Some(ask),
                );
            }
            if let Some(gone) = held.insert(job, who).filter(|g| !lives(view, *g)) {
                push(FactKey::new(gone, ROLE), Change::Tombstone, "gone", None);
            }
            if let Some(old) = entity(view, FactKey::new(who, ROLE)).filter(|o| *o != job) {
                left.push((old, who));
            }
        }
        let mut opened: BTreeSet<EntityId> = BTreeSet::new();
        for (job, who) in left {
            if held.get(&job) == Some(&who) {
                held.remove(&job);
                opened.insert(job);
                let last = Change::Set(Value::Entity(who));
                push(FactKey::new(job, JOB_LAST), last, "left", None);
                let open = Change::Set(Value::Bool(true));
                push(
                    FactKey::new(job, JOB_OPEN),
                    open,
                    "left",
                    Some(FactKey::new(who, ROLE)),
                );
            }
        }
        if !look {
            return out;
        }
        for job in view.entities_with(JOB_TO) {
            let open = view.read(FactKey::new(job, JOB_OPEN)).is_some() || opened.contains(&job);
            let holder = held.get(&job).copied();
            if open || holder.is_some_and(|h| lives(view, h)) {
                continue;
            }
            let died = holder.map(|h| FactKey::new(h, HEALTH));
            let open = Change::Set(Value::Bool(true));
            push(FactKey::new(job, JOB_OPEN), open, "fell_open", died);
            if let Some(gone) = holder {
                let last = Change::Set(Value::Entity(gone));
                push(FactKey::new(job, JOB_LAST), last, "gone", died);
                push(FactKey::new(gone, ROLE), Change::Tombstone, "gone", died);
            }
        }
        for town in view.entities_with(HEAD) {
            let key = FactKey::new(town, HEAD);
            let Some(head) = entity(view, key) else {
                continue;
            };
            if lives(view, head) {
                // Whoever has come to it since the world began is given time to show what they are like
                // (Amendment A-120).
                let since = view.read(key).map_or(0, |f| f.provenance.tick);
                let held = self.clock.ms_at(view.tick()) - self.clock.ms_at(since);
                let settle = self.heads.map_or(0, |r| r.settle_days.max(0)) as u64 * 86_400_000;
                if since > 0 && held < settle {
                    continue;
                }
                // They stay unless there is someone to follow them.
                let next = match self.against(view, town, head) {
                    (false, _) => None,
                    (true, Some(leader)) => Some((leader, "overthrown")),
                    (true, None) => self
                        .choice(view, town, Some(head))
                        .map(|n| (n, "cast_down")),
                };
                if let Some((next, why)) = next {
                    push(key, Change::Set(Value::Entity(next)), why, None);
                }
                continue;
            }
            let died = Some(FactKey::new(head, HEALTH));
            match self.choice(view, town, None) {
                Some(next) => push(key, Change::Set(Value::Entity(next)), "chosen", died),
                None => push(key, Change::Tombstone, "gone", died),
            }
        }
        out
    }
}
