//! Grounds for quarrel that are no blow and no theft: a word not kept (Amendment A-77), wrongs that add
//! up (A-78), a love won by another (A-79), and a place another has (A-80).

use information::schema::{AFFECTION, PROMISED, TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{FORSOOK, OUTDONE, STRUCK, TOOK, WON};
use information::talk::{AGREE, BRING, STOP};
use kernel::fact::{FactKey, FactType};
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GUILT};
use minds::schema::{MOTIVE_POWER, MOTIVE_STATUS};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::BOND;

const HOUR: u64 = 60;

/// `who` by Bob's lamp, side by side, at eleven in the morning, where nobody decides anything and
/// nobody speaks but as they are told.
fn together(who: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.clear();
    pkg.speech_rules = None;
    pkg.motives.clear();
    pkg.kin.clear();
    let lamp = pkg.positions.iter().find(|p| p.entity_id == LAMP).unwrap();
    let (x, y) = (lamp.x, lamp.y);
    let room = pkg.containment.iter().find(|c| c.child_id == LAMP);
    let room = room.unwrap().parent_id;
    for (n, who) in who.iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == *who).unwrap();
        body.region_id = room;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == *who);
        let at = at.unwrap();
        (at.x, at.y) = (x + 60 * (n as i64 - 1), y + 60);
    }
    change(&mut pkg);
    let mut city = City::from(pkg);
    for who in who {
        city.rest(*who, false);
    }
    city.run(11 * HOUR);
    city
}

/// How many tales `who` has of `by` having done `kind` to `to`.
fn tales(city: &City, who: u64, kind: i64, by: u64, to: u64) -> usize {
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let told = store.read_about(e(who), TALE).into_iter().map(|(t, _)| t);
    told.filter(|t| {
        is(*t, TALE_KIND, Value::Int(kind))
            && is(*t, TALE_BY, Value::Entity(e(by)))
            && is(*t, TALE_TO, Value::Entity(e(to)))
    })
    .count()
}

/// How much `who` feels of `fact` about `about` now.
fn feels(city: &City, who: u64, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(who), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(60_000), store.tick(), 0, 10_000))
}

/// Alice asks Erin to bring her Bob's lamp, and Erin says she will.
fn a_promise() -> City {
    let mut city = together(&[ALICE, ERIN], |_| {});
    city.say(ALICE, BRING, ERIN, LAMP).run(2);
    city.say(ERIN, AGREE, ALICE, LAMP).run(2);
    let word = FactKey::pair(e(ALICE), PROMISED, e(ERIN));
    assert!(city.store().read(word).is_some(), "she has her word");
    city
}

#[test]
fn a_word_not_kept_is_held_against_one() {
    let mut city = a_promise();
    city.run(10 * HOUR);
    assert_eq!(
        tales(&city, ALICE, FORSOOK, ERIN, ALICE),
        0,
        "there is time"
    );
    city.run(4 * HOUR);
    assert_eq!(tales(&city, ALICE, FORSOOK, ERIN, ALICE), 1);
    assert!(feels(&city, ALICE, ANGER, ERIN) > 0);
    assert!(feels(&city, ERIN, GUILT, ALICE) > 0, "and she knows it");
    city.run(24 * HOUR);
    assert_eq!(tales(&city, ALICE, FORSOOK, ERIN, ALICE), 1, "once");
}

#[test]
fn a_word_kept_or_let_off_is_not() {
    let mut kept = a_promise();
    kept.take(ERIN, LAMP).run(2);
    kept.drop_into(ERIN, LAMP, ALICE).run(3);
    let word = FactKey::pair(e(ALICE), PROMISED, e(ERIN));
    assert!(kept.store().read(word).is_none(), "she has kept it");
    let mut let_off = a_promise();
    let_off.say(ALICE, STOP, ERIN, 0).run(3);
    for mut city in [kept, let_off] {
        city.run(16 * HOUR);
        assert_eq!(tales(&city, ALICE, FORSOOK, ERIN, ALICE), 0);
    }
}

#[test]
fn a_second_wrong_weighs_more_and_is_longer_let_go_of() {
    // Alice takes Bob's lamp, and strikes him; how much the blow alone angers him, and how much of
    // his anger is gone a day later.
    let struck = |again: i64| {
        let mut city = together(&[ALICE, BOB], |p| {
            p.feeling_rules.as_mut().unwrap().again_percent = again;
            p.norms.as_mut().unwrap().took = -500;
        });
        city.take(ALICE, LAMP).run(6);
        assert_eq!(tales(&city, BOB, TOOK, ALICE, BOB), 1);
        let before = feels(&city, BOB, ANGER, ALICE);
        city.strike(ALICE, BOB).run(6);
        assert_eq!(tales(&city, BOB, STRUCK, ALICE, BOB), 1);
        let after = feels(&city, BOB, ANGER, ALICE);
        city.run(24 * HOUR);
        [after - before, after - feels(&city, BOB, ANGER, ALICE)]
    };
    let ([alone, faded], [more, less]) = (struck(0), struck(50));
    assert!(more > alone * 14 / 10, "{more} against {alone}");
    assert!(less < faded * 8 / 10, "{less} against {faded}");
}

/// Finn, Gwen and Dave together, where fondness is quick to grow; Finn and Gwen are made for each
/// other, and Dave, `like` so much like her in temper, is not quite.
fn a_triangle(like: i64) -> City {
    let mut city = together(&[FINN, GWEN, DAVE], |p| {
        p.information_rules.as_mut().unwrap().affection_per_hour = 4_000;
        // Bob, whose room it is, is like none of them.
        let bob = p.temperament.iter_mut().find(|t| t.0 == BOB).unwrap();
        bob.1 = [0, 10_000, 0];
        let gwen = p.temperament.iter().find(|t| t.0 == GWEN).unwrap().1;
        let dave = p.temperament.iter_mut().find(|t| t.0 == DAVE).unwrap();
        dave.1 = gwen.map(|t| t - (10_000 - like) * (t - 5_000).signum());
    });
    city.run(6 * HOUR);
    assert!(city
        .store()
        .read(FactKey::pair(e(FINN), BOND, e(GWEN)))
        .is_some());
    city
}

#[test]
fn whoever_loves_someone_minds_whom_they_love() {
    let city = a_triangle(8_400);
    let fond = city
        .store()
        .read(FactKey::pair(e(DAVE), AFFECTION, e(GWEN)));
    assert!(fond.is_some_and(|f| f.value.as_int() > Some(8_000)));
    assert_eq!(tales(&city, DAVE, WON, FINN, DAVE), 1);
    assert!(feels(&city, DAVE, ANGER, FINN) > 0);
    assert_eq!(feels(&city, DAVE, ANGER, GWEN), 0, "he does not blame her");
    // Finn has done nothing, and feels nothing about it.
    assert_eq!(feels(&city, FINN, GUILT, DAVE), 0);
    // One who is not so fond of her does not mind.
    let city = a_triangle(5_000);
    assert_eq!(tales(&city, DAVE, WON, FINN, DAVE), 0);
}

#[test]
fn the_ambitious_begrudge_whoever_has_the_place_they_want() {
    let city = together(&[STEWARD, BOB, FINN], |p| {
        p.motives = vec![(BOB, vec![(MOTIVE_STATUS, 90), (MOTIVE_POWER, 90)])];
    });
    assert_eq!(tales(&city, BOB, OUTDONE, STEWARD, BOB), 1);
    assert!(feels(&city, BOB, ANGER, STEWARD) > 0);
    assert_eq!(tales(&city, FINN, OUTDONE, STEWARD, FINN), 0);
}
