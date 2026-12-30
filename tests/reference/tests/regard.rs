//! What people think of each other, and what is known of them: respect (Amendment A-105), trust
//! (A-106), shame (A-107), and secrets (A-108).

use information::schema::{
    ACT_SAY, CONFIDED, CONFIDED_TO, RESPECT, TALE, TALE_BY, TALE_KIND, TALE_TO, TRUST,
};
use information::tales::{BETRAYED, EXTORTED, FORSOOK, KEPT, REFUSED, REPROACHED, STRUCK};
use information::talk::{AGREE, BRING, REPROACH, SORRY, TELL};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GUILT, HEALTH, SHAME};
use minds::schema::{
    MOTIVE_ACQUISITIVENESS, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_POWER, MOTIVE_STATUS,
    STYLE_BOLDNESS,
};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::HEAD;

const HOUR: u64 = 60;
const TOWN: u64 = 10;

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
struct Given(FactKey, Value, u64);

impl System for Given {
    fn id(&self) -> SystemId {
        SystemId::new("test.given")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[RESPECT, TRUST, SHAME]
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
    city.attach(Box::new(Given(key, value, at)));
    city.run(3);
    assert!(city.store().read(key).is_some());
}

/// What `who` makes of `of`: respect, or trust.
fn thinks(city: &City, who: u64, fact: FactType, of: u64) -> i64 {
    let held = city.store().read(FactKey::pair(e(who), fact, e(of)));
    held.and_then(|f| f.value.as_int()).unwrap_or(0)
}

fn shame(city: &City, who: u64) -> i64 {
    city.read(who, SHAME)
        .and_then(Level::from_value)
        .map_or(0, |l| {
            l.at(SimClock::new(60_000), city.store().tick(), 0, 10_000)
        })
}

#[test]
fn a_blow_costs_respect_by_how_much_each_minds_it() {
    let soft = [(MOTIVE_COMPASSION, 100)];
    let hard = [(MOTIVE_COMPASSION, 10)];
    let minds = [(ERIN, &soft[..], 50), (FINN, &hard[..], 50)];
    let mut city = together(&[ALICE, BOB, ERIN, FINN], &minds, |_| {});
    city.strike(BOB, ALICE).run(4);
    let [erin, finn] = [ERIN, FINN].map(|who| thinks(&city, who, RESPECT, BOB));
    assert_eq!((erin, finn), (-3_000, -300));
    assert_eq!(thinks(&city, ERIN, RESPECT, ALICE), 0);
    // It is lived down in time.
    city.run(24 * HOUR);
    assert_eq!(thinks(&city, ERIN, RESPECT, BOB), -2_950);
}

#[test]
fn a_town_has_whom_it_respects_for_its_head() {
    let next = |respected: u64| {
        let mut city = together(&[ALICE, BOB, STEWARD, FINN], &[], |p| {
            for (town, people) in &mut p.towns {
                if *town == TOWN {
                    *people = vec![STEWARD, ALICE, BOB, FINN];
                }
            }
        });
        let key = FactKey::pair(e(FINN), RESPECT, e(respected));
        give(&mut city, key, Value::Int(9_000));
        for _ in 0..200 {
            if city.int(STEWARD, HEALTH) == Some(0) {
                break;
            }
            city.strike(CAROL, STEWARD).strike(FINN, STEWARD).run(1);
        }
        assert_eq!(city.int(STEWARD, HEALTH), Some(0));
        city.run(2 * HOUR);
        city.read(TOWN, HEAD)
    };
    assert_eq!(next(ALICE), Some(Value::Entity(e(ALICE))));
    assert_eq!(next(BOB), Some(Value::Entity(e(BOB))));
}

#[test]
fn a_word_kept_is_trusted_and_a_word_broken_is_not() {
    // Bob has said he will bring Alice his lamp.
    let promised = || {
        let mut city = together(&[ALICE, BOB], &[], |_| {});
        city.say(ALICE, BRING, BOB, LAMP).run(3);
        city.say(BOB, AGREE, ALICE, LAMP).run(3);
        city
    };
    let mut kept = promised();
    kept.take(BOB, LAMP).run(2);
    kept.drop_into(BOB, LAMP, ALICE).run(4);
    assert!(knows(&kept, ALICE, KEPT, BOB, ALICE));
    assert_eq!(thinks(&kept, ALICE, TRUST, BOB), 1_000);
    let mut broken = promised();
    broken.run(16 * HOUR);
    assert!(knows(&broken, ALICE, FORSOOK, BOB, ALICE));
    assert!(thinks(&broken, ALICE, TRUST, BOB) < -2_000);
    assert!(thinks(&broken, ALICE, RESPECT, BOB) < -1_000);
}

#[test]
fn whoever_is_not_trusted_is_not_believed() {
    let sure = |trust: i64| {
        let mut city = together(&[ALICE, BOB, ERIN], &[], |_| {});
        city.rest(ALICE, true).run(3);
        city.strike(BOB, ERIN).run(4);
        city.rest(ALICE, false).run(3);
        let key = FactKey::pair(e(ALICE), TRUST, e(ERIN));
        give(&mut city, key, Value::Int(trust));
        let tale = tales(&city, ERIN, STRUCK, BOB, ERIN)[0];
        city.say(ERIN, TELL, ALICE, tale.raw()).run(4);
        let held = city.store().read(FactKey::pair(e(ALICE), TALE, tale));
        held.and_then(|f| f.value.as_vec3()).map_or(0, |v| v[0])
    };
    let (well, badly) = (sure(5_000), sure(-5_000));
    assert!(badly + 2_000 < well, "{badly} beside {well}");
}

#[test]
fn a_broken_word_hurts_the_more_from_whom_one_trusted() {
    // Bob does not bring what he said he would.
    let angry = |trust: i64| {
        let mut city = together(&[ALICE, BOB], &[], |p| {
            p.promise_rules.as_mut().unwrap().kept_within_seconds = 3_600;
        });
        let key = FactKey::pair(e(ALICE), TRUST, e(BOB));
        give(&mut city, key, Value::Int(trust));
        city.say(ALICE, BRING, BOB, LAMP).run(3);
        city.say(BOB, AGREE, ALICE, LAMP).run(3 * HOUR);
        assert!(knows(&city, ALICE, FORSOOK, BOB, ALICE));
        feels(&city, ALICE, ANGER, BOB)
    };
    let (relied_on, not) = (angry(9_000), angry(1));
    assert!(relied_on > not * 13 / 10, "{relied_on} beside {not}");
}

/// Bob has struck Alice; and she reproaches him for it before `others`.
fn reproached(others: &[u64]) -> City {
    let mut who = vec![ALICE, BOB];
    who.extend(others);
    let mut city = together(&who, &[], |_| {});
    city.strike(BOB, ALICE).run(4);
    assert_eq!(shame(&city, BOB), 0);
    let tale = tales(&city, ALICE, STRUCK, BOB, ALICE)[0];
    city.say(ALICE, REPROACH, BOB, tale.raw()).run(4);
    assert!(knows(&city, BOB, REPROACHED, ALICE, BOB));
    city
}

#[test]
fn it_is_worse_to_be_reproached_before_others_and_better_to_own_it() {
    let alone = shame(&reproached(&[]), BOB);
    let mut city = reproached(&[ERIN, FINN]);
    let seen = shame(&city, BOB);
    assert!(alone > 500 && seen > alone * 3 / 2, "{seen} beside {alone}");
    let tale = tales(&city, BOB, STRUCK, BOB, ALICE)[0];
    city.say(BOB, SORRY, ALICE, tale.raw()).run(4);
    let owned = shame(&city, BOB);
    assert!(owned < seen / 2, "{owned} after {seen}");
}

#[test]
fn whoever_did_nothing_is_not_ashamed() {
    let mut city = together(&[ALICE, BOB, DAVE], &[], |_| {});
    city.strike(DAVE, ALICE).run(4);
    let tale = tales(&city, ALICE, STRUCK, DAVE, ALICE)[0];
    city.say(ALICE, REPROACH, BOB, tale.raw()).run(4);
    assert_eq!(shame(&city, BOB), 0);
}

#[test]
fn the_ashamed_keep_to_themselves() {
    let speaks = |shame: i64| {
        let mut city = together(&[ALICE, BOB], &[(BOB, &[], 50)], |_| {});
        let level = Level::new(shame, 0, city.tick);
        give(&mut city, FactKey::new(e(BOB), SHAME), level.to_value());
        city.release(BOB);
        city.run_until(3 * HOUR, |c| c.read(BOB, ACT_SAY).is_some()) < 3 * HOUR
    };
    assert!(speaks(1));
    assert!(!speaks(10_000));
}

/// Dave, whom Erin is so fond of, strikes Finn before her; and then she is alone with Alice.
fn a_friends_wrong(fond: i64, change: impl FnOnce(&mut WorldPackage)) -> City {
    let minds = [(ERIN, &[][..], 50)];
    let mut city = together(&[ERIN, DAVE, FINN, ALICE], &minds, |p| {
        p.kin = vec![(ERIN, DAVE, fond)];
        p.safety_rules = None;
        change(p);
    });
    city.rest(ALICE, true).run(3);
    city.strike(DAVE, FINN).run(6);
    city.rest(DAVE, true).rest(FINN, true).rest(ALICE, false);
    city.run(3);
    city.release(ERIN).run(2 * HOUR);
    city
}

#[test]
fn one_keeps_quiet_about_what_a_friend_did() {
    assert!(knows(
        &a_friends_wrong(0, |_| {}),
        ALICE,
        STRUCK,
        DAVE,
        FINN
    ));
    assert!(!knows(
        &a_friends_wrong(9_000, |_| {}),
        ALICE,
        STRUCK,
        DAVE,
        FINN
    ));
    let blunt = a_friends_wrong(9_000, |p| p.secret_rules = None);
    assert!(knows(&blunt, ALICE, STRUCK, DAVE, FINN));
}

/// Bob, who is alone with his friend Alice, to whom honour matters so much, and who is
/// so fond of Finn, has struck Finn; and is let go of for an hour, before she is, with Erin there and him asleep.
fn a_confidence(honour: i64, fond_of_finn: i64) -> (City, EntityId, i64) {
    let mild = [(MOTIVE_COMPASSION, 90), (MOTIVE_HONOR, 80)];
    let drives = [(MOTIVE_HONOR, honour)];
    let minds = [(BOB, &mild[..], 50), (ALICE, &drives[..], 50)];
    let mut city = together(&[ALICE, BOB, FINN, ERIN], &minds, |p| {
        p.kin = vec![(BOB, ALICE, 8_000), (ALICE, FINN, fond_of_finn)];
        p.safety_rules = None;
        p.regard_rules = None;
        p.scheme_rules = None;
        p.living_rules.as_mut().unwrap().hunger_per_hour = 0;
    });
    city.rest(ALICE, true).rest(ERIN, true).run(3);
    city.strike(BOB, FINN).run(6);
    let tale = tales(&city, BOB, STRUCK, BOB, FINN)[0];
    city.rest(FINN, true).rest(ALICE, false).run(3);
    let guilt = feels(&city, BOB, GUILT, FINN);
    city.release(BOB).run(HOUR);
    city.rest(BOB, true).rest(ERIN, false).run(3);
    city.release(ALICE);
    city.run(2 * HOUR);
    (city, tale, guilt)
}

#[test]
fn the_guilty_confide_in_a_friend_and_it_weighs_the_less() {
    let (city, tale, before) = a_confidence(80, 0);
    let read = |who, fact| {
        let held = city.store().read(FactKey::pair(e(who), fact, tale));
        held.map(|f| f.value)
    };
    assert_eq!(read(ALICE, CONFIDED), Some(Value::Entity(e(BOB))));
    assert_eq!(read(BOB, CONFIDED_TO), Some(Value::Entity(e(ALICE))));
    let after = feels(&city, BOB, GUILT, FINN);
    assert!(after < before * 7 / 10, "{after} after {before}");
    // And she keeps it.
    assert!(!knows(&city, ERIN, STRUCK, BOB, FINN));
}

#[test]
fn whoever_tells_on_a_friend_has_betrayed_them() {
    let (mut city, tale, _) = a_confidence(10, 10_000);
    assert!(knows(&city, ERIN, STRUCK, BOB, FINN), "she told");
    assert!(!knows(&city, BOB, BETRAYED, ALICE, BOB), "behind his back");
    city.rest(BOB, false).run(3);
    city.say(ERIN, REPROACH, BOB, tale.raw()).run(4);
    assert!(knows(&city, BOB, BETRAYED, ALICE, BOB));
    assert!(feels(&city, BOB, ANGER, ALICE) > 2_000);
    assert!(thinks(&city, BOB, TRUST, ALICE) < -2_000);
}

const RUTHLESS: &[(i64, i64)] = &[
    (MOTIVE_ACQUISITIVENESS, 90),
    (MOTIVE_POWER, 90),
    (MOTIVE_COMPASSION, 10),
    (MOTIVE_HONOR, 10),
];

/// Bob, who is ruthless, alone with Alice, who has struck Finn before him or has not, and is to whom
/// her name matters so much; and Finn asleep.
fn blackmail(struck: bool, honour: i64) -> City {
    let drives = [(MOTIVE_HONOR, honour), (MOTIVE_STATUS, honour)];
    let minds = [(BOB, RUTHLESS, 80), (ALICE, &drives[..], 50)];
    let mut city = together(&[ALICE, BOB, FINN, ERIN], &minds, |p| {
        p.fear_rules = None;
        p.living_rules.as_mut().unwrap().hunger_per_hour = 0;
        p.scheme_rules.as_mut().unwrap().make_good_above = 200;
        p.safety_rules = None;
    });
    city.rest(ERIN, true).run(3);
    if struck {
        city.strike(ALICE, FINN).run(6);
    }
    city.rest(FINN, true).run(3);
    city.release(BOB).release(ALICE).run(2 * HOUR);
    assert!(knows(&city, ALICE, EXTORTED, BOB, ALICE));
    city
}

#[test]
fn whoever_has_something_to_hide_pays_to_have_it_hidden() {
    let refused = |c: &City| knows(c, BOB, REFUSED, ALICE, BOB);
    assert!(refused(&blackmail(false, 100)), "there is nothing to hide");
    let mut paid = blackmail(true, 100);
    assert!(!refused(&paid));
    let mut shameless = blackmail(true, 0);
    assert!(refused(&shameless), "she does not care who knows");
    // Paid, he says nothing; and not paid, he does.
    let then_told = |city: &mut City| {
        city.rest(ALICE, true).rest(ERIN, false).run(2 * HOUR);
        knows(city, ERIN, STRUCK, ALICE, FINN)
    };
    assert!(!then_told(&mut paid));
    assert!(then_told(&mut shameless));
}
