//! Kindred (Vol. III Ch. 5; Amendment A-118): a child is of the household and the town of whoever bore it,
//! and kin to its parents and to their other children. One left with nobody grown is taken in.

use crate::schema::{
    AFFECTION, BIRTH, BOND, HEALTH, HOUSEHOLD, KIN, MEMBER, PARENT, TEMPERAMENT, YOUTH,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::BTreeSet;

const READS: &[FactType] = &[
    AFFECTION,
    BIRTH,
    BOND,
    HEALTH,
    HOUSEHOLD,
    MEMBER,
    PARENT,
    TEMPERAMENT,
    YOUTH,
];
const WRITES: &[FactType] = &[BOND, HOUSEHOLD, MEMBER];

/// Gives children their place among people.
pub struct Kindred {
    daily: Step,
}

impl Kindred {
    /// Looking for children with nobody once a day, on `clock`.
    pub fn new(clock: SimClock) -> Self {
        let daily = clock.step(86_400_000);
        Self { daily }
    }

    /// Whether `who` is a person, grown, and alive.
    fn grown(view: &dyn CommittedView, who: EntityId) -> bool {
        let health = view.read(FactKey::new(who, HEALTH));
        view.read(FactKey::new(who, TEMPERAMENT)).is_some()
            && view.read(FactKey::new(who, YOUTH)).is_none()
            && health.is_some_and(|f| f.value != Value::Int(0))
    }

    /// Who takes `child` in: of those grown who have a household, their nearest: kin before others, and
    /// then whoever is fondest of them.
    fn taken_in_by(view: &dyn CommittedView, child: EntityId) -> Option<(EntityId, Value)> {
        let grown = view.entities_with(TEMPERAMENT).into_iter();
        grown
            .filter(|who| Self::grown(view, *who))
            .filter_map(|who| {
                let home = view.read(FactKey::new(who, HOUSEHOLD))?.value;
                let bond = view.read(FactKey::pair(child, BOND, who));
                let kin = bond.is_some_and(|f| f.value == Value::Int(KIN));
                let fond = view.read(FactKey::pair(who, AFFECTION, child));
                let fond = fond.and_then(|f| f.value.as_int()).unwrap_or(0);
                Some((kin, fond, std::cmp::Reverse(who), home))
            })
            .max_by_key(|(kin, fond, who, _)| (*kin, *fond, *who))
            .filter(|(kin, fond, _, _)| *kin || *fond > 0)
            .map(|(_, _, who, home)| (who.0, home))
    }
}

impl System for Kindred {
    fn id(&self) -> SystemId {
        SystemId::new("society.kindred")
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
        let mut out = Vec::new();
        let mut push = |key, value, why, from| {
            let (set, why) = (Change::Set(value), Cause::new(why));
            let made = Proposal::new(self.id(), key, ctx.basis_tick(), set, why);
            out.push(made.because(from));
        };
        for child in view.entities_with(BIRTH) {
            let from = FactKey::new(child, BIRTH);
            let Some(Value::Entity(bore)) = view.read(from).map(|f| f.value) else {
                continue;
            };
            for fact in [HOUSEHOLD, MEMBER] {
                if let Some(f) = view.read(FactKey::new(bore, fact)) {
                    push(FactKey::new(child, fact), f.value, "born", from);
                }
            }
            let parents = view.read_about(child, PARENT).into_iter();
            let parents: BTreeSet<EntityId> = parents.map(|(p, _)| p).collect();
            let mut kin = parents.clone();
            for other in view.entities_with(PARENT) {
                let theirs = view.read_about(other, PARENT);
                // Whoever is born in the same tick is not kin before it.
                let sooner = view.read(FactKey::new(other, BIRTH)).is_none() || other < child;
                if other != child && sooner && theirs.iter().any(|(p, _)| parents.contains(p)) {
                    kin.insert(other);
                }
            }
            for one in kin {
                for (a, b) in [(child, one), (one, child)] {
                    push(FactKey::pair(a, BOND, b), Value::Int(KIN), "born", from);
                }
            }
        }
        if ctx.tick() % self.daily.period_ticks.max(1) != 0 {
            return out;
        }
        for child in view.entities_with(YOUTH) {
            let lives = view.read(FactKey::new(child, HEALTH));
            if lives.map_or(true, |f| f.value == Value::Int(0)) {
                continue;
            }
            let home = view.read(FactKey::new(child, HOUSEHOLD)).map(|f| f.value);
            let looked_after = home.is_some_and(|h| {
                let house = view.holding(HOUSEHOLD, h).into_iter();
                house.into_iter().any(|who| Self::grown(view, who))
            });
            if looked_after {
                continue;
            }
            if let Some((by, theirs)) = Self::taken_in_by(view, child) {
                let from = FactKey::new(by, HOUSEHOLD);
                push(FactKey::new(child, HOUSEHOLD), theirs, "taken_in", from);
            }
        }
        out
    }
}
