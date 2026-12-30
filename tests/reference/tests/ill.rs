//! Illness and the care of it (Amendment A-115), and what grave wounds leave behind (A-116).

use information::schema::{AFFECTION, SEEMS_ILL, TALE, TALE_KIND};
use information::tales::TENDED as LOOKED_AFTER;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{
    COURSE, GRATITUDE, HEALTH, HUNGER, IMMUNE, INJURY, SICKNESS, STRENGTH, TENDED, VIGOUR,
};
use minds::schema::{STYLE_BOLDNESS, WALK_SPEED};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};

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

/// Makes one thing so, once, without what would bring it about.
struct Given(FactKey, Value, u64, &'static str);

impl System for Given {
    fn id(&self) -> SystemId {
        SystemId::new(self.3)
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[AFFECTION, COURSE, IMMUNE, SICKNESS]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let (set, why) = (Change::Set(self.1), Cause::new("given"));
        let given = Proposal::new(self.id(), self.0, ctx.basis_tick(), set, why);
        let now = ctx.tick() == self.2;
        now.then_some(given).into_iter().collect()
    }
}

fn give(city: &mut City, key: FactKey, value: Value) {
    let at = city.tick + 1;
    let name = format!("test.given.{at}").leak();
    city.attach(Box::new(Given(key, value, at, name)));
    city.run(3);
    assert!(city.store().read(key).is_some());
}

/// Nobody falls ill of themselves, nor catches it, but as `change` has it.
fn as_told(p: &mut WorldPackage) {
    let r = p.sickness_rules.as_mut().unwrap();
    (r.arises_per_million_day, r.catch_per_hour) = (0, 0);
}

/// `who` is as ill as `bad`, and getting better, or worse until it is as bad as `peak`.
fn falls_ill(city: &mut City, who: u64, bad: i64, peak: i64) {
    let course = Value::Vec3([peak, i64::from(bad >= peak), 0]);
    give(city, FactKey::new(e(who), COURSE), course);
    give(city, FactKey::new(e(who), SICKNESS), Value::Int(bad));
}

#[test]
fn an_illness_gets_worse_and_then_better_and_does_not_come_again() {
    let mut city = together(&[ALICE], &[(ALICE, &[], 50)], |p| {
        as_told(p);
        p.sickness_rules.as_mut().unwrap().ease_per_day = 4_800;
    });
    let (strength, pace) = (city.int(ALICE, STRENGTH), city.int(ALICE, WALK_SPEED));
    falls_ill(&mut city, ALICE, 3_000, 4_000);
    city.run(4 * HOUR);
    assert!(city.int(ALICE, SICKNESS).unwrap() > 3_300);
    assert!(city.int(ALICE, VIGOUR).unwrap() < 8_500);
    assert!(city.int(ALICE, STRENGTH) < strength, "she is weak with it");
    assert!(city.int(ALICE, WALK_SPEED) < pace, "and slow");
    city.run(48 * HOUR);
    assert_eq!(city.int(ALICE, SICKNESS), None);
    assert_eq!(city.int(ALICE, STRENGTH), strength);
    assert_eq!(city.int(ALICE, WALK_SPEED), pace);
    assert!(city.int(ALICE, IMMUNE).is_some());
}

#[test]
fn it_is_caught_from_whoever_has_it_but_not_twice() {
    let caught = |immune: bool| {
        let mut city = together(&[ALICE, BOB], &[], |p| {
            as_told(p);
            p.sickness_rules.as_mut().unwrap().catch_per_hour = 10_000;
        });
        if immune {
            let key = FactKey::new(e(BOB), IMMUNE);
            give(&mut city, key, Value::Int(i64::MAX));
        }
        falls_ill(&mut city, ALICE, 9_000, 9_000);
        city.run(5 * HOUR);
        city.int(BOB, SICKNESS).is_some()
    };
    assert!(caught(false));
    assert!(!caught(true));
}

#[test]
fn whoever_is_fond_of_the_ill_looks_after_them_and_they_are_the_better_for_it() {
    let after = |nurses: bool| {
        let mut city = together(&[ALICE, BOB], &[(BOB, &[], 50)], |p| {
            as_told(p);
            if !nurses {
                p.nursing_rules = None;
            }
        });
        let fond = FactKey::pair(e(BOB), AFFECTION, e(ALICE));
        give(&mut city, fond, Value::Int(9_000));
        falls_ill(&mut city, ALICE, 5_000, 8_000);
        city.release(BOB);
        city.run(6 * HOUR);
        assert!(city
            .store()
            .read(FactKey::pair(e(BOB), SEEMS_ILL, e(ALICE)))
            .is_some());
        let tended = FactKey::pair(e(ALICE), TENDED, e(BOB));
        assert_eq!(city.store().read(tended).is_some(), nurses);
        let thankful = city
            .store()
            .read(FactKey::pair(e(ALICE), GRATITUDE, e(BOB)));
        let thankful = thankful.and_then(|f| Level::from_value(f.value));
        assert!(!nurses || thankful.is_some_and(|l| l.value > 500));
        city.read(ALICE, COURSE).unwrap().as_vec3().unwrap()[0]
    };
    let (alone, cared_for) = (after(false), after(true));
    assert_eq!(alone, 8_000);
    assert!(cared_for < alone, "{cared_for}: it does not get as bad");
}

#[test]
fn to_see_someone_through_an_illness_is_one_deed() {
    let mut city = together(&[ALICE, BOB], &[(BOB, &[], 50)], |p| {
        as_told(p);
        p.tale_rules.as_mut().unwrap().same_hours = 1;
        p.nursing_rules.as_mut().unwrap().again_hours = 2;
    });
    let fond = FactKey::pair(e(BOB), AFFECTION, e(ALICE));
    give(&mut city, fond, Value::Int(9_000));
    falls_ill(&mut city, ALICE, 5_000, 8_000);
    city.release(BOB);
    let tended = FactKey::pair(e(ALICE), TENDED, e(BOB));
    let mut times = std::collections::BTreeSet::new();
    for _ in 0..7 * 6 {
        city.run(HOUR / 6);
        times.extend(city.store().read(tended).map(|f| f.provenance.tick));
    }
    assert!(times.len() > 1, "again and again: {times:?}");
    let s = city.store();
    let kind = |t| s.read(FactKey::new(t, TALE_KIND)).map(|f| f.value);
    let tales = s.read_about(e(ALICE), TALE).into_iter();
    let nursed = tales.filter(|(t, _)| kind(*t) == Some(Value::Int(LOOKED_AFTER)));
    assert_eq!(nursed.count(), 1);
}

#[test]
fn whoever_is_ill_and_alone_gets_up_to_eat() {
    // Alice, at home, gravely ill for days, with nobody to look after her.
    let eats = |bed_most: i64| {
        let mut city = together(&[ALICE], &[(ALICE, &[], 50)], |p| {
            as_told(p);
            let r = p.sickness_rules.as_mut().unwrap();
            (r.ease_per_day, r.harm_per_hour) = (1, 0);
            p.nursing_rules.as_mut().unwrap().bed_most = bed_most;
        });
        falls_ill(&mut city, ALICE, 9_000, 9_000);
        city.release(ALICE);
        let mut most = 0;
        for _ in 0..4 * 24 {
            city.run(HOUR);
            let hunger = city.read(ALICE, HUNGER).and_then(Level::from_value);
            let hunger = hunger
                .unwrap()
                .at(SimClock::new(60_000), city.tick, 0, 10_000);
            most = most.max(hunger);
        }
        most
    };
    let (rises, stays) = (eats(8_000), eats(10_000));
    assert!(rises < 9_500, "{rises}: she sees to herself");
    assert_eq!(stays, 10_000);
}

#[test]
fn whoever_is_ill_enough_dies_of_it() {
    let mut city = together(&[ALICE], &[], |p| {
        as_told(p);
        p.sickness_rules.as_mut().unwrap().harm_per_hour = 5_000;
    });
    falls_ill(&mut city, ALICE, 9_500, 9_500);
    city.run(6 * HOUR);
    assert_eq!(city.int(ALICE, HEALTH), Some(0));
    assert_eq!(city.int(ALICE, SICKNESS), None);
}

#[test]
fn a_grave_wound_never_quite_comes_right() {
    let struck = |below: i64| {
        let mut city = together(&[ALICE, BOB], &[], |p| {
            as_told(p);
            let r = p.injury_rules.as_mut().unwrap();
            (r.grave_below, r.lasting_percent) = (below, 50);
        });
        let strength = city.int(ALICE, STRENGTH).unwrap();
        city.strike(BOB, ALICE).run(2 * HOUR);
        let hurt = city.int(ALICE, INJURY).unwrap_or(0);
        assert_eq!(city.int(ALICE, STRENGTH).unwrap() < strength, hurt > 0);
        city.run(24 * HOUR);
        assert_eq!(city.int(ALICE, INJURY).unwrap_or(0), hurt, "for good");
        hurt
    };
    assert_eq!(struck(1_000), 0);
    assert!(struck(10_000) > 0);
}
