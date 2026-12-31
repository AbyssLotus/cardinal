//! What people are like, and what comes of it: traits (Amendment A-122), what the dials of style do
//! (A-123), getting on (A-124), being known (A-125), and becoming what one does (A-126). Each puts
//! different people in the same place, and has the same thing happen to them.

use information::impressions::thinks;
use information::schema::{
    ACT_SAY_AS, AFFECTION, HEARD, IMPRESSION, TALE, TALE_BY, TALE_KIND, TALE_TO,
};
use information::talk::{AGREE, BRING, REFUSE, REPROACH, TELL};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use living::schema::{ANGER, HEALTH, MOOD};
use minds::schema::*;
use minds::traits::OF_STYLE;
use packages::WorldPackage;
use physical::schema::CONTAINED_IN;
use reference::id::*;
use reference::{e, with_tick_seconds, City};
use society::schema::HEAD;

const TOWN: u64 = 10;
const HOUR: u64 = 60;
const DAY: u64 = 24 * HOUR;

/// Someone who decides for themself: who, what drives them, and how they go about things.
type Mind<'a> = (u64, &'a [(i64, i64)], &'a [(i64, i64)]);

/// `who` by Bob's lamp, side by side, at eleven in the morning, all alike of temperament and of
/// ordinary dials but as `are` says; only `decide` decide anything, once they are let go.
fn together(
    who: &[u64],
    are: &[Mind],
    decide: &[u64],
    change: impl FnOnce(&mut WorldPackage),
) -> City {
    let mut pkg = with_tick_seconds(60);
    pkg.minds.retain(|m| decide.contains(&m.0));
    pkg.motives = are.iter().map(|m| (m.0, m.1.to_vec())).collect();
    pkg.style = are.iter().map(|m| (m.0, m.2.to_vec())).collect();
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

/// Nobody comes to like anyone.
fn strangers(p: &mut WorldPackage) {
    p.information_rules.as_mut().unwrap().affection_per_hour = 0;
}

fn feels(city: &City, who: u64, fact: FactType, about: u64) -> i64 {
    let store = city.store();
    store
        .read(FactKey::pair(e(who), fact, e(about)))
        .and_then(|f| Level::from_value(f.value))
        .map_or(0, |l| l.at(SimClock::new(60_000), store.tick(), 0, 10_000))
}

/// The tale `who` has of `by` having done `kind`, and how sure of it they are.
fn tale(city: &City, who: u64, kind: i64, by: u64) -> Option<(EntityId, i64)> {
    let store = city.store();
    let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
    let mut held = store.read_about(e(who), TALE).into_iter();
    let held = held.find(|(t, _)| {
        is(*t, TALE_KIND, Value::Int(kind)) && is(*t, TALE_BY, Value::Entity(e(by)))
    });
    held.map(|(t, f)| (t, f.value.as_vec3().unwrap()[0]))
}

/// What `who` last heard `from` say to them.
fn heard(city: &City, who: u64, from: u64) -> Option<i64> {
    let said = city.store().read(FactKey::pair(e(who), HEARD, e(from)))?;
    Some(said.value.as_vec3()?[0])
}

fn world(change: impl Fn(String) -> String) -> Result<WorldPackage, packages::ParseError> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/ashford.world");
    packages::parse_world(&change(std::fs::read_to_string(path).unwrap()))
}

#[test]
fn a_trait_moves_the_dials_a_world_says_it_does() {
    let named = |words: &str| {
        let line = format!("[character]\n2999 = {words}\n");
        world(|w| w.replace("[character]\n", &line))
    };
    let of = |p: &WorldPackage, which: i64| {
        let own = p.style.iter().find(|(who, _)| *who == 2999).unwrap();
        own.1.iter().find(|(w, _)| *w == which).unwrap().1
    };
    let temper = |words: &str| of(&named(words).unwrap(), STYLE_TEMPER);
    assert_eq!(
        [
            temper("mildly hot_tempered"),
            temper("hot_tempered"),
            temper("very hot_tempered")
        ],
        [65, 80, 95]
    );
    // Nobody is both, nor what the world has no name for.
    for wrong in ["a_pushover, stubborn", "forgetful, sharp_witted", "wicked"] {
        assert!(named(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_hot_temper_flares_and_is_soon_over_and_the_unforgiving_do_not_get_over_it() {
    let struck = |temper: i64, forgiveness: i64| {
        let style = [(STYLE_TEMPER, temper), (STYLE_FORGIVENESS, forgiveness)];
        let mut city = together(&[ALICE, BOB], &[(ALICE, &[], &style)], &[], |_| {});
        city.strike(BOB, ALICE).run(5);
        let at_once = feels(&city, ALICE, ANGER, BOB);
        city.run(DAY);
        (at_once, at_once - feels(&city, ALICE, ANGER, BOB))
    };
    let all = [(20, 50), (50, 50), (80, 50), (50, 90), (50, 10)];
    let [calm, most, hot, lets_go, holds_on] = std::thread::scope(|s| {
        let each = all.map(|(temper, forgives)| s.spawn(move || struck(temper, forgives)));
        each.map(|one| one.join().unwrap())
    });
    assert!(
        calm.0 < most.0 && most.0 < hot.0,
        "{calm:?} {most:?} {hot:?}"
    );
    assert!(hot.1 > most.1, "it burns out the sooner: {hot:?} {most:?}");
    assert_eq!(lets_go.0, holds_on.0);
    assert!(lets_go.1 > 3 * holds_on.1, "{lets_go:?} {holds_on:?}");
}

#[test]
fn a_pushover_cannot_say_no_and_the_stubborn_can() {
    // Someone they are nothing to asks Alice to bring them something.
    let says = |firmness: i64, kindness: i64| {
        let (is, style) = ([(MOTIVE_KINDNESS, kindness)], [(STYLE_FIRMNESS, firmness)]);
        let mut city = together(&[ALICE, BOB], &[(ALICE, &is, &style)], &[ALICE], |p| {
            strangers(p);
        });
        city.release(ALICE);
        city.say(BOB, BRING, ALICE, LAMP);
        // What she says to that, whatever she says after.
        let answers = |c: &City| [AGREE, REFUSE].map(Some).contains(&heard(c, BOB, ALICE));
        city.run_until(10, answers);
        heard(&city, BOB, ALICE)
    };
    assert_eq!(says(50, 20), Some(REFUSE));
    assert_eq!(says(10, 20), Some(AGREE));
    assert_eq!(says(50, 90), Some(AGREE));
    assert_eq!(says(90, 90), Some(REFUSE));
}

#[test]
fn some_forget_what_others_remember() {
    let remembers = |memory: i64| {
        let style = [(STYLE_MEMORY, memory)];
        let mut city = together(&[ALICE, BOB, CAROL], &[(CAROL, &[], &style)], &[], |p| {
            p.tale_rules.as_mut().unwrap().remember_days = 4
        });
        city.strike(BOB, ALICE).run(5);
        assert!(tale(&city, CAROL, TALE_STRUCK, BOB).is_some());
        city.run(3 * DAY);
        tale(&city, CAROL, TALE_STRUCK, BOB).is_some()
    };
    // Three days, of what most would not forget for four.
    assert!(remembers(50));
    assert!(!remembers(10));
}

#[test]
fn a_stickler_has_a_word_for_whoever_does_wrong_to_anyone() {
    let scolds = |lawfulness: i64| {
        let style = [(STYLE_LAWFULNESS, lawfulness), (STYLE_CANDOUR, 70)];
        let mut city = together(
            &[ALICE, BOB, CAROL],
            &[(CAROL, &[], &style)],
            &[CAROL],
            |p| strangers(p),
        );
        city.strike(BOB, ALICE).run(3);
        city.release(CAROL);
        city.run_until(30, |c| heard(c, BOB, CAROL) == Some(REPROACH));
        heard(&city, BOB, CAROL) == Some(REPROACH)
    };
    assert!(scolds(100));
    assert!(!scolds(50));
    assert!(!scolds(0));
}

#[test]
fn a_gossip_tells_and_the_discreet_do_not() {
    let tells = |discretion: i64| {
        let style = [(STYLE_DISCRETION, discretion)];
        let mut city = together(
            &[ALICE, BOB, CAROL, FINN],
            &[(CAROL, &[], &style)],
            &[CAROL],
            |p| {
                strangers(p);
            },
        );
        // Finn sleeps through it.
        city.rest(FINN, true).run(5);
        city.strike(BOB, ALICE).run(3);
        assert!(tale(&city, FINN, TALE_STRUCK, BOB).is_none());
        city.rest(FINN, false);
        let known = tale(&city, CAROL, TALE_STRUCK, BOB).unwrap().0;
        city.release(CAROL);
        city.run(2 * HOUR);
        let told = city.store().read_all(FactKey::pair(e(CAROL), TOLD, known));
        told.iter().any(|f| f.value == Value::Entity(e(FINN)))
    };
    assert!(tells(0));
    assert!(!tells(100));
}

#[test]
fn some_believe_anyone_and_some_nobody() {
    let sure = |trustfulness: i64| {
        let style = [(STYLE_TRUSTFULNESS, trustfulness)];
        let mut city = together(&[ALICE, BOB, FINN], &[(FINN, &[], &style)], &[], strangers);
        // Finn sleeps through a blow, and is told of it.
        city.rest(FINN, true).run(5);
        city.strike(BOB, ALICE).run(5);
        assert!(tale(&city, FINN, TALE_STRUCK, BOB).is_none());
        city.rest(FINN, false).run(5);
        let known = tale(&city, ALICE, TALE_STRUCK, BOB).unwrap().0;
        city.say(ALICE, TELL, FINN, known.raw()).run(5);
        tale(&city, FINN, TALE_STRUCK, BOB).map_or(0, |t| t.1)
    };
    let (nobody, most, anyone) = (sure(10), sure(50), sure(90));
    assert!(nobody < most && most < anyone, "{nobody} {most} {anyone}");
}

#[test]
fn the_cheerful_are_happier_with_the_same_life() {
    let mood = |cheer: i64| {
        let style = [(STYLE_CHEER, cheer)];
        let mut city = together(&[ALICE, BOB], &[(ALICE, &[], &style)], &[], |_| {});
        city.run(DAY);
        city.int(ALICE, MOOD).unwrap()
    };
    let (gloomy, most, bright) = (mood(10), mood(50), mood(90));
    assert!(
        gloomy + 500 < most && most + 500 < bright,
        "{gloomy} {most} {bright}"
    );
}

#[test]
fn people_grow_fond_of_those_who_mind_about_the_same_things() {
    let fond = |his: &[(i64, i64)], how: &[(i64, i64)]| {
        let hers = [(MOTIVE_HONOR, 90), (MOTIVE_KINDNESS, 80)];
        let are: [Mind; 2] = [(ALICE, &hers, &[]), (BOB, his, how)];
        let mut city = together(&[ALICE, BOB], &are, &[], |p| {
            let rules = p.information_rules.as_mut().unwrap();
            rules.affection_per_hour = 5_000;
            for (_, t) in &mut p.temperament {
                *t = [5_000; 3];
            }
        });
        city.run(6 * HOUR);
        let held = city
            .store()
            .read(FactKey::pair(e(ALICE), AFFECTION, e(BOB)));
        held.unwrap().value.as_int().unwrap()
    };
    let alike = fond(&[(MOTIVE_HONOR, 90), (MOTIVE_KINDNESS, 80)], &[]);
    let unlike = fond(&[(MOTIVE_HONOR, 10), (MOTIVE_KINDNESS, 80)], &[]);
    let hot = fond(
        &[(MOTIVE_HONOR, 90), (MOTIVE_KINDNESS, 80)],
        &[(STYLE_TEMPER, 100), (STYLE_CHEER, 0)],
    );
    assert!(unlike < alike && hot < alike, "{alike} {unlike} {hot}");
}

#[test]
fn people_are_known_by_what_they_are_thought_to_have_done() {
    let mut city = together(&[ALICE, BOB, CAROL], &[], &[], |_| {});
    let temper = OF_STYLE + STYLE_TEMPER;
    let idea = |c: &City, who| thinks(c.store(), e(who), e(BOB), temper);
    assert_eq!(idea(&city, CAROL), 50);
    city.strike(BOB, ALICE).run(5);
    assert!(idea(&city, CAROL) > 55 && idea(&city, ALICE) > 55);
    // Nobody makes up their mind about themself by it; and it fades, if nothing bears it out.
    assert_eq!(idea(&city, BOB), 50);
    let was = idea(&city, CAROL);
    city.run(12 * DAY);
    assert!(idea(&city, CAROL) < was);
}

#[test]
fn one_becomes_what_one_does_and_comes_back_when_one_stops() {
    let style = |c: &City, who, which| minds::traits::dial_of(c.store(), e(who), OF_STYLE + which);
    let mut city = together(&[ALICE, BOB, CAROL, DAVE], &[], &[], |p| {
        let r = p.character_rules.as_mut().unwrap();
        (r.habit, r.habit_times, r.mellow_days) = (4, 2, 1);
    });
    city.strike(BOB, ALICE).run(5);
    assert_eq!(style(&city, BOB, STYLE_TEMPER), 50, "once is not a habit");
    city.strike(BOB, CAROL).run(5);
    assert_eq!(style(&city, BOB, STYLE_TEMPER), 54);
    city.run(6 * DAY);
    assert_eq!(style(&city, BOB, STYLE_TEMPER), 50);
    // And nothing is left of it to remember.
    assert!(city.read(BOB, NATURE).is_none());
}

#[test]
fn whoever_does_not_mind_lying_says_it_was_someone_they_have_a_grudge_against() {
    // Dave has hit Carol, and Bob hits Alice; Finn, who slept through both, has it from Carol.
    let blames_dave = |candour: i64| {
        let style = [(STYLE_CANDOUR, candour), (STYLE_DISCRETION, 0)];
        let who = [ALICE, BOB, CAROL, DAVE, FINN];
        let mut city = together(&who, &[(CAROL, &[], &style)], &[CAROL], strangers);
        city.rest(FINN, true).run(5);
        city.strike(DAVE, CAROL).run(5);
        city.strike(BOB, ALICE).run(5);
        // Whoever else was there sleeps now, and cannot say otherwise.
        for who in [ALICE, BOB, DAVE] {
            city.rest(who, true);
        }
        city.rest(FINN, false).run(3);
        city.release(CAROL);
        city.run(2 * HOUR);
        let store = city.store();
        let is = |t, fact, v| store.read(FactKey::new(t, fact)).map(|f| f.value) == Some(v);
        let of_alice: Vec<EntityId> = store
            .read_about(e(FINN), TALE)
            .into_iter()
            .map(|(t, _)| t)
            .filter(|t| is(*t, TALE_KIND, Value::Int(TALE_STRUCK)))
            .filter(|t| is(*t, TALE_TO, Value::Entity(e(ALICE))))
            .collect();
        assert!(!of_alice.is_empty(), "he was told");
        of_alice
            .iter()
            .any(|t| is(*t, TALE_BY, Value::Entity(e(DAVE))))
    };
    assert!(blames_dave(5));
    assert!(!blames_dave(50));
}

#[test]
fn some_forget_what_they_said_they_would_do() {
    let brings = |memory: i64| {
        let (is, style) = ([(MOTIVE_KINDNESS, 90)], [(STYLE_MEMORY, memory)]);
        let mut city = together(&[ALICE, BOB], &[(BOB, &is, &style)], &[BOB], |p| {
            strangers(p);
            p.nature_rules.as_mut().unwrap().forget_percent = 100;
        });
        city.release(BOB);
        city.say(ALICE, BRING, BOB, LAMP);
        city.run_until(10, |c| heard(c, ALICE, BOB) == Some(AGREE));
        assert_eq!(heard(&city, ALICE, BOB), Some(AGREE));
        // Something else comes between: two hours' sleep.
        city.rest(BOB, true).run(2 * HOUR);
        city.rest(BOB, false).run(3);
        city.release(BOB);
        city.run(HOUR);
        city.read(LAMP, CONTAINED_IN) == Some(Value::Entity(e(ALICE)))
    };
    assert!(brings(50));
    assert!(!brings(0));
}

#[test]
fn a_pushover_gives_in_to_a_threat() {
    // Bob, whom Alice has no other cause to fear, says what he will tell if she does not pay him.
    let says = |firmness: i64| {
        let style = [(STYLE_FIRMNESS, firmness)];
        let mut city = together(&[ALICE, BOB], &[(ALICE, &[], &style)], &[ALICE], strangers);
        city.strike(ALICE, BOB).run(5);
        let known = tale(&city, BOB, TALE_STRUCK, ALICE).unwrap().0;
        city.release(ALICE);
        city.say(BOB, SAY_DEMAND, ALICE, known.raw());
        let answers = |c: &City| [AGREE, REFUSE].map(Some).contains(&heard(c, BOB, ALICE));
        city.run_until(10, answers);
        heard(&city, BOB, ALICE)
    };
    assert_eq!(says(0), Some(AGREE));
    assert_eq!(says(100), Some(REFUSE));
}

#[test]
fn a_false_tale_makes_one_think_wrongly_of_someone() {
    // Finn slept through it, and Alice says that it was Dave who hit her.
    let mut city = together(&[ALICE, BOB, DAVE, FINN], &[], &[], strangers);
    city.rest(FINN, true).run(5);
    city.strike(BOB, ALICE).run(5);
    city.rest(FINN, false).rest(DAVE, true).run(5);
    let known = tale(&city, ALICE, TALE_STRUCK, BOB).unwrap().0;
    city.say(ALICE, TELL, FINN, known.raw());
    city.ask(ALICE, ACT_SAY_AS, Value::Entity(e(DAVE))).run(5);
    let temper = OF_STYLE + STYLE_TEMPER;
    let idea = |of| thinks(city.store(), e(FINN), e(of), temper);
    assert!(idea(DAVE) > 50, "he takes Dave for a brawler");
    assert_eq!(idea(BOB), 50, "and thinks nothing of Bob");
}

/// Has it that the first takes the second to be so, from that tick on.
struct Given(u64, u64, [i64; 2], u64);

impl System for Given {
    fn id(&self) -> SystemId {
        SystemId::new("test.given")
    }
    fn reads(&self) -> &'static [FactType] {
        &[]
    }
    fn writes(&self) -> &'static [FactType] {
        &[IMPRESSION]
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, _: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let key = FactKey::pair(e(self.0), IMPRESSION, e(self.1));
        let add = Change::Add(Value::Vec3([self.2[0], self.2[1], 0]));
        let given = Proposal::new(self.id(), key, ctx.basis_tick(), add, Cause::new("given"));
        (ctx.tick() == self.3)
            .then_some(given)
            .into_iter()
            .collect()
    }
}

#[test]
fn a_town_has_whom_it_takes_to_be_honest_for_its_head() {
    let next = |honest: u64| {
        let mut city = together(&[ALICE, BOB, STEWARD, FINN], &[], &[], |p| {
            strangers(p);
            for (town, people) in &mut p.towns {
                if *town == TOWN {
                    *people = vec![STEWARD, ALICE, BOB, FINN];
                }
            }
        });
        let at = city.tick + 1;
        city.attach(Box::new(Given(FINN, honest, [MOTIVE_HONOR, 100], at)));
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
