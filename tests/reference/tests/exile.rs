//! Exile (Amendment A-95): whoever is cast out of one town is told the way to another, goes there, and
//! comes to belong; and has no more business in the old one.

use information::schema::{CAST_OUT, PLACE_OF, REFUGE};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::hierarchy::ancestry;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::value::Value;
use living::schema::HEALTH;
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{ACT_JUDGE, MEMBER};

const ASHFORD: u64 = 10;
const FENWICK: u64 = 20;
/// Two minutes a tick.
const HOUR: u64 = 30;

/// Osric casts Bob out, at ten in the morning of the first day.
struct CastsOut;

impl System for CastsOut {
    fn id(&self) -> SystemId {
        SystemId::new("test.casts_out")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[ACT_JUDGE]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let key = FactKey::pair(e(STEWARD), ACT_JUDGE, e(BOB));
        let out = Change::Set(Value::Vec3([society::judgement::BANISHED, 100, 0]));
        let judges = Proposal::new(self.id(), key, ctx.basis_tick(), out, Cause::new("judging"));
        (ctx.tick() == 10 * HOUR)
            .then_some(judges)
            .into_iter()
            .collect()
    }
}

/// Ashford and Fenwick, where only Bob decides anything, and Osric casts him out at ten.
fn cast_out(change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(120);
    pkg.minds.retain(|(who, _)| *who == BOB);
    change(&mut pkg);
    let mut city = City::from(pkg);
    city.attach(Box::new(CastsOut));
    city.run(10 * HOUR + 3);
    city
}

fn is_in(city: &City, who: u64, town: u64) -> bool {
    ancestry(city.store(), e(who), CONTAINED_IN).contains(&e(town))
}

fn town(city: &City, who: u64) -> Option<Value> {
    city.read(who, MEMBER)
}

#[test]
fn whoever_is_cast_out_goes_to_the_next_town_and_comes_to_belong() {
    let mut city = cast_out(|p| p.stranger_rules.as_mut().unwrap().stay_days = 2);
    let knows = |city: &City, fact, about: u64| {
        let key = FactKey::pair(e(BOB), fact, e(about));
        city.store().read(key).is_some()
    };
    assert!(knows(&city, CAST_OUT, ASHFORD));
    assert!(knows(&city, REFUGE, FENWICK), "and is told where to go");
    assert!(knows(&city, PLACE_OF, FENWICK));
    assert_eq!(town(&city, BOB), None);
    city.run(14 * HOUR);
    assert!(is_in(&city, BOB, FENWICK));
    assert_eq!(town(&city, BOB), None, "a stranger there");
    city.run(2 * 24 * HOUR);
    assert_eq!(town(&city, BOB), Some(Value::Entity(e(FENWICK))));
    assert!(is_in(&city, BOB, FENWICK), "and he stays");
    assert!(city.int(BOB, HEALTH).unwrap() > 0);
}

#[test]
fn with_nowhere_to_go_one_stays_a_stranger_in_ones_own_town() {
    let mut city = cast_out(|p| p.exile_rules = None);
    city.run(14 * HOUR);
    assert!(is_in(&city, BOB, ASHFORD));
    // However long he stays, the town that cast him out will not have him.
    let mut city = cast_out(|p| {
        p.exile_rules = None;
        p.stranger_rules.as_mut().unwrap().stay_days = 1;
    });
    city.run(3 * 24 * HOUR);
    assert_eq!(town(&city, BOB), None);
}
