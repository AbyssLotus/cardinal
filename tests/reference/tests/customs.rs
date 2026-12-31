//! Customs (Amendment A-134): what people hold is done, and is not, when, and what comes of it.

use culture::schema::KEEPS;
use culture::{ALWAYS, FEASTED, GATHERED, GUEST, KINDRED, MOURNING};
use information::schema::{
    ACT_SAY_AS, PLEDGED, SEEMS_GUEST, TALE, TALE_AMID, TALE_BY, TALE_KIND, TALE_TO, TOWN_MOURNS,
};
use information::tales::{GAVE, INSULTED, STRUCK, TOOK};
use information::talk::{HUNGRY, TELL};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, GRATITUDE, HEALTH, PRIDE, SHAME};
use minds::schema::{
    GOAL, MOTIVE_COMPASSION, MOTIVE_HONOR, MOTIVE_KINDNESS, MOTIVE_SOCIABILITY, MOTIVE_VENGEANCE,
};
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::gatherings::WEDDING;
use society::schema::{GATHERING, MOURNS, SPOUSES};

const HOUR: u64 = 60;
const DAY: u64 = 24 * HOUR;

/// `who`, all of Ashford, side by side by Bob's lamp at eleven in the morning, where only `deciding`
/// decide anything, and nobody speaks but as they are told.
fn together(who: &[u64], deciding: &[u64], change: impl FnOnce(&mut WorldPackage)) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|m| deciding.contains(&m.0));
    pkg.speech_rules = None;
    pkg.company_rules = None;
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

/// The town is gathered by the lamp, all day.
fn gathered(p: &mut WorldPackage) {
    p.gatherings = vec![(ASHFORD, LAMP, 1)];
    let rules = p.gathering_rules.as_mut().unwrap();
    (rules.from_seconds, rules.to_seconds) = (3_600, 80_000);
}

fn custom(p: &mut WorldPackage, deed: i64, when: i64, much: i64) {
    p.customs.push((ASHFORD, [deed, when, much]));
}

/// How much `who` feels of `fact`, about `about` if about anyone.
fn feels(city: &City, who: u64, fact: FactType, about: Option<u64>) -> i64 {
    let key = match about {
        Some(about) => FactKey::pair(e(who), fact, e(about)),
        None => FactKey::new(e(who), fact),
    };
    let felt = city.store().read(key);
    felt.and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| {
            l.at(SimClock::new(60_000), city.store().tick(), 0, 10_000)
        })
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

fn amid(city: &City, tale: EntityId) -> i64 {
    let said = city.store().read(FactKey::new(tale, TALE_AMID));
    said.and_then(|f| f.value.as_int()).unwrap_or(0)
}

/// Makes some things so, once.
struct Given(Vec<(FactKey, Value)>, u64);

impl System for Given {
    fn id(&self) -> SystemId {
        SystemId::new("test.given")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[ANGER, HEALTH, MOURNS, PLEDGED]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let given = |(key, value): &(FactKey, Value)| {
            let (set, why) = (Change::Set(*value), Cause::new("given"));
            Proposal::new(self.id(), *key, ctx.basis_tick(), set, why)
        };
        match ctx.tick() == self.1 {
            true => self.0.iter().map(given).collect(),
            false => Vec::new(),
        }
    }
}

fn give(city: &mut City, facts: Vec<(FactKey, Value)>) {
    let at = city.store().tick() + 1;
    city.attach(Box::new(Given(facts, at)));
    city.run(3);
}

fn mourning() -> Vec<(FactKey, Value)> {
    vec![(FactKey::new(e(ASHFORD), MOURNS), Value::Entity(e(GWEN)))]
}

/// Erin's anger with Alice, and Alice's shame, once Alice has struck Bob before her.
fn a_blow(change: impl FnOnce(&mut WorldPackage)) -> [i64; 2] {
    let mut city = together(&[ALICE, BOB, ERIN], &[], change);
    city.strike(ALICE, BOB).run(6);
    assert!(tale(&city, ERIN, STRUCK, ALICE, BOB).is_some());
    [
        feels(&city, ERIN, ANGER, Some(ALICE)),
        feels(&city, ALICE, SHAME, None),
    ]
}

#[test]
fn what_is_not_done_shocks_whoever_holds_to_it() {
    let held = |p: &mut WorldPackage| custom(p, STRUCK, GATHERED, -8_000);
    let plain = a_blow(gathered);
    let kept = a_blow(|p| {
        gathered(p);
        held(p);
    });
    let [(angry, shocked), (at_ease, ashamed)] = [(plain[0], kept[0]), (plain[1], kept[1])];
    assert!(shocked > angry + 500, "{shocked} against {angry}");
    assert!(ashamed > at_ease + 2_000, "{ashamed} against {at_ease}");
    // At any other time it is a blow like another.
    assert_eq!(a_blow(held), a_blow(|_| {}));
}

#[test]
fn what_is_done_to_others_makes_one_indignant_and_no_more() {
    // Erin's anger with Alice, and Bob's, once she has struck him four times.
    let angry = |held: bool| {
        let mut city = together(&[ALICE, BOB, ERIN], &[], |p| {
            gathered(p);
            if held {
                custom(p, STRUCK, ALWAYS, -8_000);
            }
        });
        for _ in 0..4 {
            city.strike(ALICE, BOB).run(6);
        }
        [ERIN, BOB].map(|who| feels(&city, who, ANGER, Some(ALICE)))
    };
    let ([erin, bob], [plain, his]) = (angry(true), angry(false));
    let most = with_tick_seconds(120).shock_rules.unwrap().indignant;
    assert!(
        erin > plain && erin <= plain + most,
        "{erin} against {plain}"
    );
    assert_eq!(bob, his, "whoever it was done to minds it as it is");
}

#[test]
fn whoever_only_hits_back_shocks_the_less() {
    // Erin's anger with Alice, who has struck Bob for having struck her.
    let angry = |answered: i64| {
        let mut city = together(&[ALICE, BOB, ERIN], &[], |p| {
            custom(p, STRUCK, ALWAYS, -10_000);
            p.feeling_rules.as_mut().unwrap().answered_percent = answered;
        });
        city.strike(BOB, ALICE).run(6);
        city.strike(ALICE, BOB).run(6);
        feels(&city, ERIN, ANGER, Some(ALICE))
    };
    assert_eq!(angry(0), 0);
    assert!(angry(100) > 0);
}

/// Erin's thanks to Alice, and Alice's pride, once Alice has given Bob the lamp before her.
fn a_gift(guest: bool, held: bool) -> [i64; 2] {
    let mut city = together(&[ALICE, BOB, ERIN], &[], |p| {
        if held {
            custom(p, GAVE, GUEST, 8_000);
        }
        if guest {
            p.towns[0].1.retain(|who| *who != BOB);
        }
        let lamp = p.owners.iter_mut().find(|o| o.0 == LAMP).unwrap();
        lamp.1 = ALICE;
    });
    city.take(ALICE, LAMP).run(2);
    city.drop_into(ALICE, LAMP, BOB).run(5);
    let gift = tale(&city, ERIN, GAVE, ALICE, BOB).expect("she saw it");
    assert_eq!(amid(&city, gift), if guest { GUEST } else { 0 });
    let seems = FactKey::pair(e(ERIN), SEEMS_GUEST, e(BOB));
    assert_eq!(city.store().read(seems).is_some(), guest);
    [
        feels(&city, ERIN, GRATITUDE, Some(ALICE)),
        feels(&city, ALICE, PRIDE, None),
    ]
}

#[test]
fn what_does_one_credit_is_thought_well_of() {
    let (plain, kept) = (a_gift(true, false), a_gift(true, true));
    for (plain, kept) in plain.into_iter().zip(kept) {
        assert!(kept > plain + 1_000, "{kept} against {plain}");
    }
    assert_eq!(a_gift(false, true), a_gift(false, false), "to one of them");
}

#[test]
fn a_tale_tells_what_it_was_done_amid_whoever_is_blamed_for_it() {
    // Dave is asleep, and has it from Erin, who says that it was Finn.
    let mut city = together(&[ALICE, BOB, ERIN, DAVE], &[], gathered);
    city.rest(DAVE, true).run(3);
    let word = |a, b| {
        let key = FactKey::pair(e(a), PLEDGED, e(b));
        (key, Value::Vec3([SPOUSES, 0, 0]))
    };
    let mut so = mourning();
    so.extend([word(ALICE, BOB), word(BOB, ALICE)]);
    give(&mut city, so);
    city.run(HOUR);
    city.strike(ALICE, BOB).run(6);
    let blow = tale(&city, ERIN, STRUCK, ALICE, BOB).unwrap();
    let all = GATHERED + MOURNING + KINDRED;
    assert_eq!(amid(&city, blow), all);
    city.rest(DAVE, false).run(3);
    city.say(ERIN, TELL, DAVE, blow.raw());
    city.ask(ERIN, ACT_SAY_AS, Value::Entity(e(FINN))).run(5);
    let heard = tale(&city, DAVE, STRUCK, FINN, BOB).expect("he was told so");
    assert_eq!(amid(&city, heard), all);
}

/// Whether Bob, who is as vengeful as they come, strikes Erin back.
fn strikes_back(change: impl FnOnce(&mut WorldPackage)) -> bool {
    let mut city = together(&[BOB, ERIN], &[BOB], |p| {
        let dials = [
            (MOTIVE_VENGEANCE, 95),
            (MOTIVE_HONOR, 10),
            (MOTIVE_COMPASSION, 10),
            (MOTIVE_SOCIABILITY, 100),
        ];
        p.motives = vec![(BOB, dials.to_vec())];
        change(p);
    });
    city.strike(ERIN, BOB).run(3);
    city.release(BOB).run(3 * HOUR);
    tale(&city, ERIN, STRUCK, BOB, ERIN).is_some()
}

#[test]
fn one_keeps_ones_hands_to_oneself_where_it_is_not_done() {
    assert!(strikes_back(gathered));
    let held = |p: &mut WorldPackage| custom(p, STRUCK, GATHERED, -10_000);
    assert!(strikes_back(held), "nobody is gathered");
    assert!(!strikes_back(|p| {
        gathered(p);
        held(p);
    }));
}

/// Whether Dave, who likes glass and has few scruples, helps himself to Bob's lamp.
fn helps_himself(much: i64) -> bool {
    let mut city = together(&[DAVE], &[DAVE], |p| {
        p.motives = vec![(DAVE, vec![(MOTIVE_HONOR, 25), (MOTIVE_COMPASSION, 25)])];
        if much > 0 {
            custom(p, TOOK, ALWAYS, -much);
        }
    });
    city.release(DAVE).run(4 * HOUR);
    city.chronicle.iter().any(|c| {
        c.subject() == e(LAMP)
            && c.fact_type() == CONTAINED_IN
            && c.value() == Some(Value::Entity(e(DAVE)))
    })
}

#[test]
fn it_costs_more_scruples_to_take_where_it_is_not_done() {
    assert!(helps_himself(0));
    assert!(!helps_himself(10_000));
}

/// Whether Bob, who is angry with Alice, insults her.
fn insults(change: impl FnOnce(&mut WorldPackage)) -> bool {
    let rules = with_tick_seconds(60).speech_rules;
    let mut city = together(&[ALICE, BOB], &[BOB], |p| {
        p.speech_rules = rules;
        p.motives = vec![(BOB, vec![(MOTIVE_HONOR, 20)])];
        change(p);
    });
    city.strike(ALICE, BOB).run(6);
    city.release(BOB).run(HOUR);
    tale(&city, ALICE, INSULTED, BOB, ALICE).is_some()
}

#[test]
fn one_holds_ones_tongue_where_it_is_not_done() {
    assert!(insults(gathered));
    assert!(!insults(|p| {
        gathered(p);
        custom(p, INSULTED, GATHERED, -10_000);
    }));
}

/// Whether Erin, who is only so kind, brings Alice, who is hungry and not from here, something to eat.
fn feeds(kind: i64, much: i64) -> bool {
    let mut city = together(&[ALICE, ERIN], &[ERIN], |p| {
        p.motives = vec![(
            ERIN,
            vec![(MOTIVE_KINDNESS, kind), (MOTIVE_COMPASSION, kind)],
        )];
        p.towns[0].1.retain(|who| *who != ALICE);
        if much > 0 {
            custom(p, GAVE, GUEST, much);
        }
    });
    city.release(ERIN);
    city.say(ALICE, HUNGRY, ERIN, 0).run(3 * HOUR);
    tale(&city, ALICE, GAVE, ERIN, ALICE).is_some()
}

#[test]
fn one_goes_further_to_feed_a_guest_where_that_is_done() {
    assert!(!feeds(8, 0));
    assert!(feeds(8, 10_000));
}

#[test]
fn a_town_mourns_its_dead_for_some_days() {
    let mut city = together(&[ALICE, BOB], &[], |p| {
        p.gatherings = vec![(ASHFORD, TREE, 0)];
        p.gathering_rules.as_mut().unwrap().mourn_days = 2;
    });
    let dead = Some(Value::Entity(e(BOB)));
    give(
        &mut city,
        vec![(FactKey::new(e(BOB), HEALTH), Value::Int(0))],
    );
    city.run(5);
    assert_eq!(city.read(ASHFORD, MOURNS), dead);
    assert_eq!(city.read(ALICE, TOWN_MOURNS), dead, "and she knows it");
    city.run(2 * DAY - 2 * HOUR);
    assert_eq!(city.read(ASHFORD, MOURNS), dead);
    city.run(3 * HOUR);
    assert_eq!(city.read(ASHFORD, MOURNS), None);
    assert_eq!(city.read(ALICE, TOWN_MOURNS), None);
}

/// Whether Alice makes for a feast, while the town mourns.
fn goes_to_feast(much: i64) -> bool {
    let mut city = together(&[ALICE], &[ALICE], |p| {
        p.gatherings = vec![(ASHFORD, TREE, 1)];
        p.motives = vec![(ALICE, vec![(MOTIVE_SOCIABILITY, 80)])];
        if much > 0 {
            custom(p, FEASTED, MOURNING, -much);
        }
    });
    give(&mut city, mourning());
    city.release(ALICE);
    city.run(9 * HOUR);
    let on = city.read(ASHFORD, GATHERING).and_then(|v| v.as_vec3());
    assert!(on.is_some_and(|[kind, _, _]| kind != WEDDING));
    city.chronicle.iter().any(|x| {
        x.subject() == e(ALICE) && x.fact_type() == GOAL && x.cause().event() == "gathering"
    })
}

#[test]
fn nobody_who_holds_to_it_makes_merry_in_mourning() {
    assert!(goes_to_feast(0));
    assert!(!goes_to_feast(9_000));
}

#[test]
fn a_town_holds_what_its_world_says_and_a_world_without_culture_nothing() {
    let city = City::from(with_tick_seconds(60));
    let holds = |who| city.store().read_all(FactKey::new(e(who), KEEPS)).len();
    assert_eq!(holds(ALICE), 4);
    let mut pkg = with_tick_seconds(60);
    pkg.manifest.domains.retain(|d| d != "culture");
    let city = City::from(pkg);
    assert!(city.store().entities_with(KEEPS).is_empty());
    let text =
        |line: &str| reference::ASHFORD.replace("[customs]\n", &format!("[customs]\n{line}\n"));
    for wrong in [
        "10 = never sang gathered 100",
        "10 = never struck sometimes 100",
        "10 = often struck gathered 100",
        "10 = never struck gathered 0",
        "10 = never struck gathered 100", // twice
        "10 = never struck gathered",
    ] {
        assert!(packages::parse_world(&text(wrong)).is_err(), "{wrong}");
    }
    assert!(packages::parse_world(&text("10 = never courted kin 100")).is_ok());
}
