//! Gait (Amendment A-116): one goes at one's own pace, by how much vigour one feels one has.

use crate::schema::{FELT_VIGOUR, FELT_YOUTH, PACE, WALK_SPEED};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;

const FULL: i64 = 10_000;
/// However weak, one gets along somehow.
const LEAST: i64 = 2_000;
const READS: &[FactType] = &[FELT_VIGOUR, FELT_YOUTH, PACE, WALK_SPEED];
const WRITES: &[FactType] = &[PACE, WALK_SPEED];

/// Sets each one's pace.
pub struct Gait;

impl System for Gait {
    fn id(&self) -> SystemId {
        SystemId::new("minds.gait")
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
        let basis = ctx.basis_tick();
        let mut out = Vec::new();
        let felt = match basis {
            0 => None,
            b => view.changed_since(FELT_VIGOUR, b - 1),
        };
        // A child finds its feet, and from then on decides for itself (Amendment A-117).
        for who in view.entities_with(FELT_YOUTH) {
            let int = |fact| {
                let held = view.read(FactKey::new(who, fact));
                held.and_then(|f| f.value.as_int())
            };
            let walks = int(FELT_YOUTH).is_some_and(|y| y <= FULL);
            if let (true, None, Some(pace)) = (walks, int(WALK_SPEED), int(PACE)) {
                let vigour = int(FELT_VIGOUR).unwrap_or(FULL).clamp(LEAST, FULL);
                let (key, why) = (
                    FactKey::new(who, WALK_SPEED),
                    Cause::new("found_their_feet"),
                );
                let set = Change::Set(Value::Int((pace * vigour / FULL).max(1)));
                out.push(Proposal::new(self.id(), key, basis, set, why));
            }
        }
        for who in felt.unwrap_or_else(|| view.entities_with(FELT_VIGOUR)) {
            let int = |fact| {
                let held = view.read(FactKey::new(who, fact));
                held.and_then(|f| f.value.as_int())
            };
            let (Some(vigour), Some(speed)) = (int(FELT_VIGOUR), int(WALK_SPEED)) else {
                continue;
            };
            let from = FactKey::new(who, FELT_VIGOUR);
            let mut push = |fact, v| {
                let (key, set) = (FactKey::new(who, fact), Change::Set(Value::Int(v)));
                let why = Cause::new("as_one_can");
                out.push(Proposal::new(self.id(), key, basis, set, why).because(from));
            };
            let pace = int(PACE).unwrap_or(speed);
            if int(PACE).is_none() {
                push(PACE, pace);
            }
            let now = (pace * vigour.clamp(LEAST, FULL) / FULL).max(1);
            if now != speed {
                push(WALK_SPEED, now);
            }
        }
        out
    }
}
