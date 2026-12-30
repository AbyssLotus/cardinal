//! Leaving a town for good (Vol. III Ch. 9; Amendment A-114): whoever says they are going is no longer of
//! it, nor of a household there, and has no post there.

use crate::schema::{ACT_LEAVE_TOWN, HOUSEHOLD, MEMBER, ROLE};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};

const READS: &[FactType] = &[ACT_LEAVE_TOWN, HOUSEHOLD, MEMBER, ROLE];
const WRITES: &[FactType] = READS;

/// Lets go whoever leaves.
pub struct Leaving;

impl System for Leaving {
    fn id(&self) -> SystemId {
        SystemId::new("society.leaving")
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
        for who in view.entities_with(ACT_LEAVE_TOWN) {
            let asked = FactKey::new(who, ACT_LEAVE_TOWN);
            for fact in WRITES {
                let key = FactKey::new(who, *fact);
                if view.read(key).is_some() {
                    let (gone, why) = (Change::Tombstone, Cause::new("left_town"));
                    out.push(
                        Proposal::new(self.id(), key, ctx.basis_tick(), gone, why).because(asked),
                    );
                }
            }
        }
        out
    }
}
