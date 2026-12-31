//! Money (Amendment A-64): a fixed sum of coin, that changes hands and is never made or lost; stores
//! that pay for what is brought and are paid for what is taken; and a town that gathers dues and
//! helps its poorest, as its head is inclined to.

use economy::schema::{COIN, OWNER, PRICE, RELIEF, UNPAID};
use information::schema::{HELD as BELIEF_HELD, TALE, TALE_BY, TALE_KIND, TALE_OF, TALE_TO};
use information::tales::TOOK;
use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use living::schema::HEALTH;
use minds::schema::{MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_KINDNESS};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};

const MILL: u64 = 604;
const CABIN: u64 = 402;
const TOWN: u64 = 10;
const HOUSE: u64 = 101;
const BREAD: u64 = 709;
const WHEAT: u64 = 717;
const ORE: u64 = 715;

/// Ashford with nobody deciding for themselves: what they are like, and who is kin to whom, stands.
fn nobody_decides(tick_seconds: u64) -> WorldPackage {
    let mut pkg = with_tick_seconds(tick_seconds);
    pkg.minds.clear();
    pkg
}

/// Ashford with twelve loaves in the mill, nobody deciding for themselves, and everyone in `who`
/// inside the mill with them.
fn at_the_mill(who: &[u64]) -> WorldPackage {
    let mut pkg = nobody_decides(60);
    stock(&mut pkg, MILL, BREAD, 12);
    bring(&mut pkg, who, MILL);
    pkg
}

fn stock(pkg: &mut WorldPackage, store: u64, material: u64, units: i64) {
    let held = pkg.stores.iter_mut().find(|(s, _)| *s == store).unwrap();
    held.1.retain(|(m, _)| *m != material);
    held.1.push((material, units));
}

fn bring(pkg: &mut WorldPackage, who: &[u64], place: u64) {
    for (n, who) in who.iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == *who).unwrap();
        body.region_id = place;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == *who);
        let at = at.unwrap();
        (at.x, at.y) = (60 * n as i64 - 60, 100);
    }
}

fn purse(pkg: &mut WorldPackage, whose: u64, coin: i64) {
    pkg.purses.retain(|(w, _)| *w != whose);
    pkg.purses.push((whose, coin));
}

fn all_the_coin(city: &City) -> i64 {
    let purses = city.store().entities_with(COIN);
    purses.into_iter().map(|p| city.coin(p.raw())).sum()
}

fn price_of(city: &City, store: u64, material: u64) -> i64 {
    let price = FactKey::pair(e(store), PRICE, e(material));
    city.store().read(price).unwrap().value.as_int().unwrap()
}

/// Whether `who` has taken a loaf from the mill and not paid.
fn took_from_the_mill(city: &City, who: u64) -> bool {
    let unpaid = city.store().read(FactKey::pair(e(who), UNPAID, e(MILL)));
    unpaid.is_some_and(|f| f.value == Value::Entity(e(BREAD)))
}

/// Whether `who` remembers `by` having taken bread, and that it was the miller's.
fn remembers_a_theft(city: &City, who: u64, by: u64) -> bool {
    let tales = city.store().read_about(e(who), TALE);
    tales.into_iter().any(|(tale, _)| {
        let read = |fact| city.store().read(FactKey::new(tale, fact)).map(|f| f.value);
        read(TALE_KIND) == Some(Value::Int(TOOK))
            && read(TALE_BY) == Some(Value::Entity(e(by)))
            && read(TALE_TO) == Some(Value::Entity(e(MILLER)))
            && read(TALE_OF) == Some(Value::Entity(e(BREAD)))
    })
}

#[test]
fn coin_is_never_made_or_lost() {
    // Ten days with nobody directed: hundreds of loaves bought, sheaves sold and dues gathered.
    let mut city = City::from(with_tick_seconds(600));
    let at_first = all_the_coin(&city);
    let purses: Vec<i64> = [MILL, TOWN, HOUSE, FARMER].map(|p| city.coin(p)).to_vec();
    for _ in 0..10 {
        city.run(144);
        assert_eq!(all_the_coin(&city), at_first);
    }
    let after: Vec<i64> = [MILL, TOWN, HOUSE, FARMER].map(|p| city.coin(p)).to_vec();
    assert_ne!(purses, after, "and it did change hands");
}

#[test]
fn a_loaf_is_paid_for_and_the_last_ones_are_dear() {
    let mut city = City::from(at_the_mill(&[FINN]));
    city.run(2);
    let (his, theirs) = (city.coin(FINN), city.coin(MILL));
    let asked = price_of(&city, MILL, BREAD);
    assert_eq!(asked, 5);
    city.buy(FINN, MILL, BREAD, 1).run(4);
    assert_eq!(city.held(MILL, BREAD), 11);
    assert_eq!(city.coin(FINN), his - asked);
    assert_eq!(city.coin(MILL), theirs + asked);
    // He buys all he can carry off, and by the next hour those that are left cost more.
    for _ in 0..8 {
        city.buy(FINN, MILL, BREAD, 1).run(4);
    }
    city.run(60);
    assert_eq!(city.held(MILL, BREAD), 3);
    assert!(price_of(&city, MILL, BREAD) > asked);
}

#[test]
fn one_household_has_one_purse_and_one_larder() {
    // Tilly takes a loaf of her own; Gwen, whose purse is empty, buys out of the house's.
    let mut pkg = at_the_mill(&[ERIN, GWEN, 2063]);
    purse(&mut pkg, GWEN, 0);
    let mut city = City::from(pkg);
    city.run(2);
    let (house, mill) = (city.coin(HOUSE), city.coin(MILL));
    city.pick_of(2063, MILL, BREAD, 1).run(4);
    assert_eq!(city.held(MILL, BREAD), 11);
    assert_eq!(city.coin(MILL), mill, "it was hers");
    assert!(!took_from_the_mill(&city, 2063));
    city.buy(GWEN, MILL, BREAD, 1).run(4);
    assert_eq!(city.coin(HOUSE), house - 5);
    assert_eq!(city.coin(MILL), mill + 5);
}

#[test]
fn a_loaf_not_paid_for_is_a_theft_to_whoever_sees_it() {
    let mut city = City::from(at_the_mill(&[FINN, MILLER]));
    city.run(4);
    let (his, theirs) = (city.coin(FINN), city.coin(MILL));
    city.pick_of(FINN, MILL, BREAD, 1).run(6);
    assert_eq!(city.held(MILL, BREAD), 11);
    assert_eq!((city.coin(FINN), city.coin(MILL)), (his, theirs));
    assert!(took_from_the_mill(&city, FINN));
    assert!(remembers_a_theft(&city, MILLER, FINN), "Amos saw it");
    assert!(remembers_a_theft(&city, FINN, FINN), "and Finn knows it");
}

#[test]
fn what_is_brought_to_the_towns_store_is_paid_for() {
    // Finn, who holds no post, puts down Bob's iron in the forge cabin; the town pays him for it.
    let mut pkg = nobody_decides(60);
    stock(&mut pkg, MILL, ORE, 3);
    bring(&mut pkg, &[FINN], MILL);
    let mut city = City::from(pkg);
    let before: Vec<_> = city.store().entities_with(physical::schema::MADE_OF);
    city.run(2);
    city.pick_of(FINN, MILL, ORE, 3).run(4);
    let made = city.store().entities_with(physical::schema::MADE_OF);
    let ore: Vec<u64> = made
        .into_iter()
        .filter(|t| !before.contains(t))
        .map(|t| t.raw())
        .collect();
    assert_eq!(ore.len(), 3);
    city.go(FINN, CABIN, 140);
    city.run_until(900, |c| c.room_of(FINN) == CABIN && !c.travelling(FINN));
    let (his, theirs) = (city.coin(FINN), city.coin(TOWN));
    let asked = price_of(&city, CABIN, ORE);
    for lump in &ore {
        city.drop_(FINN, *lump);
    }
    city.run(4);
    assert_eq!(city.held(CABIN, ORE), 3);
    let paid = city.coin(FINN) - his;
    assert_eq!(
        paid,
        3 * asked * 80 / 100,
        "four fifths of what it sells for"
    );
    assert_eq!(theirs - city.coin(TOWN), paid);
}

#[test]
fn one_may_sell_and_buy_the_same_thing_at_once() {
    // Finn puts his loaf back on the shelf as he takes another. Before, a world where the two were
    // settled in one tick stopped dead.
    for apart in -3..4_i64 {
        let mut city = City::from(at_the_mill(&[FINN]));
        let before: Vec<_> = city.store().entities_with(physical::schema::MADE_OF);
        city.run(2);
        city.buy(FINN, MILL, BREAD, 1).run(4);
        let made = city.store().entities_with(physical::schema::MADE_OF);
        let loaf = made.into_iter().find(|t| !before.contains(t)).unwrap();
        let coin = city.coin(FINN) + city.coin(MILL);
        let wait = apart.unsigned_abs();
        if apart < 0 {
            city.buy(FINN, MILL, BREAD, 1).run(wait);
            city.drop_(FINN, loaf.raw()).run(6);
        } else {
            city.drop_(FINN, loaf.raw()).run(wait);
            city.buy(FINN, MILL, BREAD, 1).run(6);
        }
        assert_eq!(city.held(MILL, BREAD), 11);
        assert_eq!(city.coin(FINN) + city.coin(MILL), coin);
    }
}

#[test]
fn coin_can_be_given_to_anyone_but_no_more_than_one_has() {
    let mut city = City::from(at_the_mill(&[FINN]));
    city.pay(FINN, DAVE, 25).run(4);
    assert_eq!((city.coin(FINN), city.coin(DAVE)), (35, 65));
    city.pay(FINN, DAVE, 500).run(4);
    assert_eq!((city.coin(FINN), city.coin(DAVE)), (0, 100));
}

/// Dave alone in the mill among twelve loaves, hungry, with `coin` and so much `honor`: what he has
/// after six hours, whether he took any without paying, and how many loaves are left.
fn a_hungry_dave(coin: i64, honor: i64, hunger: i64, sheaves: i64) -> (i64, bool, i64) {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|m| m.0 == DAVE);
    pkg.motives = vec![(DAVE, vec![(MOTIVE_HONOR, honor)])];
    pkg.style.clear();
    pkg.likes.clear();
    pkg.knows.retain(|(who, _)| *who != DAVE);
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
    pkg.living_rules.as_mut().unwrap().hunger_per_hour = hunger;
    stock(&mut pkg, MILL, BREAD, 12);
    bring(&mut pkg, &[DAVE], MILL);
    purse(&mut pkg, DAVE, coin);
    stock(&mut pkg, MILL, WHEAT, sheaves);
    let mut city = City::from(pkg);
    city.run(6 * 60);
    let took = took_from_the_mill(&city, DAVE);
    (city.coin(DAVE), took, city.held(MILL, BREAD))
}

#[test]
fn the_hungry_buy_if_they_can_and_steal_if_they_must() {
    let (left, took, loaves) = a_hungry_dave(40, 50, 1_200, 0);
    assert!(left < 40 && !took && loaves < 12, "{left} coin, {loaves}");
    let (_, took, loaves) = a_hungry_dave(0, 95, 1_000, 0);
    assert!(
        !took && loaves == 12,
        "with nothing, the scrupulous go without"
    );
    let (_, took, loaves) = a_hungry_dave(0, 10, 1_500, 0);
    assert!(took && loaves < 12, "and others do not");
    // Nor does it help the hungry that there is wheat there they can pay for (Amendment A-76): no
    // one eats it, and the loaves are as far beyond their purse as they were.
    let (_, took, loaves) = a_hungry_dave(1, 10, 1_500, 30);
    assert!(took && loaves < 12, "wheat is no meal: {loaves} loaves");
}

#[test]
fn whoever_looks_at_a_store_learns_what_things_cost_there() {
    let mut city = City::from(at_the_mill(&[FINN]));
    city.run(4);
    let seen = city
        .store()
        .read_all(FactKey::pair(e(FINN), BELIEF_HELD, e(MILL)));
    let bread = seen.iter().filter_map(|f| f.value.as_vec3());
    assert!(bread.into_iter().any(|held| held == [BREAD as i64, 12, 5]));
}

#[test]
fn what_the_dead_had_goes_to_their_nearest() {
    // Bob strikes Alice down. Finn is her kin here: her coin is his, and the lamp that was hers.
    let mut pkg = nobody_decides(60);
    pkg.kin = vec![(ALICE, FINN, 5_000)];
    pkg.owners.retain(|(thing, _)| *thing != LAMP);
    pkg.owners.push((LAMP, ALICE));
    bring(&mut pkg, &[ALICE, BOB], MILL);
    let mut city = City::from(pkg);
    let (hers, his) = (city.coin(ALICE), city.coin(FINN));
    for _ in 0..90 {
        city.strike(BOB, ALICE);
        city.run(1);
    }
    assert_eq!(city.int(ALICE, HEALTH), Some(0));
    city.run(61);
    assert_eq!((city.coin(ALICE), city.coin(FINN)), (0, his + hers));
    assert_eq!(city.read(LAMP, OWNER), Some(Value::Entity(e(FINN))));
}

/// What the town gives Dave, who has nothing, when Osric heads it with these dials.
fn relief_under(kindness: i64) -> (i64, i64) {
    let mut pkg = nobody_decides(600);
    pkg.trade_rules.as_mut().unwrap().dues_days = 1;
    let dials = vec![(MOTIVE_KINDNESS, kindness), (MOTIVE_COMPASSION, kindness)];
    pkg.motives = vec![(STEWARD, dials)];
    purse(&mut pkg, DAVE, 0);
    purse(&mut pkg, FARMER, 1_150);
    let mut city = City::from(pkg);
    city.run(145);
    let relief = FactKey::pair(e(DAVE), RELIEF, e(TOWN));
    let relief = city.store().read(relief).and_then(|f| f.value.as_int());
    assert_eq!(city.coin(DAVE), relief.unwrap_or(0));
    (relief.unwrap_or(0), 1_150 - city.coin(FARMER))
}

#[test]
fn a_town_takes_from_those_with_plenty_and_helps_those_with_nothing() {
    let (kind, dues) = relief_under(90);
    let (hard, _) = relief_under(10);
    assert_eq!(dues, 250, "a quarter of what the farmer has over the line");
    assert!(kind > hard && hard > 0, "{kind} under a kind head, {hard}");
}
