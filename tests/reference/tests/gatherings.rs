//! Towns coming together (Amendment A-133): when, what for, who goes, and how they find it.

use information::schema::{IN_EARSHOT, PLACE_OF, PLEDGED};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use living::schema::{ANGER, HEALTH, SHAME};
use minds::schema::{GOAL, MOTIVE_SOCIABILITY, MOTIVE_VENGEANCE};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, well_fed, with_tick_seconds, City};
use society::gatherings::{FEAST, WAKE, WEDDING, WELCOME};
use society::rule::AGE;
use society::schema::{ACT_YIELD, CALLED, GATHERING, HEAD, SPOUSES};

const HOUR: u64 = 12;
const DAY: u64 = 24 * HOUR;

/// A town of the steward, Alice, Bob and Finn, who are all in Alice's kitchen and gather in her yard,
/// where only `minds` decide anything and have nothing else to see to.
fn town(minds: &[u64], days: i64, change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = well_fed(with_tick_seconds(300));
    pkg.minds.retain(|m| minds.contains(&m.0));
    pkg.motives.clear();
    pkg.style.clear();
    pkg.kin.clear();
    // People may talk, but nobody is lonely.
    pkg.company_rules = None;
    // Nor does anyone grow fonder of anyone for being there.
    pkg.information_rules.as_mut().unwrap().affection_per_hour = 0;
    pkg.speech_rules = None;
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
    pkg.towns.retain(|(t, _)| *t == ASHFORD);
    pkg.customs.clear();
    let lamp = pkg.positions.iter().find(|p| p.entity_id == LAMP).unwrap();
    let (x, y) = (lamp.x, lamp.y);
    let four = vec![STEWARD, ALICE, BOB, FINN];
    pkg.towns[0].1 = four.clone();
    for (n, who) in four.iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == *who).unwrap();
        body.region_id = KITCHEN;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == *who);
        let at = at.unwrap();
        (at.x, at.y) = (x + 60 * (n as i64 - 1), y + 60);
    }
    pkg.government.clear();
    pkg.gatherings = vec![(ASHFORD, TREE, days)];
    change(&mut pkg);
    City::from(pkg)
}

/// What the town is gathered for, and whom it is about.
fn gathered(city: &City) -> Option<[i64; 3]> {
    city.read(ASHFORD, GATHERING).and_then(|v| v.as_vec3())
}

/// Run to `hour` of `day`, counted from nought.
fn to(city: &mut City, day: u64, hour: u64) {
    let at = day * DAY + hour * HOUR;
    let now = city.store().tick();
    city.run(at - now);
}

/// Makes some things so, once: how somebody is, without what brought it about.
struct Given(Vec<(FactKey, Value)>, u64, SystemId);

impl System for Given {
    fn id(&self) -> SystemId {
        self.2
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[ANGER, HEALTH, SHAME, PLEDGED]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let given = |(key, value): &(FactKey, Value)| {
            let (set, why) = (Change::Set(*value), Cause::new("given"));
            Proposal::new(self.id(), *key, ctx.basis_tick(), set, why)
        };
        match ctx.tick() == self.1 {
            true => self.0.iter().map(given).collect(),
            false => Vec::new(),
        }
    }
}

fn give(city: &mut City, by: &'static str, facts: Vec<(FactKey, Value)>) {
    let at = city.store().tick() + 1;
    city.attach(Box::new(Given(facts, at, SystemId::new(by))));
    city.run(2);
}

fn full(city: &City) -> Value {
    Level::new(9_000, -1, city.store().tick()).to_value()
}

#[test]
fn a_town_comes_together_of_an_evening_every_so_many_days() {
    let mut city = town(&[], 3, |_| {});
    let mut on = Vec::new();
    for hour in 0..7 * 24 {
        to(&mut city, 0, hour);
        city.run(2);
        if let Some(what) = gathered(&city) {
            assert_eq!(what, [FEAST, 0, 0]);
            on.push((hour / 24, hour % 24));
        }
    }
    let evening = |day| [(day, 18), (day, 19), (day, 20)];
    assert_eq!(on, [evening(2), evening(5)].concat());
}

/// The eldest is the next to head it: Bob, after the steward.
fn eldest_next(p: &mut WorldPackage) {
    p.government = vec![(ASHFORD, [AGE, 0, 0])];
    p.ages = vec![
        (STEWARD, 60, false),
        (BOB, 50, false),
        (ALICE, 30, false),
        (FINN, 20, false),
    ];
}

#[test]
fn it_comes_together_over_the_dead_the_married_and_a_new_head() {
    let mut city = town(&[], 0, eldest_next);
    to(&mut city, 1, 9);
    give(
        &mut city,
        "test.given",
        vec![(FactKey::new(e(FINN), HEALTH), Value::Int(0))],
    );
    assert_eq!(gathered(&city), None, "not before the evening");
    // While one is on, another is called for: that is for the day after.
    to(&mut city, 1, 19);
    assert_eq!(gathered(&city), Some([WAKE, FINN as i64, FINN as i64]));
    let word = |a, b| {
        (
            FactKey::pair(e(a), PLEDGED, e(b)),
            Value::Vec3([SPOUSES, 0, 0]),
        )
    };
    give(
        &mut city,
        "test.word",
        vec![word(ALICE, BOB), word(BOB, ALICE)],
    );
    to(&mut city, 1, 22);
    assert_eq!(gathered(&city), None, "it is over");
    to(&mut city, 2, 12);
    city.ask(STEWARD, ACT_YIELD, Value::Bool(true)).run(3);
    let Some(Value::Entity(head)) = city.read(ASHFORD, HEAD) else {
        panic!("nobody heads it");
    };
    to(&mut city, 2, 19);
    assert_eq!(gathered(&city), Some([WEDDING, ALICE as i64, BOB as i64]));
    to(&mut city, 3, 19);
    let head = head.raw() as i64;
    assert_eq!(gathered(&city), Some([WELCOME, head, head]));
    to(&mut city, 4, 19);
    assert_eq!(gathered(&city), None, "there is nothing else to come for");
    assert!(city.store().read_about(e(ASHFORD), CALLED).is_empty());
}

/// Whether `who` has made up their mind to go, and is there.
fn set_out(city: &City, who: u64) -> bool {
    let went = city.chronicle.iter().any(|x| {
        x.subject() == e(who) && x.fact_type() == GOAL && x.cause().event() == "gathering"
    });
    went && city.room_of(who) == YARD
}

/// Whether Alice is in the yard, an hour into a feast on the first evening.
fn alice_goes(change: impl FnOnce(&mut WorldPackage), given: &[FactKey]) -> bool {
    let mut city = town(&[ALICE], 1, change);
    to(&mut city, 0, 17);
    let felt = given.iter().map(|k| (*k, full(&city))).collect();
    give(&mut city, "test.felt", felt);
    assert_eq!(city.room_of(ALICE), KITCHEN, "not before the evening");
    to(&mut city, 0, 19);
    assert!(gathered(&city).is_some());
    set_out(&city, ALICE)
}

fn sociable(dial: i64) -> impl Fn(&mut WorldPackage) {
    move |p| p.motives = vec![(ALICE, vec![(MOTIVE_SOCIABILITY, dial)])]
}

#[test]
fn whoever_likes_people_goes_and_whoever_does_not_stays_in() {
    assert!(alice_goes(sociable(60), &[]));
    assert!(!alice_goes(sociable(20), &[]));
}

#[test]
fn whoever_is_ashamed_stays_away() {
    assert!(!alice_goes(sociable(60), &[FactKey::new(e(ALICE), SHAME)]));
}

/// Whether Alice, who is no great one for company, goes to what is held for a new head.
fn alice_welcomes(change: impl Fn(&mut WorldPackage), angry: bool) -> bool {
    let mut city = town(&[ALICE], 0, |p| {
        change(p);
        eldest_next(p);
    });
    to(&mut city, 0, 12);
    city.ask(STEWARD, ACT_YIELD, Value::Bool(true)).run(3);
    let Some(Value::Entity(head)) = city.read(ASHFORD, HEAD) else {
        panic!("nobody heads it");
    };
    assert_ne!(head, e(ALICE), "not her");
    if angry {
        let felt = full(&city);
        give(
            &mut city,
            "test.given",
            vec![(FactKey::pair(e(ALICE), ANGER, head), felt)],
        );
    }
    to(&mut city, 0, 19);
    assert!(gathered(&city).is_some());
    set_out(&city, ALICE)
}

#[test]
fn one_goes_for_whom_it_is_about() {
    let fond = |dial, fond| {
        move |p: &mut WorldPackage| {
            // She is not one to have it out with anybody first.
            p.motives = vec![(
                ALICE,
                vec![(MOTIVE_SOCIABILITY, dial), (MOTIVE_VENGEANCE, 0)],
            )];
            p.kin = [STEWARD, BOB, FINN].map(|o| (ALICE, o, fond)).to_vec();
        }
    };
    assert!(!alice_welcomes(fond(20, 500), false), "not for a stranger");
    assert!(alice_welcomes(fond(20, 9_000), false), "but for a friend");
    assert!(!alice_welcomes(fond(60, 500), true), "nor for an enemy");
}

#[test]
fn whoever_does_not_know_the_way_is_told_it() {
    // Alice knows her own yard, the steward the streets, and the miller the mill, where it is to be.
    let goes = |with: Vec<u64>| {
        let mut city = town(&[ALICE], 1, |p| {
            p.gatherings = vec![(ASHFORD, 604, 1)];
            p.motives = vec![(ALICE, vec![(MOTIVE_SOCIABILITY, 80)])];
            p.knows.retain(|(who, _)| [ALICE, MILLER].contains(who));
            p.knows.push((STEWARD, vec![11, 14]));
            p.towns[0].1 = with;
        });
        let mill = FactKey::pair(e(ALICE), PLACE_OF, e(604));
        to(&mut city, 0, 17);
        assert!(city.store().read(mill).is_none());
        to(&mut city, 0, 20);
        assert!(gathered(&city).is_some());
        (
            city.store().read(mill).is_some(),
            city.room_of(ALICE) == 604,
        )
    };
    assert_eq!(goes(vec![STEWARD, ALICE, MILLER]), (true, true));
    assert_eq!(goes(vec![STEWARD, ALICE]), (false, false), "nobody can say");
}

/// Alice and Bob give each other their word.
fn a_wedding() -> Vec<(FactKey, Value)> {
    let word = |a, b| {
        let key = FactKey::pair(e(a), PLEDGED, e(b));
        (key, Value::Vec3([SPOUSES, 0, 0]))
    };
    vec![word(ALICE, BOB), word(BOB, ALICE)]
}

#[test]
fn nobody_makes_merry_over_the_dead_and_a_death_is_not_passed_over() {
    // Whichever of them it is, and whichever of them the wedding was called over.
    for dead in [ALICE, BOB] {
        let mut city = town(&[], 0, |_| {});
        to(&mut city, 0, 9);
        give(&mut city, "test.word", a_wedding());
        city.run(6);
        let died = (FactKey::new(e(dead), HEALTH), Value::Int(0));
        give(&mut city, "test.given", vec![died]);
        to(&mut city, 0, 19);
        assert_eq!(gathered(&city), Some([WAKE, dead as i64, dead as i64]));
        to(&mut city, 1, 19);
        assert_eq!(gathered(&city), None, "there is no wedding");
    }
}

#[test]
fn what_comes_up_once_the_evening_has_begun_waits_for_the_next() {
    let mut city = town(&[], 0, |_| {});
    to(&mut city, 0, 19);
    give(&mut city, "test.word", a_wedding());
    to(&mut city, 0, 20);
    assert_eq!(gathered(&city), None);
    to(&mut city, 1, 19);
    assert_eq!(gathered(&city), Some([WEDDING, ALICE as i64, BOB as i64]));
}

#[test]
fn those_who_come_are_within_hearing_of_each_other() {
    // Alice is in the kitchen, Dave upstairs, and Gwen in the yard.
    let three = [ALICE, DAVE, GWEN];
    let mut city = town(&three, 1, |p| {
        p.motives = three.map(|w| (w, vec![(MOTIVE_SOCIABILITY, 80)])).to_vec();
        p.towns[0].1 = three.to_vec();
    });
    let hear = |city: &City| {
        let ears = |who| FactKey::new(e(who), IN_EARSHOT);
        let near = |who| city.store().read_all(ears(who)).into_iter();
        let one_of = |f: &kernel::fact::Fact| three.iter().any(|w| f.value == Value::Entity(e(*w)));
        three.map(|who| near(who).filter(one_of).count())
    };
    to(&mut city, 0, 18);
    assert_ne!(hear(&city), [2, 2, 2]);
    to(&mut city, 0, 20);
    assert_eq!(hear(&city), [2, 2, 2]);
}
