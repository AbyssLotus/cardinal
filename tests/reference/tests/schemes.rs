//! Schemes: what people say to get something by it. Money demanded with threats (Amendment A-96),
//! wrongs that nobody did (A-97), and plots against the head of a town (A-98).

use information::schema::{TALE, TALE_BY, TALE_KIND, TALE_MADE_UP, TALE_TO};
use information::tales::{CLEARED, EXTORTED, LIED, PLOTTED, REFUSED, STRUCK};
use information::talk::{DEMAND, REPROACH, TELL};
use kernel::fact::{FactKey, FactType};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, FEAR};
use minds::schema::{
    MADE_UP, MOTIVE_ACQUISITIVENESS, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_POWER, MOTIVE_STATUS,
    STYLE_BOLDNESS, SWORN,
};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{HEAD, SENTENCE};

const HOUR: u64 = 60;
const TOWN: u64 = 10;

/// Someone who decides for themself: who, what drives them, and how bold they are.
type Mind<'a> = (u64, &'a [(i64, i64)], i64);

/// `who` by Bob's lamp, side by side, at eleven in the morning, where only `minds` will decide
/// anything, once they are let go; and they have no work to go to.
fn together(who: &[u64], minds: &[Mind], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    let decides = |id: u64| minds.iter().any(|m| m.0 == id);
    pkg.minds.retain(|m| decides(m.0));
    pkg.motives = minds.iter().map(|m| (m.0, m.1.to_vec())).collect();
    pkg.style = minds
        .iter()
        .map(|m| (m.0, vec![(STYLE_BOLDNESS, m.2)]))
        .collect();
    pkg.talk_rules.as_mut().unwrap().garble_percent = 0;
    pkg.kin.clear();
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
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

/// The tales `who` has of `by` having done `kind` to `to`.
fn tales(city: &City, who: u64, kind: i64, by: u64, to: u64) -> Vec<EntityId> {
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let told = store.read_about(e(who), TALE).into_iter().map(|(t, _)| t);
    told.filter(|t| {
        is(*t, TALE_KIND, Value::Int(kind))
            && is(*t, TALE_BY, Value::Entity(e(by)))
            && is(*t, TALE_TO, Value::Entity(e(to)))
    })
    .collect()
}

fn knows(city: &City, who: u64, kind: i64, by: u64, to: u64) -> bool {
    !tales(city, who, kind, by, to).is_empty()
}

/// How much `who` feels of `fact` about `about` now.
fn feels(city: &City, who: u64, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(who), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(60_000), store.tick(), 0, 10_000))
}

const RUTHLESS: &[(i64, i64)] = &[
    (MOTIVE_ACQUISITIVENESS, 90),
    (MOTIVE_POWER, 90),
    (MOTIVE_COMPASSION, 10),
    (MOTIVE_HONOR, 10),
];

/// Bob, driven so, alone with Alice, who is so bold, for two hours; and what each has in their purse
/// before and after.
fn alone_with_bob(
    drives: &[(i64, i64)],
    bold: i64,
    change: impl FnOnce(&mut WorldPackage),
) -> (City, [i64; 4]) {
    let minds = [(BOB, drives, 80), (ALICE, &[][..], bold)];
    let mut city = together(&[ALICE, BOB], &minds, change);
    let before = [city.coin(ALICE), city.coin(BOB)];
    city.release(BOB).release(ALICE);
    city.run(2 * HOUR);
    let purses = [before[0], before[1], city.coin(ALICE), city.coin(BOB)];
    (city, purses)
}

#[test]
fn the_ruthless_demand_money_and_the_timid_pay() {
    let (city, [had, bob_had, has, bob_has]) = alone_with_bob(RUTHLESS, 5, |_| {});
    assert!(knows(&city, ALICE, EXTORTED, BOB, ALICE));
    assert!(had > 0);
    assert_eq!(has, had - had / 4, "a quarter, and once");
    assert_eq!(bob_has, bob_had + had / 4);
    assert!(feels(&city, ALICE, FEAR, BOB) > 0);
    assert!(feels(&city, ALICE, ANGER, BOB) > 0);
    // Nobody ordinary does any such thing.
    let (city, [had, _, has, _]) = alone_with_bob(&[], 5, |_| {});
    assert!(!knows(&city, ALICE, EXTORTED, BOB, ALICE));
    assert_eq!(had, has);
}

#[test]
fn the_bold_refuse_and_the_ruthless_make_good_the_threat_once() {
    let (city, [had, _, has, _]) = alone_with_bob(RUTHLESS, 90, |_| {});
    assert!(knows(&city, BOB, REFUSED, ALICE, BOB));
    assert_eq!(had, has);
    assert_eq!(tales(&city, ALICE, STRUCK, BOB, ALICE).len(), 1);
    let (idle, _) = alone_with_bob(RUTHLESS, 90, |p| {
        p.scheme_rules.as_mut().unwrap().make_good_above = 200;
    });
    assert!(knows(&idle, BOB, REFUSED, ALICE, BOB));
    assert!(!knows(&idle, ALICE, STRUCK, BOB, ALICE), "an idle threat");
}

#[test]
fn a_head_judges_whoever_demands_money_with_threats() {
    let judged = |extorted: i64| {
        let mut city = together(&[ALICE, BOB, STEWARD], &[(STEWARD, &[], 50)], |p| {
            let judging = p.judge_rules.as_mut().unwrap();
            (judging.extorted, judging.court_days) = (extorted, 1);
        });
        city.say(BOB, DEMAND, ALICE, 0).run(4);
        assert!(knows(&city, STEWARD, EXTORTED, BOB, ALICE));
        city.release(STEWARD).run(24 * HOUR);
        let sentence = FactKey::pair(e(TOWN), SENTENCE, e(BOB));
        city.store().read(sentence).is_some()
    };
    assert!(judged(30));
    assert!(!judged(0));
}

/// Dave has struck Erin, of so much honour; and she is with Finn, while Dave and Bob, whom she is fond
/// of, are asleep.
fn a_grudge(honour: i64) -> City {
    let drives = [(MOTIVE_HONOR, honour)];
    let minds = [(ERIN, &drives[..], 50)];
    let mut city = together(&[ERIN, DAVE, FINN, BOB], &minds, |p| {
        p.kin = vec![(ERIN, BOB, 9_000)];
        p.safety_rules = None;
    });
    city.strike(DAVE, ERIN).run(6);
    city.rest(DAVE, true).rest(BOB, true).run(3);
    city.release(ERIN);
    city.run(2 * HOUR);
    city.rest(ERIN, true).run(3);
    city
}

#[test]
fn those_with_little_honour_make_up_what_whoever_they_hate_did() {
    let city = a_grudge(5);
    let told = tales(&city, FINN, STRUCK, DAVE, BOB);
    assert_eq!(told.len(), 1, "once");
    let made_up = city.store().read(FactKey::new(told[0], TALE_MADE_UP));
    assert_eq!(made_up.unwrap().value, Value::Entity(e(ERIN)));
    assert!(!knows(&city, ERIN, STRUCK, DAVE, BOB), "she knows better");
    let mind = FactKey::pair(e(ERIN), MADE_UP, e(DAVE));
    assert!(city.store().read(mind).is_some());
    // The less honour, the less it takes; and one to whom it matters as to most never does.
    assert!(knows(&a_grudge(25), FINN, STRUCK, DAVE, BOB));
    assert!(!knows(&a_grudge(45), FINN, STRUCK, DAVE, BOB));
    assert!(!knows(&a_grudge(60), FINN, STRUCK, DAVE, BOB));
}

#[test]
fn what_was_made_up_comes_out_when_it_is_told_to_those_it_is_about() {
    // Finn, who trusts them as he trusts his own family, puts it to Dave; or tells Bob of it.
    for (kind, to) in [(REPROACH, DAVE), (TELL, BOB)] {
        let mut city = a_grudge(5);
        let tale = tales(&city, FINN, STRUCK, DAVE, BOB)[0];
        city.rest(to, false).run(3);
        for _ in 0..4 {
            city.say(FINN, kind, to, tale.raw()).run(4);
        }
        assert!(
            !knows(&city, FINN, STRUCK, DAVE, BOB),
            "he has it from them"
        );
        assert!(!knows(&city, to, STRUCK, DAVE, BOB));
        assert!(knows(&city, FINN, CLEARED, DAVE, BOB));
        assert!(knows(&city, FINN, LIED, ERIN, DAVE), "and knows who lied");
    }
}

#[test]
fn a_blow_that_was_struck_is_not_denied() {
    let mut city = together(&[ERIN, DAVE, FINN], &[], |_| {});
    city.strike(DAVE, ERIN).run(6);
    let tale = tales(&city, FINN, STRUCK, DAVE, ERIN)[0];
    city.say(FINN, REPROACH, DAVE, tale.raw()).run(4);
    assert!(knows(&city, FINN, STRUCK, DAVE, ERIN));
    assert!(!knows(&city, FINN, CLEARED, DAVE, ERIN));
}

const AMBITIOUS: &[(i64, i64)] = &[(MOTIVE_STATUS, 95), (MOTIVE_POWER, 95), (MOTIVE_HONOR, 20)];

/// Whoever plots never thinks they have enough people with them to call on the town (Amendment A-130).
fn bide(p: &mut WorldPackage) {
    let power = p.power_rules.as_mut().unwrap();
    (power.call_percent, power.call_above) = (100_000, 100_000);
}

/// A town of four, whose head is asleep across the room, while Bob, who is ambitious, is alone with
/// his friend Alice, who is so fond of the head, and to whom honour matters so much.
fn a_plot(fond_of_head: i64, honour: i64, change: impl FnOnce(&mut WorldPackage)) -> City {
    let minds = [
        (BOB, AMBITIOUS, 50),
        (ALICE, &[(MOTIVE_HONOR, honour)][..], 50),
    ];
    let mut city = together(&[ALICE, BOB, STEWARD, FINN], &minds, |p| {
        for (town, people) in &mut p.towns {
            if *town == TOWN {
                *people = vec![STEWARD, ALICE, BOB, FINN];
            }
        }
        p.kin = vec![
            (BOB, ALICE, 9_000),
            (ALICE, BOB, 9_000),
            (ALICE, STEWARD, fond_of_head),
        ];
        change(p);
    });
    city.rest(STEWARD, true).rest(FINN, true).run(3);
    city.release(BOB).release(ALICE);
    city.run(2 * HOUR);
    city
}

fn sworn(city: &City, who: u64) -> Option<Value> {
    let key = FactKey::pair(e(who), SWORN, e(STEWARD));
    city.store().read(key).map(|f| f.value)
}

#[test]
fn the_ambitious_plot_with_their_friends_and_take_the_heads_place() {
    let city = a_plot(0, 20, bide);
    assert_eq!(sworn(&city, BOB), Some(Value::Entity(e(BOB))));
    assert_eq!(sworn(&city, ALICE), Some(Value::Entity(e(BOB))));
    assert!(knows(&city, ALICE, PLOTTED, BOB, STEWARD));
    assert!(!knows(&city, STEWARD, PLOTTED, BOB, STEWARD), "in secret");
    assert_eq!(city.read(TOWN, HEAD), Some(Value::Entity(e(STEWARD))));
    // Friendship alone is not enough for one to whom honour matters.
    let upright = a_plot(0, 100, |_| {});
    assert!(sworn(&upright, BOB).is_some());
    assert_eq!(sworn(&upright, ALICE), None);
    assert_eq!(upright.read(TOWN, HEAD), Some(Value::Entity(e(STEWARD))));
    // Two of four are enough to call on the town, and enough to win, with nobody but the head against
    // them.
    let mut city = a_plot(0, 20, |_| {});
    city.run(50 * HOUR);
    assert_eq!(city.read(TOWN, HEAD), Some(Value::Entity(e(BOB))));
}

#[test]
fn whoever_is_fond_of_the_head_gives_the_plot_away() {
    let wakes = |fond: i64| {
        let mut city = a_plot(fond, 20, bide);
        city.rest(BOB, true).rest(STEWARD, false);
        city.run(2 * HOUR);
        city
    };
    let city = wakes(10_000);
    assert_eq!(sworn(&city, ALICE), None);
    assert!(knows(&city, STEWARD, PLOTTED, BOB, STEWARD));
    assert!(feels(&city, STEWARD, ANGER, BOB) > 0);
    // Whoever is in it keeps it to themself.
    let city = wakes(0);
    assert!(sworn(&city, ALICE).is_some());
    assert!(!knows(&city, STEWARD, PLOTTED, BOB, STEWARD));
}

#[test]
fn whoever_is_used_to_the_head_warns_them_even_of_a_friend() {
    let warns = |used: i64| {
        // She is fonder of Bob than of the steward.
        let mut city = a_plot(5_000, 100, |p| {
            bide(p);
            p.power_rules.as_mut().unwrap().custom_most = used;
        });
        assert!(knows(&city, ALICE, PLOTTED, BOB, STEWARD));
        // Until she has thought about how she stands to him.
        city.rest(ALICE, true).rest(BOB, true).run(3 * HOUR);
        city.rest(ALICE, false).rest(STEWARD, false).run(3);
        city.release(ALICE).run(2 * HOUR);
        knows(&city, STEWARD, PLOTTED, BOB, STEWARD)
    };
    assert!(warns(8_000));
    assert!(!warns(0));
}

#[test]
fn a_plot_comes_to_nothing_in_the_end() {
    let mut city = a_plot(0, 20, |p| {
        bide(p);
        let schemes = p.scheme_rules.as_mut().unwrap();
        schemes.plot_days = 1;
        // Nobody has another go at it.
        schemes.confide_above = 9_000;
    });
    assert!(sworn(&city, ALICE).is_some());
    city.rest(BOB, true).run(3);
    city.run(26 * HOUR);
    assert_eq!(sworn(&city, ALICE), None);
}
