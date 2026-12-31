//! Who heads a town, how they come to it, and how they stay or fall: how people stand to their head
//! (Amendment A-128), the ways a town may be governed (A-129), risings (A-130), what a head does to stay
//! one (A-131), and what they make of the town (A-132).

use information::schema::{RESPECT, TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{BLAMED, GAVE, HEARD_OUT, ROSE, STOOD_BY, THREATENED};
use information::talk::{BLAME, HEAR_OUT, INSULT};
use kernel::fact::{FactKey, FactType};
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, FEAR, GRATITUDE, HEALTH};
use minds::politics;
use minds::schema::{
    MEANS, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_IDEALISM, MOTIVE_INDUSTRY, MOTIVE_KINDNESS,
    MOTIVE_POWER, MOTIVE_STATUS, MOTIVE_VENGEANCE, SIDED, STANDING, STYLE_BOLDNESS, STYLE_CANDOUR,
    STYLE_FIRMNESS, STYLE_LAWFULNESS,
};
use packages::{parse_world, WorldPackage};
use reference::id::*;
use reference::{e, well_fed, with_tick_seconds, City};
use society::rule::{ACCLAIM, AGE, BLOOD, BY_CUSTOM, BY_FORCE, FORCE, TURNS, VOTE, WEALTH};
use society::schema::{
    ACT_GOVERN, ACT_RISE, ACT_SIDE, ACT_VOTE, ACT_YIELD, GOVERNMENT, HEAD, MEMBER, RISING, SEAT,
    SENTENCE, TERM,
};

const TOWN: u64 = 10;
const HOUR: u64 = 12;
const DAY: u64 = 24 * HOUR;
const FOUR: [u64; 4] = [STEWARD, ALICE, BOB, FINN];

/// A town of `who`, the first its head, side by side by Bob's lamp at eleven in the morning, where nobody
/// decides anything but as they are told, and nobody is kin.
fn town(who: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = well_fed(with_tick_seconds(300));
    pkg.minds.clear();
    pkg.motives.clear();
    pkg.style.clear();
    pkg.kin.clear();
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
    pkg.government.clear();
    pkg.gatherings.clear();
    pkg.towns.retain(|(town, _)| *town == TOWN);
    pkg.customs.clear();
    pkg.towns[0].1 = who.to_vec();
    // Nobody grows fonder of anyone for having stood by them.
    pkg.information_rules.as_mut().unwrap().affection_per_hour = 0;
    pkg.opinion_rules = None;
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

/// Governed so.
fn governed(by: i64, days: i64, seats: i64) -> impl Fn(&mut WorldPackage) {
    move |p| p.government = vec![(TOWN, [by, days, seats])]
}

fn head(city: &City) -> u64 {
    match city.read(TOWN, HEAD) {
        Some(Value::Entity(who)) => who.raw(),
        other => panic!("nobody heads it: {other:?}"),
    }
}

fn is(who: u64) -> Value {
    Value::Entity(e(who))
}

fn feels(city: &City, who: u64, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(who), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(300_000), store.tick(), 0, 10_000))
}

/// How `who` stands to the steward: `[how far for them, what grudge, what habit]`.
fn stands(city: &City, who: u64) -> [i64; 3] {
    let key = FactKey::pair(e(who), STANDING, e(STEWARD));
    let held = city.store().read(key).and_then(|f| f.value.as_vec3());
    held.expect("they have a head, and an opinion of them")
}

/// How many tales `who` has of `by` having done `kind` to `to`.
fn tales(city: &City, who: u64, kind: i64, by: u64, to: u64) -> usize {
    let store = city.store();
    let has = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let told = store.read_about(e(who), TALE).into_iter().map(|(t, _)| t);
    told.filter(|t| {
        has(*t, TALE_KIND, Value::Int(kind)) && has(*t, TALE_BY, is(by)) && has(*t, TALE_TO, is(to))
    })
    .count()
}

// ---- Succession and terms (Amendment A-129).

/// Who heads the town of four when its steward gives it up, governed `by` such a way.
fn after_the_steward(by: i64, change: impl FnOnce(&mut WorldPackage)) -> u64 {
    let mut city = town(&FOUR, |p| {
        governed(by, 0, 0)(p);
        change(p);
    });
    city.ask(STEWARD, ACT_YIELD, Value::Bool(true)).run(3);
    head(&city)
}

#[test]
fn a_former_heads_place_goes_by_how_the_town_is_governed() {
    // Whoever is thought best of.
    let fond = |of: u64| vec![(ALICE, of, 9_000), (STEWARD, of, 9_000)];
    assert_eq!(after_the_steward(ACCLAIM, |p| p.kin = fond(FINN)), FINN);
    assert_eq!(after_the_steward(ACCLAIM, |p| p.kin = fond(BOB)), BOB);
    // Their kin, whomever anyone would sooner have.
    let heir = |p: &mut WorldPackage| p.kin = vec![(STEWARD, FINN, 1_000), (ALICE, BOB, 9_000)];
    assert_eq!(after_the_steward(BLOOD, heir), FINN);
    assert_ne!(after_the_steward(ACCLAIM, heir), FINN);
    // The richest.
    for rich in [ALICE, FINN] {
        let coin = |p: &mut WorldPackage| {
            p.households.clear();
            p.purses.retain(|(who, _)| !FOUR.contains(who));
            p.purses.push((rich, 500));
        };
        assert_eq!(after_the_steward(WEALTH, coin), rich);
    }
    // The eldest.
    for old in [ALICE, FINN] {
        let years = |p: &mut WorldPackage| {
            p.ages = FOUR
                .map(|w| (w, if w == old { 50 } else { 30 }, false))
                .to_vec();
        };
        assert_eq!(after_the_steward(AGE, years), old);
    }
    // And whoever is next.
    assert_eq!(after_the_steward(TURNS, |_| {}), ALICE);
}

#[test]
fn where_might_is_right_whoever_is_feared_most_comes_next() {
    let next = |feared: u64| {
        let mut city = town(&FOUR, governed(FORCE, 0, 0));
        for who in [ALICE, BOB, FINN].into_iter().filter(|w| *w != feared) {
            city.strike(feared, who).run(6);
        }
        city.ask(STEWARD, ACT_YIELD, Value::Bool(true)).run(3);
        head(&city)
    };
    assert_eq!(next(FINN), FINN);
    assert_eq!(next(BOB), BOB);
}

#[test]
fn whoever_has_the_most_votes_heads_it_until_the_next() {
    let term = |votes: [(u64, u64); 4], days: i64| {
        let mut city = town(&FOUR, governed(VOTE, days, 0));
        for (who, whom) in votes {
            city.ask(who, ACT_VOTE, is(whom));
        }
        city.run(DAY + 2 * HOUR);
        let voted = city.read(ALICE, ACT_VOTE);
        (head(&city), voted.is_some())
    };
    let for_bob = [(STEWARD, STEWARD), (ALICE, BOB), (BOB, BOB), (FINN, FINN)];
    assert_eq!(
        term(for_bob, 2),
        (STEWARD, true),
        "not before the time is up"
    );
    assert_eq!(term(for_bob, 1), (BOB, false), "and the count is over");
    // Whoever heads it goes on, where as many would have them as anyone.
    let even = [
        (STEWARD, STEWARD),
        (ALICE, BOB),
        (BOB, BOB),
        (FINN, STEWARD),
    ];
    assert_eq!(term(even, 1).0, STEWARD);
}

#[test]
fn each_has_a_turn() {
    let mut city = town(&FOUR, governed(TURNS, 1, 0));
    let mut heads = Vec::new();
    for _ in 0..4 {
        city.run(DAY);
        heads.push(head(&city));
    }
    let mut each = heads.clone();
    each.sort_unstable();
    each.dedup();
    assert_eq!(each.len(), 4, "{heads:?}");
}

/// The town of four with `seats` on its council, where these would have Bob, and the rest the steward.
fn a_council(would: &[u64], seats: i64) -> City {
    let mut city = town(&FOUR, governed(ACCLAIM, 0, seats));
    let sits = |c: &City, who| c.read(who, SEAT) == Some(is(TOWN));
    let seated = [ALICE, BOB, FINN].into_iter().filter(|w| sits(&city, *w));
    assert_eq!(seated.count() as i64, seats);
    assert!(!sits(&city, STEWARD), "nobody sits with themself");
    for who in [ALICE, BOB, FINN] {
        let whom = if would.contains(&who) { BOB } else { STEWARD };
        city.ask(who, ACT_VOTE, is(whom));
    }
    city.run(2 * HOUR);
    city
}

#[test]
fn a_council_may_be_rid_of_a_head_if_most_of_it_would() {
    assert_eq!(head(&a_council(&[ALICE], 3)), STEWARD);
    let city = a_council(&[ALICE, BOB], 3);
    assert_eq!(head(&city), BOB);
    assert_eq!(city.read(BOB, SEAT), None, "he heads it now");
    assert!(city.read(STEWARD, SEAT).is_some(), "and there is a seat");
    // Without a council nobody asks them.
    assert_eq!(head(&a_council(&[ALICE, BOB, FINN], 0)), STEWARD);
}

// ---- Risings (Amendment A-130).

/// Alice rises against the steward; these stand with her, and these with him.
fn a_rising(with: &[u64], against: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut city = town(&FOUR, change);
    city.ask(ALICE, ACT_RISE, is(STEWARD)).run(2);
    for (who, whom) in [(with, ALICE), (against, STEWARD)] {
        for who in who {
            city.ask(*who, ACT_SIDE, is(whom));
        }
    }
    city.run(2 * HOUR);
    city
}

#[test]
fn a_head_falls_when_more_stand_against_them_than_with_them() {
    let outcome = |with: &[u64], against: &[u64]| {
        let mut city = a_rising(with, against, |_| {});
        assert_eq!(
            head(&city),
            STEWARD,
            "it takes a day to see who is with whom"
        );
        assert!(city.read(TOWN, RISING).is_some());
        city.run(DAY);
        assert_eq!(city.read(TOWN, RISING), None, "it is over");
        assert_eq!(city.read(BOB, ACT_SIDE), None);
        head(&city)
    };
    assert_eq!(outcome(&[], &[]), STEWARD, "one against one");
    assert_eq!(outcome(&[BOB], &[FINN]), STEWARD, "two against two");
    assert_eq!(outcome(&[BOB], &[]), ALICE);
    assert_eq!(outcome(&[BOB, FINN], &[]), ALICE);
}

#[test]
fn it_takes_a_part_of_the_town_to_be_rid_of_its_head() {
    let falls = |percent: i64| {
        let mut city = a_rising(&[BOB], &[], |p| {
            p.head_rules.as_mut().unwrap().win_percent = percent;
        });
        city.run(DAY);
        head(&city) == ALICE
    };
    assert!(falls(50));
    assert!(
        !falls(75),
        "two of four are not enough, though the rest stay at home"
    );
}

#[test]
fn whoever_takes_a_town_has_it_by_force_and_whoever_is_given_it_by_custom() {
    let mut city = a_rising(&[BOB], &[], |_| {});
    city.run(DAY);
    assert_eq!(city.int(TOWN, TERM), Some(BY_FORCE));
    let mut city = a_rising(&[], &[], |_| {});
    city.ask(STEWARD, ACT_YIELD, Value::Bool(true)).run(3);
    assert_eq!(
        (head(&city), city.int(TOWN, TERM)),
        (ALICE, Some(BY_CUSTOM))
    );
    assert_eq!(city.read(TOWN, RISING), None);
    assert!(
        city.read(STEWARD, MEMBER).is_some(),
        "he is one of them still"
    );
}

#[test]
fn it_is_remembered_who_stood_with_whom() {
    let city = a_rising(&[BOB], &[FINN], |_| {});
    // Everyone knows who has risen.
    assert_eq!(tales(&city, FINN, ROSE, ALICE, STEWARD), 1);
    assert_eq!(tales(&city, STEWARD, ROSE, BOB, STEWARD), 1);
    assert_eq!(tales(&city, ALICE, STOOD_BY, BOB, ALICE), 1);
    assert!(feels(&city, STEWARD, ANGER, ALICE) > 0);
    assert!(feels(&city, STEWARD, ANGER, BOB) > 0);
    assert!(feels(&city, STEWARD, GRATITUDE, FINN) > 0);
    assert_eq!(
        tales(&city, FINN, ROSE, BOB, STEWARD),
        0,
        "that he has only to hear"
    );
}

#[test]
fn a_head_who_gives_the_rest_a_say_is_left_in_peace() {
    let after = |how: [i64; 3]| {
        let mut city = a_rising(&[BOB, FINN], &[], |_| {});
        city.ask(STEWARD, ACT_GOVERN, Value::Vec3(how)).run(3);
        assert_eq!(city.read(TOWN, GOVERNMENT), Some(Value::Vec3(how)));
        city.run(DAY);
        head(&city)
    };
    assert_eq!(after([ACCLAIM, 0, 2]), STEWARD);
    assert_eq!(after([FORCE, 0, 0]), ALICE, "that is no answer");
    // It is the head's to say, and nobody else's.
    let mut city = town(&FOUR, |_| {});
    city.ask(BOB, ACT_GOVERN, Value::Vec3([VOTE, 1, 0])).run(3);
    assert_eq!(city.read(TOWN, GOVERNMENT), None);
}

#[test]
fn a_bargain_is_kept_by_whoever_has_any_honour() {
    let answers = |honour: i64, bargain: bool| {
        let drives = [(MOTIVE_HONOR, honour), (MOTIVE_VENGEANCE, 80)];
        let mut city = a_head(
            &drives,
            &[],
            |p| {
                p.judge_rules.as_mut().unwrap().court_days = 1;
                p.speech_rules = None;
            },
            |c| {
                c.ask(ALICE, ACT_RISE, is(STEWARD)).run(2);
                c.ask(BOB, ACT_SIDE, is(ALICE)).run(2);
                if bargain {
                    c.ask(STEWARD, ACT_GOVERN, Value::Vec3([ACCLAIM, 0, 2]))
                        .run(3);
                    assert_eq!(c.read(TOWN, RISING), None);
                }
            },
        );
        city.run(25 * HOUR);
        let sentence = FactKey::pair(e(TOWN), SENTENCE, e(ALICE));
        city.store().read(sentence).is_some()
    };
    assert!(answers(50, false), "she rose against him");
    assert!(!answers(50, true));
    assert!(answers(10, true));
}

// ---- How people stand to their head (Amendment A-128).

#[test]
fn a_town_angry_with_its_head_is_not_rid_of_them_for_that() {
    let mut city = town(&FOUR, |_| {});
    for who in [ALICE, BOB, FINN] {
        city.strike(STEWARD, who).run(6);
    }
    city.run(2 * DAY);
    assert!(stands(&city, ALICE)[0] < 0);
    assert_eq!(head(&city), STEWARD, "nobody has done anything about it");
}

#[test]
fn what_one_does_not_get_over_becomes_a_grudge_and_fear_keeps_it() {
    // Struck once; and two weeks later, long since no longer angry.
    let grudge = |afraid: bool, days: u64| {
        let mut city = town(&FOUR, |p| {
            p.fear_rules.as_mut().unwrap().struck = if afraid { 10_000 } else { 0 };
            p.fear_rules.as_mut().unwrap().fade_per_day = 24;
        });
        city.strike(STEWARD, ALICE).run(days * DAY);
        assert_eq!(feels(&city, ALICE, FEAR, STEWARD) > 0, afraid);
        (stands(&city, ALICE)[1], feels(&city, ALICE, ANGER, STEWARD))
    };
    let (soon, _) = grudge(false, 8);
    let (later, angry) = grudge(false, 16);
    assert_eq!(angry, 0);
    assert!(later > 0 && later < soon, "{soon}, then {later}");
    assert!(grudge(true, 16).0 >= soon, "swallowed, it goes nowhere");
}

#[test]
fn people_get_used_to_a_head_and_less_to_one_who_took_it() {
    let custom = |lawful: i64, change: fn(&mut City)| {
        let mut city = town(&FOUR, |p| {
            p.style = vec![(FINN, vec![(STYLE_LAWFULNESS, lawful)])]
        });
        change(&mut city);
        city.run(2 * DAY);
        let key = FactKey::pair(e(FINN), STANDING, e(head(&city)));
        city.store().read(key).unwrap().value.as_vec3().unwrap()[2]
    };
    let always = custom(50, |_| {});
    assert!(always > 0);
    assert!(
        custom(100, |_| {}) > always,
        "to a stickler it matters more"
    );
    let given: fn(&mut City) = |c| {
        c.ask(ALICE, ACT_RISE, is(STEWARD)).run(2);
        c.ask(STEWARD, ACT_YIELD, Value::Bool(true)).run(2);
    };
    let taken: fn(&mut City) = |c| {
        c.ask(ALICE, ACT_RISE, is(STEWARD))
            .ask(BOB, ACT_SIDE, is(ALICE));
        c.run(DAY + 2 * HOUR);
        assert_eq!(head(c), ALICE);
    };
    assert!((0..always).contains(&custom(50, given)));
    assert!(custom(50, taken) < 0);
}

/// Alice has risen; Bob, who is so bold, decides for himself with whom he stands, `change` having been
/// made, and `before` done.
fn whose_side(
    bold: i64,
    change: impl FnOnce(&mut WorldPackage),
    before: impl FnOnce(&mut City),
) -> Option<u64> {
    let minds = with_tick_seconds(300).minds;
    let mut city = town(&FOUR, |p| {
        p.minds = minds.into_iter().filter(|(who, _)| *who == BOB).collect();
        p.style = vec![(BOB, vec![(STYLE_BOLDNESS, bold)])];
        p.regard_rules = None;
        p.speech_rules = None;
        p.power_rules.as_mut().unwrap().custom_most = 0;
        change(p);
    });
    before(&mut city);
    city.ask(ALICE, ACT_RISE, is(STEWARD))
        .ask(ALICE, ACT_SIDE, is(ALICE));
    city.release(BOB).run(3 * HOUR);
    match city.read(BOB, SIDED) {
        Some(Value::Entity(who)) => Some(who.raw()),
        _ => None,
    }
}

#[test]
fn one_stands_with_whom_one_would_have_or_stays_at_home() {
    let fond = |of: u64| move |p: &mut WorldPackage| p.kin = vec![(BOB, of, 9_000)];
    let struck = |by: u64| {
        move |c: &mut City| {
            c.strike(by, BOB).run(6);
        }
    };
    assert_eq!(whose_side(50, |_| {}, |_| {}), None);
    assert_eq!(whose_side(50, fond(STEWARD), |_| {}), Some(STEWARD));
    assert_eq!(whose_side(50, fond(ALICE), |_| {}), Some(ALICE));
    // The bold come out for less than the timid do, though neither is afraid.
    let fearless = |p: &mut WorldPackage| p.fear_rules.as_mut().unwrap().struck = 0;
    assert_eq!(whose_side(100, fearless, struck(STEWARD)), Some(ALICE));
    assert_eq!(whose_side(0, fearless, struck(STEWARD)), None);
}

#[test]
fn fear_keeps_people_at_home() {
    let sides = |afraid: i64| {
        let afraid = |p: &mut WorldPackage| p.fear_rules.as_mut().unwrap().struck = afraid;
        // Someone bold, but not so bold that nothing scares them.
        whose_side(80, afraid, |c| {
            c.strike(STEWARD, BOB).run(6);
        })
    };
    assert_eq!(sides(0), Some(ALICE));
    assert_ne!(sides(10_000), Some(ALICE));
}

#[test]
fn whoever_is_past_caring_calls_on_the_town_themself() {
    let rises = |above: i64| {
        let minds = with_tick_seconds(300).minds;
        let mut city = town(&FOUR, |p| {
            p.minds = minds.into_iter().filter(|(who, _)| *who == BOB).collect();
            p.speech_rules = None;
            p.regard_rules = None;
            p.power_rules.as_mut().unwrap().custom_most = 0;
            p.power_rules.as_mut().unwrap().call_above = above;
        });
        city.strike(STEWARD, BOB).run(6);
        city.release(BOB).run(25 * HOUR);
        tales(&city, STEWARD, ROSE, BOB, STEWARD) > 0
    };
    assert!(rises(1_000));
    assert!(!rises(9_000));
}

#[test]
fn whoever_knows_they_are_not_alone_in_it_rises_the_sooner() {
    let rises = |others: bool, shared: i64| {
        let minds = with_tick_seconds(300).minds;
        let mut city = town(&FOUR, |p| {
            p.minds = minds.into_iter().filter(|(who, _)| *who == BOB).collect();
            p.speech_rules = None;
            p.regard_rules = None;
            // What is done to others is nothing to him but that it is done.
            p.feeling_rules.as_mut().unwrap().stranger_percent = 0;
            let power = p.power_rules.as_mut().unwrap();
            power.custom_most = 0;
            power.rise_above = 500;
            power.call_above = 9_000;
            power.shared = shared;
        });
        if others {
            city.strike(STEWARD, ALICE).run(6);
        }
        city.strike(STEWARD, BOB).run(6);
        city.release(BOB).run(25 * HOUR);
        tales(&city, STEWARD, ROSE, BOB, STEWARD) > 0
    };
    assert!(rises(true, 9_000));
    assert!(!rises(false, 9_000), "he alone was struck");
    assert!(!rises(true, 0));
}

// ---- What a head does to stay (Amendments A-131, A-132).

/// The steward, driven so and of such a style, decides for himself, among the other three.
fn a_head(
    drives: &[(i64, i64)],
    style: &[(i64, i64)],
    change: impl FnOnce(&mut WorldPackage),
    before: impl FnOnce(&mut City),
) -> City {
    let minds = with_tick_seconds(300).minds;
    let mut city = town(&FOUR, |p| {
        p.minds = minds
            .into_iter()
            .filter(|(who, _)| *who == STEWARD)
            .collect();
        p.motives = vec![(STEWARD, drives.to_vec())];
        p.style = vec![(STEWARD, style.to_vec())];
        // He never forgets himself for anger.
        p.quarrel_rules = None;
        p.scheme_rules = None;
        change(p);
    });
    before(&mut city);
    city.release(STEWARD);
    city
}

const CRUEL: &[(i64, i64)] = &[
    (MOTIVE_POWER, 90),
    (MOTIVE_KINDNESS, 10),
    (MOTIVE_COMPASSION, 10),
];
const CUNNING: &[(i64, i64)] = &[(MOTIVE_HONOR, 5), (MOTIVE_STATUS, 90)];
const GOOD: &[(i64, i64)] = &[
    (MOTIVE_HONOR, 90),
    (MOTIVE_KINDNESS, 90),
    (MOTIVE_COMPASSION, 90),
];
const IDLE: &[(i64, i64)] = &[(MOTIVE_INDUSTRY, 10)];

#[test]
fn each_stays_by_the_means_of_someone_like_them() {
    for (drives, style, means) in [
        (CRUEL, &[][..], politics::FEAR),
        (CUNNING, &[], politics::FAVOUR),
        (GOOD, &[], politics::JUSTICE),
        (IDLE, &[(STYLE_FIRMNESS, 10)], politics::DRIFT),
        (&[], &[], politics::DRIFT),
    ] {
        let mut city = a_head(drives, style, |_| {}, |_| {});
        city.run(HOUR + 2);
        assert_eq!(city.int(STEWARD, MEANS), Some(means), "{drives:?}");
    }
}

#[test]
fn a_head_goes_on_as_they_have_begun() {
    // Someone a little more given to fear than to favours, until a blow makes them less bold.
    let after = |set: i64| {
        let drives = [
            (MOTIVE_POWER, 90),
            (MOTIVE_KINDNESS, 10),
            (MOTIVE_COMPASSION, 10),
            (MOTIVE_HONOR, 10),
            (MOTIVE_STATUS, 85),
        ];
        let change = |p: &mut WorldPackage| {
            p.power_rules.as_mut().unwrap().set_in_ways = set;
            let character = p.character_rules.as_mut().unwrap();
            (character.cowed, character.mellow_days) = (15, 0);
        };
        let mut city = a_head(&drives, &[], change, |_| {});
        city.run(HOUR + 2);
        assert_eq!(city.int(STEWARD, MEANS), Some(politics::FEAR));
        city.strike(BOB, STEWARD).run(DAY + HOUR);
        city.int(STEWARD, MEANS)
    };
    assert_eq!(after(0), Some(politics::FAVOUR));
    assert_eq!(after(10), Some(politics::FEAR));
}

#[test]
fn a_head_deals_with_whoever_has_something_against_them_in_their_own_way() {
    // Bob has insulted him, and Finn has not.
    let ways = [
        (CRUEL, &[][..], THREATENED),
        (GOOD, &[], HEARD_OUT),
        (IDLE, &[(STYLE_FIRMNESS, 10), (STYLE_CANDOUR, 20)], BLAMED),
    ];
    for (drives, style, does) in ways {
        let mut city = a_head(
            drives,
            style,
            |p| p.kin = vec![(STEWARD, FINN, 5_000), (STEWARD, ERIN, 2_000)],
            |c| {
                c.say(BOB, INSULT, STEWARD, 0).run(4);
            },
        );
        city.run(4 * HOUR);
        assert_eq!(tales(&city, STEWARD, does, STEWARD, BOB), 1, "{does}, once");
        assert_eq!(tales(&city, STEWARD, does, STEWARD, FINN), 0);
    }
}

#[test]
fn a_favour_is_paid_for_and_thanked_for() {
    let mut city = a_head(CUNNING, &[], |p| p.purses.push((STEWARD, 500)), |_| {});
    let before = (city.coin(STEWARD), city.coin(BOB));
    city.run(6 * HOUR);
    assert_eq!(tales(&city, BOB, GAVE, STEWARD, BOB), 1);
    let favour = with_tick_seconds(300).power_rules.unwrap().favour;
    assert_eq!(city.coin(BOB), before.1 + favour, "once");
    assert!(city.coin(STEWARD) <= before.0 - favour);
    assert!(feels(&city, BOB, GRATITUDE, STEWARD) > 0);
    // Not by whoever has nothing to give.
    let poor = |p: &mut WorldPackage| p.purses.retain(|(who, _)| *who != STEWARD);
    let mut city = a_head(CUNNING, &[], poor, |_| {});
    city.run(6 * HOUR);
    assert_eq!(tales(&city, BOB, GAVE, STEWARD, BOB), 0);
}

#[test]
fn to_be_heard_out_eases_ones_anger_and_so_does_someone_else_to_blame() {
    let after = |kind: Option<i64>| {
        let mut city = town(&FOUR, |p| p.speech_rules = None);
        city.strike(STEWARD, BOB).run(6);
        if let Some(kind) = kind {
            city.say(STEWARD, kind, BOB, FINN);
        }
        city.run(4);
        (
            feels(&city, BOB, ANGER, STEWARD),
            feels(&city, BOB, ANGER, FINN),
        )
    };
    let (angry, nothing) = after(None);
    assert_eq!(nothing, 0);
    let (heard, with_finn) = after(Some(HEAR_OUT));
    assert!(heard < angry && with_finn == 0);
    let (eased, with_finn) = after(Some(BLAME));
    assert!(eased < angry);
    assert!(with_finn > 0, "it was all Finn's doing");
}

#[test]
fn some_give_way_some_give_ground_and_some_sit_it_out() {
    let after = |power: i64, firm: i64| {
        let drives = [(MOTIVE_POWER, power), (MOTIVE_STATUS, power)];
        let mut city = a_head(
            &drives,
            &[(STYLE_FIRMNESS, firm)],
            |_| {},
            |c| {
                c.ask(ALICE, ACT_RISE, is(STEWARD)).run(2);
                c.ask(BOB, ACT_SIDE, is(ALICE))
                    .ask(FINN, ACT_SIDE, is(ALICE));
            },
        );
        city.run(4 * HOUR);
        let shared = city.read(TOWN, GOVERNMENT).is_some();
        (head(&city), shared, city.read(TOWN, RISING).is_some())
    };
    assert_eq!(after(10, 20), (ALICE, false, false), "gave way");
    assert_eq!(after(50, 50), (STEWARD, true, false), "gave them a say");
    assert_eq!(
        after(95, 95),
        (STEWARD, false, true),
        "and will see it through"
    );
}

/// Alice has taken the town, and it has been hers for so many days; she is driven so.
fn taken(drives: &[(i64, i64)], days: u64) -> City {
    let minds = with_tick_seconds(300).minds;
    let mut city = town(&FOUR, |p| {
        p.minds = minds.into_iter().filter(|(who, _)| *who == ALICE).collect();
        p.motives = vec![(ALICE, drives.to_vec())];
        p.speech_rules = None;
        governed(VOTE, 30, 0)(p);
    });
    city.ask(ALICE, ACT_RISE, is(STEWARD))
        .ask(BOB, ACT_SIDE, is(ALICE));
    city.run(DAY + 2 * HOUR);
    assert_eq!(head(&city), ALICE);
    city.release(ALICE).run(days * DAY);
    city
}

#[test]
fn whoever_takes_a_town_makes_of_it_what_someone_like_them_would() {
    let grasping = [(MOTIVE_POWER, 90), (MOTIVE_STATUS, 90), (MOTIVE_HONOR, 30)];
    let how = |city: &City| city.read(TOWN, GOVERNMENT).and_then(|v| v.as_vec3());
    let vote = Some([VOTE, 30, 0]);
    assert_eq!(how(&taken(&grasping, 1)), vote, "not at once");
    assert_eq!(how(&taken(&grasping, 5)), Some([FORCE, 0, 0]));
    assert_eq!(how(&taken(&[], 5)), vote, "most leave it be");
}

#[test]
fn the_high_minded_give_a_town_they_take_a_say() {
    let high = [(MOTIVE_IDEALISM, 90), (MOTIVE_HONOR, 90)];
    let minds = with_tick_seconds(300).minds;
    let how = |drives: &[(i64, i64)]| {
        let mut city = town(&FOUR, |p| {
            p.minds = minds.iter().filter(|m| m.0 == ALICE).copied().collect();
            p.motives = vec![(ALICE, drives.to_vec())];
            p.speech_rules = None;
            governed(FORCE, 0, 0)(p);
        });
        city.ask(ALICE, ACT_RISE, is(STEWARD))
            .ask(BOB, ACT_SIDE, is(ALICE));
        city.run(DAY + 2 * HOUR);
        city.release(ALICE).run(5 * DAY);
        let [by, _, seats] = city.read(TOWN, GOVERNMENT).unwrap().as_vec3().unwrap();
        by == VOTE || seats > 0
    };
    assert!(how(&high));
    assert!(!how(&[]));
}

#[test]
fn some_would_sooner_not_be_voted_on_again() {
    let how = |honour: i64, bold: i64| {
        let drives = [
            (MOTIVE_POWER, 90),
            (MOTIVE_STATUS, 90),
            (MOTIVE_HONOR, honour),
        ];
        let vote = governed(VOTE, 8, 0);
        let mut city = a_head(&drives, &[(STYLE_BOLDNESS, bold)], vote, |_| {});
        city.run(5 * DAY);
        (city.read(TOWN, GOVERNMENT), city.int(TOWN, TERM))
    };
    let forever = (Some(Value::Vec3([FORCE, 0, 0])), Some(BY_FORCE));
    assert_eq!(how(20, 80), forever);
    assert_ne!(how(90, 80), forever, "it would not be right");
    assert_ne!(how(20, 20), forever, "nor would they dare");
}

#[test]
fn whoever_never_cared_for_it_and_is_low_lets_it_go() {
    let stays = |power: i64, content: i64| {
        let drives = [(MOTIVE_POWER, power), (MOTIVE_STATUS, power)];
        let mut city = a_head(
            &drives,
            &[],
            |p| {
                p.power_rules.as_mut().unwrap().weary_days = 1;
                p.mood_rules.as_mut().unwrap().content = content;
            },
            |_| {},
        );
        city.run(2 * DAY);
        head(&city) == STEWARD
    };
    assert!(!stays(10, -5_000));
    assert!(stays(10, 5_000), "he is content enough");
    assert!(stays(80, -5_000), "and he would not dream of it");
}

#[test]
fn a_world_says_how_its_towns_are_governed() {
    let world = include_str!("../../../worlds/ashford.world");
    let pkg = parse_world(world).unwrap();
    let named = |name: &str| pkg.governments.iter().find(|(n, _)| n == name).unwrap().1;
    assert_eq!(named("republic"), [VOTE, 90, 0]);
    assert_eq!(named("elders"), [AGE, 0, 3]);
    assert!(pkg.government.contains(&(TOWN, named("headship"))));
    for (is, not) in [
        ("republic = vote, 90 days", "republic = lots, 90 days"),
        ("republic = vote, 90 days", "republic = vote, 90 years"),
        ("republic = vote, 90 days", "republic = vote, 0 days"),
        ("republic = vote, 90 days", "council = vote, 90 days"),
        ("10 = headship", "10 = anarchy"),
    ] {
        assert!(world.contains(is));
        assert!(parse_world(&world.replacen(is, not, 1)).is_err(), "{not}");
    }
}

#[test]
fn nobody_votes_for_a_head_they_cannot_bear_and_thinks_of_whom_they_respect() {
    // Bob, on the last day of a term, votes for whoever he thinks most of.
    let vote = |fond: u64| {
        let minds = with_tick_seconds(300).minds;
        let mut city = town(&FOUR, |p| {
            p.minds = minds.into_iter().filter(|(who, _)| *who == BOB).collect();
            p.speech_rules = None;
            p.power_rules.as_mut().unwrap().custom_most = 0;
            p.kin = vec![(BOB, fond, 9_000), (BOB, STEWARD, 2_000)];
            governed(VOTE, 2, 0)(p);
        });
        city.release(BOB).run(38 * HOUR);
        assert_eq!(
            city.store().read(FactKey::pair(e(BOB), RESPECT, e(fond))),
            None
        );
        head(&city)
    };
    assert_eq!(vote(FINN), FINN);
    assert_eq!(vote(ALICE), ALICE);
}

#[test]
fn the_dead_do_not_rise() {
    let mut city = town(&FOUR, |_| {});
    for _ in 0..90 {
        city.strike(FINN, BOB).run(1);
    }
    assert_eq!(city.int(BOB, HEALTH), Some(0));
    city.ask(BOB, ACT_RISE, is(STEWARD)).run(3);
    assert_eq!(city.read(TOWN, RISING), None);
}
