//! Long runs (Amendments A-53, A-54): the same world on any number of workers, nothing left of what
//! is used up, and minds that forget what no longer matters to them.

use information::schema::{
    AFFECTION, HEARD, LEADS_TO, MADE_OF as BELIEF_MADE_OF, OWNER, PLACE_OF, TALE,
};
use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use minds::schema::{ASKED_FOR, DUTY, GAVE_UP_ON, JUDGED, TOLD};
use physical::schema::{BODY_SIZE, CONTAINED_IN, MADE_OF};
use reference::id::*;
use reference::{e, package, with_tick_seconds, without_minds, City};

/// Whether `who` holds any belief about where `thing` is.
fn recalls(city: &City, who: u64, thing: u64) -> bool {
    city.store()
        .read(FactKey::pair(e(who), PLACE_OF, e(thing)))
        .is_some()
}

#[test]
fn the_world_does_not_depend_on_how_many_workers_run_it() {
    let run = |workers: usize| {
        kernel::shard::set_workers(workers);
        let mut city = City::from(with_tick_seconds(120));
        city.run(12 * 30);
        (city.store().state_hash(), city.chronicle)
    };
    use kernel::store::RealityStore;
    let alone = run(1);
    for workers in [2, 7] {
        let shared = run(workers);
        assert_eq!(alone.0, shared.0, "{workers} workers");
        assert!(alone.1 == shared.1, "the same events, in the same order");
    }
}

#[test]
fn what_is_eaten_leaves_nothing_once_it_is_done_with() {
    let mut pkg = without_minds(package());
    // A second apple for Bob, beside the first.
    let apple = pkg
        .positions
        .iter()
        .find(|p| p.entity_id == APPLE)
        .cloned()
        .unwrap();
    let mut other = apple.clone();
    other.entity_id = CRATE_APPLE;
    pkg.positions.retain(|p| p.entity_id != CRATE_APPLE);
    pkg.positions.push(other);
    let container = pkg
        .containment
        .iter()
        .find(|c| c.child_id == APPLE)
        .unwrap()
        .parent_id;
    pkg.containment
        .iter_mut()
        .find(|c| c.child_id == CRATE_APPLE)
        .unwrap()
        .parent_id = container;
    let mut city = City::from(pkg);
    for thing in [APPLE, CRATE_APPLE] {
        city.take(BOB, thing);
        city.run(2);
        assert_eq!(city.room_of(thing), BOB);
        city.consume(BOB, thing);
        city.run(3);
    }
    // The last thing he ate can still be judged; the one before it is gone without a trace.
    assert!(city.read(CRATE_APPLE, MADE_OF).is_some());
    assert_eq!(city.store().facts_of(e(APPLE)), vec![]);
    use kernel::store::RealityStore;
}

#[test]
fn a_thing_long_unseen_is_forgotten_but_not_the_way_home_nor_a_friend() {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.clear();
    pkg.routines.clear();
    pkg.memory_rules.as_mut().unwrap().remember_days = 1;
    let mut city = City::from(pkg);
    // By daylight Finn looks about the yard, with Gwen in it, and the kitchen, and goes down to the
    // cellar for good.
    city.run(12 * 60);
    city.open(FINN, DOOR_OUT);
    city.go(FINN, KITCHEN, 140);
    city.run(30);
    assert_eq!(city.room_of(FINN), KITCHEN);
    assert!(recalls(&city, FINN, LAMP), "he saw the lamp");
    let fond = city
        .store()
        .read(FactKey::pair(e(FINN), AFFECTION, e(GWEN)))
        .is_some();
    city.go(FINN, CELLAR, 140);
    city.run(20);
    assert_eq!(city.room_of(FINN), CELLAR);
    city.run(16 * 60);
    assert!(
        recalls(&city, FINN, LAMP),
        "within the day, he remembers it"
    );
    city.run(12 * 60);
    assert!(!recalls(&city, FINN, LAMP), "a day on, it is gone");
    assert!(city
        .store()
        .read_all(FactKey::pair(e(FINN), BELIEF_MADE_OF, e(LAMP)))
        .is_empty());
    // His map is whole, and so is what he feels.
    assert!(recalls(&city, FINN, KITCHEN));
    assert!(city
        .store()
        .read(FactKey::pair(e(FINN), LEADS_TO, e(DOOR_IN)))
        .is_some());
    if fond {
        assert!(recalls(&city, FINN, GWEN), "one does not forget a friend");
    }
}

#[test]
fn what_is_ones_own_is_remembered() {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.clear();
    pkg.routines.clear();
    pkg.memory_rules.as_mut().unwrap().remember_days = 1;
    pkg.owners.retain(|(thing, _)| *thing != LAMP);
    pkg.owners.push((LAMP, FINN));
    let mut city = City::from(pkg);
    city.run(12 * 60);
    city.open(FINN, DOOR_OUT);
    city.go(FINN, KITCHEN, 140);
    city.run(30);
    city.go(FINN, CELLAR, 140);
    city.run(30 * 60);
    assert!(
        recalls(&city, FINN, LAMP),
        "his lamp, he knows where he left it"
    );
    assert_eq!(
        city.store()
            .read(FactKey::pair(e(FINN), OWNER, e(LAMP)))
            .map(|f| f.value),
        Some(Value::Entity(e(FINN)))
    );
}

#[test]
fn a_city_left_to_itself_does_not_grow_without_end() {
    // There is more to tell of in an eventful week than in a quiet one, so the fortieth day is
    // compared with the sixtieth: day five with day ten could not tell a busy week from a leak. It takes
    // people a month and more to make up their minds about each other (Amendment A-125).
    let mut city = City::from(with_tick_seconds(600));
    let day = 144;
    // What people come to know of a world that lasts, and have told each other of it, is not counted:
    // that goes on growing until they know it all, for some hundred days (Amendment A-86). Nor are the
    // tales themselves: those that concern someone last a season.
    let counted = |city: &City| {
        let store = city.store();
        let knowledge = information::schema::OWNED.iter();
        let knowledge = knowledge.filter(|f| {
            ["info.belief.", "info.tale."]
                .iter()
                .any(|s| f.name().starts_with(s))
        });
        let known = knowledge.chain([&HEARD, &TOLD]).map(|fact| {
            let minds = store.entities_with(*fact).into_iter();
            minds
                .map(|m| {
                    store.read_about(m, *fact).len() + store.read_all(FactKey::new(m, *fact)).len()
                })
                .sum::<usize>()
        });
        store.len() - known.sum::<usize>()
    };
    city.run(40 * day);
    let (facts, sizes) = (counted(&city), city.store().entities_with(BODY_SIZE).len());
    city.run(20 * day);
    let (later, later_sizes) = (counted(&city), city.store().entities_with(BODY_SIZE).len());
    assert!(later < facts * 11 / 10, "{facts} facts, then {later}");
    // And what they know is of things that are there.
    let gone = |city: &City| {
        let store = city.store();
        let minds = store.entities_with(PLACE_OF).into_iter();
        let places = minds.flat_map(|m| store.read_about(m, PLACE_OF));
        let there = |e| store.read(FactKey::new(e, CONTAINED_IN)).is_some();
        places.filter(|(what, _)| !there(*what)).count()
    };
    let gone = gone(&city);
    assert!(gone < 100, "{gone} places of things that are no more");
    assert!(
        later_sizes < sizes + 30,
        "{sizes} things, then {later_sizes}: what is used up is gone"
    );
    // Nor does what each has given up on, or a head has judged (Amendment A-86): just after a head
    // has sat, at ten in the morning of every seventh day, there is nothing judged but what they
    // remember.
    city.run(3 * day + 10 * 6 + 2);
    let store = city.store();
    let minds = store.entities_with(GAVE_UP_ON).into_iter();
    let given_up: usize = minds.map(|m| store.read_about(m, GAVE_UP_ON).len()).sum();
    assert!(given_up < 100, "{given_up} given up on");
    let asked = [ASKED_FOR, DUTY].map(|fact| {
        let minds = store.entities_with(fact).into_iter();
        let old = |f: &kernel::fact::Fact| store.tick() - f.provenance.tick > 3 * day;
        minds
            .flat_map(|m| store.read_about(m, fact))
            .filter(|(_, f)| old(f))
            .count()
    });
    assert!(
        asked.iter().all(|n| *n < 20),
        "{asked:?} asked and answered days ago"
    );
    let mut judged = 0;
    for head in store.entities_with(JUDGED) {
        for (tale, _) in store.read_about(head, JUDGED) {
            let remembered = store.read(FactKey::pair(head, TALE, tale)).is_some();
            judged += usize::from(!remembered);
        }
    }
    assert!(judged <= 1, "{judged} judged, and forgotten");
}
