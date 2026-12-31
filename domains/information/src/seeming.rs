//! How others seem to one (Vol. II Ch. 4; Amendment A-101): whoever is near enough to talk to can see
//! how someone is bearing up, and remembers it for a while. It is how they seemed then: what has
//! become of them since, one does not know.

use crate::amid::{is_guest, town_around};
use crate::schema::{
    IN_EARSHOT, LIVING_INFANT, LIVING_MOOD, LIVING_SICKNESS, LIVING_YOUTH, PHYS_CONTAINED_IN,
    SEEMS, SEEMS_GUEST, SEEMS_ILL, SEEMS_YOUNG, SOC_HEAD, SOC_MEMBER,
};
use crate::systems::young;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

const READS: &[FactType] = &[
    LIVING_INFANT,
    LIVING_YOUTH,
    SEEMS_YOUNG,
    IN_EARSHOT,
    LIVING_MOOD,
    LIVING_SICKNESS,
    PHYS_CONTAINED_IN,
    SEEMS,
    SEEMS_GUEST,
    SEEMS_ILL,
    SOC_HEAD,
    SOC_MEMBER,
];
/// What shows of others, and what one makes of it: how they bear up, and how ill they are (Amendment
/// A-115).
const SHOWS: [(FactType, FactType); 2] = [(LIVING_MOOD, SEEMS), (LIVING_SICKNESS, SEEMS_ILL)];
const WRITES: &[FactType] = &[SEEMS, SEEMS_GUEST, SEEMS_ILL, SEEMS_YOUNG];
const HOUR_MS: u64 = 3_600_000;

kernel::world_rules! {
    /// How well one can tell how others are (Amendment A-101). Without these, not at all.
    pub struct SeemingRules in "rules.seeming" {
        /// How often one takes a look, in seconds.
        step_seconds,
        /// How far from neither well nor badly someone must be for it to show.
        shows_above,
        /// How much it must have changed to be noticed.
        resolution,
        /// How many hours one remembers how they seemed.
        remember_hours,
    }
}

/// Each notes how those within earshot seem, and lets go of how others did.
pub struct Seeming {
    clock: SimClock,
    step: Step,
    rules: SeemingRules,
}

impl Seeming {
    /// By `rules`, on `clock`.
    pub fn new(clock: SimClock, rules: SeemingRules) -> Self {
        let step = clock.step(rules.step_seconds.max(1) as u64 * 1000);
        Self { clock, step, rules }
    }
}

impl System for Seeming {
    fn id(&self) -> SystemId {
        SystemId::new("information.seeming")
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
        let basis = ctx.basis_tick();
        let now = self.clock.ms_at(view.tick());
        let lasts = self.rules.remember_hours.max(1) as u64 * HOUR_MS;
        let mut out = Vec::new();
        let mut push = |key, change, why, from: Option<FactKey>| {
            out.push(
                Proposal::new(self.id(), key, basis, change, Cause::new(why)).because_of(from),
            );
        };
        for mind in view.entities_with(IN_EARSHOT) {
            for f in view.read_all(FactKey::new(mind, IN_EARSHOT)) {
                let Value::Entity(other) = f.value else {
                    continue;
                };
                // How old a child is, one sees, and does not forget; nor, grown, whom one knew as one
                // (Amendment A-117).
                let key = FactKey::pair(mind, SEEMS_YOUNG, other);
                let (knew, youth) = (view.read(key), young(view, other));
                let knew = knew.and_then(|f| f.value.as_int());
                let grown = young(view, mind).is_none();
                let from = Some(FactKey::new(other, LIVING_YOUTH));
                match (knew, youth) {
                    (Some(was), None) if was > 0 && grown => {
                        push(key, Change::Set(Value::Int(0)), "grew_up", from);
                    }
                    (Some(was), None) if was > 0 => {
                        push(key, Change::Tombstone, "grew_up", from);
                    }
                    (was, Some(now)) if was != Some(now) => {
                        push(key, Change::Set(Value::Int(now)), "seems", from);
                    }
                    _ => {}
                }
                // And whether they are from here (Amendment A-134).
                let key = FactKey::pair(mind, SEEMS_GUEST, other);
                let guest = town_around(view, other).is_some_and(|t| is_guest(view, other, t));
                let from = Some(FactKey::new(other, SOC_MEMBER));
                match (view.read(key).is_some(), guest) {
                    (false, true) => push(key, Change::Set(Value::Bool(true)), "seems", from),
                    (true, false) => push(key, Change::Tombstone, "is_from_here", from),
                    _ => {}
                }
                for (of, seems) in SHOWS {
                    let from = FactKey::new(other, of);
                    let shown = view.read(from).and_then(|f| f.value.as_int()).unwrap_or(0);
                    let key = FactKey::pair(mind, seems, other);
                    let held = view.read(key);
                    if shown.abs() < self.rules.shows_above {
                        if held.is_some() {
                            push(key, Change::Tombstone, "seems_well_enough", Some(from));
                        }
                        continue;
                    }
                    let same = held.is_some_and(|f| {
                        let was = f.value.as_int().unwrap_or(0);
                        let age = now.saturating_sub(self.clock.ms_at(f.provenance.tick));
                        (shown - was).abs() < self.rules.resolution && age < lasts / 2
                    });
                    if !same {
                        push(key, Change::Set(Value::Int(shown)), "seems", Some(from));
                    }
                }
            }
        }
        for (_, seems) in SHOWS {
            for mind in view.entities_with(seems) {
                let near = view.read_all(FactKey::new(mind, IN_EARSHOT));
                for (other, f) in view.read_about(mind, seems) {
                    let old = now.saturating_sub(self.clock.ms_at(f.provenance.tick)) >= lasts;
                    if old && !near.iter().any(|n| n.value == Value::Entity(other)) {
                        let key = FactKey::pair(mind, seems, other);
                        push(key, Change::Tombstone, "forgotten", None);
                    }
                }
            }
        }
        out
    }
}
