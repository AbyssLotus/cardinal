//! Needs summed, and who weighs them how (Amendment A-51; `docs/audits/needs-matrix.md` D2): a
//! choice scores every need it meets, not one; the trace keeps every part; motives weigh needs
//! differently for different people; going somewhere colder while cold counts against it, so a
//! chilled miner no longer turns back and forth; and mending is worth as much as the damage. And
//! needs that build (Amendment A-52): hunger felt early and growing, so people eat by day, and
//! tiredness that holds a sleeper down.

use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use minds::schema::{
    GOAL, MOTIVE_COMFORT, MOTIVE_INDUSTRY, PARTS, REASON, REASON_HUNGER, REASON_REPAIR,
    REASON_WARMTH, REASON_WORK,
};
use physical::schema::INTEGRITY;
use reference::id::*;
use reference::{e, with_tick_seconds, City};

const MINUTE: u64 = 1; // minute ticks
const HOUR: u64 = 60 * MINUTE;
const JORY: u64 = 2080;

/// Ashford at minute ticks on a still day, adjusted by `change`.
fn ashford(change: impl FnOnce(&mut packages::WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.physical_rules.temperature_variability_centi_c = 0;
    change(&mut pkg);
    City::from(pkg)
}

fn region_at(pkg: &mut packages::WorldPackage, region: u64, centi_c: i64) {
    pkg.regions
        .iter_mut()
        .find(|r| r.id == region)
        .unwrap()
        .temperature_centi_c = centi_c;
}

/// The needs `who`'s goal meets, by reason, as the trace keeps them.
fn parts(city: &City, who: u64) -> Vec<(i64, i64)> {
    let mut parts: Vec<(i64, i64)> = city
        .store()
        .read_all(FactKey::new(e(who), PARTS))
        .into_iter()
        .filter_map(|f| f.value.as_vec3().map(|[r, p, _]| (r, p)))
        .collect();
    parts.sort_unstable();
    parts
}

/// Finn on the doorstep on a cold night, chilled a degree below the cold line and hungry, with
/// apples on the tree beside him and apples in the warm kitchen, one door away; his comfort as
/// given. The first goal he chooses.
fn finn_hungry_in_the_cold(comfort: i64) -> (u64, i64, Vec<(i64, i64)>) {
    let mut city = ashford(|p| {
        region_at(p, VALE, 0);
        p.hunger.push((FINN, 7_000));
        for o in &mut p.organisms {
            if o.id == FINN {
                o.body_heat_centi_c = 2_200;
            }
        }
        for (store, held) in &mut p.stores {
            if *store == KITCHEN {
                *held = vec![(APPLE_STUFF, 6)];
            }
        }
        p.motives.push((FINN, vec![(MOTIVE_COMFORT, comfort)]));
    });
    for _ in 0..4 * HOUR {
        city.run(1);
        if let Some(Value::Entity(goal)) = city.read(FINN, GOAL) {
            let reason = city.int(FINN, REASON).unwrap();
            return (goal.raw(), reason, parts(&city, FINN));
        }
    }
    panic!("Finn chose nothing");
}

#[test]
fn a_cold_hungry_man_eats_where_it_is_warm() {
    // The tree is right here, and its apples as good; but the kitchen, a door away, is warm. The
    // kitchen wins on both: hunger leads, and warmth is part of it.
    let (goal, reason, parts) = finn_hungry_in_the_cold(50);
    assert_eq!(goal, KITCHEN, "{parts:?}");
    assert_eq!(reason, REASON_HUNGER);
    let reasons: Vec<i64> = parts.iter().map(|(r, _)| *r).collect();
    assert!(reasons.contains(&REASON_HUNGER) && reasons.contains(&REASON_WARMTH));
}

#[test]
fn one_who_does_not_mind_the_cold_eats_at_the_tree() {
    // The same night, the same hunger; but Finn's comfort counts for nothing: the nearer apples.
    let (goal, reason, parts) = finn_hungry_in_the_cold(0);
    assert_eq!(goal, TREE, "{parts:?}");
    assert_eq!(reason, REASON_HUNGER);
}

/// How many of the first `hours` hours of Carol's working day she spends at her work, with her
/// industry as given.
fn carol_at_work(industry: i64, hours: u64) -> u64 {
    let mut city = ashford(|p| {
        p.motives.push((CAROL, vec![(MOTIVE_INDUSTRY, industry)]));
        p.hunger.retain(|(who, _)| *who != CAROL);
        if let Some(rules) = p.living_rules.as_mut() {
            rules.hunger_per_hour = 0;
        }
    });
    city.run(6 * HOUR);
    let mut working = 0;
    for _ in 0..hours * HOUR {
        city.run(1);
        working += u64::from(city.int(CAROL, REASON) == Some(REASON_WORK));
    }
    working
}

#[test]
fn work_calls_the_industrious_and_not_the_idle() {
    // Carol keeps the orchard round. Ordinary, she fills the kitchen's apples once she has warmed
    // up from the night; with no industry at all, nothing calls her to it.
    let ordinary = carol_at_work(50, 8);
    let idle = carol_at_work(0, 8);
    assert!(ordinary >= 20, "ordinary Carol worked {ordinary} minutes");
    assert_eq!(idle, 0, "idle Carol worked {idle} minutes");
}

/// Jory's working day, seven to five, at the seam in a gallery as cold as rock, 11 °C: how many
/// times he chose to go to work or to warm up, and how many minutes he spent at the seam working.
fn jory_in_the_cold() -> (usize, u64) {
    let mut city = ashford(|p| {
        region_at(p, GALLERY_DEEP, 1_100);
        // Nothing but the cold and the work pull at him: not the iron he likes.
        p.likes.retain(|l| l.0 != JORY);
        if let Some(living) = p.living_rules.as_mut() {
            living.hunger_per_hour = 0;
        }
    });
    city.run(7 * HOUR);
    let seen = city.chronicle.len();
    let mut at_the_seam = 0;
    for _ in 0..10 * HOUR {
        city.run(1);
        at_the_seam += u64::from(
            city.room_of(JORY) == GALLERY_DEEP && city.int(JORY, REASON) == Some(REASON_WORK),
        );
    }
    let chosen = city.chronicle[seen..]
        .iter()
        .filter(|c| c.subject() == e(JORY) && c.fact_type() == REASON)
        .filter(|c| matches!(c.cause().event(), "cold" | "work"))
        .count();
    (chosen, at_the_seam)
}

#[test]
fn a_cold_miner_no_longer_turns_back_and_forth() {
    // A-47 left this open: at 11 °C, warmth outside outweighed the seam, and outside, the seam
    // outweighed warmth at once — about fifteen turns an hour. Now going back into the cold while
    // still chilled counts against it, as much as the warmth that drew him out: he goes back once
    // he has warmed enough, and works.
    let (chosen, at_the_seam) = jory_in_the_cold();
    assert!(chosen <= 20, "{chosen} choices in a ten-hour day");
    assert!(at_the_seam >= 60, "{at_the_seam} minutes at the seam");
}

/// Knocks `amount` of integrity out of the crate at the first tick.
struct Knock(i64);

const KNOCK_WRITES: &[FactType] = &[INTEGRITY];

impl System for Knock {
    fn id(&self) -> SystemId {
        SystemId::new("test.knock")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        KNOCK_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        if ctx.tick() != 1 {
            return Vec::new();
        }
        vec![Proposal::new(
            self.id(),
            FactKey::new(e(CRATE), INTEGRITY),
            ctx.basis_tick(),
            Change::Delta(-self.0),
            Cause::new("knocked"),
        )]
    }
}

/// What mending the crate is worth to Carol, who owns it and has no job to call her elsewhere, as
/// her trace shows it when she sets out to mend it, the crate damaged by `damage` hundredths of a
/// percent.
fn what_mending_is_worth(damage: i64) -> i64 {
    let mut city = ashford(|p| {
        p.owners.push((CRATE, CAROL));
        p.roles.retain(|(who, _)| *who != CAROL);
        // Whatever mood she is in (Amendment A-101).
        p.spirit_rules = None;
        if let Some(living) = p.living_rules.as_mut() {
            living.hunger_per_hour = 0;
        }
    });
    city.attach(Box::new(Knock(damage)));
    for _ in 0..18 * HOUR {
        city.run(1);
        if city.int(CAROL, REASON) == Some(REASON_REPAIR) {
            return parts(&city, CAROL)
                .into_iter()
                .find(|(r, _)| *r == REASON_REPAIR)
                .map_or(0, |(_, p)| p);
        }
    }
    panic!("Carol never set out to mend it");
}

#[test]
fn mending_is_worth_as_much_as_the_damage() {
    // Ashford's mending is worth 280, from 5% worn: half of that at the least damage worth
    // mending, rising to all of it at twice that. Six percent off is worth 60% of it; half
    // smashed, all of it. So a scratch waits behind the orchard round (250), and a smashed crate
    // does not.
    assert_eq!(what_mending_is_worth(600), 168);
    assert_eq!(what_mending_is_worth(5_000), 280);
}

/// The minutes of the day `who` ate at, Ashford left to itself for one day at minute ticks.
fn meals_of(who: &[u64]) -> Vec<Vec<u64>> {
    // Nobody takes up a post, which would keep them at it (Amendment A-65).
    let mut city = ashford(|p| p.post_rules = None);
    let mut eaten: Vec<Vec<u64>> = vec![Vec::new(); who.len()];
    let mut seen = 0;
    for minute in 1..=24 * HOUR {
        city.run(1);
        for c in &city.chronicle[seen..] {
            if c.fact_type() == physical::schema::CONSUMED {
                if let Some(i) = who.iter().position(|w| e(*w) == c.subject()) {
                    eaten[i].push(minute);
                }
            }
        }
        seen = city.chronicle.len();
    }
    eaten
}

#[test]
fn people_eat_by_day_and_sleep_through_the_night() {
    // Hunger is felt from 15% and grows, a meal fills one past not hungry, and each meal is worth
    // what it relieves. Before, hunger pulled only past 40%, and everyone ate once, after eight at
    // night. Now they eat in the morning, and a little hunger in the small hours does not get a
    // sleeper up.
    let who = [ALICE, BOB, ERIN, FINN];
    for (w, meals) in who.iter().zip(meals_of(&who)) {
        assert!(!meals.is_empty(), "{w} never ate");
        assert!(meals[0] < 12 * HOUR, "{w} first ate at minute {}", meals[0]);
        assert!(
            meals.iter().all(|m| !(HOUR..5 * HOUR).contains(m)),
            "{w} got up in the night to eat: {meals:?}"
        );
    }
}

/// Those of the town, the Hill and the farms who eat what they go and get.
const HUNGRY: [u64; 18] = [
    2001, 2002, 2003, 2011, 2030, 2060, 2061, 2062, 2063, 2070, 2080, 2081, 2082, 2084, 4102, 4104,
    4105, 4107,
];

/// Ashford fifteen degrees colder than its spring, everybody in [`HUNGRY`] two thirds starved.
fn frost() -> City {
    let mut pkg = with_tick_seconds(300);
    for region in &mut pkg.regions {
        region.temperature_centi_c -= 1_500;
    }
    pkg.hunger.retain(|(who, _)| !HUNGRY.contains(who));
    pkg.hunger.extend(HUNGRY.map(|who| (who, 6_500)));
    City::from(pkg)
}

#[test]
fn the_hungry_in_a_frost_do_not_swing_between_food_and_warmth() {
    // Cold and hunger are weighed on one scale (Amendment A-73). Those who set out to eat eat, and
    // then get warm; they used to turn back for warmth on the way, and set out again once warm.
    let mut city = frost();
    let mut last = std::collections::BTreeMap::new();
    let mut turns = 0;
    for _ in 0..2 * 288 {
        let from = city.chronicle.len();
        city.run(1);
        for c in &city.chronicle[from..] {
            let why = c.cause().event().to_string();
            if c.fact_type() == GOAL
                && matches!(c.change(), Change::Set(_))
                && HUNGRY.contains(&c.subject().raw())
                && ["cold", "hungry"].contains(&why.as_str())
            {
                let before = last.insert(c.subject(), why.clone());
                turns += u32::from(before.is_some_and(|b| b != why));
            }
        }
    }
    assert!(turns <= 70, "{turns} turns");
}

#[test]
fn good_company_does_not_keep_one_from_the_food_beside_one() {
    // Finn, by the apple tree with Erin, is lonely to the bone and glad of her; and he grows
    // hungry. What her company is worth to him he has while he eats there too (Amendment A-73): it
    // does not hold him back from the apples beside them until he is all but starved.
    let mut city = ashford(|p| {
        p.minds.retain(|(who, _)| [FINN, ERIN].contains(who));
        p.hunger.retain(|(who, _)| ![FINN, ERIN].contains(who));
        p.living_rules.as_mut().unwrap().hunger_per_hour = 2_000;
        let company = p.company_rules.as_mut().unwrap();
        company.rise_per_day = 24 * 40_000;
        company.ease_per_hour = -40_000; // and talk settles none of it
    });
    let ate = |city: &City| {
        let now = city.chronicle.iter().rev();
        now.take_while(|c| c.tick() == city.tick)
            .any(|c| c.subject() == e(FINN) && c.cause().event() == "ate")
    };
    while !ate(&city) && city.tick < 6 * HOUR {
        city.run(1);
    }
    assert_eq!(city.room_of(FINN), city.room_of(ERIN));
    // A fifth of the way to starving every hour: hungry within the first.
    assert!(city.tick < 2 * HOUR, "ate after {} minutes", city.tick);
}

#[test]
fn one_who_finds_no_way_to_a_place_leaves_be_what_is_there() {
    // Lena, on the ridgeline, hungry, thinks of the bread at the mill; and there is no way down
    // that she can walk. She finds that out, and then she does not set out for a loaf there again
    // the moment she has given up on the last (Amendment A-74), for four hours.
    const LENA: u64 = 2082;
    const MILL: u64 = 604;
    let mut pkg = with_tick_seconds(300);
    pkg.physical_rules.clamber_slope_percent = 0; // nor clamber (Amendment A-75)
    for (_, known) in pkg.knows.iter_mut().filter(|(who, _)| *who == LENA) {
        known.retain(|thing| *thing != 3114); // nor of the bush beside her
    }
    pkg.hunger.retain(|(who, _)| *who != LENA);
    pkg.hunger.push((LENA, 8_000));
    let mut city = City::from(pkg);
    let mut tries = 0;
    for _ in 0..4 * 12 {
        let from = city.chronicle.len();
        city.run(1);
        for c in &city.chronicle[from..] {
            tries += u32::from(
                c.subject() == e(LENA)
                    && c.fact_type() == GOAL
                    && c.cause().event() == "no_way"
                    && matches!(c.change(), Change::Tombstone),
            );
        }
    }
    let no_way_to = FactKey::pair(e(LENA), minds::schema::NO_WAY_TO, e(MILL));
    assert!(city.store().read(no_way_to).is_some(), "she looked for one");
    assert_eq!(tries, 1, "times in four hours");
}
