//! Ages (Amendment A-117), families (A-118), and the rearing of children (A-119).

use information::schema::{AFFECTION, PLEDGED, SEEMS_YOUNG, TALE, TALE_KIND};
use information::tales::BORE;
use information::talk::{AGREE, CONFESS, PROPOSE};
use kernel::fact::FactKey;
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{BIRTH, EXPECTING, HEALTH, HUNGER, INFANT, PARENT, TENDED, YOUTH};
use minds::schema::{MOTIVE, STYLE_BOLDNESS, TEMPERAMENT, WALK_SPEED};
use packages::WorldPackage;
use physical::schema::{BODY_SIZE, CONTAINED_IN};
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{BOND, HOUSEHOLD, KIN, MEMBER, SPOUSES};

const HOUR: u64 = 60;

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

const DAY: u64 = 24 * HOUR;

/// Alice and Bob, of an age, who can have a child, and will as soon as they may, a day after; and
/// nobody falls ill.
fn a_couple(p: &mut WorldPackage) {
    p.ages = vec![(ALICE, 30, true), (BOB, 30, false)];
    p.sickness_rules = None;
    let r = p.family_rules.as_mut().unwrap();
    (r.expects_per_million_day, r.carries_days) = (1_000_000, 1);
}

fn say_yes(city: &mut City, asks: i64, a: u64, b: u64) {
    city.say(a, asks, b, 0).run(3);
    city.say(b, AGREE, a, 0).run(4);
}

fn children(city: &City) -> Vec<EntityId> {
    city.store().entities_with(PARENT)
}

fn pair(city: &City, a: EntityId, fact: kernel::fact::FactType, b: EntityId) -> Option<Value> {
    Some(city.store().read(FactKey::pair(a, fact, b))?.value)
}

fn of(city: &City, who: EntityId, fact: kernel::fact::FactType) -> Option<Value> {
    Some(city.store().read(FactKey::new(who, fact))?.value)
}

/// The couple, married, and their child just born.
fn with_a_child(minds: &[Mind], change: impl FnOnce(&mut WorldPackage)) -> (City, EntityId) {
    let mut city = together(&[ALICE, BOB], minds, |p| {
        a_couple(p);
        change(p);
    });
    say_yes(&mut city, PROPOSE, BOB, ALICE);
    for _ in 0..6 * 24 {
        city.run(HOUR);
        if let [child] = children(&city)[..] {
            city.run(5);
            return (city, child);
        }
    }
    panic!("no child was born");
}

#[test]
fn a_married_couple_has_a_child_which_is_theirs() {
    let (mut city, child) = with_a_child(&[], |_| {});
    assert!(city.read(ALICE, EXPECTING).is_none());
    assert_eq!(of(&city, child, BIRTH), None, "that is over");
    for parent in [e(ALICE), e(BOB)] {
        let kin = Some(Value::Int(KIN));
        assert_eq!(pair(&city, child, BOND, parent), kin);
        assert_eq!(pair(&city, parent, BOND, child), kin);
    }
    for fact in [HOUSEHOLD, MEMBER, CONTAINED_IN] {
        assert!(of(&city, child, fact).is_some());
        assert_eq!(of(&city, child, fact), city.read(ALICE, fact), "{fact:?}");
    }
    assert!(of(&city, child, TEMPERAMENT).is_some(), "it has a nature");
    assert_eq!(city.store().read_all(FactKey::new(child, MOTIVE)).len(), 17);
    assert!(of(&city, child, WALK_SPEED).is_none(), "and cannot walk");
    let knows = |who: u64| {
        let tales = city.store().read_about(e(who), TALE).into_iter();
        tales
            .filter(|(t, _)| of(&city, *t, TALE_KIND) == Some(Value::Int(BORE)))
            .count()
    };
    assert_eq!((knows(ALICE), knows(BOB)), (1, 1));
    city.run(2 * HOUR);
    for parent in [ALICE, BOB] {
        let fond = pair(&city, e(parent), AFFECTION, child).and_then(|v| v.as_int());
        assert!(fond.unwrap() >= 7_500, "{fond:?}");
    }
}

#[test]
fn lovers_who_are_not_married_have_none() {
    let mut city = together(&[ALICE, BOB], &[], a_couple);
    say_yes(&mut city, CONFESS, BOB, ALICE);
    city.run(4 * DAY);
    assert!(children(&city).is_empty());
}

#[test]
fn a_little_one_is_fed_by_its_parents_or_goes_hungry() {
    let hungry = |rears: bool| {
        let deciding: &[Mind] = &[(ALICE, &[], 50), (BOB, &[], 50)];
        let (mut city, child) = with_a_child(deciding, |p| {
            if !rears {
                p.rearing_rules = None;
            }
        });
        city.release(ALICE).release(BOB);
        city.run(DAY);
        let seen = pair(&city, e(ALICE), SEEMS_YOUNG, child).and_then(|v| v.as_int());
        assert!(seen > Some(10_000), "{seen:?}");
        let fed = city.store().read_about(child, TENDED).len();
        assert_eq!(fed > 0, rears);
        let hunger = of(&city, child, HUNGER)
            .and_then(Level::from_value)
            .unwrap();
        hunger.at(SimClock::new(60_000), city.tick, 0, 10_000)
    };
    let (alone, looked_after) = (hungry(false), hungry(true));
    assert!(alone > 4_500, "{alone}");
    assert!(looked_after < 3_000, "{looked_after}");
}

#[test]
fn a_child_finds_its_feet_and_grows_up() {
    let (mut city, child) = with_a_child(&[(ALICE, &[], 50), (BOB, &[], 50)], |p| {
        let r = p.age_rules.as_mut().unwrap();
        (r.year_days, r.walks_years, r.grown_years) = (1, 1, 3);
        p.ages = vec![(ALICE, 30, true), (BOB, 30, false)];
    });
    let size = |city: &City| of(city, child, BODY_SIZE).unwrap().as_vec3().unwrap()[2];
    let small = size(&city);
    assert!(of(&city, child, INFANT).is_some());
    city.release(ALICE).release(BOB);
    city.run(2 * DAY);
    assert!(of(&city, child, INFANT).is_none());
    assert!(of(&city, child, WALK_SPEED).is_some(), "it walks");
    assert!(of(&city, child, YOUTH).is_some(), "and is still a child");
    city.run(2 * DAY + HOUR);
    assert!(of(&city, child, YOUTH).is_none(), "and then is not");
    assert!(size(&city) > 2 * small, "{} from {small}", size(&city));
}

#[test]
fn a_child_is_nobodys_to_court() {
    let courted = |years: i64| {
        let mut city = together(&[ALICE, BOB], &[], |p| {
            p.ages = vec![(ALICE, 30, true), (BOB, years, false)];
        });
        for asks in [CONFESS, PROPOSE] {
            say_yes(&mut city, asks, ALICE, BOB);
            say_yes(&mut city, asks, BOB, ALICE);
        }
        let bond = pair(&city, e(ALICE), BOND, e(BOB));
        let said = pair(&city, e(ALICE), PLEDGED, e(BOB));
        assert_eq!(bond.is_some(), said.is_some());
        bond
    };
    assert_eq!(courted(17), None);
    assert_eq!(courted(18), Some(Value::Int(SPOUSES)));
}

#[test]
fn the_old_die_of_it_and_the_young_do_not() {
    let mut city = together(&[ALICE, BOB], &[], |p| {
        p.ages = vec![(ALICE, 90, true), (BOB, 40, false)];
        p.age_rules.as_mut().unwrap().fails_per_million_day = 1_000_000;
    });
    city.run(DAY + HOUR);
    assert_eq!(city.int(ALICE, HEALTH), Some(0));
    assert!(city.int(BOB, HEALTH).unwrap() > 0);
}

#[test]
fn a_child_left_with_nobody_is_taken_in() {
    let mut city = together(&[ALICE, BOB], &[], |p| {
        p.ages = vec![(ALICE, 90, true), (BOB, 40, false), (CAROL, 10, true)];
        p.age_rules.as_mut().unwrap().fails_per_million_day = 1_000_000;
        // Carol lives with Alice, and Bob, who is kin to her, somewhere else.
        p.households = vec![(101, vec![ALICE, CAROL]), (305, vec![BOB])];
        p.kin = vec![(BOB, CAROL, 5_000)];
    });
    let home = |city: &City| city.read(CAROL, HOUSEHOLD);
    assert_eq!(home(&city), Some(Value::Entity(e(101))));
    city.run(2 * DAY);
    assert_eq!(city.int(ALICE, HEALTH), Some(0));
    assert_eq!(home(&city), Some(Value::Entity(e(305))));
}
