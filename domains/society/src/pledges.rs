//! Pledges (Vol. III Ch. 5; Amendments A-109 to A-111): two people are lovers, or married, when each has
//! said so to the other, and are so no longer when one of them says so.

use crate::schema::{BOND, CAME_FROM, HOUSEHOLD, KIN, PLEDGED, SPOUSES, YOUTH};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use std::collections::BTreeSet;

const READS: &[FactType] = &[BOND, CAME_FROM, HOUSEHOLD, PLEDGED, YOUTH];
const WRITES: &[FactType] = &[BOND, CAME_FROM, HOUSEHOLD];

/// Makes and breaks bonds as people give each other their word.
pub struct Pledges;

impl System for Pledges {
    fn id(&self) -> SystemId {
        SystemId::new("society.pledges")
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
        let mut push = |key: FactKey, change: Change, why: &'static str, from: FactKey| {
            let cause = Cause::new(why);
            out.push(Proposal::new(self.id(), key, basis, change, cause).because(from));
        };
        let said = |a, b| {
            let word = view.read(FactKey::pair(a, PLEDGED, b))?;
            let [kind, _, _] = word.value.as_vec3()?;
            Some((kind, word.provenance.tick))
        };
        let house = |who| view.read(FactKey::new(who, HOUSEHOLD)).map(|f| f.value);
        let pledged = match basis {
            0 => None,
            b => view.changed_since(PLEDGED, b - 1),
        };
        let mut made: Vec<(FactKey, i64, &'static str)> = Vec::new();
        // Two may say the same thing at once, and it happens the once.
        let mut settled: BTreeSet<(EntityId, EntityId)> = BTreeSet::new();
        let mut moved: BTreeSet<EntityId> = BTreeSet::new();
        for a in pledged.unwrap_or_else(|| view.entities_with(PLEDGED)) {
            for (b, _) in view.read_about(a, PLEDGED) {
                let Some((kind, _)) = said(a, b).filter(|(_, at)| *at == basis) else {
                    continue;
                };
                let word = FactKey::pair(a, PLEDGED, b);
                let bond = view.read(FactKey::pair(a, BOND, b));
                let bond = bond.and_then(|f| f.value.as_int());
                if bond == Some(KIN) {
                    continue; // born so
                }
                // Nor is any child anyone's, whatever anyone says (Amendment A-117).
                let young = |who| view.read(FactKey::new(who, YOUTH)).is_some();
                if young(a) || young(b) {
                    continue;
                }
                if kind == 0 {
                    // It is over as soon as one of them says it is.
                    if bond.is_none() || !settled.insert((a.min(b), a.max(b))) {
                        continue;
                    }
                    for (x, y) in [(a, b), (b, a)] {
                        let key = FactKey::pair(x, BOND, y);
                        push(key, Change::Tombstone, "broke_it_off", word);
                        // Whoever moved in goes back to where they came from.
                        let from = FactKey::new(x, CAME_FROM);
                        if let (Some(SPOUSES), Some(old)) = (bond, view.read(from)) {
                            if !moved.insert(x) {
                                continue;
                            }
                            let home = FactKey::new(x, HOUSEHOLD);
                            push(home, Change::Set(old.value), "went_back", word);
                            push(from, Change::Tombstone, "went_back", word);
                        }
                    }
                    continue;
                }
                let Some((theirs, _)) = said(b, a) else {
                    continue;
                };
                // One of the two may have just said that it is over.
                let pair = (a.min(b), a.max(b));
                if theirs != kind || bond == Some(kind) || !settled.insert(pair) {
                    continue;
                }
                let why = match kind {
                    SPOUSES => "married",
                    _ => "fell_in_love",
                };
                for (x, y) in [(a, b), (b, a)] {
                    let key = FactKey::pair(x, BOND, y);
                    // It is what both of them said that makes it so.
                    made.push((key, kind, why));
                }
                // The one who was asked moves in with the one who asked; or the one who has a home to
                // offer takes in the one who has none.
                if kind == SPOUSES && house(a) != house(b) {
                    let (moves, to): (EntityId, _) = match (house(a), house(b)) {
                        (_, Some(home)) => (a, home),
                        (Some(home), None) => (b, home),
                        (None, None) => continue,
                    };
                    if !moved.insert(moves) {
                        continue;
                    }
                    if let Some(old) = house(moves) {
                        let from = FactKey::new(moves, CAME_FROM);
                        push(from, Change::Set(old), "moved_in", word);
                    }
                    let home = FactKey::new(moves, HOUSEHOLD);
                    push(home, Change::Set(to), "moved_in", word);
                }
            }
        }
        for (key, kind, why) in made {
            let Some(other) = key.about else {
                continue;
            };
            let (mine, theirs) = (
                FactKey::pair(key.entity, PLEDGED, other),
                FactKey::pair(other, PLEDGED, key.entity),
            );
            let set = Change::Set(Value::Int(kind));
            let bond = Proposal::new(self.id(), key, basis, set, Cause::new(why));
            out.push(bond.because(mine).because(theirs));
        }
        out
    }
}
