//! What is owed between people, and what they do about it (Amendment A-62): sorry eases anger and
//! guilt, a reproach vents one and settles the other, the conscientious give back what they took,
//! the vengeful strike back, and the scrupulous leave alone what is another's.

use information::schema::{TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{APOLOGISED, KILLED, REPROACHED, STRUCK, TOOK};
use information::talk::{REPROACH, SORRY};
use kernel::fact::{FactKey, FactType};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GUILT, HEALTH};
use minds::schema::{MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_VENGEANCE};
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, with_tick_seconds, City};

const HOUR: u64 = 60;

/// `who` by Bob's lamp, at eleven in the morning. Of them, only `deciding` will decide for
/// themselves, once released, and nobody speaks but by `say`.
fn by_the_lamp(who: &[u64], deciding: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|m| deciding.contains(&m.0));
    pkg.speech_rules = None;
    pkg.motives.clear();
    pkg.style.clear();
    let lamp = pkg.positions.iter().find(|p| p.entity_id == LAMP).unwrap();
    let (x, y) = (lamp.x, lamp.y);
    let room = pkg.containment.iter().find(|c| c.child_id == LAMP);
    let room = room.unwrap().parent_id;
    for (n, who) in who.iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == *who);
        body.unwrap().region_id = room;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == *who);
        let at = at.unwrap();
        (at.x, at.y) = (x + 60 * (n as i64 - 1), y + 60);
    }
    change(&mut pkg);
    let mut city = City::from(pkg);
    for who in deciding {
        city.rest(*who, false);
    }
    city.run(11 * HOUR);
    city
}

/// The tale of `by` having done `kind` to `to` that `who` believes, if any.
fn tale(city: &City, who: u64, kind: i64, by: u64, to: u64) -> Option<EntityId> {
    let store = city.store();
    let read = |t, fact| store.read(FactKey::new(t, fact)).map(|f| f.value);
    let told = store.read_about(e(who), TALE).into_iter().map(|(t, _)| t);
    told.into_iter().find(|t| {
        read(*t, TALE_KIND) == Some(Value::Int(kind))
            && read(*t, TALE_BY) == Some(Value::Entity(e(by)))
            && read(*t, TALE_TO) == Some(Value::Entity(e(to)))
    })
}

/// How much `who` feels of `fact` about `about` now.
fn feels(city: &City, who: u64, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(who), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(60_000), store.tick(), 0, 10_000))
}

/// Alice has taken Bob's lamp, and Erin saw it.
fn a_theft() -> (City, EntityId) {
    let mut city = by_the_lamp(&[ALICE, BOB, ERIN], &[], |_| {});
    city.take(ALICE, LAMP);
    city.run(5);
    let theft = tale(&city, BOB, TOOK, ALICE, BOB).expect("he saw it");
    (city, theft)
}

#[test]
fn being_told_sorry_eases_ones_anger_and_saying_it_ones_guilt() {
    let (mut city, theft) = a_theft();
    let (angry, guilty) = (
        feels(&city, BOB, ANGER, ALICE),
        feels(&city, ALICE, GUILT, BOB),
    );
    assert!(angry > 1_000 && guilty > 1_000, "{angry} and {guilty}");
    let onlooker = feels(&city, ERIN, ANGER, ALICE);
    city.say(ALICE, SORRY, BOB, theft.raw());
    city.run(5);
    assert!(feels(&city, BOB, ANGER, ALICE) < angry / 2);
    assert!(feels(&city, ALICE, GUILT, BOB) < guilty / 2);
    // Erin heard it, and has a tale of it; what Alice owes Bob is not hers to forgive.
    assert!(tale(&city, ERIN, APOLOGISED, ALICE, BOB).is_some());
    let after = feels(&city, ERIN, ANGER, ALICE);
    assert!((onlooker - 50..=onlooker).contains(&after));
}

#[test]
fn a_reproach_settles_guilt_but_angers_whoever_did_nothing() {
    let (mut city, theft) = a_theft();
    let (angry, guilty) = (
        feels(&city, BOB, ANGER, ALICE),
        feels(&city, ALICE, GUILT, BOB),
    );
    city.say(BOB, REPROACH, ALICE, theft.raw());
    city.run(5);
    assert!(tale(&city, ERIN, REPROACHED, BOB, ALICE).is_some());
    assert!(feels(&city, BOB, ANGER, ALICE) < angry, "he has said it");
    assert!(
        feels(&city, ALICE, GUILT, BOB) < guilty,
        "she had it coming"
    );
    assert_eq!(feels(&city, ALICE, ANGER, BOB), 0, "and knows it");
    // Erin did nothing to be reproached with.
    city.say(BOB, REPROACH, ERIN, theft.raw());
    city.run(5);
    assert!(feels(&city, ERIN, ANGER, BOB) > 0);
}

/// Whether Alice, as honourable and as feeling as `conscience`, brings Bob's lamp back within four
/// hours of taking it.
fn gives_it_back(conscience: i64) -> bool {
    let mut city = by_the_lamp(&[ALICE, BOB], &[ALICE], |p| {
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        let dials = vec![(MOTIVE_HONOR, conscience), (MOTIVE_COMPASSION, conscience)];
        p.motives = vec![(ALICE, dials)];
    });
    city.take(ALICE, LAMP);
    city.run(3);
    city.release(ALICE);
    city.run(4 * HOUR);
    city.read(LAMP, CONTAINED_IN) == Some(Value::Entity(e(BOB)))
}

#[test]
fn whoever_has_a_conscience_gives_back_what_they_took() {
    assert!(gives_it_back(80));
    assert!(!gives_it_back(10));
}

/// Whether Bob, as vengeful and honourable as given, strikes Erin back within three hours of being
/// struck by her.
fn strikes_back(vengeance: i64, honour: i64) -> bool {
    let mut city = by_the_lamp(&[BOB, ERIN], &[BOB], |p| {
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        let dials = vec![
            (MOTIVE_VENGEANCE, vengeance),
            (MOTIVE_HONOR, honour),
            (MOTIVE_COMPASSION, honour),
        ];
        p.motives = vec![(BOB, dials)];
    });
    city.strike(ERIN, BOB);
    city.run(3);
    city.release(BOB);
    city.run(3 * HOUR);
    tale(&city, ERIN, STRUCK, BOB, ERIN).is_some()
}

#[test]
fn the_vengeful_strike_back_and_most_do_not() {
    assert!(strikes_back(95, 10));
    assert!(!strikes_back(50, 50));
}

/// Whether Dave, who likes glass, helps himself to Bob's lamp within four hours of seeing it.
fn helps_himself(conscience: i64) -> bool {
    let mut city = by_the_lamp(&[DAVE], &[DAVE], |p| {
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        let dials = vec![(MOTIVE_HONOR, conscience), (MOTIVE_COMPASSION, conscience)];
        p.motives = vec![(DAVE, dials)];
    });
    city.release(DAVE);
    city.run(4 * HOUR);
    city.chronicle.iter().any(|c| {
        c.subject() == e(LAMP)
            && c.fact_type() == CONTAINED_IN
            && c.value() == Some(Value::Entity(e(DAVE)))
    })
}

#[test]
fn the_scrupulous_leave_alone_what_is_anothers() {
    assert!(helps_himself(10));
    assert!(!helps_himself(80));
}

#[test]
fn a_death_is_laid_on_whoever_struck_last_before_it() {
    let mut city = by_the_lamp(&[ALICE, BOB, ERIN], &[], |_| {});
    for _ in 0..200 {
        if city.int(BOB, HEALTH) == Some(0) {
            break;
        }
        city.strike(ALICE, BOB);
        city.run(1);
    }
    assert_eq!(city.int(BOB, HEALTH), Some(0));
    // Erin strikes him when he is already dead: that did not kill him.
    city.strike(ERIN, BOB);
    city.run(30);
    assert!(tale(&city, ERIN, KILLED, ALICE, BOB).is_some());
    assert!(tale(&city, ALICE, KILLED, ERIN, BOB).is_none());
}

#[test]
fn whoever_cannot_hear_a_reproach_is_left_be_for_a_while() {
    // Alice, who took Bob's lamp, is asleep by it. He comes to have it out with her, and does not
    // stand over her all afternoon (Amendment A-69).
    let mut city = by_the_lamp(&[ALICE, BOB], &[BOB], |p| {
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        p.living_rules.as_mut().unwrap().hunger_per_hour = 0;
    });
    city.take(ALICE, LAMP);
    city.run(5);
    city.rest(ALICE, true);
    city.run(3);
    city.release(BOB);
    let seen = city.chronicle.len();
    city.run(4 * HOUR);
    let came = city.chronicle[seen..]
        .iter()
        .filter(|c| c.subject() == e(BOB) && c.fact_type() == minds::schema::GOAL)
        .filter(|c| c.cause().event() == "aggrieved")
        .count();
    assert!((1..=4).contains(&came), "he came {came} times");
}
