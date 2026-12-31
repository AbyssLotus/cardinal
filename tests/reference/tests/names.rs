//! What a town knows someone for (Amendment A-136): how a name is made, what it is worth, and how it is
//! lived down.

use culture::schema::NAME;
use information::schema::{RESPECT, TALE, TALE_KIND};
use information::tales::{GAVE, STRUCK, TOOK};
use information::talk::TELL;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use minds::schema::{MOTIVE_COMPASSION, MOTIVE_HONOR};
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, well_fed, with_tick_seconds, City};

const HOUR: u64 = 12;
const DAY: u64 = 24 * HOUR;

/// `who` side by side by Bob's lamp at eleven in the morning, and all but `strangers` of Ashford, where
/// only `deciding` decide anything, and nobody is told anything but by `say`.
fn together(
    who: &[u64],
    strangers: &[u64],
    deciding: &[u64],
    change: impl FnOnce(&mut WorldPackage),
) -> City {
    let mut pkg = well_fed(with_tick_seconds(300));
    pkg.minds.retain(|m| deciding.contains(&m.0));
    pkg.speech_rules = None;
    pkg.company_rules = None;
    pkg.information_rules.as_mut().unwrap().affection_per_hour = 0;
    pkg.motives.clear();
    pkg.style.clear();
    pkg.kin.clear();
    pkg.roles.clear();
    pkg.post_rules = None;
    pkg.routines.clear();
    pkg.customs.clear();
    pkg.gatherings.clear();
    pkg.government.clear();
    pkg.towns.retain(|(t, _)| *t == ASHFORD);
    pkg.towns[0].1 = who.to_vec();
    pkg.towns[0].1.retain(|who| !strangers.contains(who));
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

/// What Ashford knows `who` for.
fn name(city: &City, who: u64) -> Option<[i64; 3]> {
    let key = FactKey::pair(e(ASHFORD), NAME, e(who));
    city.store().read(key).and_then(|f| f.value.as_vec3())
}

/// What `mind` takes `who`'s name to be, and what it makes of them.
fn thinks(city: &City, mind: u64, who: u64) -> [i64; 2] {
    [information::schema::NAME, RESPECT].map(|fact| {
        let held = city.store().read(FactKey::pair(e(mind), fact, e(who)));
        held.and_then(|f| f.value.as_int()).unwrap_or(0)
    })
}

/// The day ends, `n` times.
fn days(city: &mut City, n: u64) {
    let into = city.store().tick() % DAY;
    city.run(n * DAY - into + 3);
}

/// Gives Ashford a name for someone, or makes someone forget, once.
struct Given(FactKey, Change, u64);

impl System for Given {
    fn id(&self) -> SystemId {
        SystemId::new("test.given")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[NAME]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let given = Proposal::new(
            self.id(),
            self.0,
            ctx.basis_tick(),
            self.1,
            Cause::new("given"),
        );
        let now = ctx.tick() == self.2;
        now.then_some(given).into_iter().collect()
    }
}

/// `who` has the name of a thief in Ashford, or of someone who gives, by how `much` is.
fn give(city: &mut City, who: u64, much: i64) {
    let what = if much < 0 { TOOK } else { GAVE };
    let key = FactKey::pair(e(ASHFORD), NAME, e(who));
    let to = Change::Set(Value::Vec3([much, what, 3]));
    let at = city.store().tick() + 1;
    city.attach(Box::new(Given(key, to, at)));
    city.run(3);
}

#[test]
fn what_enough_of_a_town_knows_of_someone_is_their_name() {
    // Five see Alice strike Bob; the miller, who is at his mill, is told nothing.
    let who = [ALICE, BOB, ERIN, DAVE, FINN];
    let mut city = together(&who, &[], &[], |p| p.towns[0].1.push(MILLER));
    city.strike(ALICE, BOB).run(6);
    assert_eq!(name(&city, ALICE), None, "not the same hour");
    days(&mut city, 1);
    let [much, what, of] = name(&city, ALICE).expect("they know of it");
    assert_eq!([what, of], [STRUCK, 4], "she does not count herself");
    assert_eq!(much, -4_000 * 4 / 6);
    assert_eq!(name(&city, BOB), None);
    // Everyone there knows her for it, the miller and herself too.
    for mind in [ALICE, BOB, MILLER] {
        assert_eq!(thinks(&city, mind, ALICE)[0], -2_600);
    }
}

#[test]
fn what_few_know_is_nobodys_name() {
    // Three strangers, and one of four, see it.
    let who = [ALICE, BOB, ERIN, DAVE];
    let mut city = {
        together(&who, &[ALICE, BOB, ERIN], &[], |p| {
            p.towns[0].1.extend([MILLER, 4102, 4103]);
        })
    };
    city.strike(ALICE, BOB).run(6);
    days(&mut city, 1);
    assert_eq!(name(&city, ALICE), None);
}

#[test]
fn a_name_fades_slowly_and_is_sooner_lived_down_by_doing_good() {
    let after = |good: bool| {
        let mut city = together(&[ALICE, BOB, ERIN], &[], &[], |p| {
            p.owners.iter_mut().find(|o| o.0 == LAMP).unwrap().1 = ALICE;
        });
        give(&mut city, ALICE, -1_000);
        if good {
            city.take(ALICE, LAMP).run(2);
            city.drop_into(ALICE, LAMP, BOB).run(5);
        }
        days(&mut city, 5);
        (name(&city, ALICE), city)
    };
    let (faded, mut city) = after(false);
    assert_eq!(faded, Some([-850, TOOK, 3]), "nobody remembers why");
    days(&mut city, 19);
    assert_eq!(name(&city, ALICE), None, "and one day it is gone");
    let (better, _) = after(true);
    let [better, ..] = better.unwrap_or([0; 3]);
    assert!(better > -600, "{better}");
}

#[test]
fn whoever_knows_nothing_better_goes_by_the_name() {
    let mut city = together(&[ALICE, BOB, ERIN], &[ERIN], &[], |_| {});
    give(&mut city, ALICE, -4_000);
    days(&mut city, 4);
    let [name, respect] = thinks(&city, BOB, ALICE);
    assert!(name < 0 && respect == -4 * 50, "{respect}");
    assert_eq!(thinks(&city, ERIN, ALICE), [0, 0], "she is not from here");
    assert_eq!(thinks(&city, ALICE, ALICE)[1], 0, "nor is it for oneself");
    // And comes to that, and no further.
    let mut city = together(&[ALICE, BOB], &[], &[], |p| {
        p.renown_rules.as_mut().unwrap().respect_percent = 5;
    });
    give(&mut city, ALICE, 2_000);
    days(&mut city, 5);
    let [name, respect] = thinks(&city, BOB, ALICE);
    assert!((80..=100).contains(&respect), "{respect}, of {name}");
}

/// How sure Finn, who was asleep, is that Alice struck Bob, once Erin has told him so.
fn believed(much: i64) -> i64 {
    let mut city = together(&[ALICE, BOB, ERIN, FINN], &[], &[], |_| {});
    city.rest(FINN, true).run(2);
    if much != 0 {
        give(&mut city, ERIN, much);
    }
    city.strike(ALICE, BOB).run(6);
    let store = city.store();
    let blow = store.read_about(e(ERIN), TALE).into_iter().find(|(t, _)| {
        let kind = store.read(FactKey::new(*t, TALE_KIND));
        kind.is_some_and(|f| f.value == Value::Int(STRUCK))
    });
    let blow: EntityId = blow.expect("she saw it").0;
    city.rest(FINN, false).run(2);
    city.say(ERIN, TELL, FINN, blow.raw()).run(2);
    let told = city.store().read(FactKey::pair(e(FINN), TALE, blow));
    told.and_then(|f| f.value.as_vec3())
        .map_or(0, |[sure, ..]| sure)
}

#[test]
fn a_good_name_is_believed_and_a_bad_one_is_not() {
    let [bad, none, good] = [-9_000, 0, 9_000].map(believed);
    assert!(bad < none && none < good, "{bad}, {none}, {good}");
}

/// Whether Dave, who likes glass and has few scruples, helps himself to Bob's lamp.
fn helps_himself(much: i64) -> bool {
    let mut city = together(&[DAVE], &[], &[DAVE], |p| {
        p.motives = vec![(DAVE, vec![(MOTIVE_HONOR, 25), (MOTIVE_COMPASSION, 25)])];
    });
    if much != 0 {
        give(&mut city, DAVE, much);
    }
    city.release(DAVE).run(4 * HOUR);
    city.chronicle.iter().any(|c| {
        c.subject() == e(LAMP)
            && c.fact_type() == CONTAINED_IN
            && c.value() == Some(Value::Entity(e(DAVE)))
    })
}

#[test]
fn a_known_thief_is_watched() {
    assert!(helps_himself(0));
    assert!(helps_himself(9_000), "nobody watches the well spoken of");
    assert!(!helps_himself(-9_000));
}
