//! What a child is like (Amendment A-118): something of each of its parents, and something of its own.

use crate::schema::{BORN_OF, HOME, MOTIVE, PACE, STYLE, TEMPERAMENT, WALK_SPEED};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;

/// How many motives and matters of style there are.
const MOTIVES: i64 = crate::schema::MOTIVES.len() as i64;
const STYLES: i64 = crate::schema::STYLES.len() as i64;
/// How far from what its parents are, between them, a child's dials may lie.
const OWN: i64 = 15;

const READS: &[FactType] = &[BORN_OF, HOME, MOTIVE, PACE, STYLE, TEMPERAMENT, WALK_SPEED];
const WRITES: &[FactType] = &[HOME, MOTIVE, PACE, STYLE, TEMPERAMENT];

/// Gives the newborn their natures.
pub struct Nature;

impl System for Nature {
    fn id(&self) -> SystemId {
        SystemId::new("minds.nature")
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
        for child in view.entities_with(BORN_OF) {
            if view.read(FactKey::new(child, TEMPERAMENT)).is_some() {
                continue;
            }
            let parents = view.read_about(child, BORN_OF).into_iter();
            let parents: Vec<EntityId> = parents.map(|(p, _)| p).collect();
            let from = FactKey::pair(child, BORN_OF, parents[0]);
            let mut push = |fact, change| {
                let (key, why) = (FactKey::new(child, fact), Cause::new("born"));
                let made = Proposal::new(self.id(), key, ctx.basis_tick(), change, why);
                out.push(made.because(from));
            };
            let mut rng = ctx.rng(child.raw());
            let mut own = |n: i64| rng.below(2 * n as u64 + 1) as i64 - n;
            let traits = parents.iter().filter_map(|p| {
                let held = view.read(FactKey::new(*p, TEMPERAMENT));
                held.and_then(|f| f.value.as_vec3())
            });
            let traits: Vec<[i64; 3]> = traits.collect();
            let many = traits.len().max(1) as i64;
            let mine = [0, 1, 2].map(|i| {
                let between = traits.iter().map(|t| t[i]).sum::<i64>() / many;
                (between + own(OWN * 100)).clamp(0, 10_000)
            });
            push(TEMPERAMENT, Change::Set(Value::Vec3(mine)));
            for (fact, many) in [(MOTIVE, MOTIVES), (STYLE, STYLES)] {
                for which in 1..=many {
                    let dials = parents.iter().map(|p| {
                        let held = view.read_all(FactKey::new(*p, fact));
                        let mut held = held.iter().filter_map(|f| f.value.as_vec3());
                        held.find(|[w, _, _]| *w == which)
                            .map_or(crate::schema::ORDINARY, |[_, dial, _]| dial)
                    });
                    let between = dials.sum::<i64>() / parents.len() as i64;
                    let dial = (between + own(OWN)).clamp(0, 100);
                    push(fact, Change::Add(Value::Vec3([which, dial, 0])));
                }
            }
            let of_them = |facts: &[FactType]| {
                let mut each = parents.iter();
                each.find_map(|p| {
                    let mut facts = facts.iter();
                    facts.find_map(|f| view.read(FactKey::new(*p, *f)).map(|f| f.value))
                })
            };
            if let Some(home) = of_them(&[HOME]) {
                push(HOME, Change::Set(home));
            }
            if let Some(pace) = of_them(&[PACE, WALK_SPEED]) {
                push(PACE, Change::Set(pace));
            }
        }
        out
    }
}
