//! Vigour (Vol. III Ch. 2; Amendment A-116): how much of the strength and pace one was made with one has.
//! Old wounds take some of it for good, and illness for as long as it lasts.

use crate::illness::SicknessRules;
use crate::schema::{BUILD, HEALTH, INJURY, SICKNESS, STRENGTH, VIGOUR};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

const FULL: i64 = 10_000;
/// Less of a change than this nobody would notice.
const NOTICED: i64 = 200;

kernel::world_rules! {
    /// What grave wounds leave behind (Amendment A-116). Without these, nothing.
    pub struct InjuryRules in "rules.injury" {
        /// How little of one's health a blow, a fall or a burn must leave one, to be grave.
        grave_below,
        /// How much of what it took beyond that never comes right, in percent.
        lasting_percent,
        /// The most of one's vigour that wounds can take.
        most,
    }
}

const READS: &[FactType] = &[BUILD, HEALTH, INJURY, SICKNESS, STRENGTH, VIGOUR];
const WRITES: &[FactType] = &[BUILD, STRENGTH, VIGOUR];

/// Works out how much vigour each has, and how strong they are for it.
pub struct Vigour {
    step: Step,
    sickness: Option<SicknessRules>,
}

impl Vigour {
    /// By what illness takes, an hour at a time on `clock`.
    pub fn new(clock: SimClock, sickness: Option<SicknessRules>) -> Self {
        let step = clock.step(3_600_000);
        Self { step, sickness }
    }

    fn of(&self, view: &dyn CommittedView, who: EntityId) -> i64 {
        let int = |fact| {
            let held = view.read(FactKey::new(who, fact));
            held.and_then(|f| f.value.as_int()).unwrap_or(0)
        };
        let ill = self.sickness.map_or(0, |r| r.weakens_percent);
        let left = (FULL - int(INJURY)) * (FULL - int(SICKNESS) * ill / 100) / FULL;
        left.clamp(0, FULL)
    }
}

impl System for Vigour {
    fn id(&self) -> SystemId {
        SystemId::new("living.vigour")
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
        let mut out = Vec::new();
        for who in view.entities_with(HEALTH) {
            let int = |fact| {
                let held = view.read(FactKey::new(who, fact));
                held.and_then(|f| f.value.as_int())
            };
            let (was, now) = (int(VIGOUR).unwrap_or(FULL), self.of(view, who));
            // Whole again, it is noticed however little was missing.
            if was == now || ((now - was).abs() < NOTICED && now != FULL) {
                continue;
            }
            let why = if now < was { "weaker" } else { "stronger" };
            let mut push = |fact, v| {
                let (key, set) = (FactKey::new(who, fact), Change::Set(Value::Int(v)));
                out.push(Proposal::new(
                    self.id(),
                    key,
                    ctx.basis_tick(),
                    set,
                    Cause::new(why),
                ));
            };
            push(VIGOUR, now);
            if let Some(strength) = int(STRENGTH) {
                let build = int(BUILD).unwrap_or(strength);
                if int(BUILD).is_none() {
                    push(BUILD, build);
                }
                push(STRENGTH, build * now / FULL);
            }
        }
        out
    }
}
