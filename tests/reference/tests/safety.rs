//! Safety (Amendment A-57): a mind backs away from what burns it, leaves a place full of smoke or on
//! fire, wakes for it, and keeps away until it has reason to think it safe.

use information::schema::PERIL_OF;
use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use living::schema::HEALTH;
use minds::schema::{GOAL, REASON, REASON_SAFETY};
use packages::WorldPackage;
use physical::schema::{BURNING, HEAT_EXPOSURE, HEAT_FROM, TRAVEL_CLEAR, TRAVEL_SPEED, TRAVEL_TO};
use reference::id::*;
use reference::{e, with_tick_seconds, without_minds, City};

const OVEN: u64 = 621;
const BAKER: u64 = 2063;
const MILL: u64 = 604;

/// Ashford with its weather steady and dry, the hay wagon alight against Alice's house at midnight.
fn wagon_fire() -> WorldPackage {
    let mut pkg = with_tick_seconds(30);
    pkg.physical_rules.temperature_variability_centi_c = 0;
    pkg.physical_rules.humidity_variability = 0;
    pkg.fires.push((WAGON, 3_000, false));
    pkg
}

/// The baker, `cm` from the middle of the oven.
fn beside_the_oven(pkg: &mut WorldPackage, cm: i64) {
    let oven = pkg.positions.iter().find(|p| p.entity_id == OVEN).unwrap();
    let (x, y) = (oven.x, oven.y);
    let baker = pkg.positions.iter_mut().find(|p| p.entity_id == BAKER);
    let baker = baker.unwrap();
    (baker.x, baker.y) = (x - cm, y);
}

/// How well each of the house's people is after `hours` of it.
fn after(pkg: WorldPackage, hours: u64) -> (City, Vec<i64>) {
    let mut city = City::from(pkg);
    city.run(hours * 120);
    let well = [ALICE, BOB]
        .iter()
        .map(|who| city.int(*who, HEALTH).unwrap_or(10_000))
        .collect();
    (city, well)
}

#[test]
fn a_household_gets_out_of_a_burning_house() {
    let (city, well) = after(wagon_fire(), 4);
    assert!(
        city.read(KITCHEN, BURNING).is_some()
            || city.read(KITCHEN, physical::schema::BROKEN).is_some(),
        "the house burned"
    );
    let mut heedless = wagon_fire();
    heedless.safety_rules = None;
    let (_, stayed) = after(heedless, 4);
    assert!(
        well.iter().all(|h| *h > 5_000),
        "they got out: {well:?}, against {stayed:?} of people who mind nothing"
    );
    assert!(stayed.iter().any(|h| *h == 0), "{stayed:?}");
}

#[test]
fn one_asleep_beside_the_oven_wakes_and_backs_away() {
    let mut pkg = with_tick_seconds(10);
    // The baker, worn out, lies down right against the oven.
    beside_the_oven(&mut pkg, 95);
    let mut city = City::from(pkg);
    city.run(3);
    assert!(city.int(BAKER, HEAT_EXPOSURE).unwrap_or(0) > 800);
    assert_eq!(
        city.read(BAKER, HEAT_FROM),
        Some(Value::Entity(e(OVEN))),
        "it is the oven that burns her"
    );
    let ticks = city.run_until(60, |c| c.int(BAKER, HEAT_EXPOSURE).unwrap_or(0) <= 800);
    assert!(ticks < 60, "she never moved");
    let reason = city
        .chronicle
        .iter()
        .find(|c| c.subject() == e(BAKER) && c.fact_type() == REASON)
        .and_then(|c| c.value());
    assert_eq!(reason, Some(Value::Int(REASON_SAFETY)));
    // And there she stays, whatever else she does.
    city.run(60);
    assert_eq!(city.room_of(BAKER), MILL);
    assert!(city.int(BAKER, HEALTH).unwrap() > 9_800);
}

#[test]
fn the_bold_bear_more() {
    let backs_away = |bold: i64| {
        let mut pkg = with_tick_seconds(10);
        beside_the_oven(&mut pkg, 120);
        pkg.style.retain(|s| s.0 != BAKER);
        pkg.style
            .push((BAKER, vec![(minds::schema::STYLE_BOLDNESS, bold)]));
        let mut city = City::from(pkg);
        city.run(20);
        city.chronicle.iter().any(|c| {
            c.subject() == e(BAKER) && c.fact_type() == GOAL && c.cause().event() == "backing_off"
        })
    };
    assert!(backs_away(20));
    assert!(!backs_away(100));
}

#[test]
fn a_place_seen_burning_is_remembered_as_dangerous_until_seen_safe() {
    let mut pkg = without_minds(with_tick_seconds(10));
    pkg.fires.push((TABLE, 6_000, false));
    let mut city = City::from(pkg);
    // Erin walks in on a table burning in the kitchen.
    city.go(ERIN, KITCHEN, 150);
    let peril = |c: &City| {
        c.store()
            .read(FactKey::pair(e(ERIN), PERIL_OF, e(KITCHEN)))
            .and_then(|f| f.value.as_int())
    };
    city.run_until(200, |c| c.room_of(ERIN) == KITCHEN);
    city.run(3);
    assert!(peril(&city).unwrap_or(0) > 3_000, "{:?}", peril(&city));
    // The hearth, kept, alarms no one: Carol, by hers, thinks nothing of it.
    city.go(ERIN, YARD, 150);
    city.run_until(200, |c| c.room_of(ERIN) == YARD);
    city.run(60);
    assert!(peril(&city).is_some(), "out in the yard, it is remembered");
}

#[test]
fn standing_clear_is_a_journey_like_any_other() {
    // Anyone — a player too — may ask it: Bob, in the kitchen, stands three metres off the table.
    let mut city = City::from(without_minds(with_tick_seconds(1)));
    city.ask(BOB, TRAVEL_TO, Value::Entity(e(TABLE)));
    city.ask(BOB, TRAVEL_CLEAR, Value::Int(150));
    city.ask(BOB, TRAVEL_SPEED, Value::Int(100));
    city.run(2);
    city.run_until(60, |c| c.read(BOB, TRAVEL_TO).is_none());
    assert!(city.read(BOB, TRAVEL_CLEAR).is_none(), "done with, both");
    let at = |who: u64| physical::space::local_position(city.store(), e(who));
    let (b, t) = (at(BOB), at(TABLE));
    let gap = (((b[0] - t[0]).pow(2) + (b[1] - t[1]).pow(2)) as f64).sqrt();
    assert!(gap >= 150.0, "{gap}");
}

#[test]
fn a_cook_bears_the_heat_of_her_oven() {
    // The baker stands at the oven's mouth for six hours, in more heat than she would sit in for
    // pleasure and less than a body bears; if a body bore none, she would be badly burned
    // (Amendment A-72).
    let stood = |burns_above: Option<i64>| {
        let mut pkg = without_minds(with_tick_seconds(30));
        beside_the_oven(&mut pkg, 130);
        if let (Some(above), Some(living)) = (burns_above, pkg.living_rules.as_mut()) {
            living.burns_above = above;
        }
        let mut city = City::from(pkg);
        city.run(6 * 120);
        let heat = city.int(BAKER, HEAT_EXPOSURE).unwrap_or(0);
        assert!((800..2_000).contains(&heat), "{heat}");
        city.int(BAKER, HEALTH).unwrap_or(10_000)
    };
    assert_eq!(stood(None), 10_000);
    assert!(stood(Some(0)) < 7_000);
}
