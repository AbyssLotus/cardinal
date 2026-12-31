//! What it is to have been cast out (Amendments A-137 to A-139): what one makes of it, what one tells of
//! it, and what it takes to have it behind one.

use crate::schema::{
    EXILED, FELT_GUILT, FELT_TOWN, MOTIVE, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_VENGEANCE,
    ORDINARY, STYLE, STYLE_BOLDNESS, STYLE_CANDOUR, TALE, TALE_BY, TALE_DIED, TALE_KILLED,
    TALE_KIND, TALE_STRUCK, TALE_TO, TALE_WHEN, TOLD, WRONGS,
};
use kernel::fact::{FactKey, FactType};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;

/// [`EXILED`]: one had it coming, and means to do better.
pub const HUMBLED: i64 = 1;
/// [`EXILED`]: it was not deserved, or one will not have it that it was.
pub const BITTER: i64 = 2;
/// [`EXILED`]: one had it coming, and what of it.
pub const HARDENED: i64 = 3;

fn int(view: &dyn CommittedView, key: FactKey) -> Option<i64> {
    view.read(key).and_then(|f| f.value.as_int())
}

fn whom(view: &dyn CommittedView, key: FactKey) -> Option<EntityId> {
    match view.read(key)?.value {
        Value::Entity(e) => Some(e),
        _ => None,
    }
}

/// Its tales of `kinds`: `(the tale, by whom, to whom)`.
fn tales(
    view: &dyn CommittedView,
    mind: EntityId,
    kinds: &[i64],
) -> Vec<(EntityId, EntityId, EntityId)> {
    let mine = view.read_about(mind, TALE).into_iter();
    mine.filter_map(|(tale, _)| {
        let kind = int(view, FactKey::new(tale, TALE_KIND))?;
        let by = whom(view, FactKey::new(tale, TALE_BY))?;
        let to = whom(view, FactKey::new(tale, TALE_TO))?;
        kinds.contains(&kind).then_some((tale, by, to))
    })
    .collect()
}

/// What `mind` makes of having been cast out by `judge`: `[how it takes it, by whom, whom it wronged, if
/// it knows that it did]`.
pub(crate) fn takes_it(
    view: &dyn CommittedView,
    clock: SimClock,
    mind: EntityId,
    judge: EntityId,
) -> [i64; 3] {
    let guilt = |who| {
        let felt = view.read(FactKey::pair(mind, FELT_GUILT, who));
        let felt = felt.and_then(|f| Level::from_value(f.value));
        felt.map_or(0, |l| l.at(clock, view.tick(), 0, 10_000))
    };
    let did = tales(view, mind, WRONGS).into_iter();
    let did = did.filter(|(_, by, to)| *by == mind && *to != mind);
    let wronged = did
        .map(|(tale, _, to)| (guilt(to), tale, to))
        .max()
        .map(|(_, _, to)| to);
    let dial = |which| {
        let dials = view.read_all(FactKey::new(mind, MOTIVE)).into_iter();
        let mut dials = dials.filter_map(|f| f.value.as_vec3());
        let held = dials.find(|[w, _, _]| *w == which);
        held.map_or(ORDINARY, |[_, dial, _]| dial)
    };
    let conscience = (dial(MOTIVE_HONOR) + dial(MOTIVE_COMPASSION)) / 2;
    let how = match wronged {
        None => BITTER,
        Some(_) if conscience >= ORDINARY => HUMBLED,
        Some(_) if dial(MOTIVE_VENGEANCE) > ORDINARY => BITTER,
        Some(_) => HARDENED,
    };
    let raw = |who: EntityId| who.raw() as i64;
    [how, raw(judge), wronged.map_or(0, raw)]
}

/// Which dials it moves to take it so, by `much`.
pub(crate) fn leaves(how: i64, much: i64) -> Vec<(FactType, i64, i64)> {
    match how {
        HUMBLED => vec![
            (MOTIVE, MOTIVE_HONOR, much),
            (MOTIVE, MOTIVE_COMPASSION, much),
            (MOTIVE, MOTIVE_VENGEANCE, -much),
        ],
        HARDENED => vec![
            (MOTIVE, MOTIVE_COMPASSION, -much),
            (STYLE, STYLE_CANDOUR, -much),
            (STYLE, STYLE_BOLDNESS, much),
        ],
        _ => vec![
            (MOTIVE, MOTIVE_HONOR, -much),
            (MOTIVE, MOTIVE_VENGEANCE, much),
        ],
    }
}

/// Whether `mind` has it behind it: the humbled, once they have said so to whom they wronged; the bitter,
/// once they have paid back whoever cast them out; the hardened, once they are of any town. The dead are
/// owed nothing, and owe nothing.
pub(crate) fn is_behind(view: &dyn CommittedView, clock: SimClock, mind: EntityId) -> bool {
    let Some(f) = view.read(FactKey::new(mind, EXILED)) else {
        return false;
    };
    let Some([how, judge, wronged]) = f.value.as_vec3() else {
        return false;
    };
    let since = clock.ms_at(f.provenance.tick) as i64;
    let who = |raw: i64| EntityId::from_raw(raw.max(0) as u64);
    let dead = |whom: EntityId| {
        let died = tales(view, mind, &[TALE_DIED, TALE_KILLED]);
        died.iter().any(|(_, _, to)| *to == whom)
    };
    match how {
        HUMBLED => {
            let whom = who(wronged);
            let mine = tales(view, mind, WRONGS).into_iter();
            let mut mine = mine.filter(|(_, by, to)| *by == mind && *to == whom);
            let said = |tale| {
                let told = view.read_all(FactKey::pair(mind, TOLD, tale));
                told.iter().any(|f| f.value == Value::Entity(whom))
            };
            dead(whom) || mine.all(|(tale, _, _)| said(tale))
        }
        BITTER => {
            let whom = who(judge);
            let blows = tales(view, mind, &[TALE_STRUCK, TALE_KILLED]).into_iter();
            let mut blows = blows.filter(|(_, by, to)| *by == mind && *to == whom);
            let later = |tale| int(view, FactKey::new(tale, TALE_WHEN)) > Some(since);
            dead(whom) || blows.any(|(tale, _, _)| later(tale))
        }
        _ => view.read(FactKey::new(mind, FELT_TOWN)).is_some(),
    }
}
