//! Speech (Vol. V Ch. 9 §9.3; Amendment A-61): what a mind says, to whom, and when.
//!
//! One speaks while about something else: a mind with company in earshot, and something worth
//! saying, says it. What is worth saying is what one feels, what one knows that others may not, and
//! what one wants. Like every decision, it is made from beliefs, and carried out by an intent any
//! player could use.

use crate::schema::*;
use crate::SpeechRules;
use kernel::fact::{Cause, Fact, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, PerEntity, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;

const FULL: i64 = 10_000;

const READS: &[FactType] = &[
    WALK_SPEED,
    DIRECTED,
    RESTING,
    FELT_HEALTH,
    FELT_HUNGER,
    FELT_LONELINESS,
    FELT_ANGER,
    FELT_GRATITUDE,
    FELT_GRIEF,
    FELT_GUILT,
    IN_EARSHOT,
    HEARD,
    AFFECTION,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    BELIEF_HELD,
    BELIEF_STOCK,
    BELIEF_YIELDS,
    BELIEF_NUTRITION,
    BELIEF_OWNER,
    BELIEF_PLACE_OF,
    GOAL,
    REASON,
    TOLD,
    MOTIVE,
    STYLE,
];
const WRITES: &[FactType] = &[ACT_SAY, ACT_SAY_TO, ACT_SAY_OF, ACT_SAY_AS, TOLD, ASKED];

/// Every mind with company, speaking when it has something to say.
pub struct Speech {
    clock: SimClock,
    every: u64,
    rules: SpeechRules,
    hungry_above: i64,
}

/// Something to say: how much it is worth saying, to whom, and what.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Saying {
    worth: i64,
    to: EntityId,
    kind: i64,
    of: Option<EntityId>,
    laid_on: Option<EntityId>,
}

struct Speaker<'a> {
    view: &'a dyn CommittedView,
    me: EntityId,
    clock: SimClock,
}

impl Speaker<'_> {
    fn own(&self, fact: FactType) -> Option<Fact> {
        self.view.read(FactKey::new(self.me, fact))
    }
    fn about(&self, fact: FactType, about: EntityId) -> Option<Fact> {
        self.view.read(FactKey::pair(self.me, fact, about))
    }
    fn level(&self, f: Option<Fact>) -> i64 {
        f.and_then(|f| Level::from_value(f.value))
            .map_or(0, |l| l.at(self.clock, self.view.tick(), 0, FULL))
    }
    fn feels(&self, fact: FactType, about: EntityId) -> i64 {
        self.level(self.about(fact, about))
    }
    fn fond(&self, of: EntityId) -> i64 {
        self.about(AFFECTION, of)
            .and_then(|f| f.value.as_int())
            .unwrap_or(0)
    }
    fn dial(&self, fact: FactType, which: i64) -> i64 {
        self.view
            .read_all(FactKey::new(self.me, fact))
            .into_iter()
            .filter_map(|f| f.value.as_vec3())
            .find(|[w, _, _]| *w == which)
            .map_or(ORDINARY, |[_, v, _]| v.clamp(0, 100))
    }
    fn of_tale(&self, tale: EntityId, fact: FactType) -> Option<EntityId> {
        match self.view.read(FactKey::new(tale, fact))?.value {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }
    /// Whom it is angriest with, if anyone.
    fn grudge(&self) -> Option<EntityId> {
        self.view
            .read_about(self.me, FELT_ANGER)
            .into_iter()
            .map(|(who, f)| (self.level(Some(f)), std::cmp::Reverse(who)))
            .max()
            .filter(|(angry, _)| *angry > 0)
            .map(|(_, who)| who.0)
    }
    fn seconds_since(&self, tick: u64) -> i64 {
        let now = self.clock.ms_at(self.view.tick());
        (now.saturating_sub(self.clock.ms_at(tick)) / 1000) as i64
    }

    /// Food the mind knows of that is no one's, by what it believes: the most of it first.
    fn food(&self) -> Option<EntityId> {
        let feeds = |m: EntityId| {
            self.about(BELIEF_NUTRITION, m)
                .and_then(|f| f.value.as_int())
                .is_some_and(|n| n > 0)
        };
        let mut known: Vec<(i64, std::cmp::Reverse<EntityId>)> = Vec::new();
        for (store, f) in self.view.read_about(self.me, BELIEF_HELD) {
            if let Some([m, units, _]) = f.value.as_vec3() {
                if units > 0 && feeds(EntityId::from_raw(m as u64)) {
                    known.push((units, std::cmp::Reverse(store)));
                }
            }
        }
        for (plant, f) in self.view.read_about(self.me, BELIEF_STOCK) {
            let yields = self.about(BELIEF_YIELDS, plant).map(|y| y.value);
            let units = f.value.as_int().unwrap_or(0);
            if let (Some(Value::Entity(m)), true) = (yields, units > 0) {
                if feeds(m) {
                    known.push((units, std::cmp::Reverse(plant)));
                }
            }
        }
        known
            .into_iter()
            .filter(|(_, at)| self.about(BELIEF_OWNER, at.0).is_none())
            .filter(|(_, at)| self.about(BELIEF_PLACE_OF, at.0).is_some())
            .max()
            .map(|(_, at)| at.0)
    }
}

impl Speech {
    /// Speaking by `rules`, on `clock`; hungry past `hungry_above`.
    pub fn new(clock: SimClock, rules: SpeechRules, hungry_above: i64) -> Self {
        let every = clock
            .step(rules.gap_seconds.max(1) as u64 * 1000)
            .period_ticks
            .max(1);
        Self {
            clock,
            every,
            rules,
            hungry_above,
        }
    }

    /// What `s` could tell of `tale` to `to`, if it is worth telling.
    fn tell(&self, s: &Speaker, tale: EntityId, sure: i64, to: EntityId) -> Option<Saying> {
        let (by, whom) = (s.of_tale(tale, TALE_BY), s.of_tale(tale, TALE_TO)?);
        let from = s.about(TALE, tale)?.value.as_vec3()?[1] as u64;
        if by == Some(to) || from == to.raw() {
            return None;
        }
        // Not to one already told, nor to one who has just told it oneself.
        let told = s.view.read_all(FactKey::pair(s.me, TOLD, tale));
        let times = told.len() as i64;
        let from_them = s.about(HEARD, to).and_then(|f| f.value.as_vec3());
        if times >= self.rules.tell_times
            || told.iter().any(|f| f.value == Value::Entity(to))
            || from_them == Some([SAY_TELL, tale.raw() as i64, 0])
        {
            return None;
        }
        // One tells what moves one: whom one is angry with, thankful to, or mourns.
        let moved = by.map_or(0, |b| {
            s.feels(FELT_ANGER, b).max(s.feels(FELT_GRATITUDE, b))
        }) + s.feels(FELT_GRIEF, whom);
        let death = s
            .view
            .read(FactKey::new(tale, TALE_KIND))
            .and_then(|f| f.value.as_int())
            .is_some_and(|k| k == TALE_KILLED || k == TALE_DIED);
        // Whoever it was done to has the best right to hear it, and a death is everyone's news.
        let mut worth = self.rules.tale_points + moved / 10;
        let mut laid_on = None;
        if whom == to || death {
            worth *= 2;
        }
        // What one did oneself one keeps quiet about if it was wrong, and is glad to mention if not.
        if by == Some(s.me) {
            let kind = s.view.read(FactKey::new(tale, TALE_KIND))?.value.as_int()?;
            if WRONGS.contains(&kind) {
                // But one with little honour may lay it on whoever one bears a grudge (Amendment
                // A-62).
                let honour = s.dial(MOTIVE, MOTIVE_HONOR);
                let other = s.grudge().filter(|g| *g != to && *g != whom)?;
                if honour >= ORDINARY / 2 {
                    return None;
                }
                laid_on = Some(other);
                worth /= 2;
            } else {
                worth = worth * s.dial(MOTIVE, MOTIVE_STATUS) / 100;
            }
        }
        Some(Saying {
            worth: worth * sure / FULL / (times + 1),
            to,
            kind: SAY_TELL,
            of: Some(tale),
            laid_on,
        })
    }

    /// What `s` could say to `to` about what is owed between them (Amendment A-62): a reproach, that
    /// it is sorry, or its thanks. Each once a tale.
    fn settle(&self, s: &Speaker, tale: EntityId, to: EntityId) -> Option<Saying> {
        let kind = s.view.read(FactKey::new(tale, TALE_KIND))?.value.as_int()?;
        let (by, whom) = (s.of_tale(tale, TALE_BY)?, s.of_tale(tale, TALE_TO)?);
        let told = s.view.read_all(FactKey::pair(s.me, TOLD, tale));
        if told.iter().any(|f| f.value == Value::Entity(to)) {
            return None;
        }
        let points = self.rules.tale_points;
        let (kind, worth) = if by == to && WRONGS.contains(&kind) {
            let near = if whom == s.me { FULL } else { s.fond(whom) };
            let anger = s.feels(FELT_ANGER, to);
            let worth = (points + anger / 10) * s.dial(STYLE, STYLE_CANDOUR) / ORDINARY;
            (
                SAY_REPROACH,
                if anger > 0 { worth * near / FULL } else { 0 },
            )
        } else if by == s.me && whom == to && WRONGS.contains(&kind) {
            // Owning up: the more it weighs on one, and the more honour matters to one.
            let guilt = s.feels(FELT_GUILT, to) * s.dial(MOTIVE, MOTIVE_HONOR) / ORDINARY;
            (SAY_SORRY, guilt / 10)
        } else if by == to && whom == s.me && [TALE_GAVE, TALE_MENDED].contains(&kind) {
            let glad = s.feels(FELT_GRATITUDE, to);
            (
                SAY_THANKS,
                if glad > 0 { 2 * points + glad / 10 } else { 0 },
            )
        } else {
            return None;
        };
        Some(Saying {
            worth,
            to,
            kind,
            of: Some(tale),
            laid_on: None,
        })
    }

    /// What `s` would best say now, if anything.
    fn choose(&self, s: &Speaker, near: &[EntityId]) -> Option<Saying> {
        let mut said: Vec<Saying> = Vec::new();
        let say = |worth, to, kind, of| Saying {
            worth,
            to,
            kind,
            of,
            laid_on: None,
        };
        let friend = near
            .iter()
            .copied()
            .filter(|o| s.feels(FELT_ANGER, *o) <= s.fond(*o) || s.fond(*o) > 0)
            .max_by_key(|o| (s.fond(*o) - s.feels(FELT_ANGER, *o), std::cmp::Reverse(*o)));
        // Hungry, and at a loss where to eat: one asks.
        let hunger = s.level(s.own(FELT_HUNGER));
        let eating = s.own(REASON).and_then(|f| f.value.as_int()) == Some(REASON_HUNGER);
        if let (true, false, Some(to)) = (hunger > self.hungry_above, eating, friend) {
            if s.food().is_none() {
                said.push(say(
                    self.rules.ask_points + hunger / 10,
                    to,
                    SAY_HUNGRY,
                    None,
                ));
            }
        }
        for &to in near {
            let angry = s.feels(FELT_ANGER, to);
            let asked = s.about(HEARD, to).filter(|f| {
                f.value.as_vec3().is_some_and(|[k, _, _]| k == SAY_HUNGRY)
                    && s.seconds_since(f.provenance.tick) <= 2 * self.rules.gap_seconds
            });
            if asked.is_some() && angry < FULL / 4 {
                if let Some(food) = s.food() {
                    said.push(say(2 * self.rules.ask_points, to, SAY_WHERE, Some(food)));
                }
            }
            for (tale, f) in s.view.read_about(s.me, TALE) {
                let sure = f.value.as_vec3().map_or(0, |[sure, _, _]| sure);
                said.extend(self.tell(s, tale, sure, to));
                said.extend(self.settle(s, tale, to));
            }
        }
        // Nothing to say but that one is glad of the company.
        if let Some(to) = friend {
            let lonely = s.level(s.own(FELT_LONELINESS));
            let worth = (self.rules.greet_points + lonely / 20)
                * s.dial(MOTIVE, MOTIVE_SOCIABILITY)
                / ORDINARY;
            said.push(say(worth, to, SAY_GREET, None));
        }
        said.into_iter()
            .filter(|s| s.worth >= self.rules.speak_above)
            .max()
    }
}

impl System for Speech {
    fn id(&self) -> SystemId {
        SystemId::new("minds.speech")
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
        self.evaluate_for(view, ctx, &self.subjects(view, ctx))
    }
    fn per_entity(&self) -> Option<&dyn PerEntity> {
        Some(self)
    }
}

impl PerEntity for Speech {
    fn subjects(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<EntityId> {
        let yes = Some(Value::Bool(true));
        view.entities_with(IN_EARSHOT)
            .into_iter()
            .filter(|me| (ctx.tick() + me.raw()) % self.every == 0)
            .filter(|me| view.read(FactKey::new(*me, WALK_SPEED)).is_some())
            .filter(|me| view.read(FactKey::new(*me, DIRECTED)).map(|f| f.value) != yes)
            .filter(|me| view.read(FactKey::new(*me, RESTING)).map(|f| f.value) != yes)
            .filter(|me| {
                view.read(FactKey::new(*me, FELT_HEALTH))
                    .and_then(|f| f.value.as_int())
                    != Some(0)
            })
            .collect()
    }
    fn evaluate_for(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        subjects: &[EntityId],
    ) -> Vec<Proposal> {
        let mut out = Vec::new();
        for &me in subjects {
            let near: Vec<EntityId> = view
                .read_all(FactKey::new(me, IN_EARSHOT))
                .into_iter()
                .filter_map(|f| match f.value {
                    Value::Entity(e) => Some(e),
                    _ => None,
                })
                .collect();
            // What it no longer believes it need not remember having told.
            for (tale, whom) in view.read_about(me, TOLD) {
                if view.read(FactKey::pair(me, TALE, tale)).is_none() {
                    out.push(Proposal::new(
                        self.id(),
                        FactKey::pair(me, TOLD, tale),
                        ctx.basis_tick(),
                        Change::Remove(whom.value),
                        Cause::new("forgotten"),
                    ));
                }
            }
            let speaker = Speaker {
                view,
                me,
                clock: self.clock,
            };
            let Some(saying) = self.choose(&speaker, &near) else {
                continue;
            };
            let because = match (saying.kind, saying.of) {
                (SAY_TELL | SAY_REPROACH | SAY_SORRY | SAY_THANKS, Some(tale)) => {
                    FactKey::pair(me, TALE, tale)
                }
                (SAY_WHERE, _) => FactKey::pair(me, HEARD, saying.to),
                (SAY_HUNGRY, _) => FactKey::new(me, FELT_HUNGER),
                _ => FactKey::new(me, FELT_LONELINESS),
            };
            let mut push = |key: FactKey, value: Value| {
                out.push(
                    Proposal::new(
                        self.id(),
                        key,
                        ctx.basis_tick(),
                        Change::Set(value),
                        Cause::new("speaks"),
                    )
                    .because(because),
                );
            };
            push(FactKey::new(me, ACT_SAY), Value::Int(saying.kind));
            push(FactKey::new(me, ACT_SAY_TO), Value::Entity(saying.to));
            for (fact, whom) in [(ACT_SAY_OF, saying.of), (ACT_SAY_AS, saying.laid_on)] {
                if let Some(whom) = whom {
                    push(FactKey::new(me, fact), Value::Entity(whom));
                }
            }
            if saying.kind == SAY_HUNGRY {
                push(FactKey::new(me, ASKED), Value::Entity(saying.to));
            }
            let tells = [SAY_TELL, SAY_REPROACH, SAY_SORRY, SAY_THANKS].contains(&saying.kind);
            if let (true, Some(tale)) = (tells, saying.of) {
                out.push(Proposal::new(
                    self.id(),
                    FactKey::pair(me, TOLD, tale),
                    ctx.basis_tick(),
                    Change::Add(Value::Entity(saying.to)),
                    Cause::new("told"),
                ));
            }
        }
        out
    }
}
