//! Work that keeps time (Amendments A-48, A-49): a node is worked at its rate for as long as one
//! works it — so an hour at the tree works the same apples, and an hour at the seam the same ore,
//! at any tick length. The hands hold no more than the body can carry, all it holds counted
//! together; full, they are refused. A load is set down in one go.

use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use packages::model::PositionSpec;
use packages::WorldPackage;
use physical::schema::{CONTAINED_IN, MADE_OF};
use reference::id::*;
use reference::{e, with_tick_seconds, without_minds, City};
use resources::schema::{LOOSE, STOCK, UNIT};

const GALLERY: u64 = 401;
const IRON_SEAM: u64 = 3120;
const IRON_ORE: u64 = 715;

/// Ashford without minds, in steady weather, at ticks of `seconds`.
fn ashford(seconds: u64) -> WorldPackage {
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

/// What `who` holds that is made of `material`.
fn holding(city: &City, who: u64, material: u64) -> Vec<u64> {
    let s = city.store();
    s.entities_with(CONTAINED_IN)
        .into_iter()
        .filter(|t| {
            s.read(FactKey::new(*t, CONTAINED_IN)).map(|f| f.value) == Some(Value::Entity(e(who)))
        })
        .filter(|t| {
            s.read_all(FactKey::new(*t, MADE_OF))
                .iter()
                .any(|m| m.value == Value::Entity(e(material)))
        })
        .map(|t| t.raw())
        .collect()
}

/// `who` works `node` for `seconds`, then stops (Amendment A-49).
fn work_for(city: &mut City, who: u64, node: u64, seconds: u64, tick_seconds: u64) {
    city.work(who, node);
    city.run(seconds / tick_seconds);
    city.stop_work(who);
    city.run(3);
}

fn loose(city: &City, node: u64) -> i64 {
    city.int(node, LOOSE).unwrap_or(0) / UNIT
}

/// `who` takes from the pile at `node` until no more come, a tick's handfuls at a time.
fn take_all(city: &mut City, who: u64, node: u64) {
    for _ in 0..20 {
        city.pick_up_to(who, node, 1_000);
        city.run(4);
    }
}

#[test]
fn an_hour_at_the_tree_is_an_hour_at_any_tick_length() {
    // Carol at an apple tree laden with a hundred, by hand: an hour's picking works sixty apples
    // loose — a hand being half a good tool — at five-second ticks or at one-minute ticks.
    let apples = |tick_seconds: u64| {
        let mut pkg = ashford(tick_seconds);
        let tree = pkg.deposits.iter_mut().find(|d| d.id == TREE).unwrap();
        tree.stock = 100;
        tree.cap = 100;
        let at = pkg.positions.iter().find(|p| p.entity_id == TREE).unwrap();
        let at = [at.x, at.y - 80];
        stand(&mut pkg, CAROL, YARD, at, false);
        let mut city = City::from(pkg);
        work_for(&mut city, CAROL, TREE, 3_600, tick_seconds);
        loose(&city, TREE)
    };
    let (minute, fine) = (apples(60), apples(5));
    assert_eq!(minute, 60);
    assert!((minute - fine).abs() <= 1, "{minute} against {fine}");
}

#[test]
fn an_hour_at_the_seam_is_an_hour_at_any_tick_length() {
    // Carol with the hammer: an hour at the iron seam works twelve lumps, at one-minute and at
    // ten-minute ticks.
    let ore = |tick_seconds: u64| {
        let mut pkg = ashford(tick_seconds);
        stand(&mut pkg, CAROL, GALLERY, [300, 80], true);
        let mut city = City::from(pkg);
        work_for(&mut city, CAROL, IRON_SEAM, 3_600, tick_seconds);
        (
            loose(&city, IRON_SEAM),
            2_000 - city.int(IRON_SEAM, STOCK).unwrap_or(0) / UNIT,
        )
    };
    assert_eq!(ore(60), (12, 12));
    assert_eq!(ore(600), (12, 12), "the same at ten-minute ticks");
}

#[test]
fn the_hands_hold_so_much_and_full_are_refused() {
    // Lumps of ore are three and a half kilos; with the hammer, six fit in a 25-kilo carry. Of
    // the twelve an hour works loose, she takes six, and then her hands are full: refused.
    let mut pkg = ashford(60);
    stand(&mut pkg, CAROL, GALLERY, [300, 80], true);
    let mut city = City::from(pkg);
    work_for(&mut city, CAROL, IRON_SEAM, 3_600, 60);
    take_all(&mut city, CAROL, IRON_SEAM);
    assert_eq!(holding(&city, CAROL, IRON_ORE).len(), 6);
    assert_eq!(loose(&city, IRON_SEAM), 6, "six left on the pile");
    assert_eq!(city.refused(CAROL), Some(CAROL), "her hands are full");
}

#[test]
fn a_load_is_set_down_in_one_go() {
    // Six lumps of ore put down together, in one tick, where she stands.
    let mut pkg = ashford(60);
    stand(&mut pkg, CAROL, GALLERY, [300, 80], true);
    let mut city = City::from(pkg);
    work_for(&mut city, CAROL, IRON_SEAM, 3_600, 60);
    take_all(&mut city, CAROL, IRON_SEAM);
    let load = holding(&city, CAROL, IRON_ORE);
    assert_eq!(load.len(), 6);
    for lump in &load {
        city.drop_(CAROL, *lump);
    }
    city.run(2);
    assert!(holding(&city, CAROL, IRON_ORE).is_empty(), "all set down");
    for lump in &load {
        assert_eq!(
            city.read(*lump, CONTAINED_IN),
            Some(Value::Entity(e(GALLERY)))
        );
    }
}
