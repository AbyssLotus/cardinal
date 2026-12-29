//! Long runs (Amendments A-53, A-54): the same world on any number of workers, nothing left of what
//! is used up, and minds that forget what no longer matters to them.

use information::schema::{AFFECTION, LEADS_TO, MADE_OF as BELIEF_MADE_OF, OWNER, PLACE_OF, TALE};
use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use minds::schema::{GAVE_UP_ON, JUDGED};
use physical::schema::{BODY_SIZE, MADE_OF};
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
    // What people tell of each other is let go of in a day here, not weeks. There is more of it in an
    // eventful week than in a quiet one, so a month is compared with the month after: day five with
    // day ten could not tell a busy week from a leak.
    let mut pkg = with_tick_seconds(600);
    let tales = pkg.tale_rules.as_mut().expect("Ashford tells tales");
    (tales.remember_days, tales.concern_days) = (1, 1);
    pkg.judge_rules.as_mut().expect("it judges").court_days = 1;
    let mut city = City::from(pkg);
    let day = 144;
    city.run(30 * day);
    let (facts, sizes) = (
        city.store().len(),
        city.store().entities_with(BODY_SIZE).len(),
    );
    city.run(30 * day);
    let (later, later_sizes) = (
        city.store().len(),
        city.store().entities_with(BODY_SIZE).len(),
    );
    assert!(later < facts * 11 / 10, "{facts} facts, then {later}");
    assert!(
        later_sizes < sizes + 30,
        "{sizes} things, then {later_sizes}: what is used up is gone"
    );
    // Nor does what each has given up on, or a head has judged (Amendment A-86): just after a head
    // has sat, at ten in the morning, there is nothing judged but what they remember.
    city.run(10 * 6 + 2);
    let store = city.store();
    let minds = store.entities_with(GAVE_UP_ON).into_iter();
    let given_up: usize = minds.map(|m| store.read_about(m, GAVE_UP_ON).len()).sum();
    assert!(given_up < 100, "{given_up} given up on");
    let mut judged = 0;
    for head in store.entities_with(JUDGED) {
        for (tale, _) in store.read_about(head, JUDGED) {
            let remembered = store.read(FactKey::pair(head, TALE, tale)).is_some();
            judged += usize::from(!remembered);
        }
    }
    assert!(judged <= 1, "{judged} judged, and forgotten");
}
