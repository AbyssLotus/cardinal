//! Purpose (Amendment A-58): one with a craft grows restless without it, settles at it, and is the
//! more drawn to it the longer it has been.

use kernel::level::Level;
use living::schema::RESTLESSNESS;
use minds::schema::{REASON, REASON_WORK, SCORE};
use reference::id::*;
use reference::{well_fed, with_tick_seconds, without_minds, City};

const BAKER: u64 = 2063;

/// How restless `who` is now.
fn restless(city: &City, who: u64) -> Option<i64> {
    let level = Level::from_value(city.read(who, RESTLESSNESS)?)?;
    let clock = kernel::time::SimClock::new(60_000);
    Some(level.at(clock, city.tick, 0, 10_000))
}

/// What the baker's work was worth to her when she first chose it, after `idle` days directed to do
/// nothing.
fn work_after(idle: u64) -> i64 {
    let mut city = City::from(well_fed(with_tick_seconds(300)));
    if idle > 0 {
        city.rest(BAKER, false);
        city.run(idle * 288);
        city.release(BAKER);
        city.chronicle.clear();
    }
    let ran = city.run_until(2 * 288, |c| c.int(BAKER, REASON) == Some(REASON_WORK));
    assert!(ran < 2 * 288, "she never went to work");
    city.int(BAKER, SCORE).unwrap()
}

#[test]
fn one_kept_from_ones_craft_grows_restless_and_work_settles_it() {
    let mut idle = City::from(without_minds(with_tick_seconds(60)));
    idle.run(1440);
    let day = restless(&idle, BAKER).expect("the baker has a craft");
    assert!((1_300..=1_600).contains(&day), "15% in a day: {day}");
    assert!(restless(&idle, ALICE).is_none(), "Alice holds no post");

    let mut at_it = City::from(with_tick_seconds(60));
    at_it.run(1440);
    let settled = restless(&at_it, BAKER).unwrap();
    assert!(
        settled < day / 2,
        "{settled} after a day's baking, {day} idle"
    );
}

#[test]
fn the_longer_without_it_the_more_ones_work_draws() {
    let (fresh, starved) = (work_after(0), work_after(3));
    assert!(
        starved > fresh + 150,
        "worth {starved} after three idle days, {fresh} after none"
    );
}

#[test]
fn a_world_without_the_rules_has_no_restlessness() {
    let mut pkg = with_tick_seconds(60);
    pkg.purpose_rules = None;
    let mut city = City::from(pkg);
    city.run(600);
    assert!(city.read(BAKER, RESTLESSNESS).is_none());
}
