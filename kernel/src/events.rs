//! The chronicle — Vol. V Ch. 6 §6.1.
//!
//! Every committed change records why it happened. The chronicle is append-only and
//! causally linked: each entry names the proposal cause that produced it and the events it rests
//! on (Amendment A-55), forming the audit trail the causal debugger and the historian read
//! (Vol. V Ch. 6 §6.1). Entries are written in the `chronicle` stage, after commit — never before
//! (Vol. V Ch. 3 §3.1).

use crate::fact::{Cause, FactKey, FactType, SystemId};
use crate::identity::EntityId;
use crate::proposal::{Change, Proposal};
use crate::value::Value;

/// An event: the writing of one fact on one tick (Amendment A-55). A change that rests on a committed
/// fact follows from the event that wrote it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct EventRef {
    /// The tick the fact was written.
    pub tick: u64,
    /// The fact.
    pub key: FactKey,
}

/// A single append-only chronicle entry: a committed change and the cause that produced it
/// (Vol. V Ch. 6 §6.1).
///
/// Entries are immutable once written and causally linked to the proposal's asserted
/// cause and to the events it rested on, so any state can be explained by walking its causes
/// backward.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChronicleEntry {
    tick: u64,
    key: FactKey,
    system: SystemId,
    cause: Cause,
    change: Change,
    value: Option<Value>,
    because: [Option<EventRef>; 2],
}

impl ChronicleEntry {
    /// Record that `proposal` was committed at `tick`, leaving its fact at `value` — `None` if the
    /// fact ended; for a set, the value added or removed — and resting on the events `because`.
    ///
    /// Constructed only in the `chronicle` stage of a committed tick (Vol. V Ch. 3 §3.1);
    /// entries are never fabricated ahead of commit.
    pub const fn new(
        tick: u64,
        proposal: &Proposal,
        value: Option<Value>,
        because: [Option<EventRef>; 2],
    ) -> Self {
        Self {
            tick,
            key: proposal.target,
            system: proposal.system,
            cause: proposal.cause,
            change: proposal.change,
            value,
            because,
        }
    }

    /// The tick at which the recorded change was committed.
    pub const fn tick(&self) -> u64 {
        self.tick
    }

    /// The fact that changed.
    pub const fn key(&self) -> FactKey {
        self.key
    }

    /// The entity the recorded change concerns.
    pub const fn subject(&self) -> EntityId {
        self.key.entity
    }

    /// The fact type that changed.
    pub const fn fact_type(&self) -> FactType {
        self.key.fact_type
    }

    /// For a fact about a pair, the second entity it is about (Amendment A-7).
    pub const fn about(&self) -> Option<EntityId> {
        self.key.about
    }

    /// The event cause the producing proposal asserted.
    pub const fn cause(&self) -> Cause {
        self.cause
    }

    /// The system that proposed it (Amendment A-55).
    pub const fn system(&self) -> SystemId {
        self.system
    }

    /// The change it asked for (Amendment A-55).
    pub const fn change(&self) -> Change {
        self.change
    }

    /// What the fact came to be (Amendment A-55): `None` if it ended; for a set, the value added or
    /// removed.
    pub const fn value(&self) -> Option<Value> {
        self.value
    }

    /// The event this entry is (Amendment A-55).
    pub const fn event(&self) -> EventRef {
        EventRef {
            tick: self.tick,
            key: self.key,
        }
    }

    /// The events it followed from (Amendment A-55), as its proposal named them.
    pub fn because(&self) -> impl Iterator<Item = EventRef> + '_ {
        self.because.iter().flatten().copied()
    }
}
