//! Posts and offices (Vol. III Ch. 5 *Role*, Ch. 9 *Succession*; Amendment A-65): what someone's
//! death leaves undone. A job whose holder is gone falls open, and whoever of a town goes to take it
//! up has it, and belongs there if they belonged nowhere (Amendment A-68). Who heads a town is
//! [`crate::rule`]'s.

use crate::judgement::BANISHED;
use crate::schema::{
    ACT_TAKE_POST, HEALTH, JOB_LAST, JOB_OPEN, JOB_TO, MEMBER, OWNER, ROLE, SENTENCE, TEMPERAMENT,
    YOUTH,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::Step;
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

const POSTS_READS: &[FactType] = &[
    ACT_TAKE_POST,
    HEALTH,
    JOB_LAST,
    JOB_OPEN,
    JOB_TO,
    MEMBER,
    OWNER,
    ROLE,
    SENTENCE,
    TEMPERAMENT,
    YOUTH,
];
const POSTS_WRITES: &[FactType] = &[ACT_TAKE_POST, JOB_LAST, JOB_OPEN, MEMBER, ROLE];

/// Who holds what, as people die and others come forward.
pub struct Posts {
    step: Step,
}

impl Posts {
    /// Look for what has fallen open as often as `step` says.
    pub const fn new(step: Step) -> Self {
        Self { step }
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
}

/// Whether `who` is a child (Amendment A-117): no child has a post, nor a say in who heads a town.
pub(crate) fn young(view: &dyn CommittedView, who: EntityId) -> bool {
    view.read(FactKey::new(who, YOUTH)).is_some()
}

/// Whether `who` is a person, and alive.
pub(crate) fn lives(view: &dyn CommittedView, who: EntityId) -> bool {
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
        out
    }
}
