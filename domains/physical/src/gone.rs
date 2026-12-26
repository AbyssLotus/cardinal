//! What is used up leaves nothing behind (Vol. III Ch. 1; Amendment A-54).

use crate::schema::GONE;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};

const FACTS: &[FactType] = &[GONE];

/// Retires every thing marked [`GONE`] from Physical Reality's keeping, the tick after it was
/// marked; every other owner that keeps facts about things does the same on the same tick, so
/// nothing in the world still speaks of it. (What minds remember of it is theirs, to forget in
/// their own time.)
pub struct Clearing;

impl System for Clearing {
    fn id(&self) -> SystemId {
        SystemId::new("physical.clearing")
    }
    fn reads(&self) -> &'static [FactType] {
        FACTS
    }
    fn writes(&self) -> &'static [FactType] {
        FACTS
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        view.entities_with(GONE)
            .into_iter()
            .map(|thing| {
                Proposal::new(
                    self.id(),
                    FactKey::new(thing, GONE),
                    ctx.basis_tick(),
                    Change::Retire,
                    Cause::new("used_up"),
                )
            })
            .collect()
    }
}
