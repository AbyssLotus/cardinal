//! Customs (Amendment A-134): what one holds is done, and is not, as things stand here and now.
//!
//! One goes by what one knows: that the town is gathered here, that someone is not from here, that the
//! town mourns. A custom keeps nobody from anything. It weighs with whoever holds to it.

use crate::schema::{
    BELIEF_PLACE_OF, BONDED, KEEPS, SEEMS_GUEST, TOWN_GATHERING, TOWN_GATHERS_AT, TOWN_MOURNS,
};
use kernel::fact::{FactKey, FactType};
use kernel::identity::EntityId;
use kernel::system::CommittedView;
use kernel::value::Value;

const FULL: i64 = 10_000;
// Occasions — Culture's.
const GATHERED: i64 = 1;
const GUEST: i64 = 2;
const MOURNING: i64 = 4;
const KINDRED: i64 = 8;
/// To make merry while the town mourns — Culture's.
pub(crate) const FEASTED: i64 = 100;
/// Kin, and married — Society's.
const NEAR: [i64; 2] = [2, 3];

/// What `me` holds of doing `deed` to `to` in `place`, now: below nothing, that it is not done; above,
/// that it does one credit.
pub(crate) fn holds(
    view: &dyn CommittedView,
    me: EntityId,
    deed: i64,
    to: EntityId,
    place: Option<EntityId>,
) -> i64 {
    let kept = view.read_all(FactKey::new(me, KEEPS));
    let mut kept = kept
        .into_iter()
        .filter_map(|f| f.value.as_vec3())
        .filter(|[d, _, _]| *d == deed)
        .peekable();
    if kept.peek().is_none() {
        return 0;
    }
    let entity = |key: FactKey| match view.read(key).map(|f| f.value) {
        Some(Value::Entity(e)) => Some(e),
        _ => None,
    };
    let own = |fact: FactType| FactKey::new(me, fact);
    let is_so = |when: i64| match when {
        GATHERED => {
            let spot = entity(own(TOWN_GATHERS_AT));
            let at = spot.and_then(|s| entity(FactKey::pair(me, BELIEF_PLACE_OF, s)));
            view.read(own(TOWN_GATHERING)).is_some()
                && place.is_some()
                && (place == spot || place == at)
        }
        GUEST => view.read(FactKey::pair(me, SEEMS_GUEST, to)).is_some(),
        MOURNING => view.read(own(TOWN_MOURNS)).is_some(),
        KINDRED => view
            .read(FactKey::pair(me, BONDED, to))
            .and_then(|f| f.value.as_int())
            .is_some_and(|kind| NEAR.contains(&kind)),
        _ => true,
    };
    let sum: i64 = kept
        .filter(|[_, when, _]| is_so(*when))
        .map(|[_, _, much]| much)
        .sum();
    sum.clamp(-FULL, FULL)
}

/// What is left of `points` for something that `held` is held of: the less, the more it is not done.
pub(crate) const fn tempered(points: i64, held: i64) -> i64 {
    match held < 0 {
        true => points * (FULL + held) / FULL,
        false => points,
    }
}
