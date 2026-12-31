//! Mood (Vol. III Ch. 2; Amendment A-101): how things have been going for someone, all in all.
//!
//! A feeling is about someone, and passes. A mood is about nothing in particular, and is what they
//! leave behind: it moves, a little at a time, toward where all that one feels and lacks would have
//! it. One bad day hardly shows in it; a bad month does, and takes as long to get over.

use crate::schema::{
    ANGER, FEAR, FULFILMENT, GRATITUDE, GRIEF, GUILT, HEALTH, HUNGER, LONELINESS, MOOD, PRIDE,
    SHAME, SICKNESS, SOCIETY_BOND, STYLE, TEMPERAMENT, YEARNING,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

const FULL: i64 = 10_000;
/// `society.bond`: lovers — Society's.
const LOVERS: i64 = 1;
const SPOUSES: i64 = 3;
/// The dial of how bright a view one takes of things, and a dial's middle — Minds'.
const CHEER: i64 = 12;
const ORDINARY: i64 = 50;
/// Less of a change than this is no change of mood.
const NOTICED: i64 = 50;

const READS: &[FactType] = &[
    SICKNESS,
    ANGER,
    FEAR,
    GRATITUDE,
    FULFILMENT,
    GRIEF,
    GUILT,
    HEALTH,
    HUNGER,
    LONELINESS,
    MOOD,
    PRIDE,
    SHAME,
    YEARNING,
    SOCIETY_BOND,
    STYLE,
    TEMPERAMENT,
];
const WRITES: &[FactType] = &[MOOD];

kernel::world_rules! {
    /// What moods are made of (Amendment A-101). Without these, nobody has one.
    ///
    /// A mood runs from −10,000, despair, to 10,000. Each of these is how far a thing, felt in full,
    /// moves it.
    pub struct MoodRules in "rules.mood" {
        /// How often a mood moves, in seconds.
        step_seconds,
        /// How much of the way to where it is going, in percent.
        pace_percent,
        /// Where it is with nothing to move it.
        content,
        /// How much higher than that it is with the most cheerful, and lower with the gloomiest (Amendment
        /// A-123).
        cheerful,
        /// Having someone to love, who loves one.
        loved,
        /// Being proud.
        proud,
        /// Being grateful to someone.
        grateful,
        /// Grief, all of it together, down.
        grief,
        /// Loneliness, down.
        lonely,
        /// Hunger, down.
        hungry,
        /// Being hurt or ill, down.
        hurt,
        /// Being afraid of someone, down.
        afraid,
        /// Guilt over someone, down.
        guilty,
        /// Anger with someone, down.
        angry,
        /// Shame, down.
        ashamed,
        /// Having got what one wanted of one's life, up (Amendment A-113).
        fulfilled,
        /// Going without it, down.
        yearning,
        /// How much of their grief a word of comfort takes away, in percent, from one they think the
        /// world of (Amendment A-103).
        comfort_percent,
    }
}

/// Moves each person's mood toward what their days are like.
pub struct Moods {
    clock: SimClock,
    step: Step,
    rules: MoodRules,
}

impl Moods {
    /// By `rules`, on `clock`.
    pub fn new(clock: SimClock, rules: MoodRules) -> Self {
        let step = clock.step(rules.step_seconds.max(1) as u64 * 1000);
        Self { clock, step, rules }
    }

    /// Where the mood of `who` would come to rest, were things to stay as they are.
    fn rests_at(&self, view: &dyn CommittedView, who: EntityId, health: i64) -> i64 {
        let r = &self.rules;
        let at =
            |value| Level::from_value(value).map_or(0, |l| l.at(self.clock, view.tick(), 0, FULL));
        let own = |fact| {
            view.read(FactKey::new(who, fact))
                .map_or(0, |f| at(f.value))
        };
        let each = |fact| {
            view.read_about(who, fact)
                .into_iter()
                .map(|(_, f)| at(f.value))
        };
        let most = |fact| each(fact).max().unwrap_or(0);
        let loved = view
            .read_about(who, SOCIETY_BOND)
            .iter()
            .any(|(_, f)| matches!(f.value.as_int(), Some(LOVERS | SPOUSES)));
        let grief = each(GRIEF).sum::<i64>().min(FULL);
        let ill = view.read(FactKey::new(who, SICKNESS));
        let ill = ill.and_then(|f| f.value.as_int()).unwrap_or(0);
        let moves = [
            (r.proud, own(PRIDE)),
            (r.grateful, most(GRATITUDE)),
            (r.loved, if loved { FULL } else { 0 }),
            (-r.grief, grief),
            (-r.lonely, own(LONELINESS)),
            (-r.hungry, own(HUNGER)),
            (-r.hurt, (FULL - health).max(ill)),
            (-r.afraid, most(FEAR)),
            (-r.guilty, most(GUILT)),
            (-r.angry, most(ANGER)),
            (-r.ashamed, own(SHAME)),
            (r.fulfilled, own(FULFILMENT)),
            (-r.yearning, own(YEARNING)),
        ];
        let moved: i64 = moves.iter().map(|(by, felt)| by * felt / FULL).sum();
        let styles = view.read_all(FactKey::new(who, STYLE)).into_iter();
        let mut styles = styles.filter_map(|f| f.value.as_vec3());
        let cheer = styles.find(|[which, _, _]| *which == CHEER);
        let bright = cheer.map_or(0, |[_, dial, _]| r.cheerful * (dial - ORDINARY) / ORDINARY);
        (r.content + bright + moved).clamp(-FULL, FULL)
    }
}

impl System for Moods {
    fn id(&self) -> SystemId {
        SystemId::new("living.mood")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let mut out = Vec::new();
        for who in view.entities_with(TEMPERAMENT) {
            let health = view.read(FactKey::new(who, HEALTH));
            let health = health.and_then(|f| f.value.as_int()).unwrap_or(0);
            if health <= 0 {
                continue;
            }
            let rests = self.rests_at(view, who, health);
            let key = FactKey::new(who, MOOD);
            let was = view.read(key).and_then(|f| f.value.as_int());
            let now = match was {
                Some(was) => was + (rests - was) * self.rules.pace_percent.clamp(0, 100) / 100,
                None => rests,
            };
            if was.is_some_and(|was| (now - was).abs() < NOTICED) {
                continue;
            }
            let why = match was {
                Some(was) if now < was => "lowered",
                Some(_) => "lifted",
                None => "began",
            };
            let (set, why) = (Change::Set(Value::Int(now)), Cause::new(why));
            out.push(Proposal::new(self.id(), key, ctx.basis_tick(), set, why));
        }
        out
    }
}
