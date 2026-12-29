//! Forgetting (Vol. II Ch. 4, *Memory*; Amendment A-54).
//!
//! A mind sees thousands of things it will never think of again: an apple in a passing hand, a
//! loaf since eaten. It keeps its map of the world — places and the ways between them, and what
//! stands fixed there, grows there, or is stored there — and it keeps what is its own and whom it
//! is fond of. Everything else it lets go of once it has not seen it for as long as the world
//! says; and at once what it no longer has any idea of the whereabouts of, or last saw going by in
//! someone's hand.
//!
//! It judges by its own beliefs alone. That a thing was used up a mile away is nothing it can know:
//! the belief goes when it has grown old, true or not.

use crate::schema::{
    AFFECTION, FIXTURE, GROUND, HELD, INTEGRITY, IN_SIGHT, LEADS_TO, LIES_AT, LOOSE, MADE_OF, OPEN,
    OWNER, PLACE_OF, STOCK, WALLED, WARMTH_OF, YIELDS,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, PerEntity, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::BTreeSet;

/// What a mind believes of a thing that is only a thing: all of it goes together.
const OF_A_THING: &[FactType] = &[PLACE_OF, MADE_OF, OWNER, INTEGRITY];
/// What a mind believes only of places, ways, and what stands fixed: its map, which it keeps.
const OF_THE_MAP: &[FactType] = &[
    LEADS_TO, LIES_AT, OPEN, WALLED, GROUND, WARMTH_OF, FIXTURE, YIELDS, STOCK, LOOSE, HELD,
];
const READS: &[FactType] = &[
    PLACE_OF, MADE_OF, OWNER, INTEGRITY, LEADS_TO, LIES_AT, OPEN, WALLED, GROUND, WARMTH_OF,
    FIXTURE, YIELDS, STOCK, LOOSE, HELD, IN_SIGHT, AFFECTION,
];

const DAY_MS: u64 = 86_400_000;

/// Each mind lets go of what it no longer remembers, on the world's step.
pub struct Forgetting {
    clock: SimClock,
    step: Step,
    remember_ms: u64,
}

impl Forgetting {
    /// Forget things unseen for `remember_days`, looking as often as `step` says.
    pub const fn new(clock: SimClock, step: Step, remember_days: i64) -> Self {
        Self {
            clock,
            step,
            remember_ms: (if remember_days > 0 { remember_days } else { 0 }) as u64 * DAY_MS,
        }
    }

    fn forget(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        mind: EntityId,
        out: &mut Vec<Proposal>,
    ) {
        let placed = view.read_about(mind, PLACE_OF);
        // What anything is believed to be in is a place, whatever else is known of it.
        let holding: BTreeSet<EntityId> = placed
            .iter()
            .filter_map(|(_, f)| match f.value {
                Value::Entity(place) => Some(place),
                _ => None,
            })
            .collect();
        let believed: BTreeSet<EntityId> = placed.iter().map(|(thing, _)| *thing).collect();
        let has = |fact: FactType, thing: EntityId| {
            !view.read_all(FactKey::pair(mind, fact, thing)).is_empty()
        };
        // A holder one knows nothing of the map about is a person, or a beast: what they carried by
        // is nowhere one could go and find it.
        let hands: BTreeSet<EntityId> = holding
            .iter()
            .copied()
            .filter(|holder| *holder != mind && believed.contains(holder))
            .filter(|holder| !OF_THE_MAP.iter().any(|fact| has(*fact, *holder)))
            .collect();
        let now = self.clock.ms_at(view.tick());
        let mut fading: BTreeSet<EntityId> = placed
            .iter()
            // Known from the start, it is one's own country (Amendment A-8), not a passing sight.
            .filter(|(_, f)| f.provenance.tick > 0)
            .filter(|(_, f)| {
                now.saturating_sub(self.clock.ms_at(f.provenance.tick)) >= self.remember_ms
                    || matches!(f.value, Value::Entity(holder) if hands.contains(&holder))
            })
            .map(|(thing, _)| *thing)
            .collect();
        for fact in [MADE_OF, OWNER, INTEGRITY] {
            fading.extend(
                view.read_about(mind, fact)
                    .into_iter()
                    .map(|(thing, _)| thing)
                    .filter(|thing| !believed.contains(thing)),
            );
        }
        for thing in fading {
            let own = view
                .read(FactKey::pair(mind, OWNER, thing))
                .map(|f| f.value)
                == Some(Value::Entity(mind));
            if thing == mind
                || own
                || holding.contains(&thing)
                || has(AFFECTION, thing)
                || OF_THE_MAP.iter().any(|fact| has(*fact, thing))
                || view
                    .read_all(FactKey::new(mind, IN_SIGHT))
                    .iter()
                    .any(|f| f.value == Value::Entity(thing))
            {
                continue;
            }
            for fact in OF_A_THING {
                let key = FactKey::pair(mind, *fact, thing);
                for held in view.read_all(key) {
                    let change = if *fact == MADE_OF {
                        Change::Remove(held.value)
                    } else {
                        Change::Tombstone
                    };
                    out.push(Proposal::new(
                        self.id(),
                        key,
                        ctx.basis_tick(),
                        change,
                        Cause::new("forgotten"),
                    ));
                }
            }
        }
    }
}

impl System for Forgetting {
    fn id(&self) -> SystemId {
        SystemId::new("information.forgetting")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        OF_A_THING
    }
    fn cadence(&self) -> Cadence {
        // Each mind on its own beat within the step, so a crowd does not forget all at once.
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        self.evaluate_for(view, ctx, &self.subjects(view, ctx))
    }
    fn per_entity(&self) -> Option<&dyn PerEntity> {
        Some(self)
    }
}

impl PerEntity for Forgetting {
    fn subjects(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<EntityId> {
        let every = self.step.period_ticks.max(1);
        view.entities_with(PLACE_OF)
            .into_iter()
            .filter(|mind| (ctx.tick() + mind.raw()) % every == 0)
            .collect()
    }
    fn evaluate_for(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        subjects: &[EntityId],
    ) -> Vec<Proposal> {
        let mut out = Vec::new();
        for &mind in subjects {
            self.forget(view, ctx, mind, &mut out);
        }
        out
    }
}
