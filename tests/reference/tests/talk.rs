//! Talk, rumour and company (Amendment A-61): who is in earshot, what is said, how far it is
//! believed, and what becomes of it as it goes round.

use information::schema::{
    ACT_SAY_AS, HEARD, IN_EARSHOT, TALE, TALE_BY, TALE_FROM, TALE_KIND, TALE_TO,
};
use information::tales::{LIED, TOOK};
use information::talk::{TELL, WHERE};
use kernel::fact::FactKey;
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, HUNGER, LONELINESS};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};

/// Everyone in `who` by Bob's lamp, at daylight, with nobody deciding for them.
fn by_the_lamp(who: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.clear();
    pkg.speech_rules = None;
    gather(&mut pkg, who);
    change(&mut pkg);
    let mut city = City::from(pkg);
    city.run(11 * 60);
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

/// The one tale of `by` taking something that `who` believes, and `[sure, from, was]` of it.
fn theft(city: &City, who: u64, by: u64) -> Option<(EntityId, [i64; 3])> {
    let store = city.store();
    store
        .read_about(e(who), TALE)
        .into_iter()
        .find_map(|(t, f)| {
            let read = |fact| store.read(FactKey::new(t, fact)).map(|f| f.value);
            let it = read(TALE_KIND) == Some(Value::Int(TOOK))
                && read(TALE_BY) == Some(Value::Entity(e(by)));
            it.then(|| (t, f.value.as_vec3().unwrap()))
        })
}

/// While Dave sleeps, Alice takes Bob's lamp, and Erin sees it. Then Dave wakes.
fn a_theft_dave_slept_through(garble: i64) -> City {
    let mut city = by_the_lamp(&[ALICE, BOB, ERIN, DAVE], |p| {
        p.talk_rules.as_mut().unwrap().garble_percent = garble;
    });
    city.rest(DAVE, true);
    city.run(3);
    city.take(ALICE, LAMP);
    city.run(5);
    city
}

#[test]
fn what_one_is_told_one_believes_as_far_as_one_trusts_the_teller() {
    let mut city = a_theft_dave_slept_through(0);
    assert_eq!(theft(&city, DAVE, ALICE), None, "he slept through it");
    let (tale, [sure, ..]) = theft(&city, ERIN, ALICE).expect("Erin saw it");
    assert_eq!(sure, 10_000);
    // Asleep, he hears nothing.
    city.say(ERIN, TELL, DAVE, tale.raw());
    city.run(3);
    assert_eq!(theft(&city, DAVE, ALICE), None);
    // Awake, he believes the same tale, as far as he trusts her, and knows whom he has it from.
    city.rest(DAVE, false);
    city.run(3);
    city.say(ERIN, TELL, DAVE, tale.raw());
    city.run(3);
    let (heard, [sure, from, was]) = theft(&city, DAVE, ALICE).expect("Erin told him");
    assert_eq!((heard, from, was), (tale, ERIN as i64, 0));
    assert!((5_000..9_000).contains(&sure), "sure to {sure}");
    // From a second mouth, he is surer.
    city.say(BOB, TELL, DAVE, tale.raw());
    city.run(3);
    let (_, [surer, ..]) = theft(&city, DAVE, ALICE).unwrap();
    assert!(surer > sure, "{surer} after {sure}");
    // And no one can tell what they do not know.
    assert_eq!(theft(&city, HAL, ALICE), None);
}

#[test]
fn a_tale_misheard_falls_on_whom_one_was_ready_to_blame() {
    // Bob has struck Dave, and Dave is angry with him. Told who took the lamp, and not listening
    // well, Dave hears that it was Bob — whose own lamp it was, so that cannot be; but told that
    // Alice took what is Erin's, he believes it of Bob.
    let mut city = by_the_lamp(&[ALICE, BOB, ERIN, DAVE], |p| {
        p.talk_rules.as_mut().unwrap().garble_percent = 100;
        p.owners.iter_mut().find(|o| o.0 == LAMP).unwrap().1 = ERIN;
        p.tale_rules.as_mut().unwrap().remember_days = 1;
    });
    city.strike(BOB, DAVE);
    city.run(3);
    city.rest(DAVE, true);
    city.run(3);
    city.take(ALICE, LAMP);
    city.run(5);
    city.rest(DAVE, false);
    city.run(3);
    let (tale, _) = theft(&city, ERIN, ALICE).expect("she saw it");
    city.say(ERIN, TELL, DAVE, tale.raw());
    city.run(3);
    assert_eq!(theft(&city, DAVE, ALICE), None);
    let (other, _) = theft(&city, DAVE, BOB).expect("he heard that it was Bob");
    let read = |fact| {
        city.store()
            .read(FactKey::new(other, fact))
            .map(|f| f.value)
    };
    assert_eq!(read(TALE_TO), Some(Value::Entity(e(ERIN))));
    assert_eq!(read(TALE_FROM), Some(Value::Entity(tale)), "and from what");
    // A day on Dave has forgotten it, and nothing is left of it.
    city.run(26 * 60);
    let store = city.store();
    assert!(store.read(FactKey::new(other, TALE_KIND)).is_none());
    assert!(store.read(FactKey::new(other, TALE_FROM)).is_none());
}

#[test]
fn a_tale_is_misheard_once_and_not_by_whoever_saw_it() {
    // Dave is angry with Bob, and Finn with Alice, who takes what is Erin's; and nobody listens well.
    let told = |saw: bool| {
        let mut city = by_the_lamp(&[ALICE, FINN, BOB, DAVE, ERIN], |p| {
            p.talk_rules.as_mut().unwrap().garble_percent = 100;
            p.owners.iter_mut().find(|o| o.0 == LAMP).unwrap().1 = ERIN;
        });
        city.strike(BOB, DAVE).run(3);
        city.strike(ALICE, FINN).run(6);
        for (who, by) in [(DAVE, BOB), (FINN, ALICE)] {
            let angry = FactKey::pair(e(who), ANGER, e(by));
            assert!(city.store().read(angry).is_some(), "{who} with {by}");
        }
        city.rest(DAVE, !saw).rest(FINN, true).run(3);
        city.take(ALICE, LAMP).run(5);
        // Neither Alice nor Bob is awake to deny it.
        city.rest(DAVE, false).rest(FINN, true);
        city.rest(ALICE, true).rest(BOB, true).run(3);
        let (tale, _) = theft(&city, ERIN, ALICE).expect("she saw it");
        city.say(ERIN, TELL, DAVE, tale.raw()).run(3);
        city
    };
    assert_eq!(theft(&told(true), DAVE, BOB), None, "he saw who it was");
    let mut city = told(false);
    let (heard, _) = theft(&city, DAVE, BOB).expect("he heard that it was Bob");
    // As Dave has it, so has Finn, whomever he would sooner it had been.
    city.rest(FINN, false).run(3);
    city.say(DAVE, TELL, FINN, heard.raw()).run(3);
    assert_eq!(theft(&city, FINN, BOB).map(|t| t.0), Some(heard));
    assert_eq!(theft(&city, FINN, ALICE), None);
}

/// `of` told by Erin to `to`, and laid on Dave.
fn lie(city: &mut City, to: u64, of: EntityId) {
    city.say(ERIN, TELL, to, of.raw());
    city.ask(ERIN, ACT_SAY_AS, Value::Entity(e(DAVE)));
    city.run(4);
}

#[test]
fn whoever_was_wrongly_blamed_is_cleared_when_the_truth_is_known() {
    let mut city = by_the_lamp(&[ALICE, BOB, ERIN, DAVE, FINN], |p| {
        p.talk_rules.as_mut().unwrap().garble_percent = 0;
        // Finn is Bob's friend, and minds what is done to him.
        p.kin = vec![(FINN, BOB, 9_000)];
    });
    city.rest(FINN, true).rest(DAVE, true);
    city.run(3);
    city.take(ALICE, LAMP);
    city.run(5);
    let (tale, _) = theft(&city, ERIN, ALICE).expect("she saw it");
    city.rest(BOB, true).rest(FINN, false).run(3);
    lie(&mut city, FINN, tale);
    let angry = |city: &City, with: u64| {
        let key = FactKey::pair(e(FINN), ANGER, e(with));
        let level = city
            .store()
            .read(key)
            .and_then(|f| Level::from_value(f.value));
        level.map_or(0, |l| {
            l.at(SimClock::new(60_000), city.store().tick(), 0, 10_000)
        })
    };
    assert!(theft(&city, FINN, DAVE).is_some());
    assert!(angry(&city, DAVE) > 0);
    // Bob, whom he trusts, saw who it was.
    city.rest(BOB, false).run(3);
    city.say(BOB, TELL, FINN, tale.raw()).run(6);
    assert!(theft(&city, FINN, ALICE).is_some());
    assert_eq!(theft(&city, FINN, DAVE), None, "he knows better");
    assert_eq!(angry(&city, DAVE), 0);
    assert!(angry(&city, ALICE) > 0);
}

/// Whether `who` thinks that Erin lied about Dave.
fn thinks_erin_lied(city: &City, who: u64) -> bool {
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    store.read_about(e(who), TALE).into_iter().any(|(t, _)| {
        is(t, TALE_KIND, Value::Int(LIED))
            && is(t, TALE_BY, Value::Entity(e(ERIN)))
            && is(t, TALE_TO, Value::Entity(e(DAVE)))
    })
}

#[test]
fn a_lie_is_found_out_by_whoever_knows_better_and_the_liar_is_believed_less() {
    // Alice takes Bob's lamp while Finn sleeps. Bob saw it, and Dave knows what he did not do.
    let after = |to: u64| {
        let mut city = by_the_lamp(&[ALICE, BOB, ERIN, DAVE, FINN], |p| {
            p.talk_rules.as_mut().unwrap().garble_percent = 0;
        });
        city.rest(FINN, true);
        city.run(3);
        city.take(ALICE, LAMP);
        city.run(5);
        let (tale, _) = theft(&city, ERIN, ALICE).expect("she saw it");
        // Whoever it is not told to is asleep, or awake to hear it.
        for who in [BOB, DAVE, FINN] {
            city.rest(who, who != to);
        }
        city.run(3);
        lie(&mut city, to, tale);
        (city, tale)
    };
    let (city, _) = after(BOB);
    assert!(thinks_erin_lied(&city, BOB), "he saw who it was");
    assert_eq!(theft(&city, BOB, DAVE), None);
    let angry = FactKey::pair(e(BOB), ANGER, e(ERIN));
    assert!(city.store().read(angry).is_none(), "it is not his quarrel");
    let (city, _) = after(DAVE);
    assert!(thinks_erin_lied(&city, DAVE), "he did not");
    let (mut fooled, tale) = after(FINN);
    assert!(!thinks_erin_lied(&fooled, FINN));
    assert!(theft(&fooled, FINN, DAVE).is_some(), "he believes it");
    // The truth, told to one who has caught her lying and to one who has not.
    fooled.say(ERIN, TELL, FINN, tale.raw()).run(4);
    let (_, [trusting, ..]) = theft(&fooled, FINN, ALICE).expect("he believes that too");
    let (mut wise, tale) = after(FINN);
    let caught = |city: &City| {
        let kinds = city.store().entities_with(TALE_KIND).into_iter();
        let lied = Some(Value::Int(LIED));
        let kind = |t: &EntityId| {
            city.store()
                .read(FactKey::new(*t, TALE_KIND))
                .map(|f| f.value)
        };
        kinds.filter(|t| kind(t) == lied).last()
    };
    assert_eq!(caught(&wise), None, "nobody there knew better");
    wise.rest(DAVE, false).run(3);
    lie(&mut wise, FINN, tale);
    let known = caught(&wise).expect("Dave heard it");
    wise.say(DAVE, TELL, FINN, known.raw()).run(4);
    wise.say(ERIN, TELL, FINN, tale.raw()).run(4);
    let wary = theft(&wise, FINN, ALICE).map_or(0, |(_, [sure, ..])| sure);
    assert!(wary * 2 < trusting, "{wary} against {trusting}");
}

#[test]
fn the_hungry_ask_and_are_told_where_there_is_food() {
    // Erin, new in the kitchen, is hungry, and knows of nothing to eat. Bob knows the tree.
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|m| [BOB, ERIN].contains(&m.0));
    pkg.stores.clear();
    pkg.jobs.clear();
    pkg.roles.clear();
    pkg.post_rules = None;
    gather(&mut pkg, &[BOB, ERIN]);
    let knows = pkg.knows.iter_mut().find(|k| k.0 == ERIN).unwrap();
    knows.1.retain(|t| *t != 3100);
    pkg.hunger.retain(|h| h.0 != ERIN);
    pkg.hunger.push((ERIN, 6_000));
    let mut city = City::from(pkg);
    let told = |c: &City| {
        let heard = c.store().read(FactKey::pair(e(ERIN), HEARD, e(BOB)));
        heard
            .and_then(|f| f.value.as_vec3())
            .map(|[k, of, _]| (k, of))
            == Some((WHERE, 3100))
    };
    city.run_until(12 * 60, told);
    assert!(told(&city), "Bob told her of the tree");
    let hungry = city.int(ERIN, HUNGER).unwrap();
    let fed = |c: &City| c.int(ERIN, HUNGER).unwrap() < hungry - 2_000;
    city.run_until(12 * 60, fed);
    assert!(fed(&city), "and she went and ate");
}

#[test]
fn alone_one_grows_lonely_and_company_eases_it() {
    let mut pkg = with_tick_seconds(300);
    pkg.minds.retain(|m| [BOB, ERIN, HAL].contains(&m.0));
    gather(&mut pkg, &[BOB, ERIN]);
    let mut city = City::from(pkg);
    let mut talked = 0;
    for _ in 0..18 * 12 {
        city.run(1);
        let near = city.store().read_all(FactKey::new(e(BOB), IN_EARSHOT));
        talked += usize::from(!near.is_empty());
    }
    assert!(talked > 0, "Bob and Erin were together");
    let lonely = |who| {
        let f = city.store().read(FactKey::new(e(who), LONELINESS)).unwrap();
        let level = kernel::level::Level::from_value(f.value).unwrap();
        level.at(SimClock::new(300_000), city.tick, 0, 10_000)
    };
    assert!(lonely(HAL) > 2_500, "Hal, alone: {}", lonely(HAL));
    assert!(lonely(BOB) < lonely(HAL), "Bob: {}", lonely(BOB));
}
