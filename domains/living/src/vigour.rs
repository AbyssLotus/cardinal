//! Vigour (Vol. III Ch. 2; Amendment A-116): how much of the strength and pace one was made with one has.
//! Old wounds take some of it for good, and illness for as long as it lasts.

use crate::ages::AgeRules;
use crate::birth::FamilyRules;
use crate::illness::SicknessRules;
use crate::schema::{BORN, BUILD, EXPECTING, HEALTH, INJURY, SICKNESS, STRENGTH, VIGOUR};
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

const READS: &[FactType] = &[
    BORN, BUILD, EXPECTING, HEALTH, INJURY, SICKNESS, STRENGTH, VIGOUR,
];
const WRITES: &[FactType] = &[BUILD, STRENGTH, VIGOUR];

/// What takes of people's vigour: illness, their age, and expecting a child, as far as a world has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Takes {
    /// Illness (Amendment A-115).
    pub sickness: Option<SicknessRules>,
    /// Being very young, or old (Amendment A-117).
    pub ages: Option<AgeRules>,
    /// Expecting a child (Amendment A-118).
    pub family: Option<FamilyRules>,
}

/// Works out how much vigour each has, and how strong they are for it.
pub struct Vigour {
    clock: SimClock,
    step: Step,
    takes: Takes,
}

impl Vigour {
    /// By what `takes` of it, an hour at a time on `clock`.
    pub fn new(clock: SimClock, takes: Takes) -> Self {
        let step = clock.step(3_600_000);
        Self { clock, step, takes }
    }

    fn of(&self, view: &dyn CommittedView, who: EntityId) -> i64 {
        let int = |fact| {
            let held = view.read(FactKey::new(who, fact));
            held.and_then(|f| f.value.as_int()).unwrap_or(0)
        };
        let ill = self.takes.sickness.map_or(0, |r| r.weakens_percent);
        let left = (FULL - int(INJURY)) * (FULL - int(SICKNESS) * ill / 100) / FULL;
        let now = self.clock.ms_at(view.tick()) as i64;
        let born = view.read(FactKey::new(who, BORN));
        let born = born.and_then(|f| f.value.as_int());
        let aged = self.takes.ages.zip(born);
        let aged = aged.map_or(FULL, |(r, born)| r.vigour(now - born));
        // The nearer its time, the more a child takes.
        let expecting = view.read(FactKey::new(who, EXPECTING));
        let expecting = expecting.and_then(|f| f.value.as_vec3());
        let carries = self
            .takes
            .family
            .zip(expecting)
            .map_or(0, |(r, [due, _, _])| {
                let all = r.carries_days.max(1) * 86_400_000;
                let gone = (all - (due - now)).clamp(0, all);
                FULL * r.slows_percent / 100 * (gone / 1000) / (all / 1000)
            });
        let left = left * aged / FULL * (FULL - carries) / FULL;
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
