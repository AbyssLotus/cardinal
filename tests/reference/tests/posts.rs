//! Posts and offices (Amendment A-65): what someone's death leaves undone, others take up, and are
//! shown how; and a town whose head has died has the one its people think best of.

use information::schema::{AFFECTION, OPEN_POST, RECIPE_MAKES, WORK_ROLE};
use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use living::schema::HEALTH;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{HEAD, JOB_OPEN, MEMBER, ROLE};

const TOWN: u64 = 10;
const BREAD_BAKING: u64 = 964;
const BREAD: u64 = 952;
const TILLY: u64 = 2063;
const HOUR: u64 = 60;

/// Ashford at a minute a tick, with nobody deciding for themselves but whom `minds` keeps, once Bob
/// has struck `dead` down, if anyone.
fn without(dead: Option<u64>, minds: impl Fn(u64) -> bool) -> City {
    let mut pkg = with_tick_seconds(60);
    // Only the posts the dead leave.
    pkg.jobs.retain(|j| !(973..980).contains(&j.id));
    pkg.minds.retain(|(who, _)| minds(*who));
    let Some(dead) = dead else {
        return City::from(pkg);
    };
    for (n, who) in [dead, BOB].into_iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == who).unwrap();
        body.region_id = CELLAR;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == who);
        let at = at.unwrap();
        (at.x, at.y) = (60 * n as i64, 100);
    }
    let mut city = City::from(pkg);
    for _ in 0..90 {
        city.strike(BOB, dead);
        city.run(1);
    }
    assert_eq!(city.int(dead, HEALTH), Some(0));
    city
}

fn role(city: &City, who: u64) -> Option<Value> {
    city.store()
        .read(FactKey::new(e(who), ROLE))
        .map(|f| f.value)
}

fn open(city: &City, job: u64) -> bool {
    city.store().read(FactKey::new(e(job), JOB_OPEN)).is_some()
}

#[test]
fn a_dead_persons_post_falls_open_and_another_has_it_for_the_asking() {
    let mut city = without(Some(TILLY), |_| false);
    city.run(HOUR + 1);
    assert!(open(&city, BREAD_BAKING));
    assert_eq!(role(&city, TILLY), None);
    // Dave knows nothing of baking.
    let recipe = FactKey::pair(e(DAVE), RECIPE_MAKES, e(BREAD));
    assert!(city.store().read(recipe).is_none());
    city.take_post(DAVE, BREAD_BAKING).run(2);
    assert_eq!(role(&city, DAVE), Some(Value::Entity(e(BREAD_BAKING))));
    assert!(!open(&city, BREAD_BAKING));
    city.run(2);
    let knows = city.store().read(recipe);
    assert!(knows.is_some(), "he is shown how");
    let mine = city.store().read(FactKey::new(e(DAVE), WORK_ROLE));
    assert_eq!(mine.map(|f| f.value), Some(Value::Entity(e(BREAD_BAKING))));
}

#[test]
fn a_post_someone_holds_is_not_to_be_had() {
    let mut city = without(None, |_| false);
    city.take_post(DAVE, BREAD_BAKING).run(2 * HOUR);
    assert_eq!(role(&city, DAVE), None);
    assert_eq!(role(&city, TILLY), Some(Value::Entity(e(BREAD_BAKING))));
}

#[test]
fn a_stranger_who_takes_up_a_post_comes_to_belong_there() {
    // Perrin, a rider passing through, belongs nowhere; nor does the fox, but it is a fox.
    let of = |city: &City, who| city.read(who, MEMBER);
    let mut city = without(Some(TILLY), |_| false);
    city.run(HOUR + 1);
    assert_eq!(of(&city, RIDER), None);
    city.take_post(FOX, BREAD_BAKING).run(2);
    assert_eq!((role(&city, FOX), of(&city, FOX)), (None, None));
    city.take_post(RIDER, BREAD_BAKING).run(2);
    assert_eq!(role(&city, RIDER), Some(Value::Entity(e(BREAD_BAKING))));
    assert_eq!(of(&city, RIDER), Some(Value::Entity(e(TOWN))));
}

#[test]
fn whoever_leaves_a_post_for_another_leaves_theirs_open() {
    let mut city = without(Some(TILLY), |_| false);
    city.run(HOUR + 1);
    let theirs = role(&city, GWEN).and_then(|v| match v {
        Value::Entity(job) => Some(job.raw()),
        _ => None,
    });
    city.take_post(GWEN, BREAD_BAKING).run(2);
    assert_eq!(role(&city, GWEN), Some(Value::Entity(e(BREAD_BAKING))));
    assert!(open(&city, theirs.expect("Gwen has a post")));
}

#[test]
fn one_with_nothing_to_do_goes_and_takes_up_the_dead_ones_work() {
    let mut city = without(Some(TILLY), |who| who == DAVE);
    // He knows the mill's oven stands cold, having been there.
    city.go(DAVE, 604, 140);
    city.run_until(12 * HOUR, |c| {
        let knows = FactKey::pair(e(DAVE), OPEN_POST, e(BREAD_BAKING));
        c.store().read(knows).is_some()
    });
    city.release(DAVE);
    city.run_until(24 * HOUR, |c| role(c, DAVE).is_some());
    assert_eq!(role(&city, DAVE), Some(Value::Entity(e(BREAD_BAKING))));
}

#[test]
fn a_town_whose_head_has_died_has_the_one_its_people_think_best_of() {
    let mut city = without(Some(STEWARD), |_| false);
    let head = |c: &City| c.store().read(FactKey::new(e(TOWN), HEAD)).map(|f| f.value);
    city.run(HOUR + 1);
    let next = head(&city).expect("someone");
    assert_ne!(next, Value::Entity(e(STEWARD)));
    let fond = |who: Value| -> i64 {
        let Value::Entity(who) = who else { return 0 };
        let people = city.store().entities_with(AFFECTION);
        let fond = people
            .iter()
            .filter_map(|p| city.store().read(FactKey::pair(*p, AFFECTION, who)));
        fond.filter_map(|f| f.value.as_int()).sum()
    };
    assert!(fond(next) >= fond(Value::Entity(e(DAVE))));
}
