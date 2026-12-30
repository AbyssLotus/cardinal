//! Love that has to be spoken of: telling someone (Amendment A-109), marrying (A-110), and betrayal and
//! leaving (A-111).

use information::schema::{AFFECTION, TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{COURTED, LEFT, MARRIED, SPURNED, UNFAITHFUL};
use information::talk::{AGREE, CONFESS, ENDEAR, PART, PROPOSE, TELL};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GRIEF, GUILT};
use minds::schema::{MOTIVE_HONOR, STYLE_BOLDNESS};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{BOND, HOUSEHOLD, LOVERS, SPOUSES};

const HOUR: u64 = 60;

/// Someone who decides for themself: who, what drives them, and how bold they are.
type Mind<'a> = (u64, &'a [(i64, i64)], i64);

/// `who` by Bob's lamp, side by side, at eleven in the morning, where only `minds` will decide
/// anything, once they are let go; and they have no work to go to.
fn together(who: &[u64], minds: &[Mind], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    let decides = |id: u64| minds.iter().any(|m| m.0 == id);
    pkg.minds.retain(|m| decides(m.0));
    pkg.motives = minds.iter().map(|m| (m.0, m.1.to_vec())).collect();
    pkg.style = minds
        .iter()
        .map(|m| (m.0, vec![(STYLE_BOLDNESS, m.2)]))
        .collect();
    pkg.talk_rules.as_mut().unwrap().garble_percent = 0;
    pkg.kin.clear();
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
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

/// The tales `who` has of `by` having done `kind` to `to`.
fn tales(city: &City, who: u64, kind: i64, by: u64, to: u64) -> Vec<EntityId> {
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let told = store.read_about(e(who), TALE).into_iter().map(|(t, _)| t);
    told.filter(|t| {
        is(*t, TALE_KIND, Value::Int(kind))
            && is(*t, TALE_BY, Value::Entity(e(by)))
            && is(*t, TALE_TO, Value::Entity(e(to)))
    })
    .collect()
}

fn knows(city: &City, who: u64, kind: i64, by: u64, to: u64) -> bool {
    !tales(city, who, kind, by, to).is_empty()
}

/// How much `who` feels of `fact` about `about` now.
fn feels(city: &City, who: u64, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(who), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(60_000), store.tick(), 0, 10_000))
}

/// Makes one thing so, once, without what would bring it about.
struct Given(FactKey, Value, u64, &'static str);

impl System for Given {
    fn id(&self) -> SystemId {
        SystemId::new(self.3)
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[AFFECTION]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let (set, why) = (Change::Set(self.1), Cause::new("given"));
        let given = Proposal::new(self.id(), self.0, ctx.basis_tick(), set, why);
        let now = ctx.tick() == self.2;
        now.then_some(given).into_iter().collect()
    }
}

fn give(city: &mut City, key: FactKey, value: Value) {
    let at = city.tick + 1;
    let name = format!("test.given.{at}").leak();
    city.attach(Box::new(Given(key, value, at, name)));
    city.run(3);
    assert!(city.store().read(key).is_some());
}

/// `who` comes to be so fond of `of`.
fn fond(city: &mut City, who: u64, of: u64, much: i64) {
    let key = FactKey::pair(e(who), AFFECTION, e(of));
    give(city, key, Value::Int(much));
}

fn bond(city: &City, a: u64, b: u64) -> Option<i64> {
    let held = city.store().read(FactKey::pair(e(a), BOND, e(b)));
    held.and_then(|f| f.value.as_int())
}

/// One says to the other that they love them, or asks them to marry them, and the other says yes.
fn say_yes(city: &mut City, asks: i64, a: u64, b: u64) {
    city.say(a, asks, b, 0).run(3);
    city.say(b, AGREE, a, 0).run(4);
}

/// Nobody goes hungry, or grows any fonder than they are.
fn quiet(p: &mut WorldPackage) {
    p.information_rules.as_mut().unwrap().affection_per_hour = 0;
    p.safety_rules = None;
    p.living_rules.as_mut().unwrap().hunger_per_hour = 0;
}

/// Bob, who is so bold, and so fond of Alice, alone with her, who is so fond of him, for an hour.
fn bob_loves_alice(bold: i64, his: i64, hers: i64) -> City {
    let minds = [(BOB, &[][..], bold), (ALICE, &[][..], 50)];
    let mut city = together(&[ALICE, BOB], &minds, quiet);
    fond(&mut city, BOB, ALICE, his);
    fond(&mut city, ALICE, BOB, hers);
    city.run(HOUR);
    assert_eq!(bond(&city, BOB, ALICE), None, "nobody has said a word");
    city.release(BOB).release(ALICE).run(HOUR);
    city
}

#[test]
fn two_are_lovers_when_one_says_so_and_the_other_will_have_them() {
    let city = bob_loves_alice(50, 8_300, 7_100);
    assert_eq!(bond(&city, BOB, ALICE), Some(LOVERS));
    assert_eq!(bond(&city, ALICE, BOB), Some(LOVERS));
    assert!(knows(&city, ALICE, COURTED, BOB, ALICE));
    // The timid say nothing yet, where another would.
    assert!(!knows(
        &bob_loves_alice(5, 8_300, 7_100),
        ALICE,
        COURTED,
        BOB,
        ALICE
    ));
}

#[test]
fn whoever_is_turned_down_takes_it_to_heart_and_does_not_ask_again() {
    let mut city = bob_loves_alice(50, 9_000, 3_000);
    assert_eq!(bond(&city, BOB, ALICE), None);
    assert!(knows(&city, BOB, SPURNED, ALICE, BOB));
    assert!(feels(&city, BOB, GRIEF, ALICE) > 3_000);
    city.run(24 * HOUR);
    assert_eq!(tales(&city, BOB, COURTED, BOB, ALICE).len(), 1);
}

#[test]
fn it_takes_nobody_to_decide_it_for_them() {
    // Neither has a mind of its own here: a player's word is as good.
    let mut city = together(&[ALICE, BOB], &[], quiet);
    city.say(ALICE, CONFESS, BOB, 0).run(4);
    assert_eq!(bond(&city, ALICE, BOB), None, "he has not answered");
    city.say(BOB, AGREE, ALICE, 0).run(4);
    assert_eq!(bond(&city, ALICE, BOB), Some(LOVERS));
    city.say(BOB, PART, ALICE, 0).run(4);
    assert_eq!(bond(&city, ALICE, BOB), None);
    assert_eq!(bond(&city, BOB, ALICE), None);
    assert!(knows(&city, ALICE, LEFT, BOB, ALICE));
}

#[test]
fn both_may_say_it_is_over_at_once() {
    let mut city = together(&[ALICE, BOB], &[], quiet);
    say_yes(&mut city, PROPOSE, BOB, ALICE);
    assert_eq!(bond(&city, ALICE, BOB), Some(SPOUSES));
    city.say(ALICE, PART, BOB, 0)
        .say(BOB, PART, ALICE, 0)
        .run(4);
    assert_eq!(bond(&city, ALICE, BOB), None);
}

#[test]
fn lovers_marry_and_live_together_until_one_leaves() {
    let minds = [(BOB, &[][..], 50), (ALICE, &[][..], 50)];
    let mut city = together(&[ALICE, BOB], &minds, |p| {
        quiet(p);
        p.households = vec![(HOUSE, vec![ALICE]), (COTTAGE, vec![BOB])];
        p.courting_rules.as_mut().unwrap().together_days = 1;
    });
    fond(&mut city, BOB, ALICE, 9_500);
    fond(&mut city, ALICE, BOB, 9_500);
    say_yes(&mut city, CONFESS, BOB, ALICE);
    let lives = |c: &City| [ALICE, BOB].map(|w| c.read(w, HOUSEHOLD));
    let apart = lives(&city);
    assert_ne!(apart[0], apart[1]);
    city.release(BOB).release(ALICE).run(HOUR);
    assert_eq!(bond(&city, BOB, ALICE), Some(LOVERS), "it is too soon");
    city.run(25 * HOUR);
    assert_eq!(bond(&city, BOB, ALICE), Some(SPOUSES));
    let wed = lives(&city);
    assert_eq!(wed[0], wed[1]);
    city.say(ALICE, PART, BOB, 0).run(4);
    assert_eq!(bond(&city, BOB, ALICE), None);
    assert_eq!(lives(&city), apart);
}

/// Bob and Alice are lovers, he, to whom honour matters so much, being fonder by now of Carol, who
/// is fond of him; and he is alone with Carol for an hour.
fn another(honour: i64) -> City {
    let drives = [(MOTIVE_HONOR, honour)];
    let minds = [(BOB, &drives[..], 50), (CAROL, &drives[..], 50)];
    let mut city = together(&[ALICE, BOB, CAROL], &minds, |p| {
        quiet(p);
        p.scheme_rules = None;
    });
    fond(&mut city, BOB, ALICE, 7_000);
    fond(&mut city, ALICE, BOB, 9_000);
    say_yes(&mut city, CONFESS, BOB, ALICE);
    fond(&mut city, BOB, CAROL, 9_500);
    fond(&mut city, CAROL, BOB, 9_000);
    city
}

#[test]
fn those_with_little_honour_stray_and_the_rest_say_it_is_over() {
    // Alone with Carol, he has another lover; and Alice knows nothing of it.
    let mut strays = another(10);
    strays.rest(ALICE, true).run(3);
    strays.release(BOB).release(CAROL).run(HOUR);
    assert_eq!(bond(&strays, BOB, CAROL), Some(LOVERS));
    assert_eq!(bond(&strays, BOB, ALICE), Some(LOVERS));
    assert!(knows(&strays, BOB, UNFAITHFUL, BOB, ALICE), "he knows it");
    assert!(!knows(&strays, ALICE, UNFAITHFUL, BOB, ALICE));
    // The other tells Alice first.
    let mut honest = another(90);
    honest.release(BOB).run(HOUR);
    assert_eq!(bond(&honest, BOB, ALICE), None);
    assert!(knows(&honest, ALICE, LEFT, BOB, ALICE));
    assert!(feels(&honest, ALICE, GRIEF, BOB) > 6_000);
    assert!(feels(&honest, ALICE, ANGER, BOB) > 1_000);
    assert!(!knows(&honest, BOB, UNFAITHFUL, BOB, ALICE));
}

#[test]
fn it_comes_out_when_somebody_who_saw_it_tells() {
    // Bob and Alice are married. While she sleeps he is sweet to Carol, before Erin.
    let minds = [(ALICE, &[][..], 50)];
    let mut city = together(&[ALICE, BOB, CAROL, ERIN], &minds, quiet);
    fond(&mut city, ALICE, BOB, 9_000);
    say_yes(&mut city, PROPOSE, BOB, ALICE);
    assert_eq!(bond(&city, BOB, ALICE), Some(SPOUSES));
    assert!(knows(&city, ERIN, MARRIED, ALICE, BOB), "she was there");
    city.run(24 * HOUR);
    city.rest(ALICE, true).run(3);
    city.say(BOB, ENDEAR, CAROL, 0).run(4);
    assert!(feels(&city, BOB, GUILT, ALICE) > 0);
    city.rest(ALICE, false).rest(BOB, true).run(3);
    assert!(!knows(&city, ALICE, UNFAITHFUL, BOB, ALICE));
    let tale = tales(&city, ERIN, COURTED, BOB, CAROL)[0];
    city.say(ERIN, TELL, ALICE, tale.raw()).run(5);
    assert!(knows(&city, ALICE, UNFAITHFUL, BOB, ALICE));
    let angry = feels(&city, ALICE, ANGER, BOB);
    assert!(angry > 4_000, "{angry}");
    assert!(feels(&city, ALICE, ANGER, CAROL) > 500);
    assert!(feels(&city, ALICE, GRIEF, BOB) > 2_000);
}

#[test]
fn one_does_not_say_yes_to_whom_one_would_leave_for_another() {
    // Bob tells Alice, who is fond enough of him; and as fond of Carol as `dearer`.
    let after = |dearer: i64| {
        let minds = [(BOB, &[][..], 50), (ALICE, &[][..], 50)];
        let mut city = together(&[ALICE, BOB, CAROL], &minds, quiet);
        fond(&mut city, BOB, ALICE, 9_000);
        fond(&mut city, ALICE, BOB, 7_100);
        fond(&mut city, ALICE, CAROL, dearer);
        city.release(ALICE);
        city.say(BOB, CONFESS, ALICE, 0).run(20);
        let turned_down = knows(&city, BOB, SPURNED, ALICE, BOB);
        let left = knows(&city, BOB, LEFT, ALICE, BOB);
        (bond(&city, BOB, ALICE), turned_down, left)
    };
    assert_eq!(after(5_000), (Some(LOVERS), false, false));
    assert_eq!(after(9_000), (None, true, false), "not yes, and then no");
}

#[test]
fn what_is_over_is_not_begun_again_the_next_day() {
    let courts = |parted: bool| {
        let minds = [(BOB, &[][..], 50), (ALICE, &[][..], 50)];
        let mut city = together(&[ALICE, BOB], &minds, |p| {
            quiet(p);
            // And neither holds it against the other.
            p.norms.as_mut().unwrap().left = 0;
        });
        if parted {
            say_yes(&mut city, CONFESS, BOB, ALICE);
            city.say(ALICE, PART, BOB, 0).run(4);
            assert_eq!(bond(&city, BOB, ALICE), None);
        }
        fond(&mut city, BOB, ALICE, 9_500);
        fond(&mut city, ALICE, BOB, 9_500);
        city.release(BOB).release(ALICE).run(26 * HOUR);
        bond(&city, BOB, ALICE)
    };
    assert_eq!(courts(false), Some(LOVERS));
    assert_eq!(courts(true), None);
}
