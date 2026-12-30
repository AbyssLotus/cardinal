//! How people bear up: moods (Amendment A-101), mourning (A-102), comfort (A-103), and pride (A-104).

use information::schema::{TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{APOLOGISED, COMFORTED, INSULTED};
use information::talk::INSULT;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GRIEF, HEALTH, MOOD, PRIDE};
use minds::schema::{GOAL, MOTIVE_HONOR, MOTIVE_VENGEANCE, MOURNED, REASON, REASON_COMFORT};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};

const HOUR: u64 = 60;

/// `who` by Bob's lamp, side by side, at eleven in the morning, where only `minds` decide anything, once
/// let go, and have nothing else to see to.
fn together(who: &[u64], minds: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|m| minds.contains(&m.0));
    pkg.motives.clear();
    pkg.style.clear();
    pkg.kin.clear();
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
    pkg.living_rules.as_mut().unwrap().hunger_per_hour = 0;
    let lamp = pkg.positions.iter().find(|p| p.entity_id == LAMP).unwrap();
    let (x, y) = (lamp.x, lamp.y);
    let room = pkg.containment.iter().find(|c| c.child_id == LAMP);
    let room = room.unwrap().parent_id;
    for (n, who) in who.iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == *who).unwrap();
        body.region_id = room;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == *who);
        let at = at.unwrap();
        (at.x, at.y) = (x + 60 * (n as i64 - 1), y + 60);
    }
    change(&mut pkg);
    let mut city = City::from(pkg);
    for who in who {
        city.rest(*who, false);
    }
    city.run(11 * HOUR);
    city
}

/// How many tales `who` has of `by` having done `kind` to `to`.
fn tales(city: &City, who: u64, kind: i64, by: u64, to: u64) -> usize {
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let told = store.read_about(e(who), TALE).into_iter().map(|(t, _)| t);
    told.filter(|t| {
        is(*t, TALE_KIND, Value::Int(kind))
            && is(*t, TALE_BY, Value::Entity(e(by)))
            && is(*t, TALE_TO, Value::Entity(e(to)))
    })
    .count()
}

fn feels(city: &City, who: u64, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(who), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(60_000), store.tick(), 0, 10_000))
}

/// Makes one thing so, once: how somebody is, without what brought it about.
struct Given(FactKey, Value, u64);

impl System for Given {
    fn id(&self) -> SystemId {
        SystemId::new("test.given")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[MOOD, PRIDE]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let (set, why) = (Change::Set(self.1), Cause::new("given"));
        let given = Proposal::new(self.id(), self.0, ctx.basis_tick(), set, why);
        (ctx.tick() == self.2)
            .then_some(given)
            .into_iter()
            .collect()
    }
}

fn give(city: &mut City, who: u64, fact: FactType, value: Value) {
    let at = city.tick + 1;
    city.attach(Box::new(Given(FactKey::new(e(who), fact), value, at)));
    city.run(3);
    assert!(city.read(who, fact).is_some());
}

fn proud(city: &mut City, who: u64) {
    let level = Level::new(9_000, -1, city.tick);
    give(city, who, PRIDE, level.to_value());
}

/// Strike until dead.
fn kill(city: &mut City, by: u64, whom: u64) {
    for _ in 0..200 {
        if city.int(whom, HEALTH) == Some(0) {
            break;
        }
        city.strike(by, whom).run(1);
    }
    assert_eq!(city.int(whom, HEALTH), Some(0));
    city.run(3);
}

#[test]
fn the_bereaved_are_low_for_days_and_come_out_of_it() {
    let mut city = together(&[ALICE, ERIN, BOB], &[], |p| {
        p.kin = vec![(ALICE, ERIN, 9_000)];
        // Nobody there has a word for anybody: that is not what this is about.
        p.company_rules = None;
        // And grief is over in days, not months, so as not to wait for it.
        p.feeling_rules.as_mut().unwrap().grief_fade_per_day = 1_500;
    });
    let before = city.int(ALICE, MOOD).unwrap();
    kill(&mut city, BOB, ERIN);
    assert!(feels(&city, ALICE, GRIEF, ERIN) > 5_000);
    city.run(6 * HOUR);
    let soon = city.int(ALICE, MOOD).unwrap();
    city.run(24 * HOUR);
    let low = city.int(ALICE, MOOD).unwrap();
    assert!(before > 0 && soon < before, "{before} then {soon}");
    assert!(low < soon - 1_000, "it takes days: {soon} then {low}");
    city.run(6 * 24 * HOUR);
    let after = city.int(ALICE, MOOD).unwrap();
    assert!(after > low + 2_000, "and passes: {low} then {after}");
}

#[test]
fn the_low_are_short_with_people_and_the_cheerful_let_it_pass() {
    // Alice strikes Bob; what he says to her, in one mood or another.
    let insults = |mood: i64| {
        let mut city = together(&[ALICE, BOB], &[BOB], |p| {
            p.motives = vec![(BOB, vec![(MOTIVE_VENGEANCE, 40), (MOTIVE_HONOR, 60)])];
            p.regard_rules.as_mut().unwrap().confront_above = 10_000;
            p.quarrel_rules.as_mut().unwrap().insult_above = 2_000;
            p.quarrel_rules.as_mut().unwrap().threaten_above = 10_000;
            p.fear_rules = None;
            p.mood_rules.as_mut().unwrap().pace_percent = 0;
        });
        city.strike(ALICE, BOB).run(4);
        give(&mut city, BOB, MOOD, Value::Int(mood));
        city.release(BOB).run(HOUR);
        tales(&city, BOB, INSULTED, BOB, ALICE)
    };
    assert_eq!(insults(-9_000), 1);
    assert_eq!(insults(9_000), 0);
}

/// Erin, whom Alice and Finn are kin to, is killed by Bob, and Finn is let go of outside.
fn finn_after_a_death(change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut city = together(&[ERIN, BOB, FINN], &[FINN], |p| {
        p.kin = vec![(ERIN, FINN, 9_000)];
        p.regard_rules = None;
        p.safety_rules = None;
        change(p);
    });
    kill(&mut city, BOB, ERIN);
    city.go(BOB, ASHFORD, 140);
    city.go(FINN, ASHFORD, 140).run(HOUR / 2);
    assert_eq!(city.room_of(FINN), ASHFORD);
    city.release(FINN).run(2 * HOUR);
    city
}

#[test]
fn whoever_grieves_goes_to_sit_with_the_dead() {
    let mourned = |city: &City| {
        let sat = city
            .store()
            .read(FactKey::pair(e(FINN), MOURNED, e(ERIN)))
            .map(|f| f.provenance.tick);
        sat
    };
    let mut city = finn_after_a_death(|_| {});
    let first = mourned(&city).expect("he went");
    city.run(6 * HOUR);
    assert_eq!(mourned(&city), Some(first), "once a day");
    city.run(30 * HOUR);
    assert!(mourned(&city) > Some(first), "and again the next");
    assert_eq!(
        mourned(&finn_after_a_death(|p| p.mourning_rules = None)),
        None
    );
}

/// Alice has lost Erin, and Dave, her friend, is there; how it is with her a day later.
fn alice_and_a_friend(fond: i64) -> City {
    let mut city = together(&[ALICE, ERIN, BOB, DAVE], &[DAVE], |p| {
        p.kin = vec![(ALICE, ERIN, 9_000), (ALICE, DAVE, fond)];
        p.regard_rules = None;
        p.safety_rules = None;
        p.information_rules.as_mut().unwrap().affection_per_hour = 0;
    });
    kill(&mut city, BOB, ERIN);
    give(&mut city, ALICE, MOOD, Value::Int(-6_000));
    city.run(HOUR / 2);
    city
}

#[test]
fn a_friend_has_a_kind_word_and_it_takes_some_of_the_grief_away() {
    let after = |fond: i64| {
        let mut city = alice_and_a_friend(fond);
        city.release(DAVE).run(HOUR);
        let said = tales(&city, ALICE, COMFORTED, DAVE, ALICE);
        (said, feels(&city, ALICE, GRIEF, ERIN))
    };
    let ((said, eased), (nothing, left)) = (after(9_000), after(1_000));
    assert_eq!((said, nothing), (1, 0));
    assert!(eased < left * 85 / 100, "{eased} against {left}");
}

#[test]
fn a_friend_who_has_left_comes_back_with_one() {
    let mut city = alice_and_a_friend(9_000);
    city.go(DAVE, ASHFORD, 140).run(HOUR / 2);
    assert_ne!(city.room_of(DAVE), city.room_of(ALICE));
    city.release(DAVE);
    let mut went = false;
    for _ in 0..2 * HOUR {
        city.run(1);
        went |= city.int(DAVE, REASON) == Some(REASON_COMFORT)
            && city.read(DAVE, GOAL) == Some(Value::Entity(e(ALICE)));
    }
    assert!(went);
    assert_eq!(tales(&city, DAVE, COMFORTED, DAVE, ALICE), 1);
}

#[test]
fn the_proud_are_quick_to_take_offence_and_it_brings_them_down() {
    let insulted = |is_proud: bool| {
        let mut city = together(&[ALICE, BOB], &[], |_| {});
        if is_proud {
            proud(&mut city, BOB);
        }
        city.say(ALICE, INSULT, BOB, 0).run(5);
        let left = city.read(BOB, PRIDE).and_then(Level::from_value);
        (feels(&city, BOB, ANGER, ALICE), left.map_or(0, |l| l.value))
    };
    let ((sore, left), (plain, _)) = (insulted(true), insulted(false));
    assert!(
        plain > 0 && sore > plain * 17 / 10,
        "{sore} against {plain}"
    );
    assert!(left > 0 && left < 9_000, "{left}");
}

#[test]
fn the_proud_do_not_say_they_are_sorry() {
    let sorry = |is_proud: bool| {
        let mut city = together(&[ALICE, BOB], &[ALICE], |p| {
            p.motives = vec![(ALICE, vec![(MOTIVE_HONOR, 70)])];
            p.speech_rules.as_mut().unwrap().speak_above = 300;
        });
        city.strike(ALICE, BOB).run(6);
        if is_proud {
            proud(&mut city, ALICE);
        }
        city.release(ALICE).run(HOUR);
        tales(&city, BOB, APOLOGISED, ALICE, BOB)
    };
    assert_eq!((sorry(false), sorry(true)), (1, 0));
}
