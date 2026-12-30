//! Birth (Vol. III Ch. 2; Amendment A-118): a married couple may come to expect a child, and in time it is
//! born. Living Systems gives it a body's needs, and says whose it is ([`BIRTH`]); the tick after,
//! every other domain gives it what is theirs to give.

use crate::schema::{
    BEARS, BIRTH, BODY_HEAT, BORN, BUILD, EXPECTING, FATIGUE, HEALTH, HUNGER, INFANT, PARENT, REST,
    SIGHT_RANGE, SOCIETY_BOND, STRENGTH, VIGOUR, YOUTH,
};
use crate::systems::alive;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

const FULL: i64 = 10_000;
const DAY_MS: i64 = 86_400_000;
/// [`SOCIETY_BOND`]: married — Society's.
const SPOUSES: i64 = 3;
/// How many days past its time a child is born wherever its parent is.
const LATEST: i64 = 3;

kernel::world_rules! {
    /// How families grow (Amendment A-118). Without these, they do not.
    pub struct FamilyRules in "rules.family" {
        /// Of a million married couples who can have a child, how many come to expect one in a day.
        expects_per_million_day,
        /// Until what age one can bear a child.
        until_years,
        /// For how many days one expects it.
        carries_days,
        /// How much of one's vigour that takes, by the end, in percent.
        slows_percent,
        /// How hungry is too hungry to come to expect one.
        hungry_above,
        /// How much of its hunger being looked after takes from a child too little to walk.
        feeds,
        /// How much hungrier that makes whoever does it.
        feeding_costs,
    }
}

const READS: &[FactType] = &[
    BEARS,
    BIRTH,
    BODY_HEAT,
    BORN,
    BUILD,
    EXPECTING,
    FATIGUE,
    HEALTH,
    HUNGER,
    REST,
    SIGHT_RANGE,
    SOCIETY_BOND,
    STRENGTH,
    YOUTH,
];
const WRITES: &[FactType] = &[
    BEARS,
    BIRTH,
    BODY_HEAT,
    BORN,
    BUILD,
    EXPECTING,
    FATIGUE,
    HEALTH,
    HUNGER,
    INFANT,
    PARENT,
    SIGHT_RANGE,
    STRENGTH,
    VIGOUR,
    YOUTH,
];

/// Has families grow.
pub struct Births {
    clock: SimClock,
    daily: Step,
    ages: crate::ages::AgeRules,
    rules: FamilyRules,
}

impl Births {
    /// By `rules`, of people who live as long as `ages` says, on `clock`.
    pub fn new(clock: SimClock, ages: crate::ages::AgeRules, rules: FamilyRules) -> Self {
        let daily = clock.step(DAY_MS as u64);
        Self {
            clock,
            daily,
            ages,
            rules,
        }
    }

    /// To whom `who`, who can bear a child, is married, if the two of them can have one.
    fn partner(&self, view: &dyn CommittedView, who: EntityId) -> Option<EntityId> {
        let bears =
            |e| view.read(FactKey::new(e, BEARS)).map(|f| f.value) == Some(Value::Bool(true));
        let grown = |e| {
            view.read(FactKey::new(e, YOUTH)).is_none()
                && view.read(FactKey::new(e, BORN)).is_some()
                && alive(view, e)
        };
        let fed = |e| {
            let hunger = view.read(FactKey::new(e, HUNGER));
            let hunger = hunger.and_then(|f| Level::from_value(f.value));
            hunger.map_or(0, |l| l.at(self.clock, view.tick(), 0, FULL)) < self.rules.hungry_above
        };
        let born = view.read(FactKey::new(who, BORN))?.value.as_int()?;
        let age = self.clock.ms_at(view.tick()) as i64 - born;
        let until = self.rules.until_years * self.ages.year_days.max(1) * DAY_MS;
        if !bears(who) || !grown(who) || !fed(who) || age >= until {
            return None;
        }
        let bonds = view.read_about(who, SOCIETY_BOND).into_iter();
        bonds
            .filter(|(_, f)| f.value == Value::Int(SPOUSES))
            .map(|(other, _)| other)
            .find(|other| grown(*other) && !bears(*other))
    }
}

impl System for Births {
    fn id(&self) -> SystemId {
        SystemId::new("living.births")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let now = self.clock.ms_at(view.tick()) as i64;
        let mut out = Vec::new();
        let mut push = |key, change, why, from: Option<FactKey>| {
            let why = Cause::new(why);
            out.push(Proposal::new(self.id(), key, basis, change, why).because_of(from));
        };
        // Everyone has seen by now whose they are.
        for child in view.entities_with(BIRTH) {
            push(
                FactKey::new(child, BIRTH),
                Change::Tombstone,
                "is_born",
                None,
            );
        }
        for who in view.entities_with(EXPECTING) {
            let key = FactKey::new(who, EXPECTING);
            let held = view.read(key).and_then(|f| f.value.as_vec3());
            let Some([due, other, _]) = held else {
                continue;
            };
            if !alive(view, who) {
                push(key, Change::Tombstone, "died", None);
                continue;
            }
            // At home, that is, and lying down, if there is any choice in it.
            let rests = view.read(FactKey::new(who, REST)).map(|f| f.value);
            let abed = rests == Some(Value::Bool(true));
            if now < due || (!abed && now < due + LATEST * DAY_MS) {
                continue;
            }
            push(key, Change::Tombstone, "gave_birth", None);
            let child = ctx.new_entity();
            let mut rng = ctx.rng(who.raw());
            let other = EntityId::from_raw(other.max(0) as u64);
            let level = |per_hour| Level::new(0, per_hour, basis).to_value();
            let mut give = |fact, value| {
                push(
                    FactKey::new(child, fact),
                    Change::Set(value),
                    "born",
                    Some(key),
                );
            };
            for fact in [BODY_HEAT, SIGHT_RANGE] {
                if let Some(f) = view.read(FactKey::new(who, fact)) {
                    give(fact, f.value);
                }
            }
            // As strong, one day, as either of them.
            let from = if rng.below(2) == 0 { who } else { other };
            let build = [BUILD, STRENGTH]
                .iter()
                .find_map(|fact| view.read(FactKey::new(from, *fact))?.value.as_int());
            if let Some(build) = build {
                give(BUILD, Value::Int(build));
                let now = build * self.ages.infant_vigour / FULL;
                give(STRENGTH, Value::Int(now));
            }
            for (fact, value) in [
                (HEALTH, Value::Int(FULL)),
                (HUNGER, level(0)),
                (FATIGUE, level(0)),
                (BORN, Value::Int(now)),
                (BEARS, Value::Bool(rng.below(2) == 0)),
                (YOUTH, Value::Int(FULL)),
                (INFANT, Value::Bool(true)),
                (VIGOUR, Value::Int(self.ages.infant_vigour)),
                (BIRTH, Value::Entity(who)),
            ] {
                give(fact, value);
            }
            for parent in [who, other] {
                push(
                    FactKey::pair(child, PARENT, parent),
                    Change::Set(Value::Bool(true)),
                    "born",
                    Some(key),
                );
            }
        }
        if ctx.tick() % self.daily.period_ticks.max(1) != 0 {
            return out;
        }
        for who in view.entities_with(BEARS) {
            if view.read(FactKey::new(who, EXPECTING)).is_some() {
                continue;
            }
            let Some(other) = self.partner(view, who) else {
                continue;
            };
            let chance = self.rules.expects_per_million_day.max(0) as u64;
            if ctx.rng(who.raw()).below(1_000_000) < chance {
                let due = now + self.rules.carries_days * DAY_MS;
                out.push(
                    Proposal::new(
                        self.id(),
                        FactKey::new(who, EXPECTING),
                        basis,
                        Change::Set(Value::Vec3([due, other.raw() as i64, 0])),
                        Cause::new("expects_a_child"),
                    )
                    .because(FactKey::pair(who, SOCIETY_BOND, other)),
                );
            }
        }
        out
    }
}
