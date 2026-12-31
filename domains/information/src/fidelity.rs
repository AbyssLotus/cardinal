//! Finding out (Vol. II Ch. 4; Amendment A-111): whoever learns that the one they are bound to has
//! courted another knows what that is. They need not have seen it: it is enough to be told.

use crate::schema::{SOC_BOND, TALE, TALE_BY, TALE_KIND, TALE_OF, TALE_TO, TALE_WHEN};
use crate::tales::{
    entity, int, remember, Account, Accounts, COURTED, TALE_WRITES, UNFAITHFUL, WON,
};
use kernel::fact::{FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::Proposal;
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;

/// `society.bond`: lovers, and married — Society's.
const LOVERS: i64 = 1;
const SPOUSES: i64 = 3;

const READS: &[FactType] = &[
    SOC_BOND,
    TALE,
    TALE_BY,
    TALE_KIND,
    TALE_OF,
    TALE_TO,
    crate::schema::TALE_AMID,
    TALE_WHEN,
];

/// Draws from a tale of courting what it is to whoever is bound to the one who did it.
pub struct Fidelity {
    clock: SimClock,
}

impl Fidelity {
    /// On `clock`.
    pub const fn new(clock: SimClock) -> Self {
        Self { clock }
    }
}

impl System for Fidelity {
    fn id(&self) -> SystemId {
        SystemId::new("information.fidelity")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        TALE_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        if basis == 0 {
            return Vec::new();
        }
        let mut learned = Accounts::new();
        let mut learn = |kind, by, to, of, mind: EntityId, from| {
            let account = Account {
                kind,
                by: Some(by),
                to,
                of: Some(of),
            };
            // For as long as it is remembered, it is the same wrong.
            let new = || (Vec::new(), from, u64::MAX);
            learned.entry(account).or_insert_with(new).0.push(mind);
        };
        for mind in view.changed_since(TALE, basis - 1).unwrap_or_default() {
            for (tale, f) in view.read_about(mind, TALE) {
                let courted = f.provenance.tick == basis
                    && int(view, FactKey::new(tale, TALE_KIND)) == Some(COURTED);
                if !courted {
                    continue;
                }
                let who = |fact| entity(view, FactKey::new(tale, fact));
                let (Some(by), Some(to)) = (who(TALE_BY), who(TALE_TO)) else {
                    continue;
                };
                let when = int(view, FactKey::new(tale, TALE_WHEN)).unwrap_or(0).max(0) as u64;
                for (bound, bond) in view.read_about(by, SOC_BOND) {
                    let since = self.clock.ms_at(bond.provenance.tick);
                    let love = matches!(bond.value.as_int(), Some(LOVERS | SPOUSES));
                    // Each knows it of their own bond, and of nobody else's; and what was before it
                    // is no wrong to it.
                    if !love || bound == to || when < since || (mind != by && mind != bound) {
                        continue;
                    }
                    let from = FactKey::pair(mind, TALE, tale);
                    learn(UNFAITHFUL, by, bound, to, mind, from);
                    if mind == bound {
                        learn(WON, to, bound, by, mind, from);
                    }
                }
            }
        }
        remember(self.id(), self.clock, view, ctx, learned)
    }
}
