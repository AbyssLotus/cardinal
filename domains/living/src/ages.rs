//! Ages (Vol. III Ch. 2; Amendment A-117): people are born, grow up, grow old, and die of it.

use crate::schema::{BORN, FAILING, HEALTH, INFANT, YOUTH};
use crate::systems::alive;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

const FULL: i64 = 10_000;
const DAY_MS: i64 = 86_400_000;
/// Nobody notices a child grow by less than this.
const NOTICED: i64 = 50;

kernel::world_rules! {
    /// How long lives are (Amendment A-117). Without these, nobody is of any age.
    pub struct AgeRules in "rules.ages" {
        /// How many days there are to a year of someone's life.
        year_days,
        /// At what age one walks, and does things for oneself.
        walks_years,
        /// At what age one is grown.
        grown_years,
        /// At what age one is old.
        old_years,
        /// Of those whose age the world does not say, how young the youngest are.
        youngest_years,
        /// And how old the oldest.
        eldest_years,
        /// Of a million people just old, how many die of it in a day.
        fails_per_million_day,
        /// In how many years that doubles.
        doubles_years,
        /// How much of one's vigour goes with each year of being old.
        weakens_per_year,
        /// How much vigour the newborn have.
        infant_vigour,
    }
}

impl AgeRules {
    /// The years `days` are.
    const fn years(&self, ms: i64) -> i64 {
        ms / (DAY_MS
            * if self.year_days > 0 {
                self.year_days
            } else {
                1
            })
    }

    /// How far someone `ms` old is from being grown: all the way, for the newborn; not at all, for the
    /// grown.
    pub fn youth(&self, ms: i64) -> i64 {
        let grown = self.grown_years.max(1) as i128 * self.year_days.max(1) as i128;
        let grown = grown * DAY_MS as i128;
        let left = (grown - ms as i128).clamp(0, grown);
        // Until the very day.
        ((left * FULL as i128 + grown - 1) / grown) as i64
    }

    /// How much of their vigour someone `ms` old has.
    pub fn vigour(&self, ms: i64) -> i64 {
        let grown = FULL - (FULL - self.infant_vigour) * self.youth(ms) / FULL;
        let old = (self.years(ms) - self.old_years).max(0) * self.weakens_per_year;
        (grown - old).clamp(FULL / 5, FULL)
    }
}

const READS: &[FactType] = &[BORN, FAILING, HEALTH, INFANT, YOUTH];
const WRITES: &[FactType] = &[FAILING, INFANT, YOUTH];

/// Has the young grow up, and the old fail.
pub struct Ages {
    clock: SimClock,
    step: Step,
    rules: AgeRules,
}

impl Ages {
    /// By `rules`, a day at a time on `clock`.
    pub fn new(clock: SimClock, rules: AgeRules) -> Self {
        let step = clock.step(DAY_MS as u64);
        Self { clock, step, rules }
    }
}

impl System for Ages {
    fn id(&self) -> SystemId {
        SystemId::new("living.ages")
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
        let r = &self.rules;
        let now = self.clock.ms_at(view.tick()) as i64;
        let mut out = Vec::new();
        for who in view.entities_with(BORN) {
            let int = |fact| {
                let held = view.read(FactKey::new(who, fact));
                held.and_then(|f| f.value.as_int())
            };
            let (Some(born), true) = (int(BORN), alive(view, who)) else {
                continue;
            };
            let mut push = |fact, change, why| {
                let (key, why) = (FactKey::new(who, fact), Cause::new(why));
                out.push(Proposal::new(self.id(), key, ctx.basis_tick(), change, why));
            };
            let age = now - born;
            let (was, youth) = (int(YOUTH).unwrap_or(0), r.youth(age));
            if youth == 0 && was > 0 {
                push(YOUTH, Change::Tombstone, "came_of_age");
            } else if (was - youth).abs() >= NOTICED || (was == 0 && youth > 0) {
                push(YOUTH, Change::Set(Value::Int(youth)), "grew");
            }
            let infant = r.years(age) < r.walks_years;
            let held = view.read(FactKey::new(who, INFANT)).is_some();
            if infant && !held {
                push(INFANT, Change::Set(Value::Bool(true)), "is_little");
            } else if held && !infant {
                push(INFANT, Change::Tombstone, "found_their_feet");
            }
            // The older, the likelier.
            let old = r.years(age) - r.old_years;
            if old >= 0 && view.read(FactKey::new(who, FAILING)).is_none() {
                let doubled = (old / r.doubles_years.max(1)).min(20);
                let chance = (r.fails_per_million_day.max(0) as u64) << doubled;
                if ctx.rng(who.raw()).below(1_000_000) < chance {
                    push(FAILING, Change::Set(Value::Bool(true)), "old_age");
                }
            }
        }
        out
    }
}
