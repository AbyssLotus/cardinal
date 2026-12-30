//! Illness (Vol. III Ch. 2; Amendment A-115): it comes of itself, or from whoever has it, gets worse,
//! and then better, sooner for whoever rests and is looked after; and one does not get it again for a
//! while.

use crate::schema::{ACT_TEND, CONTAINED_IN, COURSE, HEALTH, IMMUNE, REST, SICKNESS, TENDED};
use crate::systems::alive;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

const FULL: i64 = 10_000;
const HOUR_MS: u64 = 3_600_000;
const MILLION: u64 = 1_000_000;

kernel::world_rules! {
    /// The illness that goes about (Amendment A-115). Without these, nobody is ever ill.
    pub struct SicknessRules in "rules.sickness" {
        /// How many of a million people come down with it of themselves on any day.
        arises_per_million_day,
        /// The chance of catching it in an hour in the same place as someone who has it as badly as can
        /// be, in hundredths of a percent.
        catch_per_hour,
        /// How bad it gets, at the least.
        mildest,
        /// And at the most.
        worst,
        /// How much worse it gets in a day, until it is as bad as it will get.
        worsen_per_day,
        /// How much better, in a day, after that.
        ease_per_day,
        /// How much sooner it is over for resting, in percent.
        rest_percent,
        /// How much sooner for being looked after.
        care_percent,
        /// How much less bad it gets, for each day of being looked after.
        care_spares_per_day,
        /// For how many hours one is better for having been looked after.
        care_hours,
        /// How bad it must be to do harm.
        harms_above,
        /// Health lost in an hour of it at its worst.
        harm_per_hour,
        /// For how many days after it one does not catch it again.
        immune_days,
        /// How much of one's strength and pace it takes at its worst, in percent.
        weakens_percent,
    }
}

const READS: &[FactType] = &[CONTAINED_IN, COURSE, HEALTH, IMMUNE, REST, SICKNESS, TENDED];
const WRITES: &[FactType] = &[COURSE, IMMUNE, SICKNESS];

/// Has people fall ill, and get better.
pub struct Illness {
    clock: SimClock,
    step: Step,
    rules: SicknessRules,
}

impl Illness {
    /// By `rules`, an hour at a time on `clock`.
    pub fn new(clock: SimClock, rules: SicknessRules) -> Self {
        let step = clock.step(HOUR_MS);
        Self { clock, step, rules }
    }

    /// From whom `who` might catch it, being where they are: the worst case there.
    fn source(view: &dyn CommittedView, who: EntityId) -> Option<(i64, EntityId)> {
        let place = view.read(FactKey::new(who, CONTAINED_IN))?.value;
        let there = view.holding(CONTAINED_IN, place).into_iter();
        there
            .filter(|o| *o != who && alive(view, *o))
            .filter_map(|o| Some((view.read(FactKey::new(o, SICKNESS))?.value.as_int()?, o)))
            .max()
    }

    /// Whether anyone has looked after `who` lately.
    fn cared_for(&self, view: &dyn CommittedView, who: EntityId) -> bool {
        let now = self.clock.ms_at(view.tick());
        let lately = self.rules.care_hours.max(0) as u64 * HOUR_MS;
        let mut tended = view.read_about(who, TENDED).into_iter();
        tended.any(|(_, f)| now - self.clock.ms_at(f.provenance.tick.min(view.tick())) < lately)
    }
}

impl System for Illness {
    fn id(&self) -> SystemId {
        SystemId::new("living.illness")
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
        for who in view.entities_with(HEALTH) {
            let int = |fact| {
                let held = view.read(FactKey::new(who, fact));
                held.and_then(|f| f.value.as_int())
            };
            let mut push = |fact, change, why, from: Option<FactKey>| {
                let key = FactKey::new(who, fact);
                let why = Cause::new(why);
                out.push(
                    Proposal::new(self.id(), key, ctx.basis_tick(), change, why).because_of(from),
                );
            };
            let set = |v| Change::Set(Value::Int(v));
            let sick = int(SICKNESS);
            if !alive(view, who) {
                if sick.is_some() {
                    push(SICKNESS, Change::Tombstone, "died", None);
                    push(COURSE, Change::Tombstone, "died", None);
                }
                continue;
            }
            let mut rng = ctx.rng(who.raw());
            let course = view.read(FactKey::new(who, COURSE));
            let course = course.and_then(|f| f.value.as_vec3());
            let (Some(sick), Some([peak, easing, began])) = (sick, course) else {
                if int(IMMUNE).is_some_and(|until| now < until) {
                    continue;
                }
                let source = Self::source(view, who);
                let caught = source.filter(|(bad, _)| {
                    let chance = r.catch_per_hour.max(0) * bad / FULL;
                    (rng.below(FULL as u64) as i64) < chance
                });
                let arises = r.arises_per_million_day.max(0) as u64 > rng.below(24 * MILLION);
                if caught.is_none() && !arises {
                    continue;
                }
                let between = (r.worst - r.mildest).max(0) as u64 + 1;
                let peak = (r.mildest + rng.below(between) as i64).clamp(1, FULL);
                let from = caught.map(|(_, o)| FactKey::new(o, SICKNESS));
                let why = if from.is_some() {
                    "caught_it"
                } else {
                    "fell_ill"
                };
                let begins = (r.worsen_per_day / 24).clamp(1, peak);
                push(SICKNESS, set(begins), why, from);
                push(COURSE, Change::Set(Value::Vec3([peak, 0, now])), why, from);
                continue;
            };
            let cared = self.cared_for(view, who);
            let rests = view.read(FactKey::new(who, REST)).map(|f| f.value);
            if easing == 0 {
                let spared = if cared { r.care_spares_per_day / 24 } else { 0 };
                let peak = (peak - spared).max(1);
                let next = sick + (r.worsen_per_day / 24).max(1);
                let turns = next >= peak;
                if turns || spared > 0 {
                    let course = Value::Vec3([peak, i64::from(turns), began]);
                    push(COURSE, Change::Set(course), "runs_its_course", None);
                }
                let next = if turns { peak.max(sick) } else { next };
                if next != sick {
                    push(SICKNESS, set(next), "worse", None);
                }
                continue;
            }
            let sooner = if rests == Some(Value::Bool(true)) {
                r.rest_percent
            } else {
                0
            } + if cared { r.care_percent } else { 0 };
            let next = sick - (r.ease_per_day * (100 + sooner) / 2400).max(1);
            if next > 0 {
                push(SICKNESS, set(next), "better", None);
            } else {
                let until = now + r.immune_days.max(0) * 24 * HOUR_MS as i64;
                push(SICKNESS, Change::Tombstone, "well_again", None);
                push(COURSE, Change::Tombstone, "well_again", None);
                push(IMMUNE, set(until), "well_again", None);
            }
        }
        out
    }
}

const TEND_READS: &[FactType] = &[ACT_TEND, CONTAINED_IN, HEALTH];
const TEND_WRITES: &[FactType] = &[ACT_TEND, TENDED];

/// Whoever looks after someone does so where they are.
pub struct Tending;

impl System for Tending {
    fn id(&self) -> SystemId {
        SystemId::new("living.tending")
    }
    fn reads(&self) -> &'static [FactType] {
        TEND_READS
    }
    fn writes(&self) -> &'static [FactType] {
        TEND_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let mut out = Vec::new();
        for by in view.entities_with(ACT_TEND) {
            let at = |who| view.read(FactKey::new(who, CONTAINED_IN)).map(|f| f.value);
            for (who, _) in view.read_about(by, ACT_TEND) {
                let asked = FactKey::pair(by, ACT_TEND, who);
                let mut push = |key, change, why| {
                    let why = Cause::new(why);
                    out.push(Proposal::new(self.id(), key, basis, change, why).because(asked));
                };
                push(asked, Change::Tombstone, "done");
                let both = alive(view, by) && alive(view, who) && by != who;
                if both && at(by).is_some() && at(by) == at(who) {
                    let now = Change::Set(Value::Int(ctx.tick() as i64));
                    push(FactKey::pair(who, TENDED, by), now, "looked_after");
                }
            }
        }
        out
    }
}
