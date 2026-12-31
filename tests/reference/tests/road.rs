//! What exile makes of people (Amendments A-137 to A-139): how each takes it, what they say of it where
//! they come to, and who goes home.

use culture::schema::NAME;
use information::schema::{CAST_OUT, LET_BACK, RESPECT, TALE, TALE_BY, TALE_KIND, TALE_TO, TRUST};
use information::tales::{APOLOGISED, BANISHED, STRUCK};
use information::talk::TELL;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::hierarchy::ancestry;
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GUILT};
use minds::road::{BITTER, HARDENED, HUMBLED};
use minds::schema::{
    EXILED, MOTIVE, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_VENGEANCE, STYLE, STYLE_BOLDNESS,
    STYLE_CANDOUR,
};
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, well_fed, with_tick_seconds, City};
use society::schema::{ACT_JUDGE, MEMBER};

const FENWICK: u64 = 20;
/// Two minutes a tick.
const HOUR: u64 = 30;
const DAY: u64 = 24 * HOUR;

/// Osric casts Bob out, when it is time.
struct CastsOut(u64);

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
        let now = ctx.tick() == self.0;
        now.then_some(judges).into_iter().collect()
    }
}

/// Bob is as feeling and honourable as `conscience`, and as vengeful as `vengeance`.
fn like(conscience: i64, vengeance: i64) -> Vec<(u64, Vec<(i64, i64)>)> {
    let dials = [
        (MOTIVE_HONOR, conscience),
        (MOTIVE_COMPASSION, conscience),
        (MOTIVE_VENGEANCE, vengeance),
    ];
    vec![(BOB, dials.to_vec())]
}

/// Bob, Alice and Osric by Bob's lamp, at ten in the morning; where Bob strikes Alice, if he `did`, and is
/// cast out for it, or for nothing. Only he decides anything, once released.
fn cast_out(did: bool, change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = well_fed(with_tick_seconds(120));
    pkg.minds.retain(|(who, _)| *who == BOB);
    pkg.speech_rules = None;
    pkg.company_rules = None;
    pkg.style.clear();
    pkg.kin.clear();
    pkg.gatherings.clear();
    pkg.government.clear();
    pkg.fear_rules = None;
    pkg.stranger_rules.as_mut().unwrap().stay_days = 1;
    let lamp = pkg.positions.iter().find(|p| p.entity_id == LAMP).unwrap();
    let (x, y) = (lamp.x, lamp.y);
    for (n, who) in [ALICE, BOB, STEWARD].iter().enumerate() {
        let body = pkg.organisms.iter_mut().find(|o| o.id == *who).unwrap();
        body.region_id = KITCHEN;
        let at = pkg.positions.iter_mut().find(|p| p.entity_id == *who);
        let at = at.unwrap();
        (at.x, at.y) = (x + 60 * (n as i64 - 1), y + 60);
    }
    change(&mut pkg);
    let mut city = City::from(pkg);
    for who in [ALICE, BOB, STEWARD] {
        city.rest(who, false);
    }
    city.run(10 * HOUR);
    if did {
        city.strike(BOB, ALICE);
    }
    city.run(5);
    let at = city.store().tick() + 1;
    city.attach(Box::new(CastsOut(at)));
    city.run(5);
    let told = city
        .store()
        .read(FactKey::pair(e(BOB), CAST_OUT, e(ASHFORD)));
    assert!(told.is_some());
    city
}

fn taken(city: &City) -> Option<[i64; 3]> {
    city.read(BOB, EXILED).and_then(|v| v.as_vec3())
}

/// Bob's dial `which` of `fact`.
fn dial(city: &City, fact: FactType, which: i64) -> i64 {
    let dials = city.store().read_all(FactKey::new(e(BOB), fact));
    let mut dials = dials.into_iter().filter_map(|f| f.value.as_vec3());
    dials
        .find(|[w, _, _]| *w == which)
        .map_or(50, |[_, dial, _]| dial)
}

/// What Bob feels of `fact` about `about` now.
fn feels(city: &City, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(BOB), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(120_000), store.tick(), 0, 10_000))
}

/// The tale of `by` having done `kind` to `to` that `who` believes, if any.
fn tale(city: &City, who: u64, kind: i64, by: u64, to: u64) -> Option<EntityId> {
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let mut told = store.read_about(e(who), TALE).into_iter().map(|(t, _)| t);
    told.find(|t| {
        is(*t, TALE_KIND, Value::Int(kind))
            && is(*t, TALE_BY, Value::Entity(e(by)))
            && is(*t, TALE_TO, Value::Entity(e(to)))
    })
}

fn is_in(city: &City, who: u64, town: u64) -> bool {
    ancestry(city.store(), e(who), CONTAINED_IN).contains(&e(town))
}

#[test]
fn each_takes_it_as_they_are_and_as_they_think_they_deserved() {
    let osric = STEWARD as i64;
    let how =
        |did, conscience, vengeance| cast_out(did, |p| p.motives = like(conscience, vengeance));
    let motives = |city: &City| {
        [MOTIVE_HONOR, MOTIVE_COMPASSION, MOTIVE_VENGEANCE].map(|m| dial(city, MOTIVE, m))
    };
    let humbled = how(true, 60, 60);
    assert_eq!(taken(&humbled), Some([HUMBLED, osric, ALICE as i64]));
    assert_eq!(motives(&humbled), [66, 66, 54]);
    let hardened = how(true, 40, 50);
    assert_eq!(taken(&hardened), Some([HARDENED, osric, ALICE as i64]));
    assert_eq!(motives(&hardened), [40, 34, 50]);
    let style = [STYLE_CANDOUR, STYLE_BOLDNESS].map(|s| dial(&hardened, STYLE, s));
    assert_eq!(style, [44, 56]);
    let bitter = how(true, 40, 60);
    assert_eq!(taken(&bitter), Some([BITTER, osric, ALICE as i64]));
    // However good someone is, it is bitter to be cast out for nothing.
    let wronged = how(false, 60, 40);
    assert_eq!(taken(&wronged), Some([BITTER, osric, 0]));
    assert_eq!(motives(&wronged), [54, 60, 46]);
}

/// What Bob feels, five days after he was cast out, of guilt over Alice and of anger with Osric.
fn five_days_on(did: bool, nursed: bool) -> [i64; 2] {
    let mut city = cast_out(did, |p| {
        p.motives = like(60, 40);
        if !nursed {
            p.nursed_rules = None;
        }
    });
    city.run(5 * DAY);
    [feels(&city, GUILT, ALICE), feels(&city, ANGER, STEWARD)]
}

#[test]
fn the_humbled_nurse_their_guilt() {
    let ([guilt, _], [without, _]) = (five_days_on(true, true), five_days_on(true, false));
    assert!(guilt > 5_500, "{guilt}");
    assert!(without < 4_500, "{without}: he would be getting over it");
}

#[test]
fn the_bitter_nurse_their_anger() {
    let ([_, anger], [_, without]) = (five_days_on(false, true), five_days_on(false, false));
    assert!(anger > 5_500, "{anger}");
    assert!(without < 4_500, "{without}: he would be getting over it");
}

#[test]
fn nobody_is_themself_again_till_they_may_go_home() {
    let honour = |days: i64| {
        let mut city = cast_out(false, |p| {
            p.motives = like(60, 40);
            p.character_rules.as_mut().unwrap().mellow_days = 1;
            p.judgement_rules.as_mut().unwrap().banish_days = days;
        });
        city.run(5 * DAY);
        dial(&city, MOTIVE, MOTIVE_HONOR)
    };
    assert_eq!(honour(30), 54);
    assert!(honour(1) > 54);
}

/// Whether Bob, cast out for striking Alice, and like that, tells Erin, whom he comes upon, that he was;
/// and what she makes of him, respect and trust.
fn tells(conscience: i64) -> (bool, [i64; 2]) {
    let rules = with_tick_seconds(120).speech_rules;
    let mut city = cast_out(true, |p| {
        p.speech_rules = rules;
        p.motives = like(conscience, 50);
        p.exile_rules = None;
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        // Erin knows nothing of it: she is upstairs, and of Fenwick.
        p.towns
            .iter_mut()
            .for_each(|(_, all)| all.retain(|who| *who != ERIN));
        let erin = p.organisms.iter_mut().find(|o| o.id == ERIN).unwrap();
        erin.region_id = BEDROOM;
    });
    city.rest(ERIN, false).run(2);
    assert!(tale(&city, ERIN, BANISHED, STEWARD, BOB).is_none());
    city.go(ERIN, KITCHEN, 140).run(HOUR / 2);
    city.release(BOB).run(3 * HOUR);
    let thinks = [RESPECT, TRUST].map(|fact| {
        let held = city.store().read(FactKey::pair(e(ERIN), fact, e(BOB)));
        held.and_then(|f| f.value.as_int()).unwrap_or(0)
    });
    let knows = tale(&city, ERIN, BANISHED, STEWARD, BOB).is_some();
    (knows, thinks)
}

#[test]
fn the_humbled_own_up_and_are_thought_the_better_of_and_the_hardened_do_not() {
    let (told, [respect, trust]) = tells(60);
    assert!(told);
    assert!(respect > 0 && trust > 0, "{respect}, and {trust}");
    assert_eq!(tells(30).0, false);
}

/// Bob in Fenwick, in Maud's hall with her and two more of her people, where `told` tells them of him.
fn in_fenwick(told: Option<u64>) -> City {
    let theirs = [4101, 4102, 4103];
    let mut city = cast_out(true, |p| {
        p.motives = like(60, 50);
        p.exile_rules = None;
        p.minds.clear();
        let fenwick = p.towns.iter_mut().find(|(t, _)| *t == FENWICK).unwrap();
        fenwick.1 = theirs.to_vec();
    });
    for who in theirs.into_iter().chain([BOB, STEWARD]) {
        city.rest(who, false).go(who, 4001, 10_000);
    }
    city.run(4 * HOUR);
    for who in theirs.into_iter().chain([BOB, STEWARD]) {
        assert!(is_in(&city, who, 4001), "{who} is in {}", city.room_of(who));
    }
    let of = tale(&city, BOB, BANISHED, STEWARD, BOB).unwrap();
    for (who, to) in told.into_iter().flat_map(|w| theirs.map(|t| (w, t))) {
        city.say(who, TELL, to, of.raw()).run(3);
    }
    city
}

/// His name there two days on, and whether he has come to be one of them.
fn two_days_on(told: Option<u64>) -> (Option<i64>, bool) {
    let mut city = in_fenwick(told);
    city.run(2 * DAY + 2 * HOUR);
    let name = city.store().read(FactKey::pair(e(FENWICK), NAME, e(BOB)));
    let name = name.and_then(|f| f.value.as_vec3());
    let of = city.read(BOB, MEMBER);
    (
        name.map(|[much, ..]| much),
        of == Some(Value::Entity(e(FENWICK))),
    )
}

#[test]
fn where_nobody_knows_of_it_one_begins_again() {
    assert_eq!(two_days_on(None), (None, true));
}

#[test]
fn what_one_says_of_oneself_is_not_held_against_one() {
    assert_eq!(two_days_on(Some(BOB)), (None, true));
}

#[test]
fn ones_name_follows_one_if_someone_brings_the_story() {
    let (name, one_of_them) = two_days_on(Some(STEWARD));
    assert!(name.unwrap() < -3_000, "{name:?}");
    assert!(!one_of_them, "they will not have him yet");
}

/// Bob, cast out for three days, and like that, for having struck Alice, or for nothing; four days
/// after he may go home.
fn home_again(did: bool, conscience: i64, vengeance: i64) -> City {
    let words = with_tick_seconds(120).speech_rules;
    let mut city = cast_out(did, |p| {
        p.speech_rules = words;
        p.motives = like(conscience, vengeance);
        p.judgement_rules.as_mut().unwrap().banish_days = 3;
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        p.name_rules = None;
    });
    // She sleeps till he is gone.
    city.rest(ALICE, true).release(BOB);
    city.run(3 * DAY - 2 * HOUR);
    assert!(is_in(&city, BOB, FENWICK));
    city.rest(ALICE, false);
    let of = Some(Value::Entity(e(FENWICK)));
    assert_eq!(city.read(BOB, MEMBER), of, "he belongs there by now");
    city.run(3 * HOUR);
    let back = city
        .store()
        .read(FactKey::pair(e(BOB), LET_BACK, e(ASHFORD)));
    assert!(back.is_some(), "and may go home");
    assert_eq!(did_so(&city), (false, false), "nothing is put right yet");
    city.run(4 * DAY);
    city
}

/// Whether Bob has said he is sorry to Alice, and whether he has struck Osric.
fn did_so(city: &City) -> (bool, bool) {
    (
        tale(city, ALICE, APOLOGISED, BOB, ALICE).is_some(),
        tale(city, STEWARD, STRUCK, BOB, STEWARD).is_some(),
    )
}

#[test]
fn the_humbled_go_back_to_put_it_right() {
    let sorry = home_again(true, 70, 40);
    assert_eq!(did_so(&sorry), (true, false));
    assert_eq!(taken(&sorry), None, "it is behind him");
    // He goes to be there again, and not only for as long as it takes to say so.
    let there = since(true, 70, 40, false);
    assert!(is_in(&there, BOB, ASHFORD));
}

/// Bob, cast out for having struck Alice, or for nothing, and like that, who has been in Fenwick ever
/// since, and decides for himself from when he may go home; two days later.
fn since(did: bool, conscience: i64, vengeance: i64, regard: bool) -> City {
    let mut city = cast_out(did, |p| {
        p.regard_rules = p.regard_rules.filter(|_| regard);
        p.motives = like(conscience, vengeance);
        p.judgement_rules.as_mut().unwrap().banish_days = 3;
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        p.name_rules = None;
    });
    city.go(BOB, 4001, 10_000);
    city.run(3 * DAY + HOUR);
    assert!(is_in(&city, BOB, FENWICK));
    let of = Some(Value::Entity(e(FENWICK)));
    assert_eq!(city.read(BOB, MEMBER), of, "he belongs there by now");
    city.release(BOB).run(2 * DAY);
    city
}

#[test]
fn the_vengeful_go_back_for_revenge() {
    let vengeful = since(false, 20, 95, true);
    assert_eq!(did_so(&vengeful), (false, true));
    assert_eq!(taken(&vengeful), None, "they are quits");
    // Or, if it does not come to blows, to be where the one is who did it to them.
    let sore = since(false, 85, 65, true);
    assert_eq!(did_so(&sore), (false, false));
    assert!(is_in(&sore, BOB, ASHFORD));
    assert!(taken(&sore).is_some(), "it is not behind him");
}

#[test]
fn the_bitter_who_are_not_vengeful_never_go_back() {
    let bitter = home_again(false, 50, 30);
    assert!(is_in(&bitter, BOB, FENWICK), "he will not set foot there");
    assert!(taken(&bitter).is_some());
}

#[test]
fn the_hardened_who_belong_elsewhere_stay_there() {
    let hardened = home_again(true, 30, 40);
    assert!(is_in(&hardened, BOB, FENWICK));
    assert_eq!(taken(&hardened), None, "he is somebody else's by now");
}

#[test]
fn whoever_is_let_back_and_belongs_nowhere_goes_home_and_has_to_be_taken_in() {
    let mut city = cast_out(true, |p| {
        p.motives = like(30, 40);
        p.judgement_rules.as_mut().unwrap().banish_days = 2;
        p.stranger_rules.as_mut().unwrap().stay_days = 3;
        p.roles.clear();
        p.post_rules = None;
        p.routines.clear();
        p.name_rules = None;
    });
    city.release(BOB);
    city.run(2 * DAY - HOUR);
    assert!(is_in(&city, BOB, FENWICK));
    city.run(DAY);
    assert!(is_in(&city, BOB, ASHFORD));
    assert_eq!(city.read(BOB, MEMBER), None, "not at once");
    city.run(4 * DAY);
    assert_eq!(city.read(BOB, MEMBER), Some(Value::Entity(e(ASHFORD))));
    let back = city
        .store()
        .read(FactKey::pair(e(BOB), LET_BACK, e(ASHFORD)));
    assert!(back.is_none());
}
