//! Bodies for the newborn, and growing (Amendment A-118): a child begins beside whoever bore it, small,
//! and comes to be as big as they are.

use crate::schema::{BODY_SIZE, CONTAINED_IN, GROWN_SIZE, MOBILE, POSITION};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

/// Whoever has just been born, naming who bore them — **Living Systems'**.
pub const BIRTH: FactType = FactType::new("living.birth");
/// How far one is from being grown — **Living Systems'**.
pub const YOUTH: FactType = FactType::new("living.vital.youth");
const FULL: i64 = 10_000;
/// How much smaller the newborn are than the grown, in percent.
const SMALLER: i64 = 70;

const READS: &[FactType] = &[
    BIRTH,
    BODY_SIZE,
    CONTAINED_IN,
    GROWN_SIZE,
    MOBILE,
    POSITION,
    YOUTH,
];
const WRITES: &[FactType] = &[BODY_SIZE, CONTAINED_IN, GROWN_SIZE, MOBILE, POSITION];

fn sized(grown: [i64; 3], youth: i64) -> Value {
    let share = 100 * FULL - SMALLER * youth.clamp(0, FULL);
    Value::Vec3(grown.map(|side| (side * share / (100 * FULL)).max(1)))
}

/// Gives the newborn bodies, and has them grow.
pub struct Growth {
    daily: Step,
}

impl Growth {
    /// Growing by the day, on `clock`.
    pub fn new(clock: SimClock) -> Self {
        let daily = clock.step(86_400_000);
        Self { daily }
    }
}

impl System for Growth {
    fn id(&self) -> SystemId {
        SystemId::new("physical.growth")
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
        let mut push = |key, value, why| {
            let (set, why) = (Change::Set(value), Cause::new(why));
            out.push(Proposal::new(self.id(), key, ctx.basis_tick(), set, why));
        };
        for child in view.entities_with(BIRTH) {
            let bore = view.read(FactKey::new(child, BIRTH)).map(|f| f.value);
            let Some(Value::Entity(bore)) = bore else {
                continue;
            };
            for fact in [CONTAINED_IN, POSITION] {
                if let Some(f) = view.read(FactKey::new(bore, fact)) {
                    push(FactKey::new(child, fact), f.value, "born");
                }
            }
            push(FactKey::new(child, MOBILE), Value::Bool(true), "born");
            let size = view.read(FactKey::new(bore, BODY_SIZE));
            if let Some(size) = size.and_then(|f| f.value.as_vec3()) {
                push(FactKey::new(child, GROWN_SIZE), Value::Vec3(size), "born");
                push(FactKey::new(child, BODY_SIZE), sized(size, FULL), "born");
            }
        }
        if ctx.tick() % self.daily.period_ticks.max(1) == 0 {
            for who in view.entities_with(GROWN_SIZE) {
                let grown = view.read(FactKey::new(who, GROWN_SIZE));
                let Some(grown) = grown.and_then(|f| f.value.as_vec3()) else {
                    continue;
                };
                let youth = view.read(FactKey::new(who, YOUTH));
                let youth = youth.and_then(|f| f.value.as_int()).unwrap_or(0);
                let (key, now) = (FactKey::new(who, BODY_SIZE), sized(grown, youth));
                if view.read(key).map(|f| f.value) != Some(now) {
                    push(key, now, "grew");
                }
            }
        }
        out
    }
}
