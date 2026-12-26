//! Stores (Amendment A-50): a store — a store room, or a bin — holds quantities of any number of
//! materials. A unit set down in it goes into what it holds, and leaves the world as a thing;
//! taken out, a handful of units are things in the hand again. Anything else set down there — no
//! unit of anything, or someone's own — stays a thing. Anyone there can take from it, whoever it
//! belongs to; and those standing in a store room know what it holds.

use information::schema::HELD as BELIEF_HELD;
use kernel::fact::FactKey;
use kernel::system::{CommittedView, RUNTIME_ID_FLOOR};
use kernel::value::Value;
use physical::schema::{BODY_SIZE, CONTAINED_IN, MADE_OF};
use reference::id::*;
use reference::{e, without_minds, City};

/// The things in `who`'s hand that did not exist when the world began.
fn new_things_held(city: &City, who: u64) -> Vec<u64> {
    city.store()
        .entities_with(CONTAINED_IN)
        .into_iter()
        .filter(|t| t.raw() >= RUNTIME_ID_FLOOR)
        .filter(|t| {
            city.store()
                .read(FactKey::new(*t, CONTAINED_IN))
                .map(|f| f.value)
                == Some(Value::Entity(e(who)))
        })
        .map(|t| t.raw())
        .collect()
}

/// `who` takes from `store` — `material`, if named — go after go, until something comes to hand
/// or a minute has passed: a go is five seconds' work, a tick one second (Amendment A-48).
fn take_from(city: &mut City, who: u64, store: u64, material: Option<u64>, units: i64) {
    for _ in 0..15 {
        match material {
            Some(m) => city.pick_of(who, store, m, units),
            None => city.pick_up_to(who, store, units),
        };
        city.run(4);
        if !new_things_held(city, who).is_empty() {
            return;
        }
    }
}

fn place_of(city: &City, thing: u64) -> Option<u64> {
    match city.read(thing, CONTAINED_IN) {
        Some(Value::Entity(p)) => Some(p.raw()),
        _ => None,
    }
}

/// Ashford with nobody acting unless told, Bob holding the apple that lay at his feet.
fn bob_with_the_apple() -> City {
    let mut city = City::from(without_minds(reference::package()));
    city.take(BOB, APPLE);
    city.run(2);
    assert_eq!(place_of(&city, APPLE), Some(BOB));
    city
}

#[test]
fn an_apple_set_down_in_the_kitchen_goes_into_its_store() {
    let mut city = bob_with_the_apple();
    assert_eq!(city.held(KITCHEN, APPLE_STUFF), 0);
    city.drop_(BOB, APPLE);
    city.run(3);
    assert_eq!(place_of(&city, APPLE), None, "the apple is no thing now");
    assert_eq!(
        city.held(KITCHEN, APPLE_STUFF),
        1,
        "but one the kitchen holds"
    );
}

#[test]
fn taken_out_it_is_an_apple_in_hand_again() {
    let mut city = bob_with_the_apple();
    city.drop_(BOB, APPLE);
    city.run(3);
    take_from(&mut city, BOB, KITCHEN, Some(APPLE_STUFF), 5);
    let held = new_things_held(&city, BOB);
    assert_eq!(held.len(), 1, "one apple, all the kitchen held");
    let apple = held[0];
    assert_eq!(
        city.store()
            .read(FactKey::new(e(apple), MADE_OF))
            .map(|f| f.value),
        Some(Value::Entity(e(APPLE_STUFF)))
    );
    assert_eq!(
        city.read(apple, BODY_SIZE),
        Some(Value::Vec3([4, 4, 8])),
        "an apple's size"
    );
    assert_eq!(city.held(KITCHEN, APPLE_STUFF), 0);
}

#[test]
fn a_store_room_holds_many_things() {
    let mut city = bob_with_the_apple();
    city.drop_(BOB, APPLE);
    city.run(3);
    // A scoop of flour from the bin, set down in the kitchen too.
    city.go(BOB, FLOUR_BIN, 140);
    city.run_until(60, |c| !c.travelling(BOB));
    take_from(&mut city, BOB, FLOUR_BIN, None, 1);
    let scoop = new_things_held(&city, BOB)[0];
    city.drop_(BOB, scoop);
    city.run(3);
    assert_eq!(city.held(KITCHEN, APPLE_STUFF), 1);
    assert_eq!(city.held(KITCHEN, FLOUR), 1);
    assert_eq!(city.held(FLOUR_BIN, FLOUR), 19);
}

#[test]
fn a_scoop_from_the_flour_bin_and_back_into_it() {
    let mut city = City::from(without_minds(reference::package()));
    city.go(BOB, FLOUR_BIN, 140);
    city.run_until(60, |c| !c.travelling(BOB));
    take_from(&mut city, BOB, FLOUR_BIN, None, 1);
    let held = new_things_held(&city, BOB);
    assert_eq!(held.len(), 1, "a scoop of flour");
    assert_eq!(city.held(FLOUR_BIN, FLOUR), 19);
    // Into the bin it goes again, not onto the kitchen floor.
    city.drop_into(BOB, held[0], FLOUR_BIN);
    city.run(3);
    assert_eq!(place_of(&city, held[0]), None);
    assert_eq!(city.held(FLOUR_BIN, FLOUR), 20);
    assert_eq!(city.held(KITCHEN, FLOUR), 0);
}

#[test]
fn put_into_a_bin_out_of_reach_nothing_is_put_down() {
    let mut city = bob_with_the_apple();
    // Bob stands by the front door, four metres from the bin.
    city.drop_into(BOB, APPLE, FLOUR_BIN);
    city.run(2);
    assert_eq!(city.refused(BOB), Some(FLOUR_BIN));
    assert_eq!(place_of(&city, APPLE), Some(BOB), "still in his hand");
}

#[test]
fn a_store_holding_none_of_it_refuses() {
    let mut city = City::from(without_minds(reference::package()));
    city.go(BOB, FLOUR_BIN, 140);
    city.run_until(60, |c| !c.travelling(BOB));
    city.pick_of(BOB, FLOUR_BIN, APPLE_STUFF, 1);
    city.run(2);
    assert_eq!(city.refused(BOB), Some(FLOUR_BIN));
    assert!(new_things_held(&city, BOB).is_empty());
}

#[test]
fn what_is_no_unit_set_down_in_a_store_stays_a_thing() {
    // The yard a store for once: the bottle is glass, which no store keeps; the hammer is iron,
    // but no bar.
    let mut package = without_minds(reference::package());
    package.stores.push((YARD, Vec::new()));
    let mut city = City::from(package);
    city.go(DAVE, BOTTLE, 140);
    city.run_until(120, |c| !c.travelling(DAVE));
    city.take(DAVE, BOTTLE);
    city.run(2);
    assert_eq!(place_of(&city, BOTTLE), Some(DAVE));
    city.drop_(DAVE, BOTTLE);
    city.run(3);
    assert_eq!(place_of(&city, BOTTLE), Some(YARD), "it lies in the yard");
    assert_eq!(city.held(YARD, GLASS), 0);
}

#[test]
fn what_is_someones_own_stays_a_thing() {
    let mut package = without_minds(reference::package());
    package.owners.push((APPLE, BOB));
    let mut city = City::from(package);
    city.take(BOB, APPLE);
    city.run(2);
    city.drop_(BOB, APPLE);
    city.run(3);
    assert_eq!(
        place_of(&city, APPLE),
        Some(KITCHEN),
        "his apple, on the floor"
    );
    assert_eq!(city.held(KITCHEN, APPLE_STUFF), 0);
}

#[test]
fn anyone_there_can_take_from_a_store_whoever_it_belongs_to() {
    let mut package = without_minds(reference::package());
    package.owners.push((FLOUR_BIN, ALICE));
    let mut city = City::from(package);
    city.go(BOB, FLOUR_BIN, 140);
    city.run_until(60, |c| !c.travelling(BOB));
    take_from(&mut city, BOB, FLOUR_BIN, None, 1);
    assert_eq!(
        new_things_held(&city, BOB).len(),
        1,
        "Alice's flour, in Bob's hand"
    );
    assert_eq!(city.held(FLOUR_BIN, FLOUR), 19);
}

#[test]
fn those_in_a_store_room_know_what_it_holds() {
    let mut city = bob_with_the_apple();
    city.drop_(BOB, APPLE);
    city.run(4);
    let believed: Vec<Value> = city
        .store()
        .read_all(FactKey::pair(e(BOB), BELIEF_HELD, e(KITCHEN)))
        .into_iter()
        .map(|f| f.value)
        .collect();
    assert_eq!(
        believed,
        vec![Value::Vec3([APPLE_STUFF as i64, 1, 4])],
        "one apple in the kitchen, and dear, being the last"
    );
}

#[test]
fn units_carried_in_by_the_handful_count_up() {
    // Carol brings three apples from the tree and sets them all down in the kitchen at once.
    let mut city = City::from(without_minds(reference::package()));
    city.go(CAROL, TREE, 140);
    city.run_until(60, |c| !c.travelling(CAROL));
    city.work(CAROL, TREE);
    city.run_until(600, |c| {
        c.int(TREE, resources::schema::LOOSE).unwrap_or(0) >= 3 * resources::schema::UNIT
    });
    city.stop_work(CAROL);
    city.run(3);
    for _ in 0..30 {
        if new_things_held(&city, CAROL).len() >= 3 {
            break;
        }
        city.pick_up_to(CAROL, TREE, 3);
        city.run(4);
    }
    let apples = new_things_held(&city, CAROL);
    assert_eq!(apples.len(), 3);
    city.go(CAROL, KITCHEN, 140);
    city.run_until(600, |c| c.room_of(CAROL) == KITCHEN && !c.travelling(CAROL));
    for apple in &apples {
        city.drop_(CAROL, *apple);
    }
    city.run(3);
    assert_eq!(city.held(KITCHEN, APPLE_STUFF), 3);
    assert!(apples.iter().all(|a| place_of(&city, *a).is_none()));
}
