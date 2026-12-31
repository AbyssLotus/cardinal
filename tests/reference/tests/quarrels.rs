//! Grounds for quarrel that are no blow and no theft: a word not kept (Amendment A-77), wrongs that add
//! up (A-78), a love won by another (A-79), and a place another has (A-80). And what comes of them:
//! insults (A-82), good words (A-83), feuds (A-84), heads cast down (A-85), and fear (A-87). And whose
//! side one is on (A-88), what the dead leave (A-89), what one's neighbours have (A-90), and
//! threats (A-91).

use information::schema::{AFFECTION, PROMISED, TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{
    FORSOOK, GAVE, INHERITED, INSULTED, LIED, OUTDONE, PLEADED, RICHER, STRUCK, THREATENED, TOOK,
    WON,
};
use information::talk::{
    AGREE, BRING, CONFESS, INSULT, PLEAD, REPROACH, SORRY, STOP, TELL, THREATEN,
};
use kernel::fact::{FactKey, FactType};
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, FEAR, GRATITUDE, GUILT, HEALTH};
use minds::schema::{
    GAVE_UP_ON, MOTIVE_ACQUISITIVENESS, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_KINDNESS,
    MOTIVE_POWER, MOTIVE_STATUS, MOTIVE_VENGEANCE, REASON, REASON_REVENGE, SCORE, STYLE_BOLDNESS,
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
    pkg.style.clear();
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

#[test]
fn whoever_only_hits_back_is_blamed_less_and_it_does_not_mount_up() {
    // Alice and Bob come to blows as `first` says, with Erin looking on: how much the last blow, Alice's,
    // has angered Bob, who has no conscience to be uneasy about his own, and Erin.
    let last = |first: &[u64], answered: i64| {
        let mut city = together(&[ALICE, BOB, ERIN], |p| {
            p.norms.as_mut().unwrap().struck = -500;
            p.feeling_rules.as_mut().unwrap().answered_percent = answered;
            // Each blow a deed of its own.
            p.tale_rules.as_mut().unwrap().same_hours = 0;
            p.motives = vec![(BOB, vec![(MOTIVE_COMPASSION, 0), (MOTIVE_HONOR, 0)])];
        });
        for who in first {
            let whom = if *who == ALICE { BOB } else { ALICE };
            city.strike(*who, whom).run(6);
        }
        let before = [BOB, ERIN].map(|who| feels(&city, who, ANGER, ALICE));
        city.strike(ALICE, BOB).run(6);
        let after = [BOB, ERIN].map(|who| feels(&city, who, ANGER, ALICE));
        [after[0] - before[0], after[1] - before[1]]
    };
    let [begun, _] = last(&[], 100);
    assert_eq!(
        last(&[], 40),
        last(&[], 100),
        "whoever began it is blamed in full"
    );
    let ([full, seen_full], [less, seen]) = (last(&[BOB], 100), last(&[BOB], 40));
    assert!(less > 0 && less * 2 < full, "{less} against {full}");
    assert!(
        seen > 0 && seen * 2 < seen_full,
        "{seen} against {seen_full}"
    );
    // Blow for blow is no worse than the first; blow upon blow is.
    let [even, _] = last(&[ALICE, BOB], 100);
    let [upon, _] = last(&[ALICE], 100);
    assert!(even <= begun * 11 / 10, "{even} against {begun}");
    assert!(upon > begun * 13 / 10, "{upon} against {begun}");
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
    city.run(3 * HOUR);
    // They say so to each other, which is what makes it so (Amendment A-109).
    city.say(FINN, CONFESS, GWEN, 0).run(3);
    city.say(GWEN, AGREE, FINN, 0).run(3 * HOUR);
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

/// A town of four whose steward has struck them all, after whoever `also` strikes has struck; new heads
/// have `settle` days. Who heads it then, and who the others are.
fn after_the_steward(settle: i64, also: Option<u64>) -> (City, u64) {
    const TOWN: u64 = 10;
    let four = [STEWARD, ALICE, BOB, FINN];
    let mut city = together(&four, |p| {
        p.head_rules.as_mut().unwrap().settle_days = settle;
        // Nobody grows fonder of anyone, or less, nor thinks more or less of them.
        p.information_rules.as_mut().unwrap().affection_per_hour = 0;
        p.opinion_rules = None;
        for (town, people) in &mut p.towns {
            if *town == TOWN {
                *people = four.to_vec();
            }
        }
    });
    let rest = [ALICE, BOB, FINN];
    if let Some(striker) = also {
        for who in rest.into_iter().filter(|w| *w != striker) {
            city.strike(striker, who).run(6);
        }
    }
    for who in rest {
        city.strike(STEWARD, who).run(6);
    }
    city.run(2 * HOUR);
    let head = heads(&city);
    (city, head)
}

fn heads(city: &City) -> u64 {
    match city.read(10, HEAD) {
        Some(Value::Entity(who)) => who.raw(),
        other => panic!("nobody heads it: {other:?}"),
    }
}

#[test]
fn a_new_head_is_given_time_before_the_town_turns_on_them() {
    let after = |settle: i64| {
        let (mut city, next) = after_the_steward(settle, None);
        assert_ne!(next, STEWARD);
        for who in [STEWARD, ALICE, BOB, FINN] {
            if who != next {
                city.strike(next, who).run(6);
            }
        }
        city.run(2 * HOUR);
        heads(&city) == next
    };
    assert!(after(30), "it is too soon");
    assert!(!after(0));
}

#[test]
fn a_town_does_not_choose_whom_it_is_angry_with() {
    let (_, liked) = after_the_steward(30, None);
    let (_, next) = after_the_steward(30, Some(liked));
    assert_ne!(next, STEWARD);
    assert_ne!(next, liked, "they have struck the others");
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

/// How many blows `who`, who is as vengeful as can be, strikes in the `hours` after Alice has struck Bob
/// before their eyes, as fond of Bob as `fond`; and whether she insults them every hour after.
fn blows(who: u64, fond: i64, hours: u64, insults: bool) -> u32 {
    let rules = with_tick_seconds(60);
    let mut city = together(&[ALICE, BOB, ERIN], |p| {
        p.minds = rules.minds.iter().filter(|m| m.0 == who).copied().collect();
        p.motives = vec![(who, vec![(MOTIVE_VENGEANCE, 100), (MOTIVE_HONOR, 0)])];
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        p.kin = vec![(ERIN, BOB, fond)];
        // Anger that a blow does not spend, nor fear hold back.
        p.norms.as_mut().unwrap().struck = -5_000;
        p.feeling_rules.as_mut().unwrap().stranger_percent = 100;
        p.feeling_rules.as_mut().unwrap().again_percent = 100;
        p.fear_rules = None;
    });
    city.strike(ALICE, BOB).run(6);
    city.release(who);
    let mut blows = 0;
    let did = FactKey::new(e(who), physical::schema::DID);
    for minute in 0..hours * HOUR {
        if insults && minute % HOUR == HOUR - 1 {
            city.say(ALICE, INSULT, who, 0);
        }
        city.run(1);
        let last = city.store().read(did);
        blows += u32::from(last.is_some_and(|f| {
            f.provenance.tick == city.tick && f.value == Value::Int(physical::schema::DID_STRIKE)
        }));
    }
    blows
}

#[test]
fn nobody_comes_to_blows_over_what_was_done_to_just_anyone() {
    assert_eq!(
        blows(ERIN, 2_000, 3, false),
        0,
        "it is not hers to pay back"
    );
    assert_eq!(
        blows(ERIN, 9_500, 3, false),
        1,
        "but for someone dear to her"
    );
}

#[test]
fn a_blow_paid_back_is_done_with() {
    // However angry he still is, and however long he has got over having seen to it.
    assert_eq!(blows(BOB, 0, 30, false), 1);
    // Nor is what Alice says to him about it a new one.
    assert_eq!(blows(BOB, 0, 30, true), 1);
}

#[test]
fn whoever_is_struck_is_afraid_and_less_so_once_it_is_made_up() {
    let afraid = |bold: i64| {
        let mut city = together(&[ALICE, BOB, ERIN], |p| {
            p.style = vec![(BOB, vec![(STYLE_BOLDNESS, bold)])];
        });
        city.strike(ALICE, BOB).run(6);
        assert_eq!(feels(&city, ERIN, FEAR, ALICE), 0, "it was not her");
        let first = feels(&city, BOB, FEAR, ALICE);
        city.say(ALICE, SORRY, BOB, 0).run(4);
        (first, feels(&city, BOB, FEAR, ALICE))
    };
    let (timid, bold) = (afraid(10), afraid(90));
    assert!(timid.0 > 3 * bold.0, "{timid:?} against {bold:?}");
    assert!(timid.1 < timid.0 * 6 / 10, "{timid:?}");
}

#[test]
fn the_timid_keep_out_of_the_way_of_whom_they_fear() {
    // Alice has struck Bob, and stays; how many of the next minutes he is in the room with her.
    let minutes_with_her = |fear: bool| {
        let rules = with_tick_seconds(60);
        let mut city = together(&[ALICE, BOB], |p| {
            p.minds = rules.minds.iter().filter(|m| m.0 == BOB).copied().collect();
            p.style = vec![(BOB, vec![(STYLE_BOLDNESS, 5)])];
            p.motives = vec![(BOB, vec![(MOTIVE_VENGEANCE, 0)])];
            p.roles.clear();
            p.post_rules = None;
            p.routines.clear();
            if !fear {
                p.fear_rules = None;
            }
        });
        city.strike(ALICE, BOB).run(6);
        city.release(BOB);
        let mut with_her = 0;
        for _ in 0..HOUR {
            city.run(1);
            with_her += u64::from(city.room_of(BOB) == city.room_of(ALICE));
        }
        with_her
    };
    let (afraid, not) = (minutes_with_her(true), minutes_with_her(false));
    assert!(afraid < 15 && not > 45, "{afraid} minutes against {not}");
}

#[test]
fn kindness_to_ones_enemy_is_no_kindness_to_oneself() {
    let of_bob = |enemies: bool| {
        let mut city = together(&[ALICE, BOB, ERIN], |_| {});
        if enemies {
            city.strike(ALICE, ERIN).run(6);
        }
        city.take(BOB, LAMP).run(4);
        city.drop_into(BOB, LAMP, ALICE).run(4);
        assert_eq!(tales(&city, ERIN, GAVE, BOB, ALICE), 1);
        (
            feels(&city, ERIN, GRATITUDE, BOB) > 0,
            feels(&city, ERIN, ANGER, BOB) > 0,
        )
    };
    assert_eq!(of_bob(false), (true, false));
    assert_eq!(of_bob(true), (false, true));
}

#[test]
fn whoever_is_as_near_to_the_dead_minds_who_got_it_all() {
    // Erin dies, whom Finn and Dave were both kin to; one of them is left what she had.
    let left = |greed: i64| {
        let mut city = together(&[ERIN, BOB], |p| {
            p.kin = vec![(ERIN, FINN, 5_000), (ERIN, DAVE, 5_000)];
            let dials = vec![(MOTIVE_ACQUISITIVENESS, greed)];
            p.motives = vec![(FINN, dials.clone()), (DAVE, dials)];
        });
        let coin = [FINN, DAVE].map(|who| city.coin(who));
        for _ in 0..90 {
            city.strike(BOB, ERIN).run(1);
        }
        assert_eq!(city.int(ERIN, HEALTH), Some(0));
        city.run(2 * HOUR);
        let finn_got_it = city.coin(FINN) > coin[0];
        assert_ne!(finn_got_it, city.coin(DAVE) > coin[1], "one of them");
        let (heir, other) = if finn_got_it {
            (FINN, DAVE)
        } else {
            (DAVE, FINN)
        };
        assert_eq!(tales(&city, other, INHERITED, heir, other), 1);
        assert_eq!(feels(&city, heir, ANGER, other), 0);
        feels(&city, other, ANGER, heir)
    };
    let (grasping, content) = (left(90), left(10));
    assert!(
        grasping > 3 * content && content >= 0,
        "{grasping} against {content}"
    );
}

#[test]
fn the_grasping_begrudge_a_neighbour_who_has_so_much_more() {
    let minds_it = |greed: i64, has: i64| {
        let city = together(&[BOB, FINN], |p| {
            p.motives = vec![(BOB, vec![(MOTIVE_ACQUISITIVENESS, greed)])];
            for purse in &mut p.purses {
                if purse.0 == BOB || purse.0 == FINN {
                    purse.1 = if purse.0 == BOB { 10 } else { has };
                }
            }
        });
        let told = tales(&city, BOB, RICHER, FINN, BOB);
        assert_eq!(told > 0, feels(&city, BOB, ANGER, FINN) > 0);
        assert_eq!(feels(&city, FINN, GUILT, BOB), 0, "he has done nothing");
        told
    };
    assert_eq!(minds_it(90, 5_000), 1);
    assert_eq!(minds_it(90, 20), 0, "not so much more");
    assert_eq!(minds_it(50, 5_000), 0, "it does not matter to him so");
}

#[test]
fn whoever_likes_power_and_feels_for_nobody_threatens_instead() {
    let who = [ALICE, BOB, ERIN];
    let says = |compassion: i64| {
        let dials = [
            (MOTIVE_POWER, 90),
            (MOTIVE_HONOR, 20),
            (MOTIVE_COMPASSION, compassion),
        ];
        let city = after_a_blow(&who, BOB, &dials, &[]);
        [THREATENED, INSULTED].map(|kind| tales(&city, ALICE, kind, BOB, ALICE))
    };
    assert_eq!(says(10)[0], 1, "once");
    assert_eq!(says(95), [0, 1]);
}

#[test]
fn one_does_what_one_is_told_by_whom_one_is_afraid_of() {
    // Alice, whom Erin thinks nothing of, asks her for the lamp.
    let answer = |threat: bool| {
        let rules = with_tick_seconds(60);
        let mut city = together(&[ALICE, ERIN], |p| {
            p.minds = rules
                .minds
                .iter()
                .filter(|m| m.0 == ERIN)
                .copied()
                .collect();
            p.speech_rules = rules.speech_rules;
            let dials = vec![(MOTIVE_KINDNESS, 0), (MOTIVE_VENGEANCE, 0)];
            p.motives = vec![(ERIN, dials)];
            p.style = vec![(ERIN, vec![(STYLE_BOLDNESS, 5)])];
            // She stays, for the test: it is what she says that matters.
            p.safety_rules = None;
        });
        if threat {
            city.say(ALICE, THREATEN, ERIN, 0).run(4);
            assert_eq!(tales(&city, ERIN, THREATENED, ALICE, ERIN), 1);
            assert!(feels(&city, ERIN, FEAR, ALICE) > 1_500);
        }
        city.release(ERIN);
        city.say(ALICE, BRING, ERIN, LAMP).run(4);
        city.store()
            .read(FactKey::pair(e(ERIN), minds::schema::DUTY, e(ALICE)))
            .and_then(|f| f.value.as_vec3())
            .map(|[_, _, much]| much > 0)
    };
    assert_eq!(answer(false), Some(false), "she will not");
    assert_eq!(answer(true), Some(true));
}

#[test]
fn a_tale_is_forgotten_soonest_by_those_it_is_not_about_and_then_is_gone() {
    let mut city = together(&[ALICE, BOB, ERIN], |p| {
        let tales = p.tale_rules.as_mut().unwrap();
        (tales.remember_days, tales.concern_days) = (1, 3);
    });
    city.strike(ALICE, BOB).run(6);
    let knows = |city: &City| [BOB, ERIN].map(|who| tales(city, who, STRUCK, ALICE, BOB));
    assert_eq!(knows(&city), [1, 1]);
    let is = |city: &City, t, fact| city.store().read(FactKey::new(t, fact)).map(|f| f.value);
    let kinds = city.store().entities_with(TALE_KIND).into_iter();
    let struck = Some(Value::Int(STRUCK));
    let blow = kinds.filter(|t| is(&city, *t, TALE_KIND) == struck).last();
    let blow = blow.expect("it is told of");
    city.run(36 * HOUR);
    assert_eq!(knows(&city), [1, 0], "it did not concern her");
    city.run(48 * HOUR);
    assert_eq!(knows(&city), [0, 0]);
    for fact in [TALE_KIND, TALE_BY, TALE_TO] {
        assert_eq!(is(&city, blow, fact), None, "nothing is left of it");
    }
}

#[test]
fn those_with_little_honour_lay_what_others_did_on_whom_they_hate() {
    // Dave has struck Erin. Alice takes Bob's lamp before her, while the others sleep; and Finn
    // wakes.
    let blames = |honour: i64| {
        let rules = with_tick_seconds(60);
        let mut city = together(&[ALICE, ERIN, DAVE, FINN, BOB], |p| {
            p.minds = rules
                .minds
                .iter()
                .filter(|m| m.0 == ERIN)
                .copied()
                .collect();
            p.speech_rules = rules.speech_rules;
            p.talk_rules.as_mut().unwrap().garble_percent = 0;
            p.motives = vec![(ERIN, vec![(MOTIVE_HONOR, honour)])];
            p.safety_rules = None;
            p.roles.clear();
            p.post_rules = None;
            p.routines.clear();
        });
        city.strike(DAVE, ERIN).run(6);
        for who in [FINN, DAVE, BOB] {
            city.rest(who, true);
        }
        city.run(3);
        city.take(ALICE, LAMP).run(6);
        city.rest(FINN, false).run(3);
        city.release(ERIN);
        city.run(2 * HOUR);
        [ALICE, DAVE].map(|by| tales(&city, FINN, TOOK, by, BOB))
    };
    assert_eq!(blames(5), [0, 1]);
    assert_eq!(blames(60), [1, 0]);
}

#[test]
fn whoever_is_caught_lying_about_someone_does_not_try_it_again() {
    // Dave has struck Erin. She tells Finn that it was Dave who took the lamp; and then Bob wakes.
    let lies_to_bob = |dave_hears: bool| {
        let rules = with_tick_seconds(60);
        let mut city = together(&[ALICE, ERIN, DAVE, FINN, BOB], |p| {
            p.minds = rules
                .minds
                .iter()
                .filter(|m| m.0 == ERIN)
                .copied()
                .collect();
            p.speech_rules = rules.speech_rules;
            p.talk_rules.as_mut().unwrap().garble_percent = 0;
            p.motives = vec![(ERIN, vec![(MOTIVE_HONOR, 5)])];
            // Who likes a liar the less is another matter (Amendment A-124).
            p.affinity_rules = None;
            p.safety_rules = None;
            p.roles.clear();
            p.post_rules = None;
            p.routines.clear();
        });
        city.strike(DAVE, ERIN).run(6);
        for who in [FINN, DAVE, BOB] {
            city.rest(who, true);
        }
        city.run(3);
        city.take(ALICE, LAMP).run(6);
        city.rest(FINN, false).rest(DAVE, !dave_hears).run(3);
        city.release(ERIN);
        city.run(2 * HOUR);
        assert_eq!(tales(&city, DAVE, LIED, ERIN, DAVE) > 0, dave_hears);
        assert_eq!(feels(&city, DAVE, ANGER, ERIN) > 0, dave_hears);
        city.rest(DAVE, true).rest(BOB, false);
        city.run(2 * HOUR);
        // He may overhear her have it out with Alice, too: what matters is whether she lies to him.
        tales(&city, BOB, TOOK, DAVE, BOB)
    };
    assert_eq!(lies_to_bob(false), 1);
    assert_eq!(lies_to_bob(true), 0);
}

#[test]
fn what_others_said_is_forgotten_before_what_they_did() {
    let mut city = together(&[ALICE, BOB, ERIN], |p| {
        let tales = p.tale_rules.as_mut().unwrap();
        (tales.words_days, tales.remember_days) = (1, 5);
    });
    city.strike(BOB, ALICE).run(6);
    city.say(BOB, INSULT, ALICE, 0).run(4);
    let knows = |city: &City, who| [STRUCK, INSULTED].map(|k| tales(city, who, k, BOB, ALICE));
    assert_eq!(knows(&city, ERIN), [1, 1]);
    city.run(30 * HOUR);
    assert_eq!(knows(&city, ERIN), [1, 0]);
    assert_eq!(knows(&city, ALICE), [1, 1], "it was said to her");
    // A good word even she forgets.
    city.say(ERIN, PLEAD, ALICE, BOB).run(4);
    assert_eq!(tales(&city, ALICE, PLEADED, ERIN, ALICE), 1);
    city.run(30 * HOUR);
    assert_eq!(tales(&city, ALICE, PLEADED, ERIN, ALICE), 0);
}

#[test]
fn nobody_steps_in_over_what_is_long_past_however_lately_they_heard_of_it() {
    // Alice strikes Bob while Finn, a friend of both, is asleep; `later`, he hears one of them say
    // something of it.
    let steps_in = |later: u64, who: u64, kind: i64, to: u64| {
        let rules = with_tick_seconds(60);
        let mut city = together(&[ALICE, BOB, ERIN, FINN], |p| {
            p.minds = rules
                .minds
                .iter()
                .filter(|m| m.0 == FINN)
                .copied()
                .collect();
            p.speech_rules = rules.speech_rules;
            p.talk_rules.as_mut().unwrap().garble_percent = 0;
            p.motives = vec![(FINN, vec![(MOTIVE_KINDNESS, 80), (MOTIVE_COMPASSION, 80)])];
            p.kin = vec![
                (FINN, ALICE, 9_500),
                (FINN, BOB, 9_500),
                (FINN, ERIN, 9_500),
            ];
            // Nor does he want for food, or for company, before anything else.
            p.living_rules.as_mut().unwrap().hunger_per_hour = 0;
            p.company_rules = None;
            p.roles.clear();
            p.post_rules = None;
            p.routines.clear();
        });
        city.rest(FINN, true).run(3);
        city.strike(ALICE, BOB).run(6);
        let blow = city.store().entities_with(TALE_KIND).into_iter().find(|t| {
            let kind = city.store().read(FactKey::new(*t, TALE_KIND));
            kind.map(|f| f.value) == Some(Value::Int(STRUCK))
        });
        city.run(later * HOUR);
        city.rest(FINN, false).run(3);
        assert_eq!(tales(&city, FINN, STRUCK, ALICE, BOB), 0, "he slept");
        city.say(who, kind, to, blow.unwrap().raw()).run(3);
        city.release(FINN);
        city.run(HOUR);
        tales(&city, BOB, PLEADED, FINN, BOB)
    };
    assert_eq!(steps_in(1, ERIN, TELL, FINN), 1);
    assert_eq!(steps_in(30, ERIN, TELL, FINN), 0);
    // Nor over a complaint of it (Amendment A-99); but over an insult he does.
    assert_eq!(steps_in(30, BOB, REPROACH, ALICE), 0);
    assert_eq!(steps_in(30, BOB, INSULT, ALICE), 1);
}

#[test]
fn whoever_goes_after_someone_who_is_gone_lets_it_rest() {
    // Alice strikes Bob, who stops at nothing. Out in the town he falls asleep, and she leaves
    // for good, or stays. Out there nobody sees the whole of the place, to know who is not in it.
    let after_her = |goes: bool| {
        let rules = with_tick_seconds(60);
        let mut city = together(&[ALICE, BOB], |p| {
            p.minds = rules.minds.iter().filter(|m| m.0 == BOB).copied().collect();
            p.motives = vec![(BOB, vec![(MOTIVE_VENGEANCE, 100), (MOTIVE_HONOR, 0)])];
            p.roles.clear();
            p.post_rules = None;
            p.safety_rules = None;
            p.routines.clear();
        });
        city.strike(ALICE, BOB).run(6);
        city.go(BOB, ASHFORD, 140);
        city.go(ALICE, ASHFORD, 140).run(HOUR / 2);
        assert_eq!((city.room_of(ALICE), city.room_of(BOB)), (ASHFORD, ASHFORD));
        city.rest(BOB, true).run(3);
        if goes {
            city.go(ALICE, SOUTHFEN, 140).run(HOUR / 2);
            assert_ne!(city.room_of(ALICE), ASHFORD);
        }
        city.rest(BOB, false).run(3);
        city.release(BOB);
        let mut set_on_it = 0;
        for _ in 0..2 * HOUR {
            city.run(1);
            if city.int(BOB, REASON) == Some(REASON_REVENGE) {
                set_on_it = set_on_it.max(city.int(BOB, SCORE).unwrap());
            }
        }
        let rests = FactKey::pair(e(BOB), GAVE_UP_ON, e(ALICE));
        assert!(city.store().read(rests).is_some());
        assert!(set_on_it > 0);
        assert!(set_on_it < 6_500, "{set_on_it}: as pressing as starving is");
        tales(&city, BOB, STRUCK, BOB, ALICE)
    };
    assert_eq!(after_her(false), 1);
    assert_eq!(after_her(true), 0, "he does not know where she went");
}
