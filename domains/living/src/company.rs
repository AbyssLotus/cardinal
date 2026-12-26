//! Company (Vol. III Ch. 2; Amendment A-61): being without anyone to talk to wears on a mind, and
//! talk settles it. Loneliness is a level (Amendment A-20), as hunger is.

use crate::schema::{HEALTH, LONELINESS, TALKED, TEMPERAMENT};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};

const FULL: i64 = 10_000;
const READS: &[FactType] = &[TEMPERAMENT, TALKED, HEALTH, LONELINESS];
const WRITES: &[FactType] = &[LONELINESS];

kernel::world_rules! {
    /// How lonely one grows with no one to talk to (Amendment A-61). Without these, no one does.
    pub struct CompanyRules in "rules.company" {
        /// How lonely one grows in a day without a word, in hundredths of a percent.
        rise_per_day,
        /// How much of it an hour of talk settles.
        ease_per_hour,
        /// How long after the last word one is still in company, in seconds.
        lasts_seconds,
    }
}

/// Moves loneliness up in silence, and down in talk.
pub struct Loneliness {
    clock: SimClock,
    step: Step,
    rules: CompanyRules,
}

impl Loneliness {
    /// By `rules`, looking as `step` says on `clock`.
    pub const fn new(clock: SimClock, step: Step, rules: CompanyRules) -> Self {
        Self { clock, step, rules }
    }
}

impl System for Loneliness {
    fn id(&self) -> SystemId {
        SystemId::new("living.loneliness")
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
        let now = self.clock.ms_at(view.tick());
        let lasts = self.rules.lasts_seconds.max(0) as u64 * 1000;
        let who = view.entities_with(TEMPERAMENT).into_iter();
        who.filter_map(|who: EntityId| {
            let health = view.read(FactKey::new(who, HEALTH))?.value.as_int()?;
            let level = view
                .read(FactKey::new(who, LONELINESS))
                .and_then(|f| Level::from_value(f.value));
            let talked = view
                .read(FactKey::new(who, TALKED))
                .is_some_and(|f| now.saturating_sub(self.clock.ms_at(f.provenance.tick)) < lasts);
            let (rate, why) = if health == 0 {
                (0, "died")
            } else if talked {
                (-self.rules.ease_per_hour, "in_company")
            } else {
                ((self.rules.rise_per_day / 24).max(1), "alone")
            };
            let next = match level {
                Some(level) if level.per_hour == rate => return None,
                Some(level) => level.from_tick(self.clock, ctx.basis_tick(), 0, FULL, rate),
                None => Level::new(0, rate, ctx.basis_tick()),
            };
            Some(
                Proposal::new(
                    self.id(),
                    FactKey::new(who, LONELINESS),
                    ctx.basis_tick(),
                    Change::Set(next.to_value()),
                    Cause::new(why),
                )
                .because_of(talked.then_some(FactKey::new(who, TALKED))),
            )
        })
        .collect()
    }
}
