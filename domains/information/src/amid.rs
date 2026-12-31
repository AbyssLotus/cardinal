//! What a deed was done amid (Amendment A-134): that the town was gathered there, that whoever it was
//! done to was not of the town, that the town mourned, that they were kin. It goes with the tale: to
//! have struck someone is one thing, and to have struck them at a wedding is another.

use crate::schema::{
    PHYS_CONTAINED_IN, SOC_BOND, SOC_GATHERING, SOC_GATHERS_AT, SOC_HEAD, SOC_MEMBER, SOC_MOURNS,
};
use crate::tales::{
    entity, Account, BROKE, BURNED, COURTED, EXTORTED, GAVE, INSULTED, KILLED, REFUSED, REPROACHED,
    STRUCK, THREATENED, TOOK,
};
use kernel::fact::FactKey;
use kernel::hierarchy::ancestry;
use kernel::identity::EntityId;
use kernel::system::CommittedView;

// Occasions — Culture's.
const GATHERED: i64 = 1;
const GUEST: i64 = 2;
const MOURNING: i64 = 4;
const KINDRED: i64 = 8;
/// Kin, and married — Society's.
const NEAR: [i64; 2] = [2, 3];

/// What there may be a custom about, of what tales tell.
const DEEDS: &[i64] = &[
    TOOK, GAVE, STRUCK, KILLED, BURNED, BROKE, REPROACHED, REFUSED, INSULTED, THREATENED, EXTORTED,
    COURTED,
];

/// The town `who` is in, wherever they are from.
pub(crate) fn town_around(view: &dyn CommittedView, who: EntityId) -> Option<EntityId> {
    let mut around = ancestry(view, who, PHYS_CONTAINED_IN).into_iter().skip(1);
    around.find(|at| view.read(FactKey::new(*at, SOC_HEAD)).is_some())
}

/// Whether `to` is a guest in `town`: someone of no town, or of another.
pub(crate) fn is_guest(view: &dyn CommittedView, to: EntityId, town: EntityId) -> bool {
    entity(view, FactKey::new(to, SOC_MEMBER)) != Some(town)
}

/// What `what`, done now, is done amid: occasions, added together.
pub(crate) fn amid(view: &dyn CommittedView, what: &Account) -> i64 {
    let Some(by) = what.by.filter(|_| DEEDS.contains(&what.kind)) else {
        return 0;
    };
    let bond = view.read(FactKey::pair(by, SOC_BOND, what.to));
    let kin = bond
        .and_then(|f| f.value.as_int())
        .is_some_and(|kind| NEAR.contains(&kind));
    let mut all = if kin { KINDRED } else { 0 };
    let Some(town) = town_around(view, by) else {
        return all;
    };
    if is_guest(view, what.to, town) {
        all += GUEST;
    }
    if view.read(FactKey::new(town, SOC_MOURNS)).is_some() {
        all += MOURNING;
    }
    if view.read(FactKey::new(town, SOC_GATHERING)).is_some() {
        let spot = view.read(FactKey::new(town, SOC_GATHERS_AT));
        let spot = spot.and_then(|f| f.value.as_vec3());
        let spot = spot.map(|[at, _, _]| EntityId::from_raw(at.max(0) as u64));
        let here = entity(view, FactKey::new(by, PHYS_CONTAINED_IN));
        let around = spot.and_then(|s| entity(view, FactKey::new(s, PHYS_CONTAINED_IN)));
        if here.is_some() && (here == spot || here == around) {
            all += GATHERED;
        }
    }
    all
}
