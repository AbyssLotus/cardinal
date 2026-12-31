//! History with causes (Amendments A-55, A-56): every change that follows from another names it, a
//! history keeps what is worth keeping with all that led to it, and the world's own names tell it.

use kernel::events::ChronicleEntry;
use kernel::fact::{FactKey, FactType};
use kernel::store::RealityStore;
use narrator::lines::{Weight, IGNORED, LINES};
use narrator::{Narrator, Notable};
use observe::History;
use physical::schema::{ACT_CONSUME, ACT_TAKE, CONSUMED, CONTAINED_IN};
use reference::id::*;
use reference::{e, package, with_tick_seconds, without_minds, City};

/// The first change of `fact` of `who` for `why`.
fn change<'a>(city: &'a City, who: u64, fact: FactType, why: &str) -> &'a ChronicleEntry {
    city.chronicle
        .iter()
        .find(|c| c.subject() == e(who) && c.fact_type() == fact && c.cause().event() == why)
        .unwrap_or_else(|| panic!("{} never changed for {why}", fact.name()))
}

/// The entry a change followed from.
fn led_to<'a>(city: &'a City, from: &ChronicleEntry) -> Vec<&'a ChronicleEntry> {
    from.because()
        .filter_map(|at| city.chronicle.iter().find(|c| c.event() == at))
        .collect()
}

/// Ashford told for `days` at five minutes a tick: every line, in order.
fn told(days: u64, least: Weight) -> (Vec<String>, City) {
    let pkg = with_tick_seconds(300);
    let (names, tick_ms) = (pkg.names.clone(), pkg.clock.tick_ms);
    let mut city = City::from(pkg);
    let mut narrator = Narrator::new(names, tick_ms, city.store(), least);
    let mut history = narrator.history();
    let mut lines = Vec::new();
    for _ in 0..days * 288 {
        city.chronicle.clear();
        city.run(1);
        narrator.learn(&city.chronicle);
        for id in history.watch(&city.chronicle) {
            lines.push(narrator.say(history.event(id).unwrap()).unwrap());
        }
    }
    (lines, city)
}

#[test]
fn an_act_follows_from_the_intent_and_the_meal_from_the_act() {
    let mut city = City::from(without_minds(package()));
    city.take(BOB, APPLE);
    city.run(4);
    let taken = change(&city, APPLE, CONTAINED_IN, "taken");
    assert_eq!(taken.value(), Some(kernel::value::Value::Entity(e(BOB))));
    let asked = led_to(&city, taken);
    assert_eq!(asked.len(), 1, "it was taken because Bob meant to take it");
    assert_eq!(asked[0].key(), FactKey::new(e(BOB), ACT_TAKE));
    assert!(asked[0].tick() < taken.tick());

    city.consume(BOB, APPLE);
    city.run(130);
    let ate = change(&city, BOB, living::schema::HUNGER, "ate");
    let meal = led_to(&city, ate);
    assert_eq!(meal[0].key(), FactKey::new(e(BOB), CONSUMED));
    assert_eq!(
        led_to(&city, meal[0])[0].key(),
        FactKey::new(e(BOB), ACT_CONSUME)
    );
}

#[test]
fn a_death_can_be_walked_back_to_what_led_to_it() {
    // Out on Highmoor in the winter, with nothing on and nowhere to go, Hal freezes.
    let mut pkg = without_minds(with_tick_seconds(60));
    for r in pkg.regions.iter_mut() {
        r.temperature_centi_c = -1500;
    }
    let (names, tick_ms) = (pkg.names.clone(), pkg.clock.tick_ms);
    let mut city = City::from(pkg);
    let mut narrator = Narrator::new(names, tick_ms, city.store(), Weight::Great);
    let mut history = narrator.history();
    let mut died = None;
    for _ in 0..3 * 1440 {
        city.chronicle.clear();
        city.run(1);
        narrator.learn(&city.chronicle);
        for id in history.watch(&city.chronicle) {
            let event = history.event(id).unwrap();
            if event.subject() == e(HAL) {
                died = Some(event.clone());
            }
        }
        if died.is_some() {
            break;
        }
    }
    let died = died.expect("no one lasts three days of that");
    assert_eq!(narrator.say(&died).unwrap(), "Hal froze to death");
    let cause = history.because(&died).next().expect("something led to it");
    assert_eq!(cause.key, FactKey::new(e(HAL), living::schema::BODY_HEAT));
}

#[test]
fn a_meal_bought_can_be_walked_back_to_the_hunger_it_was_bought_for() {
    // So can one that was stolen: both start with a hand in the store (Amendment A-68).
    let pkg = with_tick_seconds(300);
    let (names, tick_ms) = (pkg.names.clone(), pkg.clock.tick_ms);
    let mut city = City::from(pkg);
    let mut narrator = Narrator::new(names, tick_ms, city.store(), Weight::Everyday);
    let mut history = narrator.history();
    let mut meals = Vec::new();
    for _ in 0..288 {
        city.chronicle.clear();
        city.run(1);
        narrator.learn(&city.chronicle);
        for id in history.watch(&city.chronicle) {
            let event = history.event(id).unwrap();
            if narrator.say(event).unwrap().contains(" bought ") {
                let why = narrator.why(&history, event, 1);
                let because = why.iter().map(|(_, id)| history.event(*id).unwrap());
                meals.push(
                    because
                        .map(|e| narrator.say(e).unwrap())
                        .collect::<Vec<_>>(),
                );
            }
        }
    }
    // What is bought for the work one took on, or for whoever asked for it, is no meal, and says so.
    let other = ["set to work", "set out to bring"];
    meals.retain(|why| !why.iter().any(|w| other.iter().any(|o| w.contains(o))));
    assert!(!meals.is_empty(), "someone bought something to eat");
    for why in meals {
        assert!(why.iter().any(|w| w.contains("was hungry")), "{why:?}");
    }
}

#[test]
fn a_history_keeps_what_led_to_what_it_keeps_and_lets_the_rest_go() {
    let pkg = with_tick_seconds(300);
    let names = pkg.names.clone();
    let mut city = City::from(pkg);
    let mut narrator = Narrator::new(names, 300_000, city.store(), Weight::Great);
    let mut history: History<Notable> = narrator.history();
    let mut read = 0;
    for _ in 0..6 * 288 {
        city.chronicle.clear();
        city.run(1);
        read += city.chronicle.len();
        narrator.learn(&city.chronicle);
        history.watch(&city.chronicle);
    }
    history.let_go();
    assert!(history.len() * 4 < read, "{} of {read}", history.len());
    let love = history
        .kept()
        .find(|k| k.cause == "fell_in_love")
        .expect("someone falls in love within the week");
    // Each of them said so, and for being fond of the other (Amendment A-109).
    let why = narrator.why(&history, love, 4);
    let why: Vec<String> = why
        .into_iter()
        .map(|(_, id)| narrator.say(history.event(id).unwrap()).unwrap())
        .collect();
    // Whichever way that last went: by being together, or by having been apart.
    let fond = |s: &&String| {
        s.contains(" had grown fond of ")
            || s.contains(" for a while") && s.contains(" had not been with ")
    };
    assert_eq!(why.iter().filter(fond).count(), 2, "both ways: {why:?}");
}

#[test]
fn telling_a_world_is_the_same_every_time_and_changes_nothing() {
    let (first, watched) = told(2, Weight::Everyday);
    let (again, _) = told(2, Weight::Everyday);
    assert!(first.len() > 100);
    assert_eq!(first, again);
    let mut alone = City::from(with_tick_seconds(300));
    alone.run(2 * 288);
    assert_eq!(alone.store().state_hash(), watched.store().state_hash());
    // Everyone and everything told of has a name, or is made of something that has.
    let nameless: Vec<&String> = first.iter().filter(|l| l.contains('#')).collect();
    assert!(nameless.is_empty(), "{nameless:?}");
}

#[test]
fn everyone_in_ashford_has_a_name() {
    let pkg = package();
    let mut given = std::collections::BTreeSet::new();
    let people = pkg.organisms.iter().map(|o| o.id);
    for who in people.chain(pkg.residents.iter().map(|r| r.id)) {
        let name = pkg
            .names
            .of(e(who))
            .unwrap_or_else(|| panic!("{who} has no name"));
        assert!(given.insert(name.to_string()), "two are called {name}");
    }
    // Those who share a home share a family name; those the world names keep theirs.
    let family = |who: u64| {
        pkg.names
            .of(e(who))
            .unwrap()
            .split(' ')
            .nth(1)
            .unwrap()
            .to_string()
    };
    assert_eq!(family(5001), family(5002));
    assert_ne!(family(5001), family(5003));
    assert_eq!(pkg.names.of(e(ALICE)), Some("Alice"));
    assert_eq!(pkg.names.find("bram"), Some(e(VILLAGER)));
}

#[test]
fn every_sentence_is_about_a_fact_someone_owns() {
    let city = City::new();
    let owned = |fact: &'static str| {
        let fact = FactType::new(fact);
        city.domains().iter().any(|d| d.owns(fact))
    };
    for fact in LINES.iter().map(|l| l.fact).chain(IGNORED.iter().copied()) {
        assert!(owned(fact), "no domain owns {fact}");
    }
}
