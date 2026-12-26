//! Deeds, tales and what is felt about them (Amendments A-59, A-60): what one does to another is
//! seen for what the one who sees it believes it is.

use information::schema::{FELT_ANGER, OWNER, TALE, TALE_BY, TALE_KIND, TALE_OF, TALE_TO};
use information::tales::{DIED, GAVE, KILLED, STRUCK, TOOK};
use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use living::schema::{ANGER, GRATITUDE, GRIEF, GUILT, HEALTH, PRIDE};
use reference::id::*;
use reference::{e, without_minds, City};

/// The tales `who` believes: kind, by, to, of.
type Told = (i64, Option<Value>, Option<Value>, Option<Value>);

fn tales(city: &City, who: u64) -> Vec<Told> {
    let store = city.store();
    let read = |t, fact| store.read(FactKey::new(t, fact)).map(|f| f.value);
    store
        .read_about(e(who), TALE)
        .into_iter()
        .map(|(t, _)| {
            let kind = read(t, TALE_KIND).and_then(|v| v.as_int()).unwrap();
            (kind, read(t, TALE_BY), read(t, TALE_TO), read(t, TALE_OF))
        })
        .collect()
}

fn feels(city: &City, who: u64, fact: kernel::fact::FactType, about: u64) -> bool {
    city.store()
        .read(FactKey::pair(e(who), fact, e(about)))
        .is_some()
}

fn some(who: u64) -> Option<Value> {
    Some(Value::Entity(e(who)))
}

/// Alice, Bob and Erin by Bob's lamp, in the light, with nobody deciding for them.
fn by_the_lamp() -> City {
    let mut pkg = without_minds(reference::with_tick_seconds(60));
    let lamp = pkg.positions.iter().find(|p| p.entity_id == LAMP).unwrap();
    let (x, y) = (lamp.x, lamp.y);
    let room = pkg.containment.iter().find(|c| c.child_id == LAMP);
    let room = room.unwrap().parent_id;
    for (n, who) in [ALICE, BOB, ERIN].into_iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == who);
        body.unwrap().region_id = room;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == who);
        let at = at.unwrap();
        (at.x, at.y) = (x + 60 * (n as i64 - 1), y + 60);
    }
    let mut city = City::from(pkg);
    // To daylight, when everyone can see.
    city.run(11 * 60);
    city
}

#[test]
fn whoever_sees_a_theft_has_a_tale_of_it() {
    let mut city = by_the_lamp();
    city.take(ALICE, LAMP);
    city.run(5);
    let theft = (TOOK, some(ALICE), some(BOB), some(LAMP));
    for who in [ALICE, BOB, ERIN] {
        assert_eq!(tales(&city, who), [theft], "{who} saw it");
    }
    // One tale, believed by three.
    assert_eq!(city.store().entities_with(TALE_KIND).len(), 1);
    // Bob is angry, and Erin a little, and Alice sorry; and each of them knows it.
    assert!(feels(&city, BOB, ANGER, ALICE) && feels(&city, BOB, FELT_ANGER, ALICE));
    assert!(feels(&city, ERIN, ANGER, ALICE) && feels(&city, ALICE, GUILT, BOB));
    assert!(!feels(&city, ALICE, ANGER, ALICE));
    let angry = |who| {
        let key = FactKey::pair(e(who), ANGER, e(ALICE));
        city.store().read(key).unwrap().value.as_vec3().unwrap()[0]
    };
    assert!(angry(BOB) > angry(ERIN), "it was his lamp");
}

#[test]
fn taking_ones_own_is_no_theft() {
    let mut city = by_the_lamp();
    // Alice takes the lamp in the sight of Bob, whose it is; Erin has never known it to be anyone's.
    let key = FactKey::pair(e(ERIN), OWNER, e(LAMP));
    assert!(city.store().read(key).is_some(), "she knows it for his");
    city.take(BOB, LAMP);
    city.run(5);
    for who in [ALICE, BOB, ERIN] {
        assert_eq!(tales(&city, who), [], "one's own lamp is one's to take");
    }
}

#[test]
fn a_blow_hurts_and_a_killing_is_remembered() {
    let mut city = by_the_lamp();
    city.strike(BOB, ALICE);
    city.run(3);
    let hurt = city.int(ALICE, HEALTH).unwrap();
    assert!(hurt < 9_800, "it hurt her: {hurt}");
    let blow = (STRUCK, some(BOB), some(ALICE), None);
    assert_eq!(tales(&city, ERIN), [blow]);
    for _ in 0..60 {
        city.strike(BOB, ALICE);
        city.run(1);
    }
    city.run(5);
    assert_eq!(city.int(ALICE, HEALTH), Some(0));
    let killing = (KILLED, some(BOB), some(ALICE), None);
    assert!(tales(&city, ERIN).contains(&killing));
    assert_eq!(tales(&city, ERIN).len(), 2, "one beating, one death");
    assert!(feels(&city, ERIN, ANGER, BOB));
    // Anyone who comes on her after knows only that she is dead.
    let mut later = by_the_lamp();
    later.strike(BOB, ALICE);
    later.run(3);
    assert!(!tales(&later, ERIN).iter().any(|t| t.0 == DIED));
}

#[test]
fn what_is_given_is_held_and_felt() {
    let mut city = by_the_lamp();
    // Bob gives his own lamp to Alice.
    city.take(BOB, LAMP);
    city.run(2);
    city.drop_into(BOB, LAMP, ALICE);
    city.run(5);
    assert_eq!(city.room_of(LAMP), ALICE, "in her hands");
    let gift = (GAVE, some(BOB), some(ALICE), None);
    assert_eq!(tales(&city, ALICE), [gift]);
    assert!(feels(&city, ALICE, GRATITUDE, BOB));
    assert!(city.read(BOB, PRIDE).is_some());
    assert!(!feels(&city, ALICE, GRIEF, BOB));
}
