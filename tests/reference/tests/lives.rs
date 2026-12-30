//! What becomes of people: how what they live through changes them (Amendment A-112), what they want of
//! their lives (A-113), and leaving for good (A-114).

use information::schema::AFFECTION;
use information::talk::{AGREE, COMFORT, CONFESS, PART, PROPOSE};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::hierarchy::ancestry;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use living::schema::MOOD;
use minds::ambition::{AWAY, A_FAMILY, RICHES};
use minds::schema::{
    AMBITION, FULFILMENT, MOTIVE, MOTIVE_ACQUISITIVENESS, MOTIVE_CURIOSITY, MOTIVE_INDEPENDENCE,
    MOTIVE_KINDNESS, MOTIVE_ROMANCE, PAST_AMBITION, STYLE, STYLE_BOLDNESS, YEARNING,
};
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{HOUSEHOLD, MEMBER, ROLE};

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
        &[AFFECTION, MOOD]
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

/// How much `which` matters to `who`, or how they go about things, as it is now.
fn dial(city: &City, who: u64, fact: FactType, which: i64) -> i64 {
    let held = city.store().read_all(FactKey::new(e(who), fact));
    let mut dials = held.iter().filter_map(|f| f.value.as_vec3());
    let one = dials.find(|[w, _, _]| *w == which);
    one.map_or(50, |[_, dial, _]| dial)
}

/// What `who` wants of their life.
fn wants(city: &City, who: u64) -> Option<i64> {
    Some(city.read(who, AMBITION)?.as_vec3()?[0])
}

fn say_yes(city: &mut City, asks: i64, a: u64, b: u64) {
    city.say(a, asks, b, 0).run(3);
    city.say(b, AGREE, a, 0).run(4);
}

#[test]
fn whoever_is_struck_is_the_less_bold_for_it_and_never_quite_someone_else() {
    let struck = |most: i64| {
        let mut city = together(&[ALICE, BOB], &[(ALICE, &[], 60)], |p| {
            let r = p.character_rules.as_mut().unwrap();
            (r.cowed, r.most) = (7, most);
        });
        assert_eq!(dial(&city, ALICE, STYLE, STYLE_BOLDNESS), 60);
        city.strike(BOB, ALICE).run(4);
        dial(&city, ALICE, STYLE, STYLE_BOLDNESS)
    };
    assert_eq!(struck(25), 53);
    assert_eq!(struck(5), 55);
}

#[test]
fn whoever_is_left_is_slower_to_love_again() {
    let mut city = together(&[ALICE, BOB], &[], |_| {});
    say_yes(&mut city, CONFESS, BOB, ALICE);
    city.say(BOB, PART, ALICE, 0).run(4);
    assert_eq!(dial(&city, ALICE, MOTIVE, MOTIVE_ROMANCE), 40);
    assert_eq!(
        dial(&city, BOB, MOTIVE, MOTIVE_ROMANCE),
        50,
        "it was his doing"
    );
    // And it does not pass.
    city.run(24 * HOUR);
    assert_eq!(dial(&city, ALICE, MOTIVE, MOTIVE_ROMANCE), 40);
}

#[test]
fn a_kindness_changes_whoever_was_in_need_of_it() {
    let kinder = |mood: i64| {
        let mut city = together(&[ALICE, BOB], &[], |p| {
            p.character_rules.as_mut().unwrap().softened = 4;
            p.mood_rules.as_mut().unwrap().pace_percent = 0;
        });
        give(&mut city, FactKey::new(e(ALICE), MOOD), Value::Int(mood));
        city.say(BOB, COMFORT, ALICE, 0).run(4);
        dial(&city, ALICE, MOTIVE, MOTIVE_KINDNESS)
    };
    assert_eq!(kinder(-5_000), 54);
    assert_eq!(kinder(5_000), 50);
}

#[test]
fn those_who_are_driven_want_something_and_the_more_the_longer_they_wait() {
    let romantic = [(MOTIVE_ROMANCE, 90)];
    let mut city = together(&[ALICE, BOB], &[(ALICE, &romantic, 50)], |p| {
        p.ambition_rules.as_mut().unwrap().yearn_per_day = 2_400;
    });
    assert_eq!(wants(&city, ALICE), Some(A_FAMILY));
    assert_eq!(wants(&city, BOB), None, "he is content as he is");
    let yearning = |c: &City| c.read(ALICE, YEARNING).and_then(Level::from_value);
    let clock = kernel::time::SimClock::new(60_000);
    city.run(24 * HOUR);
    let now = yearning(&city).unwrap().at(clock, city.tick, 0, 10_000);
    assert!(now > 3_000, "{now}");
    // Married, she has what she wanted, and is glad of it, and wants nothing for now.
    say_yes(&mut city, PROPOSE, BOB, ALICE);
    city.run(2 * HOUR);
    assert_eq!(wants(&city, ALICE), None);
    assert_eq!(city.int(ALICE, PAST_AMBITION), Some(A_FAMILY));
    assert!(city.read(ALICE, FULFILMENT).is_some());
}

#[test]
fn one_may_give_up_on_it() {
    let grasping = [(MOTIVE_ACQUISITIVENESS, 90)];
    let mut city = together(&[ALICE, BOB], &[(ALICE, &grasping, 50)], |p| {
        let r = p.ambition_rules.as_mut().unwrap();
        (r.give_up_days, r.riches_least) = (1, 1_000_000);
    });
    assert_eq!(wants(&city, ALICE), Some(RICHES));
    city.run(24 * HOUR);
    assert_eq!(wants(&city, ALICE), None);
    assert!(city.read(ALICE, FULFILMENT).is_none());
}

#[test]
fn whoever_longs_to_be_away_goes_and_makes_a_home_elsewhere() {
    const HOUR: u64 = 30;
    const TOWN: u64 = 10;
    const FENWICK: u64 = 20;
    let mut pkg = with_tick_seconds(120);
    pkg.minds.retain(|(who, _)| *who == BOB);
    pkg.motives = vec![(BOB, vec![(MOTIVE_CURIOSITY, 90), (MOTIVE_INDEPENDENCE, 90)])];
    pkg.stranger_rules.as_mut().unwrap().stay_days = 1;
    let r = pkg.ambition_rules.as_mut().unwrap();
    (r.yearn_per_day, r.leave_above) = (4_800, 1_000);
    let mut city = City::from(pkg);
    city.run(3 * HOUR);
    assert_eq!(wants(&city, BOB), Some(AWAY));
    assert_eq!(city.read(BOB, MEMBER), Some(Value::Entity(e(TOWN))));
    city.run(5 * HOUR);
    for fact in [MEMBER, HOUSEHOLD, ROLE] {
        assert_eq!(city.read(BOB, fact), None, "he has left it all");
    }
    city.run(3 * 24 * HOUR);
    assert!(ancestry(city.store(), e(BOB), CONTAINED_IN).contains(&e(FENWICK)));
    assert_eq!(city.read(BOB, MEMBER), Some(Value::Entity(e(FENWICK))));
    assert_eq!(wants(&city, BOB), None);
    assert_eq!(city.int(BOB, PAST_AMBITION), Some(AWAY));
}
