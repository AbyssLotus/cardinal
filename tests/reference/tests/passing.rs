//! How customs pass from one to another, begin, change and die out (Amendment A-135).

use culture::schema::{CUSTOM, KEEPS};
use culture::{ALWAYS, GATHERED};
use information::schema::{TALE, TALE_KIND};
use information::tales::{GAVE, STRUCK};
use information::talk::TELL;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use living::schema::{HEALTH, PARENT, YOUTH};
use minds::schema::MOTIVE_INDEPENDENCE;
use packages::WorldPackage;
use reference::id::*;
use reference::{e, well_fed, with_tick_seconds, City};

const HOUR: u64 = 12;
const DAY: u64 = 24 * HOUR;

/// `who`, all of Ashford, side by side by Bob's lamp, where nobody decides anything and nobody is told
/// anything but by `say`. Nothing fades, and nobody goes by what others do, but as `change` has it.
fn together(who: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = well_fed(with_tick_seconds(300));
    pkg.minds.clear();
    pkg.speech_rules = None;
    pkg.company_rules = None;
    // Nobody grows fonder of anyone for being there.
    pkg.information_rules.as_mut().unwrap().affection_per_hour = 0;
    pkg.motives.clear();
    pkg.style.clear();
    pkg.kin.clear();
    pkg.customs.clear();
    pkg.gatherings.clear();
    pkg.government.clear();
    pkg.towns.retain(|(t, _)| *t == ASHFORD);
    pkg.towns[0].1 = who.to_vec();
    let r = pkg.passing_rules.as_mut().unwrap();
    (r.settle_per_thousand, r.upbringing_per_thousand) = (0, 0);
    (r.fade_per_day, r.learn_percent) = (0, 10);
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

fn rules(p: &mut WorldPackage) -> &mut culture::passing::PassingRules {
    p.passing_rules.as_mut().unwrap()
}

/// What `who` holds of doing `deed` at `when`.
fn holds(city: &City, who: u64, deed: i64, when: i64) -> i64 {
    let all = city.store().read_all(FactKey::new(e(who), KEEPS));
    let mut all = all.into_iter().filter_map(|f| f.value.as_vec3());
    all.find(|[d, w, _]| [*d, *w] == [deed, when])
        .map_or(0, |[_, _, much]| much)
}

/// What Ashford holds to.
fn customs(city: &City) -> Vec<Value> {
    let all = city.store().read_all(FactKey::new(e(ASHFORD), CUSTOM));
    all.into_iter().map(|f| f.value).collect()
}

/// Makes some things so, once.
struct Given(Vec<(FactKey, Change)>, u64, SystemId);

impl System for Given {
    fn id(&self) -> SystemId {
        self.2
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[KEEPS, HEALTH, YOUTH, PARENT]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let given = |&(key, change): &(FactKey, Change)| {
            Proposal::new(
                self.id(),
                key,
                ctx.basis_tick(),
                change,
                Cause::new("given"),
            )
        };
        match ctx.tick() == self.1 {
            true => self.0.iter().map(given).collect(),
            false => Vec::new(),
        }
    }
}

fn give(city: &mut City, facts: Vec<(FactKey, Change)>) {
    let at = city.store().tick() + 1;
    let ids = [
        "test.first",
        "test.second",
        "test.third",
        "test.fourth",
        "test.fifth",
        "test.sixth",
    ];
    let id = ids[(at / DAY) as usize % ids.len()];
    city.attach(Box::new(Given(facts, at, SystemId::new(id))));
    city.run(2);
}

/// `who` holds, by `much`, that nobody is struck.
fn held(who: u64, much: i64) -> (FactKey, Change) {
    let what = Value::Vec3([STRUCK, ALWAYS, much]);
    (FactKey::new(e(who), KEEPS), Change::Add(what))
}

/// The day ends, `n` times.
fn days(city: &mut City, n: u64) {
    let into = city.store().tick() % DAY;
    city.run(n * DAY - into + 2);
}

/// What Erin holds of blows, on any day and at gatherings, once she has seen Alice strike Bob `times`,
/// having held that much `before`.
fn after_blows(times: usize, before: i64, change: impl FnOnce(&mut WorldPackage)) -> [i64; 2] {
    let mut city = together(&[ALICE, BOB, ERIN], change);
    if before != 0 {
        give(&mut city, vec![held(ERIN, before)]);
    }
    for _ in 0..times {
        // Each a new day's deed.
        city.strike(ALICE, BOB).run(6);
        city.run(DAY);
    }
    [ALWAYS, GATHERED].map(|when| holds(&city, ERIN, STRUCK, when))
}

#[test]
fn one_learns_that_a_thing_is_not_done_from_seeing_it_done() {
    let [once, never] = after_blows(1, 0, |_| {});
    // A tenth of what a blow is worth; and it was no gathering.
    assert_eq!([once, never], [-400, 0]);
    let [twice, _] = after_blows(2, 0, |_| {});
    assert!(
        (-800..-700).contains(&twice),
        "{twice}: a little less each time"
    );
    let gathered = after_blows(1, 0, |p| {
        p.gatherings = vec![(ASHFORD, LAMP, 1)];
        let r = p.gathering_rules.as_mut().unwrap();
        (r.from_seconds, r.to_seconds) = (600, 80_000);
    });
    assert_eq!(gathered, [0, -400], "it is where it was done that counts");
}

#[test]
fn from_a_friend_one_learns_that_there_is_not_so_much_in_it() {
    let friend = |p: &mut WorldPackage| p.kin = vec![(ERIN, ALICE, 9_000)];
    let [stranger, _] = after_blows(1, -3_000, |_| {});
    assert!(stranger < -3_000, "{stranger}");
    let [friends, _] = after_blows(1, -3_000, friend);
    assert!((-2_999..0).contains(&friends), "{friends}");
    // But nobody comes to think it a fine thing to do.
    assert_eq!(after_blows(3, 0, friend), [0, 0]);
}

#[test]
fn what_one_does_oneself_one_minds_less_and_what_is_good_is_what_one_does() {
    let mut city = together(&[ALICE, BOB, ERIN], |p| {
        p.owners.iter_mut().find(|o| o.0 == LAMP).unwrap().1 = ALICE;
    });
    give(&mut city, vec![held(ALICE, -3_000)]);
    city.strike(ALICE, BOB).run(6);
    let now = holds(&city, ALICE, STRUCK, ALWAYS);
    assert!((-2_999..0).contains(&now), "{now}");
    city.take(ALICE, LAMP).run(2);
    city.drop_into(ALICE, LAMP, BOB).run(5);
    assert_eq!(holds(&city, ALICE, GAVE, ALWAYS), 200);
    assert_eq!(holds(&city, ERIN, GAVE, ALWAYS), 100, "of a stranger");
}

#[test]
fn one_makes_what_one_will_of_a_deed_once() {
    // Erin, who was upstairs, is told of it by Dave, and again by Bob; and is the surer of it.
    let mut city = together(&[ALICE, BOB, ERIN, DAVE], |_| {});
    city.go(ERIN, BEDROOM, 140).run(2);
    city.strike(ALICE, BOB).run(3);
    let blow = |city: &City, who: u64| {
        let store = city.store();
        let mut all = store.read_about(e(who), TALE).into_iter();
        let found = all.find(|(t, _)| {
            let kind = store.read(FactKey::new(*t, TALE_KIND));
            kind.is_some_and(|f| f.value == Value::Int(STRUCK))
        });
        found.map(|(t, f)| (t, f.value.as_vec3().unwrap()[0]))
    };
    assert_eq!(blow(&city, ERIN), None, "she saw nothing");
    let tale = blow(&city, BOB).expect("he felt it").0;
    city.go(ERIN, KITCHEN, 140).run(3);
    city.say(DAVE, TELL, ERIN, tale.raw()).run(5);
    let (sure, holds_it) = (
        blow(&city, ERIN).unwrap().1,
        holds(&city, ERIN, STRUCK, ALWAYS),
    );
    assert!(holds_it < 0);
    city.say(BOB, TELL, ERIN, tale.raw()).run(5);
    let surer = blow(&city, ERIN).unwrap().1;
    assert!(surer > sure, "{surer} against {sure}");
    assert_eq!(holds(&city, ERIN, STRUCK, ALWAYS), holds_it);
}

#[test]
fn whoever_lives_among_people_comes_to_hold_what_they_do_and_some_sooner_than_others() {
    let mut city = together(&[ALICE, BOB, ERIN, FINN], |p| {
        rules(p).settle_per_thousand = 100;
        let own_way = |who, dial| (who, vec![(MOTIVE_INDEPENDENCE, dial)]);
        p.motives = vec![own_way(ERIN, 10), own_way(FINN, 90)];
    });
    give(&mut city, vec![held(ALICE, -8_000), held(BOB, -8_000)]);
    days(&mut city, 3);
    let [bob, erin, finn] = [BOB, ERIN, FINN].map(|who| holds(&city, who, STRUCK, ALWAYS));
    assert!(erin < finn && finn < 0, "{erin}, and {finn}");
    assert!(bob > -8_000, "{bob}: and they to what the newcomers do");
}

#[test]
fn a_child_takes_after_its_parents_and_not_the_town() {
    let mut city = together(&[ALICE, BOB, ERIN, FINN], |p| {
        rules(p).upbringing_per_thousand = 100;
    });
    let young = |who| (FactKey::new(e(who), YOUTH), Change::Set(Value::Int(3_000)));
    let of = FactKey::pair(e(FINN), PARENT, e(ALICE));
    give(
        &mut city,
        vec![
            held(ALICE, -8_000),
            young(FINN),
            young(ERIN),
            (of, Change::Set(Value::Bool(true))),
        ],
    );
    days(&mut city, 1);
    assert_eq!(holds(&city, FINN, STRUCK, ALWAYS), -800);
    // Erin's are nobody here: she goes by what the grown do, all in all.
    assert_eq!(holds(&city, ERIN, STRUCK, ALWAYS), -400);
}

#[test]
fn a_custom_takes_hold_when_enough_hold_to_it_and_dies_out_when_too_few_do() {
    let mut city = together(&[ALICE, BOB, ERIN, FINN], |p| {
        let r = rules(p);
        (r.counts_above, r.common_percent, r.fade_per_day) = (1_000, 50, 100);
    });
    give(&mut city, vec![held(ALICE, -5_000)]);
    days(&mut city, 1);
    assert_eq!(customs(&city), [], "one of four");
    give(&mut city, vec![held(BOB, -1_250), held(FINN, 5_000)]);
    days(&mut city, 1);
    let never = Value::Vec3([STRUCK, ALWAYS, -1]);
    assert_eq!(
        customs(&city),
        [never],
        "two of four, and one who holds otherwise"
    );
    days(&mut city, 2);
    assert_eq!(customs(&city), [], "it has faded with Bob");
    assert_eq!(holds(&city, ALICE, STRUCK, ALWAYS), -4_600);
    // The dead hold to nothing.
    give(&mut city, vec![held(ERIN, -5_000)]);
    days(&mut city, 1);
    assert_eq!(customs(&city), [never]);
    let dies = |who| (FactKey::new(e(who), HEALTH), Change::Set(Value::Int(0)));
    give(&mut city, vec![dies(ALICE)]);
    days(&mut city, 1);
    assert_eq!(customs(&city), [], "one of three");
}

#[test]
fn what_is_held_by_nobody_any_more_is_gone() {
    let mut city = together(&[ALICE, BOB], |p| rules(p).fade_per_day = 100);
    give(&mut city, vec![held(ALICE, -150)]);
    days(&mut city, 1);
    assert_eq!(holds(&city, ALICE, STRUCK, ALWAYS), -50);
    days(&mut city, 1);
    let left = city.store().read_all(FactKey::new(e(ALICE), KEEPS));
    assert!(left.is_empty(), "{left:?}");
}
