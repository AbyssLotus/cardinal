//! Asking things of each other (Amendment A-63): a player asks with the same words anyone uses, and
//! whoever is asked does it, or will not, by what they think of whoever asked.

use information::schema::{AFFECTION, HEARD, TALE, TALE_BY, TALE_KIND};
use information::tales::{GAVE, REFUSED, STRUCK};
use information::talk::{AGREE, BRING, CANNOT, FOLLOW, HUNGRY, REFUSE, STOP, STRIKE};
use kernel::fact::FactKey;
use kernel::system::CommittedView;
use kernel::value::Value;
use minds::schema::{DUTY, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_INDEPENDENCE, MOTIVE_KINDNESS};
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, with_tick_seconds, City};

const HOUR: u64 = 60;

/// `who` by Bob's lamp at eleven in the morning, ERIN with a mind of her own once released, of the
/// given `dials`, and kin to — so fond of — Alice if `fond`.
fn by_the_lamp(who: &[u64], fond: bool, dials: &[(i64, i64)]) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|m| m.0 == ERIN);
    pkg.motives = vec![(ERIN, dials.to_vec())];
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
    pkg.likes.clear();
    pkg.kin.clear();
    if fond {
        pkg.kin = vec![(ERIN, ALICE, 9_500), (ALICE, ERIN, 9_500)];
    }
    gather(&mut pkg, who);
    let mut city = City::from(pkg);
    city.rest(ERIN, false);
    city.run(11 * HOUR);
    city.release(ERIN);
    city
}

/// Put everyone in `who` beside Bob's lamp.
fn gather(pkg: &mut WorldPackage, who: &[u64]) {
    let lamp = pkg.positions.iter().find(|p| p.entity_id == LAMP).unwrap();
    let (x, y) = (lamp.x, lamp.y);
    let room = pkg.containment.iter().find(|c| c.child_id == LAMP);
    let room = room.unwrap().parent_id;
    for (n, who) in who.iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == *who);
        body.unwrap().region_id = room;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == *who);
        let at = at.unwrap();
        (at.x, at.y) = (x + 60 * (n as i64 - 1), y + 60);
    }
}

/// What `who` last heard from Erin: the kind of saying.
fn answer(city: &City, who: u64) -> Option<i64> {
    let heard = city.store().read(FactKey::pair(e(who), HEARD, e(ERIN)))?;
    Some(heard.value.as_vec3()?[0])
}

/// Whether `who` has a tale of `by` having done `kind`.
fn told(city: &City, who: u64, kind: i64, by: u64) -> bool {
    let store = city.store();
    store.read_about(e(who), TALE).iter().any(|(t, _)| {
        let read = |fact| store.read(FactKey::new(*t, fact)).map(|f| f.value);
        read(TALE_KIND) == Some(Value::Int(kind)) && read(TALE_BY) == Some(Value::Entity(e(by)))
    })
}

#[test]
fn a_friend_brings_what_one_asks_for() {
    let mut city = by_the_lamp(&[ALICE, ERIN], true, &[]);
    city.say(ALICE, BRING, ERIN, LAMP);
    city.run(5);
    assert_eq!(answer(&city, ALICE), Some(AGREE));
    city.run(HOUR);
    assert_eq!(
        city.read(LAMP, CONTAINED_IN),
        Some(Value::Entity(e(ALICE))),
        "she put it into her hands"
    );
    assert!(told(&city, ALICE, GAVE, ERIN), "and Alice knows who did");
    let duty = city.store().read(FactKey::pair(e(ERIN), DUTY, e(ALICE)));
    assert!(duty.is_none(), "the errand is done");
}

#[test]
fn a_stranger_who_is_not_kind_will_not() {
    let mut city = by_the_lamp(&[ALICE, ERIN], false, &[(MOTIVE_KINDNESS, 10)]);
    city.say(ALICE, BRING, ERIN, LAMP);
    city.run(5);
    assert_eq!(answer(&city, ALICE), Some(REFUSE));
    assert!(told(&city, ALICE, REFUSED, ERIN));
    city.run(HOUR);
    assert_ne!(city.read(LAMP, CONTAINED_IN), Some(Value::Entity(e(ALICE))));
}

#[test]
fn a_friend_comes_along_until_told_to_stop() {
    let mut city = by_the_lamp(&[ALICE, ERIN], true, &[(MOTIVE_INDEPENDENCE, 50)]);
    city.say(ALICE, FOLLOW, ERIN, 0);
    city.run(5);
    assert_eq!(answer(&city, ALICE), Some(AGREE));
    city.go(ALICE, BEDROOM, 140);
    city.run(20);
    assert_eq!(city.room_of(ALICE), BEDROOM);
    assert_eq!(city.room_of(ERIN), BEDROOM, "she came along");
    city.say(ALICE, STOP, ERIN, 0);
    city.run(5);
    let duty = city.store().read(FactKey::pair(e(ERIN), DUTY, e(ALICE)));
    assert!(duty.is_none(), "and is let off");
}

#[test]
fn hardly_anyone_strikes_another_because_they_are_asked() {
    let strikes = |conscience: i64| {
        let dials = [(MOTIVE_HONOR, conscience), (MOTIVE_COMPASSION, conscience)];
        let mut city = by_the_lamp(&[ALICE, ERIN, DAVE], true, &dials);
        city.say(ALICE, STRIKE, ERIN, DAVE);
        city.run(HOUR);
        told(&city, DAVE, STRUCK, ERIN)
    };
    assert!(strikes(30), "devoted, and with little to hold her back");
    assert!(!strikes(80), "devoted, but it is wrong");
}

#[test]
fn the_kind_bring_the_hungry_something_to_eat() {
    let feeds = |kindness: i64| {
        let dials = [(MOTIVE_KINDNESS, kindness), (MOTIVE_COMPASSION, kindness)];
        let mut city = by_the_lamp(&[ALICE, ERIN], true, &dials);
        city.say(ALICE, HUNGRY, ERIN, 0);
        city.run(3 * HOUR);
        told(&city, ALICE, GAVE, ERIN)
    };
    assert!(feeds(90));
    assert!(!feeds(0));
}

#[test]
fn being_fond_is_not_the_same_as_being_asked() {
    // Nobody asked anything: Erin, however fond, brings Alice nothing.
    let mut city = by_the_lamp(&[ALICE, ERIN], true, &[]);
    city.run(HOUR);
    let fond = city
        .store()
        .read(FactKey::pair(e(ERIN), AFFECTION, e(ALICE)));
    assert!(fond.is_some());
    assert!(!told(&city, ALICE, GAVE, ERIN));
}

#[test]
fn one_gives_ones_word_only_for_what_one_could_do() {
    // Something Erin has never seen or heard of, whoever may ask, and nobody holds it against her.
    const NOWHERE: u64 = 999_999;
    let mut city = by_the_lamp(&[ALICE, ERIN], true, &[]);
    city.say(ALICE, BRING, ERIN, NOWHERE);
    city.run(5);
    assert_eq!(answer(&city, ALICE), Some(CANNOT));
    assert!(!told(&city, ALICE, REFUSED, ERIN));
    let word = FactKey::pair(e(ALICE), information::schema::PROMISED, e(ERIN));
    assert!(city.store().read(word).is_none());
}

#[test]
fn the_honourable_leave_what_they_are_about_to_keep_their_word_to_a_stranger() {
    // Alice and Erin are down in the cellar, where Erin means to be all day; the lamp is above.
    let brings = |honour: i64| {
        let mut pkg = with_tick_seconds(60);
        pkg.minds.retain(|m| m.0 == ERIN);
        pkg.motives = vec![(ERIN, vec![(MOTIVE_KINDNESS, 80), (MOTIVE_HONOR, honour)])];
        pkg.roles.clear();
        pkg.post_rules = None;
        pkg.routines = vec![(ERIN, 6, 22, CELLAR)];
        pkg.information_rules.as_mut().unwrap().affection_per_hour = 0;
        pkg.likes.clear();
        pkg.kin.clear();
        for (n, who) in [ALICE, ERIN].into_iter().enumerate() {
            let body = pkg.organisms.iter_mut().find(|o| o.id == who);
            body.unwrap().region_id = CELLAR;
            let at = pkg.positions.iter_mut().find(|p| p.entity_id == who);
            let at = at.unwrap();
            (at.x, at.y) = (60 * n as i64, 100);
        }
        let knows = pkg.knows.iter_mut().find(|(who, _)| *who == ERIN).unwrap();
        knows.1.push(LAMP);
        let mut city = City::from(pkg);
        city.rest(ERIN, false);
        city.run(11 * HOUR);
        city.release(ERIN);
        city.say(ALICE, BRING, ERIN, LAMP);
        city.run(5);
        let said = answer(&city, ALICE);
        city.run(5 * HOUR);
        (said, told(&city, ALICE, GAVE, ERIN))
    };
    assert_eq!(brings(80), (Some(AGREE), true));
    assert_eq!(
        brings(20),
        (Some(AGREE), false),
        "to some it is only a word"
    );
}

#[test]
fn whom_one_is_to_strike_one_does_not_look_for_where_they_are_not() {
    // As devoted as above; but Dave has left the town while she slept.
    let dials = [(MOTIVE_HONOR, 30), (MOTIVE_COMPASSION, 30)];
    let mut city = by_the_lamp(&[ALICE, ERIN, DAVE], true, &dials);
    city.run(1);
    for who in [ALICE, ERIN, DAVE] {
        city.go(who, ASHFORD, 140);
    }
    city.run(HOUR / 2);
    city.rest(ERIN, true).run(3);
    city.go(DAVE, SOUTHFEN, 140).run(HOUR / 2);
    assert_ne!(city.room_of(DAVE), ASHFORD);
    city.rest(ERIN, false).run(3);
    assert_eq!(city.room_of(ERIN), ASHFORD);
    city.say(ALICE, STRIKE, ERIN, DAVE).run(1);
    city.release(ERIN);
    let (mut set_out, mut after_him) = (0, false);
    for _ in 0..HOUR {
        city.run(1);
        assert_ne!(
            city.room_of(ERIN),
            REACH,
            "she cannot know he went that way"
        );
        let now = city.read(ERIN, minds::schema::GOAL) == Some(Value::Entity(e(DAVE)));
        set_out += i32::from(now && !after_him);
        after_him = now;
    }
    assert_eq!(set_out, 1, "and he is not there");
}
