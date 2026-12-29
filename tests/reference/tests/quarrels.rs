//! Grounds for quarrel that are no blow and no theft: a word not kept (Amendment A-77), wrongs that add
//! up (A-78), a love won by another (A-79), and a place another has (A-80). And what comes of them:
//! insults (A-82), good words (A-83), feuds (A-84), and heads cast down (A-85).

use information::schema::{AFFECTION, PROMISED, TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{FORSOOK, INSULTED, OUTDONE, PLEADED, STRUCK, TOOK, WON};
use information::talk::{AGREE, BRING, INSULT, PLEAD, STOP};
use kernel::fact::{FactKey, FactType};
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GUILT};
use minds::schema::{
    MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_KINDNESS, MOTIVE_POWER, MOTIVE_STATUS, MOTIVE_VENGEANCE,
};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{BOND, HEAD, MEMBER};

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

/// Ashford's speech and `minds` for `who`, once Alice has struck Bob before them all and an hour has
/// gone by; `kin` as in the package.
fn after_a_blow(who: &[u64], speaks: u64, dials: &[(i64, i64)], kin: &[(u64, u64, i64)]) -> City {
    let rules = with_tick_seconds(60);
    let mut city = together(who, |p| {
        p.minds = rules
            .minds
            .iter()
            .filter(|m| m.0 == speaks)
            .copied()
            .collect();
        p.speech_rules = rules.speech_rules;
        p.motives = vec![(speaks, dials.to_vec())];
        p.kin = kin.to_vec();
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
    });
    // They stay where they are, but say what they like.
    city.strike(ALICE, BOB).run(6);
    city.release(speaks);
    city.run(HOUR);
    city
}

#[test]
fn the_angry_insult_whom_they_are_angry_with_and_the_honourable_hold_their_tongue() {
    let who = [ALICE, BOB, ERIN];
    let blunt = after_a_blow(&who, BOB, &[(MOTIVE_HONOR, 20)], &[]);
    assert_eq!(tales(&blunt, ALICE, INSULTED, BOB, ALICE), 1, "once");
    assert_eq!(feels(&blunt, ALICE, ANGER, BOB), 0, "she had it coming");
    let proper = after_a_blow(&who, BOB, &[(MOTIVE_HONOR, 100)], &[]);
    assert_eq!(tales(&proper, ALICE, INSULTED, BOB, ALICE), 0);
}

#[test]
fn saying_an_insult_lets_off_steam() {
    let mut city = together(&[ALICE, BOB, ERIN], |_| {});
    city.strike(ALICE, BOB).run(6);
    let angry = feels(&city, BOB, ANGER, ALICE);
    city.say(BOB, INSULT, ALICE, 0).run(4);
    assert!(feels(&city, BOB, ANGER, ALICE) < angry - 500);
    // And angers whoever did nothing.
    city.say(ALICE, INSULT, BOB, 0).run(4);
    city.say(BOB, INSULT, ERIN, 0).run(4);
    assert!(feels(&city, ERIN, ANGER, BOB) > 0);
}

#[test]
fn a_friend_of_both_speaks_up_and_is_listened_to_as_a_friend() {
    let who = [ALICE, BOB, ERIN];
    let friends = [
        (ERIN, ALICE, 9_000),
        (ERIN, BOB, 9_000),
        (BOB, ERIN, 9_000),
        (ALICE, ERIN, 9_000),
    ];
    let kind = [(MOTIVE_KINDNESS, 80), (MOTIVE_COMPASSION, 80)];
    let city = after_a_blow(&who, ERIN, &kind, &friends);
    assert_eq!(tales(&city, BOB, PLEADED, ERIN, BOB), 1);
    let strangers = after_a_blow(&who, ERIN, &kind, &[]);
    assert_eq!(tales(&strangers, BOB, PLEADED, ERIN, BOB), 0);
    // What it does, to one who is fond of whoever says it, and to one who is not.
    let eased = |kin: &[(u64, u64, i64)]| {
        let mut city = together(&who, |p| p.kin = kin.to_vec());
        city.strike(ALICE, BOB).run(6);
        let angry = feels(&city, BOB, ANGER, ALICE);
        city.say(ERIN, PLEAD, BOB, ALICE).run(4);
        angry - feels(&city, BOB, ANGER, ALICE)
    };
    assert!(eased(&friends) > 1_000);
    assert!(eased(&[]) < 300);
}

#[test]
fn a_grave_wrong_is_held_against_the_family() {
    let against_erin = |kin: &[(u64, u64, i64)]| {
        let mut city = together(&[ALICE, BOB, ERIN], |p| p.kin = kin.to_vec());
        city.strike(ALICE, BOB).run(6);
        assert!(feels(&city, BOB, ANGER, ALICE) > 0);
        feels(&city, BOB, ANGER, ERIN)
    };
    let sisters = [(ALICE, ERIN, 9_000), (ERIN, ALICE, 9_000)];
    assert!(against_erin(&sisters) > 300);
    assert_eq!(against_erin(&[]), 0);
    // But not where they are one's own family too.
    let cousins = [sisters[0], sisters[1], (BOB, ERIN, 0), (ERIN, BOB, 0)];
    assert_eq!(against_erin(&cousins), 0);
}

#[test]
fn a_head_whom_the_town_is_against_is_cast_down() {
    const TOWN: u64 = 10;
    // A town of four, whose head strikes `struck` of the others.
    let town = |struck: &[u64]| {
        let mut city = together(&[STEWARD, ALICE, BOB, FINN], |p| {
            for (town, people) in &mut p.towns {
                if *town == TOWN {
                    *people = vec![STEWARD, ALICE, BOB, FINN];
                }
            }
        });
        for who in struck {
            city.strike(STEWARD, *who).run(6);
        }
        city.run(2 * HOUR);
        city
    };
    let head = |city: &City| city.read(TOWN, HEAD);
    assert_eq!(head(&town(&[])), Some(Value::Entity(e(STEWARD))));
    let city = town(&[ALICE, BOB, FINN]);
    let next = head(&city).expect("someone else");
    assert_ne!(next, Value::Entity(e(STEWARD)));
    assert!(
        city.read(STEWARD, MEMBER).is_some(),
        "he is one of them still"
    );
}

#[test]
fn nobody_blames_whoever_strikes_the_one_they_are_angry_with() {
    let blames_bob = |first: bool| {
        let mut city = together(&[ALICE, BOB, ERIN], |_| {});
        if first {
            city.strike(ALICE, ERIN).run(6);
        }
        let angry = feels(&city, ERIN, ANGER, ALICE);
        city.strike(BOB, ALICE).run(6);
        let eased = feels(&city, ERIN, ANGER, ALICE) < angry;
        (feels(&city, ERIN, ANGER, BOB) > 0, eased)
    };
    assert_eq!(blames_bob(false), (true, false));
    assert_eq!(blames_bob(true), (false, true), "it settles something");
}

#[test]
fn whoever_has_struck_back_leaves_it_at_that_for_a_while() {
    let rules = with_tick_seconds(60);
    let mut city = together(&[ALICE, BOB], |p| {
        p.minds = rules.minds.iter().filter(|m| m.0 == BOB).copied().collect();
        p.motives = vec![(BOB, vec![(MOTIVE_VENGEANCE, 100), (MOTIVE_HONOR, 0)])];
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        // Anger that a blow does not spend.
        p.norms.as_mut().unwrap().struck = -9_000;
        p.feeling_rules.as_mut().unwrap().again_percent = 100;
    });
    city.take(ALICE, LAMP).run(6);
    city.strike(ALICE, BOB).run(6);
    city.release(BOB);
    let mut blows = 0;
    let did = FactKey::new(e(BOB), physical::schema::DID);
    for _ in 0..3 * HOUR {
        city.run(1);
        let last = city.store().read(did);
        blows += u32::from(last.is_some_and(|f| f.provenance.tick == city.tick));
    }
    assert_eq!(blows, 1);
}
