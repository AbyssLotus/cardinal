//! Proposals — the tick's currency (Vol. V Ch. 3 §3.1, Proposals).
//!
//! Systems never mutate; they emit proposals (Vol. V Ch. 3 §3.5, invariant 3). Every
//! proposal names the fact it targets, the change it requests, the basis tick it read (for
//! conflict detection), and the event cause it asserts. No cause, no commit
//! (Vol. V Ch. 3 §3.1).

use crate::fact::{Cause, FactKey, SystemId};
use crate::value::Value;

/// The kind of change a proposal requests against a fact (Vol. V Ch. 3 §3.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    /// Bring a fact into existence with an initial value.
    Create(Value),
    /// Set the fact to an absolute value.
    Set(Value),
    /// Add a signed amount to an integer fact (fixed-point deltas compose by summation).
    Delta(i64),
    /// Remove the fact; identity is retained via tombstoning (Vol. V Ch. 2 §2.1, clause 4).
    Tombstone,
    /// Add a value to a cardinality-many (set-valued) fact. Adding a present value is a no-op.
    Add(Value),
    /// Remove a value from a cardinality-many (set-valued) fact. Removing an absent value is
    /// a no-op.
    Remove(Value),
    /// Retire the entity from the keeping of the fact type's owner (Amendment A-25): every fact
    /// the entity holds whose type that owner owns ends this tick, and every other change
    /// proposed to those facts this tick is moot. How a person leaves the scene: each domain
    /// lets go of them at once, whatever its other systems were about to write. The kernel
    /// carries it out; an owner's composition never sees it.
    Retire,
}

/// One system's requested change to one fact, with its basis and cause
/// (Vol. V Ch. 3 §3.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Proposal {
    /// The system making the proposal.
    pub system: SystemId,
    /// The fact this proposal targets.
    pub target: FactKey,
    /// The committed tick the system read as its basis (conflict detection — §3.1).
    pub basis_tick: u64,
    /// The requested change.
    pub change: Change,
    /// The event this proposal asserts it participates in.
    pub cause: Cause,
    /// The committed facts it rests on, if it names any (Amendment A-55).
    pub because: [Option<FactKey>; 2],
}

impl Proposal {
    /// Construct a proposal.
    pub const fn new(
        system: SystemId,
        target: FactKey,
        basis_tick: u64,
        change: Change,
        cause: Cause,
    ) -> Self {
        Self {
            system,
            target,
            basis_tick,
            change,
            cause,
            because: [None, None],
        }
    }

    /// Rest this proposal on the committed fact at `key` (Amendment A-55): it was made because of
    /// what that fact says. A fact's provenance names the tick that wrote it, so naming the fact
    /// names the event, and the chronicle can be walked from any change back to what led to it. Two
    /// at most; more are let go.
    pub const fn because(mut self, key: FactKey) -> Self {
        if self.because[0].is_none() {
            self.because[0] = Some(key);
        } else if self.because[1].is_none() {
            self.because[1] = Some(key);
        }
        self
    }

    /// [`Proposal::because`], if there is something to rest on.
    pub const fn because_of(self, key: Option<FactKey>) -> Self {
        match key {
            Some(key) => self.because(key),
            None => self,
        }
    }
}
