//! The second town (Amendment A-68): Fenwick, down in the fens, and the way between the two.

use economy::schema::{COIN, UNPAID};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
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
const SALT_HOUSE: u64 = 4003;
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
fn a_carrier_buys_no_more_than_there_is_coin_for() {
    // There is coin for a few loaves, and bread for many. Wren buys what can be paid for, and stops:
    // nobody reaches for another on the strength of coin they have just spent. (Amendment A-68)
    let mut pkg = with_tick_seconds(300);
    pkg.minds.retain(|(m, _)| *m == WREN);
    let shelf = pkg.stores.iter_mut().find(|(s, _)| *s == MILL).unwrap();
    shelf.1.push((BREAD, 16));
    pkg.purses
        .retain(|(who, _)| ![WREN, REED_HALL].contains(who));
    pkg.purses.push((WREN, 28));
    let mut city = City::from(pkg);
    let mut bought = false;
    for _ in 0..14 * HOUR {
        city.run(1);
        bought |= coin(&city, WREN) < 28;
        let unpaid = city.store().read_about(e(WREN), UNPAID);
        assert!(unpaid.is_empty(), "short at tick {}", city.tick);
    }
    assert!(bought, "Wren bought some");
}

/// Eight of each good come to each shelf at this tick.
struct Stock(Vec<(u64, u64)>, u64);

impl System for Stock {
    fn id(&self) -> SystemId {
        SystemId::new("test.stock")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[physical::schema::RESOURCE_HELD]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let come = ctx.tick() == self.1;
        let shelves = self.0.iter().filter(|_| come);
        shelves
            .map(|(store, good)| {
                Proposal::new(
                    self.id(),
                    FactKey::pair(e(*store), physical::schema::RESOURCE_HELD, e(*good)),
                    ctx.basis_tick(),
                    Change::Set(Value::Int(800)),
                    Cause::new("stocked"),
                )
            })
            .collect()
    }
}

#[test]
fn a_carrier_who_found_the_shelf_bare_goes_back_to_look() {
    // On the first day the mill's bread is sold out before Wren gets there, and the salt house has
    // only peat. Nobody tells either of them when that changes; but what they remember grows old,
    // and within the week bread has come down and salt has gone up. (Amendment A-68)
    let mut pkg = with_tick_seconds(300);
    pkg.minds.retain(|(m, _)| [WREN, JESS].contains(m));
    let mut later = Vec::new();
    for (store, good) in [(MILL, BREAD), (SALT_HOUSE, SALT)] {
        let shelf = pkg.stores.iter_mut().find(|(s, _)| *s == store).unwrap();
        shelf.1.retain(|(m, _)| *m != good);
        later.push((store, good));
    }
    let mut city = City::from(pkg);
    city.attach(Box::new(Stock(later, 2 * 24 * HOUR)));
    city.run(2 * 24 * HOUR);
    // What the reed hall began with is all there is.
    let first = units(&city, REED_HALL, BREAD);
    assert_eq!(units(&city, KITCHEN, SALT), 0);
    let (mut bread, mut salt) = (0, 0);
    for _ in 0..5 * 24 * HOUR {
        city.run(1);
        bread = bread.max(units(&city, REED_HALL, BREAD));
        salt = salt.max(units(&city, KITCHEN, SALT));
    }
    assert!(bread > first, "bread came to the reed hall");
    assert!(salt > 0, "salt came to Alice's kitchen");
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
