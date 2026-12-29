//! Learning a trade (Vol. II Ch. 4; Amendment A-65): whoever takes up a post is shown it — where its
//! goods come from and go to, the way there, and how the thing is made.

use crate::schema::{
    ECON_RECIPE_AT, ECON_RECIPE_MAKES, ECON_RECIPE_NEEDS, FIXTURE, HARDNESS, LEADS_TO, LIES_AT,
    NUTRITION, OPEN, PHYS_CONTAINED_IN, PHYS_ENCLOSED, PHYS_HARDNESS, PHYS_LEADS_TO,
    PHYS_NUTRITION, PHYS_PORTAL_OPEN, PHYS_POSITION, PHYS_SOLID, PLACE_OF, RECIPE_AT, RECIPE_MAKES,
    RECIPE_NEEDS, RES_STOCK, RES_YIELD, SOC_JOB_FROM, SOC_JOB_MAKES, SOC_JOB_TO, SOC_ROLE, STOCK,
    WALLED, YIELDS,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::hierarchy::ancestry;
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

const READS: &[FactType] = &[
    SOC_ROLE,
    SOC_JOB_FROM,
    SOC_JOB_TO,
    SOC_JOB_MAKES,
    ECON_RECIPE_AT,
    ECON_RECIPE_MAKES,
    ECON_RECIPE_NEEDS,
    PHYS_CONTAINED_IN,
    PHYS_ENCLOSED,
    PHYS_HARDNESS,
    PHYS_LEADS_TO,
    PHYS_NUTRITION,
    PHYS_PORTAL_OPEN,
    PHYS_POSITION,
    PHYS_SOLID,
    RES_STOCK,
    RES_YIELD,
    // What one knows of it already.
    PLACE_OF,
    LEADS_TO,
    LIES_AT,
    OPEN,
    WALLED,
    YIELDS,
    STOCK,
    HARDNESS,
    NUTRITION,
    FIXTURE,
    RECIPE_AT,
    RECIPE_MAKES,
    RECIPE_NEEDS,
];

/// What one is shown on taking up a post.
const WRITES: &[FactType] = &[
    PLACE_OF,
    LEADS_TO,
    LIES_AT,
    OPEN,
    WALLED,
    YIELDS,
    STOCK,
    HARDNESS,
    NUTRITION,
    FIXTURE,
    RECIPE_AT,
    RECIPE_MAKES,
    RECIPE_NEEDS,
];

/// Whether a belief is one that is shown to whoever takes up a post, and so may be seen at the same
/// time: what one sees stands.
pub fn shown(fact: FactType) -> bool {
    WRITES.contains(&fact)
}

/// One hundredth of a unit is what a deposit counts in — **Resources'**.
const UNIT: i64 = 100;

/// Those who take up a post are shown it.
pub struct Apprenticeship;

impl System for Apprenticeship {
    fn id(&self) -> SystemId {
        SystemId::new("information.apprenticeship")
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
        if basis == 0 {
            return Vec::new();
        }
        let took = view
            .changed_since(SOC_ROLE, basis - 1)
            .unwrap_or_else(|| view.entities_with(SOC_ROLE));
        let value = |e: EntityId, fact| view.read(FactKey::new(e, fact)).map(|f| f.value);
        let entity = |e: EntityId, fact| match value(e, fact) {
            Some(Value::Entity(x)) => Some(x),
            _ => None,
        };
        let mut out = Vec::new();
        for who in took {
            let key = FactKey::new(who, SOC_ROLE);
            let Some(f) = view.read(key).filter(|f| f.provenance.tick == basis) else {
                continue;
            };
            let Value::Entity(job) = f.value else {
                continue;
            };
            let mut shown: BTreeMap<FactKey, Value> = BTreeMap::new();
            let mut things: BTreeSet<EntityId> = BTreeSet::new();
            things.extend(entity(job, SOC_JOB_FROM));
            things.extend(entity(job, SOC_JOB_TO));
            if let Some(recipe) = entity(job, SOC_JOB_MAKES) {
                let at = entity(recipe, ECON_RECIPE_AT);
                things.extend(at);
                for (mine, theirs) in [
                    (RECIPE_AT, ECON_RECIPE_AT),
                    (RECIPE_MAKES, ECON_RECIPE_MAKES),
                ] {
                    if let Some(v) = value(recipe, theirs) {
                        shown.insert(FactKey::pair(who, mine, recipe), v);
                    }
                }
                let needs = FactKey::pair(who, RECIPE_NEEDS, recipe);
                let known: Vec<Value> = view.read_all(needs).iter().map(|f| f.value).collect();
                for (material, count) in view.read_about(recipe, ECON_RECIPE_NEEDS) {
                    let count = count.value.as_int().unwrap_or(0);
                    let need = Value::Vec3([material.raw() as i64, count, 0]);
                    if !known.contains(&need) {
                        let why = Cause::new("shown");
                        let add = Proposal::new(self.id(), needs, basis, Change::Add(need), why);
                        out.push(add.because(key));
                    }
                }
            }
            // Where each is, all the way out, and the openings in and out of each place on the way.
            let mut places: BTreeSet<EntityId> = BTreeSet::new();
            for thing in things {
                let around = ancestry(view, thing, PHYS_CONTAINED_IN);
                for pair in around.windows(2) {
                    let place = Value::Entity(pair[1]);
                    shown.insert(FactKey::pair(who, PLACE_OF, pair[0]), place);
                    places.insert(pair[1]);
                }
                if value(thing, PHYS_SOLID) == Some(Value::Bool(true)) {
                    let fixed = FactKey::pair(who, FIXTURE, thing);
                    shown.insert(fixed, Value::Bool(true));
                }
                if let Some(Value::Entity(material)) = value(thing, RES_YIELD) {
                    let yields = FactKey::pair(who, YIELDS, thing);
                    shown.insert(yields, Value::Entity(material));
                    if let Some(stock) = value(thing, RES_STOCK).and_then(|v| v.as_int()) {
                        let stock = Value::Int(stock / UNIT);
                        shown.insert(FactKey::pair(who, STOCK, thing), stock);
                    }
                    for (mine, theirs) in [(HARDNESS, PHYS_HARDNESS), (NUTRITION, PHYS_NUTRITION)] {
                        if let Some(v) = value(material, theirs) {
                            shown.insert(FactKey::pair(who, mine, material), v);
                        }
                    }
                } else if value(thing, PHYS_SOLID) != Some(Value::Bool(true)) {
                    places.insert(thing);
                }
            }
            for &place in &places {
                let walled = value(place, PHYS_ENCLOSED) == Some(Value::Bool(true));
                shown.insert(FactKey::pair(who, WALLED, place), Value::Bool(walled));
                if let Some(lies) = value(place, PHYS_POSITION) {
                    shown.insert(FactKey::pair(who, LIES_AT, place), lies);
                }
                for opening in view.holding(PHYS_LEADS_TO, Value::Entity(place)) {
                    let Some(from) = entity(opening, PHYS_CONTAINED_IN) else {
                        continue;
                    };
                    let open = value(opening, PHYS_PORTAL_OPEN) != Some(Value::Bool(false));
                    let about = |fact| FactKey::pair(who, fact, opening);
                    shown.insert(about(PLACE_OF), Value::Entity(from));
                    shown.insert(about(LEADS_TO), Value::Entity(place));
                    shown.insert(about(OPEN), Value::Bool(open));
                    if let Some(lies) = value(opening, PHYS_POSITION) {
                        shown.insert(about(LIES_AT), lies);
                    }
                }
            }
            for (about, v) in shown {
                if view.read(about).map(|f| f.value) != Some(v) {
                    let change = Change::Set(v);
                    let why = Cause::new("shown");
                    out.push(Proposal::new(self.id(), about, basis, change, why).because(key));
                }
            }
        }
        out
    }
}
