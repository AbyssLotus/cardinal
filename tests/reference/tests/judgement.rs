//! Judgement (Amendment A-67): the head of a town sits, now and then, over the wrongs they have come
//! to believe in. What they decide is an intent like any other; what comes of it is Society's, and
//! what is thought of it, everyone's.

use information::schema::{TALE, TALE_BY, TALE_KIND, TALE_TO};
use information::tales::{BANISHED, FINED};
use kernel::fact::{FactKey, FactType};
use kernel::level::Level;
use kernel::system::CommittedView;
use kernel::value::Value;
use living::schema::{ANGER, GRATITUDE, HEALTH};
use minds::schema::{
    MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_INDUSTRY, MOTIVE_KINDNESS, MOTIVE_ORDER, MOTIVE_POWER,
    MOTIVE_STATUS, MOTIVE_VENGEANCE,
};
use packages::WorldPackage;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::{HOUSEHOLD, MEMBER, ROLE, SENTENCE};

const TOWN: u64 = 10;
const HOUR: u64 = 60;

/// Ashford at a minute a tick, where only Osric, its head, decides anything: he, Bob and Finn stand
/// in the kitchen in broad daylight, and he sits every day.
fn before_osric(dials: &[(i64, i64)], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|(who, _)| *who == STEWARD);
    pkg.post_rules = None;
    pkg.judge_rules.as_mut().unwrap().court_days = 1;
    let others = pkg.motives.iter().filter(|(who, _)| *who != STEWARD);
    let mut motives: Vec<_> = others.cloned().collect();
    motives.push((STEWARD, dials.to_vec()));
    pkg.motives = motives;
    for (n, who) in [STEWARD, BOB, FINN].into_iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == who).unwrap();
        body.region_id = KITCHEN;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == who);
        let at = at.unwrap();
        (at.x, at.y) = (80 * n as i64, 100);
    }
    change(&mut pkg);
    let mut city = City::from(pkg);
    // He stands and watches.
    city.go(STEWARD, KITCHEN, 0);
    city.run(9 * HOUR);
    city
}

fn sentence(city: &City, who: u64) -> Option<[i64; 3]> {
    let key = FactKey::pair(e(TOWN), SENTENCE, e(who));
    city.store().read(key).and_then(|f| f.value.as_vec3())
}

fn feels(city: &City, who: u64, feeling: FactType, about: u64) -> i64 {
    let felt = city.store().read(FactKey::pair(e(who), feeling, e(about)));
    let level = felt.and_then(|f| Level::from_value(f.value));
    level.map_or(0, |l| l.value)
}

/// What Osric does about Bob, who has struck Finn once in front of him, with these dials.
fn for_a_blow(dials: &[(i64, i64)]) -> (City, [i64; 2]) {
    let mut city = before_osric(dials, |_| {});
    city.strike(BOB, FINN).run(2);
    let had = [city.coin(BOB), city.coin(FINN)];
    city.release(STEWARD);
    city.run(2 * HOUR);
    (city, had)
}

#[test]
fn a_blow_is_fined_and_half_of_it_goes_to_whoever_was_struck() {
    let (city, [bobs, finns]) = for_a_blow(&[]);
    let Some([1, fine, to]) = sentence(&city, BOB) else {
        panic!("{:?}", sentence(&city, BOB))
    };
    assert!(fine > 0);
    assert_eq!(to as u64, FINN);
    assert_eq!(city.coin(BOB), bobs - fine);
    assert_eq!(city.coin(FINN), finns + fine / 2);
}

#[test]
fn the_town_hears_of_it_and_whoever_was_wronged_is_content() {
    let (city, _) = for_a_blow(&[]);
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let tale = store.entities_with(TALE_KIND).into_iter().find(|t| {
        is(*t, TALE_KIND, Value::Int(FINED))
            && is(*t, TALE_BY, Value::Entity(e(STEWARD)))
            && is(*t, TALE_TO, Value::Entity(e(BOB)))
    });
    let tale = tale.expect("it is told of");
    for who in [ALICE, BOB, FINN, GWEN] {
        let knows = store.read(FactKey::pair(e(who), TALE, tale));
        assert!(knows.is_some(), "{who}");
    }
    assert!(feels(&city, FINN, GRATITUDE, STEWARD) > 0);
    assert!(feels(&city, BOB, ANGER, STEWARD) > 0);
}

#[test]
fn a_hard_head_takes_more_than_a_kind_one() {
    let much = |dials: &[(i64, i64)]| sentence(&for_a_blow(dials).0, BOB).map_or(0, |s| s[1]);
    let hard = much(&[(MOTIVE_VENGEANCE, 80), (MOTIVE_ORDER, 80)]);
    let kind = much(&[(MOTIVE_KINDNESS, 70), (MOTIVE_COMPASSION, 70)]);
    assert!(hard > much(&[]) && much(&[]) > kind, "{hard} {kind}");
}

#[test]
fn whoever_kills_is_cast_out_and_after_a_season_let_back() {
    let mut city = before_osric(&[], |p| {
        p.judgement_rules.as_mut().unwrap().banish_days = 2;
        // Where nobody has to come back for it (Amendment A-139).
        p.return_rules = None;
    });
    for _ in 0..50 {
        city.strike(BOB, FINN).run(1);
    }
    assert_eq!(city.int(FINN, HEALTH), Some(0));
    city.release(STEWARD);
    city.run(2 * HOUR);
    assert_eq!(sentence(&city, BOB).map(|s| s[0]), Some(2));
    for fact in [MEMBER, HOUSEHOLD, ROLE] {
        assert_eq!(city.read(BOB, fact), None, "{fact:?}");
    }
    let told = |c: &City| {
        let kinds = c.store().entities_with(TALE_KIND);
        let banished = Some(Value::Int(BANISHED));
        kinds
            .into_iter()
            .any(|t| c.store().read(FactKey::new(t, TALE_KIND)).map(|f| f.value) == banished)
    };
    assert!(told(&city));
    city.run(3 * 24 * HOUR);
    assert_eq!(city.read(BOB, MEMBER), Some(Value::Entity(e(TOWN))));
    assert_eq!(sentence(&city, BOB).map(|s| s[0]), Some(3));
}

#[test]
fn nobody_is_judged_twice_for_one_deed_nor_by_themself() {
    let (mut city, _) = for_a_blow(&[]);
    let coin = city.coin(BOB);
    let was = city.store().read(FactKey::pair(e(TOWN), SENTENCE, e(BOB)));
    city.run(3 * 24 * HOUR);
    let now = city.store().read(FactKey::pair(e(TOWN), SENTENCE, e(BOB)));
    assert_eq!(
        was.map(|f| f.provenance.tick),
        now.map(|f| f.provenance.tick)
    );
    assert_eq!(city.coin(BOB), coin);
    let mut city = before_osric(&[], |_| {});
    city.strike(STEWARD, FINN).run(2);
    city.release(STEWARD);
    city.run(2 * HOUR);
    assert_eq!(
        sentence(&city, STEWARD),
        None,
        "Osric is head, and nobody judges him"
    );
}

/// What Osric, driven so and of such a style, does about Bob, who has struck Finn an hour after he began to
/// think of how to stay head, if he does think of it; `change` having been made.
fn as_a_ruler(
    dials: &[(i64, i64)],
    rules: bool,
    change: impl FnOnce(&mut WorldPackage),
) -> Option<[i64; 3]> {
    let mut city = before_osric(dials, |p| {
        // He has nothing else to say or do about it.
        p.speech_rules = None;
        p.quarrel_rules = None;
        if !rules {
            p.power_rules = None;
        }
        change(p);
    });
    city.release(STEWARD).run(HOUR + 2);
    city.strike(BOB, FINN);
    city.run(25 * HOUR);
    sentence(&city, BOB)
}

#[test]
fn one_judges_as_one_rules() {
    let fine = |dials: &[(i64, i64)], rules: bool, fond: i64| {
        let kin = |p: &mut WorldPackage| p.kin = vec![(STEWARD, BOB, fond)];
        as_a_ruler(dials, rules, kin).map_or(0, |[_, much, _]| much)
    };
    // By fear, hard on whoever one does not care for.
    let cruel = [
        (MOTIVE_POWER, 90),
        (MOTIVE_KINDNESS, 20),
        (MOTIVE_COMPASSION, 20),
    ];
    assert!(fine(&cruel, true, 0) > fine(&cruel, false, 0));
    // By favours, easy on one's friends.
    let crooked = [(MOTIVE_HONOR, 5), (MOTIVE_STATUS, 90)];
    assert!(fine(&crooked, true, 9_000) < fine(&crooked, false, 9_000));
}

#[test]
fn whoever_puts_things_off_casts_nobody_out_for_as_little() {
    let cast_out = |rules: bool, above: i64| {
        let line = |p: &mut WorldPackage| p.judge_rules.as_mut().unwrap().banish_above = above;
        as_a_ruler(&[(MOTIVE_INDUSTRY, 5)], rules, line).map(|[kind, _, _]| kind == 2)
    };
    let blow = as_a_ruler(&[(MOTIVE_INDUSTRY, 5)], false, |_| {}).unwrap()[1];
    assert_eq!(cast_out(false, blow), Some(true));
    assert_eq!(cast_out(true, blow), Some(false));
    assert_eq!(
        cast_out(true, blow / 2),
        Some(true),
        "there is an end to it"
    );
}
