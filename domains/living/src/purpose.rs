//! Restlessness (Amendment A-58): what days without one's craft do to one who has a craft.
//!
//! Whoever holds a post, or ever has, grows restless while not at its work and settles while at it.
//! It is a level (Amendment A-20), written when it changes course: at work, or not. Whether one is at
//! work is read from what one does — making, or working a node — and from what one is about, whoever
//! decides it.

use crate::schema::{FULL, HEALTH, RESTLESSNESS};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::BTreeSet;

/// The post one holds — **Society's**.
pub const ROLE: FactType = FactType::new("society.role");
/// What one is making — **Economy's**.
pub const MAKING: FactType = FactType::new("economy.making");
/// The node one works — **Physical Reality's**.
pub const WORKING_AT: FactType = FactType::new("physical.body.working_at");
/// What one is about — **a decision system's**.
pub const GOAL_REASON: FactType = FactType::new("mind.goal.reason");
/// Being about one's work, among those reasons (Amendment A-18).
pub const ABOUT_WORK: i64 = 6;

const READS: &[FactType] = &[RESTLESSNESS, ROLE, MAKING, WORKING_AT, GOAL_REASON, HEALTH];
const WRITES: &[FactType] = &[RESTLESSNESS];

kernel::world_rules! {
    /// How restless those with a craft grow without it (Amendment A-58). Without these, no one does.
    pub struct PurposeRules in "rules.purpose" {
        /// How restless one grows in a day away from one's craft, in hundredths of a percent.
        rise_per_day,
        /// How much of it an hour at one's craft settles.
        ease_per_hour,
    }
}

/// Moves restlessness up away from one's craft, and down at it.
pub struct Restlessness {
    clock: SimClock,
    step: Step,
    rules: PurposeRules,
}

impl Restlessness {
    /// By `rules`, looking as `step` says on `clock`.
    pub const fn new(clock: SimClock, step: Step, rules: PurposeRules) -> Self {
        Self { clock, step, rules }
    }
}

impl System for Restlessness {
    fn id(&self) -> SystemId {
        SystemId::new("living.restlessness")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let mut crafts: BTreeSet<EntityId> = view.entities_with(RESTLESSNESS).into_iter().collect();
        crafts.extend(view.entities_with(ROLE));
        let read = |who, fact| view.read(FactKey::new(who, fact)).map(|f| f.value);
        crafts
            .into_iter()
            .filter_map(|who| {
                // Only what is alive: a post can be held by one whose body is not kept here.
                let health = read(who, HEALTH)?.as_int()?;
                let level = read(who, RESTLESSNESS).and_then(Level::from_value);
                let at_it = read(who, MAKING).is_some()
                    || read(who, WORKING_AT).is_some()
                    || read(who, GOAL_REASON) == Some(Value::Int(ABOUT_WORK));
                let (rate, why) = if health == 0 {
                    (0, "died")
                } else if at_it {
                    (-self.rules.ease_per_hour, "at_work")
                } else {
                    // By the hour, at least one: a slow rise is still a rise.
                    ((self.rules.rise_per_day / 24).max(1), "idle")
                };
                let next = match level {
                    Some(level) if level.per_hour == rate => return None,
                    Some(level) => level.from_tick(self.clock, ctx.basis_tick(), 0, FULL, rate),
                    None => Level::new(0, rate, ctx.basis_tick()),
                };
                Some(Proposal::new(
                    self.id(),
                    FactKey::new(who, RESTLESSNESS),
                    ctx.basis_tick(),
                    Change::Set(next.to_value()),
                    Cause::new(why),
                ))
            })
            .collect()
    }
}
