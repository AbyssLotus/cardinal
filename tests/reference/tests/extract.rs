//! Working nodes (Vol. III Ch. 3; Amendments A-41, A-49): what is hard is worked only with a tool
//! no softer than it; a node is worked at its rate for each worker, by the quality of their tool,
//! as many as it has room for, into a pile taken from by hand. Ore never regrows; timber felled
//! below its floor never regrows either; wheat grows only when it is warm and the ground is wet;
//! a spring refills.

use packages::model::{BodySpec, MadeOfSpec, PositionSpec};
use packages::WorldPackage;
use reference::id::*;
use reference::{with_tick_seconds, without_minds, City};
use resources::schema::{COLLAPSED, LOOSE, STOCK, UNIT};

const IRON_SEAM: u64 = 3120;
const TIMBER: u64 = 3122;
const WHEAT: u64 = 3123;
const BRAMBLES: u64 = 3110;
const GALLERY: u64 = 401;
const WOOD: u64 = 603;
const VALE: u64 = 1;

/// Ashford without minds at minute ticks, in steady weather.
fn ashford() -> WorldPackage {
    at_ticks(60)
}

/// As [`ashford`], at ticks of `seconds`: days pass faster at ten-minute ticks.
fn at_ticks(seconds: u64) -> WorldPackage {
    let mut pkg = without_minds(with_tick_seconds(seconds));
    pkg.physical_rules.temperature_variability_centi_c = 0;
    pkg.physical_rules.humidity_variability = 0;
    pkg.physical_rules.pressure_variability = 0;
    pkg
}

/// Put `who` in `place` at `at`, and the hammer in their hand if `hammer`.
fn stand(pkg: &mut WorldPackage, who: u64, place: u64, at: [i64; 2], hammer: bool) {
    for c in &mut pkg.containment {
        if c.child_id == who {
            c.parent_id = place;
        }
        if hammer && c.child_id == HAMMER {
            c.parent_id = who;
        }
    }
    for o in &mut pkg.organisms {
        if o.id == who {
            o.region_id = place;
        }
    }
    pkg.positions.retain(|p| p.entity_id != who);
    pkg.positions.push(PositionSpec {
        entity_id: who,
        x: at[0],
        y: at[1],
        z: Some(0),
    });
}

fn stock(city: &City, deposit: u64) -> i64 {
    city.int(deposit, STOCK).unwrap_or(0) / UNIT
}

fn loose(city: &City, node: u64) -> i64 {
    city.int(node, LOOSE).unwrap_or(0) / UNIT
}

/// `who` works `node` for `ticks` ticks, then stops (Amendment A-49).
fn work_for(city: &mut City, who: u64, node: u64, ticks: u64) {
    city.work(who, node);
    city.run(ticks);
    city.stop_work(who);
    city.run(3);
}

/// A granite chisel in `who`'s hand: a poor tool, quality 40, but harder than ore.
fn chisel(pkg: &mut WorldPackage, who: u64) {
    let id = 9_300;
    pkg.containment.push(packages::model::ContainmentSpec {
        child_id: id,
        parent_id: who,
    });
    pkg.positions.push(PositionSpec {
        entity_id: id,
        x: 0,
        y: 0,
        z: Some(0),
    });
    pkg.bodies.push(BodySpec {
        entity_id: id,
        half_width: 2,
        half_depth: 2,
        height: 15,
    });
    pkg.made_of.push(MadeOfSpec {
        object_id: id,
        material_id: 703,
    });
}

#[test]
fn bare_hands_cannot_work_iron_ore_and_a_hammer_can() {
    let mut pkg = ashford();
    stand(&mut pkg, CAROL, GALLERY, [300, 80], false);
    let mut city = City::from(pkg);
    city.work(CAROL, IRON_SEAM);
    city.run(3);
    assert_eq!(
        city.refused(CAROL),
        Some(IRON_SEAM),
        "ore is too hard for a hand"
    );
    // With the hammer — iron, harder than the ore, a tool of quality 100 — an hour works the
    // seam's rate loose: twelve lumps, out of the seam and onto the pile.
    let mut pkg = ashford();
    stand(&mut pkg, CAROL, GALLERY, [300, 80], true);
    let mut city = City::from(pkg);
    work_for(&mut city, CAROL, IRON_SEAM, 60);
    assert_eq!(loose(&city, IRON_SEAM), 12);
    assert_eq!(stock(&city, IRON_SEAM), 1_988);
}

#[test]
fn a_better_tool_works_faster_and_more_hands_up_to_the_room() {
    // An hour at the seam: the hammer works twelve lumps; a granite chisel, a poorer tool (40),
    // four; the two together sixteen. With room for only one at the seam, only Carol counts.
    let hour = |hammer: bool, chiseler: Option<u64>, slots: i64| {
        let mut pkg = ashford();
        stand(&mut pkg, CAROL, GALLERY, [300, 80], hammer);
        if !hammer {
            chisel(&mut pkg, CAROL);
        }
        if let Some(who) = chiseler {
            stand(&mut pkg, who, GALLERY, [300, -60], false);
            chisel(&mut pkg, who);
        }
        pkg.deposits
            .iter_mut()
            .find(|d| d.id == IRON_SEAM)
            .unwrap()
            .slots = Some(slots);
        let mut city = City::from(pkg);
        city.work(CAROL, IRON_SEAM);
        if let Some(who) = chiseler {
            city.work(who, IRON_SEAM);
        }
        city.run(60);
        city.stop_work(CAROL);
        if let Some(who) = chiseler {
            city.stop_work(who);
        }
        city.run(3);
        loose(&city, IRON_SEAM)
    };
    assert_eq!(hour(true, None, 4), 12, "the hammer");
    assert_eq!(hour(false, None, 4), 4, "the chisel");
    assert_eq!(hour(true, Some(ERIN), 4), 16, "both");
    assert_eq!(hour(true, Some(ERIN), 1), 12, "room for one");
}

#[test]
fn ore_never_regrows() {
    let mut pkg = at_ticks(600);
    stand(&mut pkg, CAROL, GALLERY, [300, 80], true);
    let mut city = City::from(pkg);
    work_for(&mut city, CAROL, IRON_SEAM, 6);
    assert_eq!(stock(&city, IRON_SEAM), 1_988, "an hour's work");
    city.run(3 * 144);
    assert_eq!(stock(&city, IRON_SEAM), 1_988, "three days on");
}

#[test]
fn timber_felled_below_its_floor_never_regrows() {
    // The stand regrows a log a day in spring, down to its floor of ten. Felled to ten, it
    // regrows; felled to nine, it is spent for good. (Worked at six logs an hour with the hammer:
    // a log a ten-minute tick.)
    let after_felling = |logs: u64| {
        let mut pkg = at_ticks(600);
        stand(&mut pkg, CAROL, WOOD, [500, 640], true);
        let stand_of = pkg.deposits.iter_mut().find(|d| d.id == TIMBER).unwrap();
        stand_of.stock = 11;
        stand_of.rate = Some(6);
        let mut city = City::from(pkg);
        work_for(&mut city, CAROL, TIMBER, logs);
        let felled = stock(&city, TIMBER);
        city.run(3 * 144);
        (
            felled,
            stock(&city, TIMBER),
            city.read(TIMBER, COLLAPSED).is_some(),
        )
    };
    let (felled, later, collapsed) = after_felling(1);
    assert_eq!(felled, 10);
    assert!(later >= 12 && !collapsed, "it regrows: {later}");
    let (felled, later, collapsed) = after_felling(2);
    assert_eq!(felled, 9);
    assert_eq!(later, 9, "spent");
    assert!(collapsed);
}

#[test]
fn wheat_grows_when_it_is_warm_and_wet() {
    // Three spring days: the Vale's wheat ripens as warm as it stands and as wet as its ground is,
    // by half again at least.
    // In frost, nothing; on dry ground, nothing.
    let after_three_days = |change: &dyn Fn(&mut WorldPackage)| {
        let mut pkg = at_ticks(600);
        change(&mut pkg);
        let mut city = City::from(pkg);
        city.run(3 * 144);
        stock(&city, WHEAT)
    };
    let start = at_ticks(600)
        .deposits
        .iter()
        .find(|d| d.id == WHEAT)
        .unwrap()
        .stock;
    let spring = after_three_days(&|_| {});
    let frost = after_three_days(&|p| {
        p.regions
            .iter_mut()
            .find(|r| r.id == VALE)
            .unwrap()
            .temperature_centi_c = -1_000;
    });
    let drought = after_three_days(&|p| p.ground_water.retain(|(c, _)| *c != VALE));
    assert!(spring >= start * 3 / 2, "it grew: {start} to {spring}");
    assert_eq!(frost, start, "not in frost");
    assert_eq!(drought, start, "not on dry ground");
}

#[test]
fn a_flowing_deposit_refills() {
    // Brambles declared to flow, as a spring does: worked two minutes by hand — a handful a
    // minute, a hand being half a good tool — they hold two fewer, and are back to their full
    // eight at the next renewal.
    let mut pkg = ashford();
    stand(&mut pkg, CAROL, WOOD, [60, 80], false);
    pkg.deposits
        .iter_mut()
        .find(|d| d.id == BRAMBLES)
        .unwrap()
        .renewal = Some(4);
    let mut city = City::from(pkg);
    let before = stock(&city, BRAMBLES);
    work_for(&mut city, CAROL, BRAMBLES, 2);
    assert_eq!(loose(&city, BRAMBLES), 2);
    assert!(stock(&city, BRAMBLES) < 8, "worked down from {before}");
    city.run(60);
    assert_eq!(stock(&city, BRAMBLES), 8);
}
