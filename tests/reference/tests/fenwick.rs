//! The second town (Amendment A-68): Fenwick, down in the fens, and the way between the two.

use economy::schema::COIN;
use kernel::fact::{FactKey, FactType};
use kernel::identity::EntityId;
use kernel::system::CommittedView;
use kernel::value::Value;
use living::schema::HEALTH;
use physical::schema::{CONTAINED_IN, FALL_HEIGHT};
use reference::{e, with_tick_seconds, City};
use society::schema::{HEAD, MEMBER};

const FENWICK: u64 = 20;
const ASHFORD: u64 = 10;
const MAUD: u64 = 4101;
const WREN: u64 = 4103;
const JESS: u64 = 4107;
const REED_HALL: u64 = 4001;
const MILL: u64 = 604;
const MILLSIDE: u64 = 14;
const KITCHEN: u64 = 103;
const BREAD: u64 = 709;
const SALT: u64 = 724;
const HOUR: u64 = 12;

fn entity(city: &City, who: u64, fact: FactType) -> Option<EntityId> {
    match city.read(who, fact) {
        Some(Value::Entity(x)) => Some(x),
        _ => None,
    }
}

fn units(city: &City, store: u64, material: u64) -> i64 {
    city.store()
        .read(FactKey::pair(
            e(store),
            physical::schema::RESOURCE_HELD,
            e(material),
        ))
        .and_then(|f| f.value.as_int())
        .unwrap_or(0)
}

fn coin(city: &City, who: u64) -> i64 {
    city.read(who, COIN).and_then(|v| v.as_int()).unwrap_or(0)
}

/// Both towns at five minutes a tick, with nobody deciding for themselves but `who`.
fn only(who: &[u64]) -> City {
    let mut pkg = with_tick_seconds(300);
    pkg.minds.retain(|(m, _)| who.contains(m));
    City::from(pkg)
}

#[test]
fn the_two_towns_are_two_towns() {
    let city = only(&[]);
    assert_eq!(entity(&city, FENWICK, HEAD), Some(e(MAUD)));
    let of = |town: u64| city.store().holding(MEMBER, Value::Entity(e(town)));
    // Eight people — Ida comes in off the fen — and their three houses.
    assert_eq!(of(FENWICK).len(), 11);
    assert!(of(ASHFORD).iter().all(|p| !of(FENWICK).contains(p)));
}

#[test]
fn one_walks_down_into_the_fens_without_falling() {
    // Southfen lies forty-five metres below the Vale. Before, whoever came down by the open country
    // stepped off its edge, and died.
    let mut city = only(&[WREN]);
    let mut been = false;
    for _ in 0..12 * HOUR {
        city.run(1);
        been |= entity(&city, WREN, CONTAINED_IN) == Some(e(MILL));
        assert_eq!(city.read(WREN, FALL_HEIGHT), None, "at tick {}", city.tick);
    }
    assert!(been, "Wren was at the mill");
    assert!(city.read(WREN, HEALTH).and_then(|v| v.as_int()).unwrap() > 0);
}

#[test]
fn a_carrier_buys_in_one_town_and_sells_in_the_other() {
    // Wren takes bread from the mill's shelf at the mill's price, and the reed hall pays for it.
    let mut city = only(&[WREN]);
    let before = (units(&city, REED_HALL, BREAD), coin(&city, MILL));
    let mut most = before.0;
    for _ in 0..14 * HOUR {
        city.run(1);
        most = most.max(units(&city, REED_HALL, BREAD));
    }
    assert!(most > before.0, "bread came to the reed hall");
    assert!(coin(&city, MILL) > before.1, "and the mill was paid");
}

#[test]
fn salt_comes_to_ashford_from_the_fens() {
    // Jess carries what Corin has boiled; there is none to begin with, so some is laid by.
    let mut pkg = with_tick_seconds(300);
    pkg.minds.retain(|(m, _)| *m == JESS);
    let salt_house = pkg.stores.iter_mut().find(|(s, _)| *s == 4003).unwrap();
    salt_house.1.push((SALT, 8));
    let mut city = City::from(pkg);
    assert_eq!(units(&city, KITCHEN, SALT), 0);
    city.run_until(14 * HOUR, |c| units(c, KITCHEN, SALT) > 0);
    assert!(units(&city, KITCHEN, SALT) > 0);
    assert_eq!(entity(&city, MILLSIDE, HEAD), None);
}
