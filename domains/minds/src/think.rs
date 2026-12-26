//! Thinking (Vol. I Ch. 4 §11; Vol. V Ch. 9 §9.3; Amendment A-9): pressures, candidates,
//! evaluation against beliefs, commitment, action through intents, and a trace.
//!
//! Every input is a belief or the mind's own commitment; nothing here reads reality. A mind that
//! has never seen or been told of a place cannot choose it, because it is not among the
//! candidates: candidates are drawn from beliefs alone.

use crate::schema::{
    ABOUT, ACT_CLAIM, ACT_CONSUME, ACT_DROP, ACT_MAKE, ACT_OPEN, ACT_PICK, ACT_PICK_UP_TO,
    ACT_TAKE, AT, BELIEF_LEADS_TO, BELIEF_MADE_OF, BELIEF_NUTRITION, BELIEF_OWNER, BELIEF_PLACE_OF,
    BELIEF_RECIPE_AT, BELIEF_RECIPE_MAKES, BELIEF_RECIPE_NEEDS, BELIEF_STOCK, BELIEF_WARMTH_OF,
    BELIEF_YIELDS, BLOCKED, CURIOSITY, DIRECTED, FELT_BODY_HEAT, FELT_FATIGUE, FELT_HEALTH,
    FELT_HUNGER, FELT_NEED, FELT_NEED_MET_BY, GAVE_UP_ON, GOAL, GOING_TO, HOME, LIKES, MET_BY_DOSE,
    MET_BY_PRESENCE, OBJECT, REASON, REASON_CURIOSITY, REASON_DOSE, REASON_HUNGER, REASON_NEED,
    REASON_ROUTINE, REASON_WANT, REASON_WARMTH, REASON_WORK, REFUSED, REST, RESTING, ROUTINE,
    SCORE, STEP, STEP_APPROACH, STEP_CLAIM, STEP_CONSUME, STEP_DROP, STEP_FETCH, STEP_GO,
    STEP_MAKE, STEP_OPEN, STEP_PICK, STEP_TAKE, TRAVEL_SPEED, TRAVEL_TO, VIA, WALK_SPEED,
    WORK_CARRIES, WORK_FROM, WORK_HOURS, WORK_KEEP, WORK_MAKES, WORK_ROLE, WORK_TO,
};
use crate::schema::{
    ACT_DIG, ACT_MEND, ACT_PICK_OF, ACT_WORK, BELIEF_FIXTURE, BELIEF_GROUND, BELIEF_HARDNESS,
    BELIEF_HELD, BELIEF_INTEGRITY, BELIEF_LOOSE, BELIEF_TOOL_QUALITY, BELIEF_WALLED, REASON_REPAIR,
    STEP_DIG, STEP_MEND, STEP_WORK,
};
use crate::schema::{
    MOTIVE, MOTIVE_ACQUISITIVENESS, MOTIVE_APPETITE, MOTIVE_COMFORT, MOTIVE_CURIOSITY,
    MOTIVE_INDUSTRY, MOTIVE_ORDER, MOTIVE_ROMANCE, ORDINARY, PARTS, STYLE, STYLE_FORESIGHT,
    STYLE_PERSISTENCE,
};
use kernel::fact::{Cause, Fact, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, PerEntity, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How many ticks a mind lets pass after acting before it judges what came of it: its intent
/// reaches reality the next tick, and reality reaches its beliefs through perception the tick
/// after that.
pub const SETTLE_TICKS: u64 = 3;

/// How many ticks a mind waits after picking or eating before doing it again: what is picked is
/// reported, made, placed in the hand, and only then felt there — twice as long as an act takes
/// to tell.
pub const FEEL_TICKS: u64 = 2 * SETTLE_TICKS;

/// The rules every mind decides by, all from the world package (Vol. IV Ch. 2 §2.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MindRules {
    /// How often a mind thinks, in seconds of simulated time.
    pub think_step_seconds: u64,
    /// Body heat, in centidegrees, below which a mind feels cold; the further below, the more
    /// it wants warmth.
    pub cold_below_centi_c: i64,
    /// The age, in seconds, at which a belief is trusted half as much as a fresh one.
    pub trust_half_age_seconds: u64,
    /// What each opening on the way costs a choice: the effort of going somewhere.
    pub hop_cost: i64,
    /// What keeping a routine is worth.
    pub routine_value: i64,
    /// How much better a new choice must be before a mind abandons the one it has made.
    pub switch_margin: i64,
    /// And by how much more, as a percent of the kept choice's own score, for a mind of ordinary
    /// persistence (Amendment A-51): the more a choice is worth, the more it takes to drop it.
    pub commitment_percent: i64,
    /// How much going somewhere colder while cold counts against a choice, as a percent of the
    /// warmth the way back would be worth, for a mind of ordinary foresight (Amendment A-51): the
    /// cold one will feel there, against the cold one feels now.
    pub cold_cost_percent: i64,
    /// How far below the cold line, in centidegrees, the urgency of warmth doubles (Amendment
    /// A-52): a little cold is borne, much is not.
    pub warmth_doubling_centi_c: i64,
    /// How urgent warmth is one doubling below the line.
    pub warmth_urgency: i64,
    /// How far, in hundredths of a percent, the urgency of hunger and of fatigue doubles
    /// (Amendment A-52).
    pub urgency_doubling: i64,
    /// How urgent hunger or fatigue is at one doubling.
    pub urgency_points: i64,
    /// How far past not hungry a meal fills a body (Living's rule, Amendment A-52): what is eaten
    /// beyond the hunger, up to this, is kept for later, not wasted.
    pub satiety_reserve: i64,
    /// Fatigue, in hundredths of a percent, above which a mind is tired: it rests when it has
    /// nowhere it wants to go, and lets routines wait (Amendment A-10).
    pub tired_above: i64,
    /// Fatigue below which a resting mind is rested and gets up.
    pub rested_below: i64,
    /// How far past the tired line a mind already up and about its routine or work carries on
    /// before it lets them wait (Amendment A-20): so it does not lie down again the moment it
    /// tips over the line it got up under.
    pub tired_margin: i64,
    /// How strongly a need that arose must be felt, in hundredths of a percent, before it moves
    /// a mind (Amendment A-11).
    pub need_above: i64,
    /// What each hundredth of a percent of need beyond that line is worth, in percent of a unit.
    pub need_weight: i64,
    /// Hunger past which a mind goes looking for food (Amendment A-16).
    pub hungry_above: i64,
    /// What working one's job is worth, in its hours (Amendment A-18).
    pub work_value: i64,
    /// When the world's sleeping hours begin and end, in seconds into the day (a window that
    /// wraps past midnight when `from > to`): in them, a mind with nothing better to do lies down
    /// once at all tired, and stays down till they end unless something calls it (Amendment
    /// A-18).
    pub sleep_from_seconds: i64,
    /// When they end.
    pub sleep_to_seconds: i64,
    /// The hardest material a bare hand works (Physical's rule, Amendment A-41): a mind knows
    /// that anything harder wants a tool (Amendment A-45).
    pub bare_hand_hardness: i64,
    /// What mending something of one's own, or one's household's, is worth (Amendment A-45).
    pub repair_value: i64,
    /// How whole a thing must fall below, in hundredths of a percent, before it is worth mending;
    /// once begun, mending goes on until it is whole (Amendment A-46).
    pub repair_below: i64,
}

const THINK_READS: &[FactType] = &[
    MOTIVE,
    STYLE,
    PARTS,
    BELIEF_HELD,
    BELIEF_HARDNESS,
    BELIEF_FIXTURE,
    BELIEF_LOOSE,
    BELIEF_TOOL_QUALITY,
    BELIEF_WALLED,
    BELIEF_GROUND,
    BELIEF_INTEGRITY,
    BELIEF_OWNER,
    CURIOSITY,
    LIKES,
    HOME,
    OBJECT,
    GAVE_UP_ON,
    WORK_ROLE,
    WORK_CARRIES,
    WORK_MAKES,
    WORK_FROM,
    WORK_TO,
    WORK_KEEP,
    WORK_HOURS,
    BELIEF_RECIPE_NEEDS,
    BELIEF_RECIPE_MAKES,
    BELIEF_RECIPE_AT,
    ABOUT,
    FELT_HUNGER,
    BELIEF_NUTRITION,
    BELIEF_YIELDS,
    BELIEF_STOCK,
    DIRECTED,
    BELIEF_MADE_OF,
    FELT_NEED,
    FELT_NEED_MET_BY,
    FELT_FATIGUE,
    FELT_HEALTH,
    RESTING,
    BELIEF_PLACE_OF,
    BELIEF_LEADS_TO,
    BELIEF_WARMTH_OF,
    FELT_BODY_HEAT,
    GOING_TO,
    BLOCKED,
    REFUSED,
    WALK_SPEED,
    ROUTINE,
    GOAL,
    REASON,
    SCORE,
    STEP,
    VIA,
    AT,
];
const THINK_WRITES: &[FactType] = &[
    PARTS,
    ACT_PICK_OF,
    ACT_DIG,
    ACT_MEND,
    ACT_CLAIM,
    OBJECT,
    GAVE_UP_ON,
    ACT_DROP,
    ACT_MAKE,
    ABOUT,
    ACT_PICK,
    ACT_PICK_UP_TO,
    ACT_WORK,
    ACT_TAKE,
    ACT_CONSUME,
    RESTING,
    REST,
    GOAL,
    REASON,
    SCORE,
    STEP,
    VIA,
    AT,
    TRAVEL_TO,
    TRAVEL_SPEED,
    ACT_OPEN,
];

/// Every mind, thinking on the world's cadence (staggered by id so a crowd does not think in
/// lockstep):
///
/// 1. **Pressures** — how cold it feels, against the world's comfort line;
/// 2. **Candidates** — the places it remembers warmer than here, and the routine the hour gives
///    it, each reachable by a way it believes in;
/// 3. **Evaluation** — the cold it feels times the warmth it remembers, trusted less the older
///    the memory; or the worth of the routine; less the cost of the openings on the way;
/// 4. **Commitment** — a goal is kept until reached, unwanted, impossible, or clearly beaten;
/// 5. **Acting** — by travel and open intents: when the way proves shut, it walks to the first
///    opening it believes is on the way and opens it;
/// 6. **Trace** — the goal, its reason, and its winning score, as facts;
/// 7. **Rest** — tired, with nowhere it wants to go, it lies down; it gets up when rested, when
///    the cold calls, or when a routine calls and it is no longer tired — in the sleeping hours,
///    only for what presses, never a want (Amendment A-40). The dead do not think (Amendment
///    A-10).
pub struct Think {
    clock: SimClock,
    think_ticks: u64,
    day_ms: u64,
    rules: MindRules,
}

impl Think {
    /// Minds deciding by `rules`, on `clock`, over a day of `day_seconds`.
    pub fn new(clock: SimClock, day_seconds: u64, rules: MindRules) -> Self {
        Self {
            clock,
            think_ticks: clock
                .step(rules.think_step_seconds.saturating_mul(1000))
                .period_ticks,
            day_ms: day_seconds.saturating_mul(1000).max(1),
            rules,
        }
    }
}

/// One option a mind weighs (Amendment A-51): what it is for, every need it meets, and the way
/// there.
#[derive(Clone, Debug)]
struct Choice {
    target: EntityId,
    /// The lead need: the one whose plan the choice follows.
    reason: i64,
    /// Every need's points, less the way there.
    score: i64,
    /// For a craving: the substance the goal is for.
    about: Option<EntityId>,
    /// Every need it meets, `(reason, points)`, weighed; the lead's first.
    parts: Vec<(i64, i64)>,
    /// What the way there costs.
    effort: i64,
    /// Where it happens, for the presence needs met there.
    place: Option<EntityId>,
}

impl Choice {
    fn new(
        target: EntityId,
        reason: i64,
        points: i64,
        effort: i64,
        place: Option<EntityId>,
    ) -> Self {
        Self {
            target,
            reason,
            score: points - effort,
            about: None,
            parts: vec![(reason, points)],
            effort,
            place,
        }
    }

    fn about(mut self, substance: EntityId) -> Self {
        self.about = Some(substance);
        self
    }

    fn rescore(&mut self) {
        self.score = self.parts.iter().map(|(_, p)| p).sum::<i64>() - self.effort;
    }

    /// Led by the need that weighs most in it, the lower reason among equals.
    fn lead_by_points(&mut self) {
        if let Some(&(reason, _)) = self.parts.iter().max_by_key(|(r, p)| (*p, -*r)) {
            self.reason = reason;
        }
    }
}

/// How much each need weighs for one mind, in percent, by reason (Amendment A-51): the mean of the
/// motives that weigh it, 2% a point, so an ordinary dial weighs 100%. A need no motive weighs —
/// a craving — weighs 100%.
struct Weights([i64; 10]);

impl Weights {
    fn of(mind: &Mind) -> Self {
        let dial = |m: i64| mind.dial(MOTIVE, m);
        let mut w = [100; 10];
        for (reason, motives) in [
            (REASON_WARMTH, &[MOTIVE_COMFORT][..]),
            (REASON_ROUTINE, &[MOTIVE_ORDER]),
            (REASON_NEED, &[MOTIVE_ROMANCE]),
            (REASON_HUNGER, &[MOTIVE_APPETITE]),
            (REASON_WORK, &[MOTIVE_INDUSTRY]),
            (REASON_CURIOSITY, &[MOTIVE_CURIOSITY]),
            (REASON_WANT, &[MOTIVE_ACQUISITIVENESS]),
            (REASON_REPAIR, &[MOTIVE_ORDER]),
        ] {
            let mean = motives.iter().map(|m| dial(*m)).sum::<i64>() / motives.len() as i64;
            w[reason as usize] = mean * 100 / ORDINARY;
        }
        Self(w)
    }

    fn weigh(&self, reason: i64, points: i64) -> i64 {
        points * self.0.get(reason as usize).copied().unwrap_or(100) / 100
    }
}

/// What a mind's work or wants ask of it next (Amendments A-18, A-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    /// Put this down in the store.
    Deliver(EntityId),
    /// Get this: take it, or pick from it if it bears.
    Get(EntityId),
    /// Make this recipe at its workplace.
    Make(EntityId),
    /// Claim this, which no one owns (Amendment A-19).
    Claim(EntityId),
    /// Dig the ground of this place, where it is what is wanted (Amendment A-45).
    Dig(EntityId),
    /// Take this material from this store (Amendment A-50).
    Take(EntityId, EntityId),
    /// Wait at the workplace for what the making needs to be brought (Amendment A-52).
    Await,
}

/// What a mind has to work something with (Amendment A-45).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hand {
    /// Its hand, or a tool it carries, will do.
    Ready,
    /// It must fetch this tool first.
    Fetch(EntityId),
    /// It must take a tool of this material from this store first (Amendment A-50).
    Take(EntityId, EntityId),
    /// It knows of no tool hard enough.
    Lacking,
}

/// One mind's view of itself and the world: its beliefs and commitments, and nothing else.
struct Mind<'a> {
    view: &'a dyn CommittedView,
    me: EntityId,
}

impl Mind<'_> {
    fn own(&self, fact: FactType) -> Option<Fact> {
        self.view.read(FactKey::new(self.me, fact))
    }
    fn own_entity(&self, fact: FactType) -> Option<EntityId> {
        match self.own(fact)?.value {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }
    fn own_int(&self, fact: FactType) -> Option<i64> {
        self.own(fact)?.value.as_int()
    }
    /// One of the mind's dials — a motive or a style (Amendment A-51) — from 0 to 100; ordinary,
    /// if the mind has none set.
    fn dial(&self, fact: FactType, which: i64) -> i64 {
        self.view
            .read_all(FactKey::new(self.me, fact))
            .into_iter()
            .find_map(|f| match f.value.as_vec3() {
                Some([w, v, _]) if w == which => Some(v.clamp(0, 100)),
                _ => None,
            })
            .unwrap_or(ORDINARY)
    }
    /// One of the mind's own levels — felt hunger, felt fatigue — as it stands at `tick`
    /// (Amendment A-20).
    fn own_level(&self, fact: FactType, clock: SimClock, tick: u64) -> Option<i64> {
        let level = kernel::level::Level::from_value(self.own(fact)?.value)?;
        Some(level.at(clock, tick, 0, 10_000))
    }
    fn belief_entity(&self, fact: FactType, about: EntityId) -> Option<EntityId> {
        match self.view.read(FactKey::pair(self.me, fact, about))?.value {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }
    fn belief_int(&self, fact: FactType, about: EntityId) -> Option<i64> {
        self.view
            .read(FactKey::pair(self.me, fact, about))?
            .value
            .as_int()
    }

    /// Where the mind believes it stands.
    fn here(&self) -> Option<EntityId> {
        self.belief_entity(BELIEF_PLACE_OF, self.me)
    }

    /// The openings the mind believes in, by the place each is in: `place → [(opening, leads)]`.
    fn ways(&self) -> BTreeMap<EntityId, Vec<(EntityId, EntityId)>> {
        let mut ways: BTreeMap<EntityId, Vec<(EntityId, EntityId)>> = BTreeMap::new();
        for (opening, leads) in self.view.read_about(self.me, BELIEF_LEADS_TO) {
            let (Value::Entity(to), Some(from)) =
                (leads.value, self.belief_entity(BELIEF_PLACE_OF, opening))
            else {
                continue;
            };
            ways.entry(from).or_default().push((opening, to));
        }
        // Open ground (Amendments A-30, A-45): out of a place believed open into the place it is
        // believed to lie in, and into it from there, anywhere along its edge. The step is named
        // by the open place itself.
        for (place, walled) in self.view.read_about(self.me, BELIEF_WALLED) {
            if walled.value != Value::Bool(false) {
                continue;
            }
            if let Some(around) = self.belief_entity(BELIEF_PLACE_OF, place) {
                ways.entry(place).or_default().push((place, around));
                ways.entry(around).or_default().push((place, place));
            }
        }
        ways
    }

    /// How hard the mind believes a material is (Amendment A-45).
    fn hardness(&self, material: EntityId) -> Option<i64> {
        self.belief_int(BELIEF_HARDNESS, material)
    }

    /// How hard the mind believes `thing` is: as the softest of what it is believed made of.
    fn hardness_of(&self, thing: EntityId) -> Option<i64> {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .filter_map(|m| match m.value {
                Value::Entity(m) => self.hardness(m),
                _ => None,
            })
            .min()
    }

    /// The material the mind believes `thing` would be mended with: the softest it is believed
    /// made of — what gave way (Amendment A-45).
    fn weakest_material(&self, thing: EntityId) -> Option<EntityId> {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .filter_map(|m| match m.value {
                Value::Entity(m) => Some((self.hardness(m).unwrap_or(0), m)),
                _ => None,
            })
            .min()
            .map(|(_, m)| m)
    }

    /// Whether the mind believes `deposit` has something to give: stock in it, or, at a node,
    /// something worked loose (Amendment A-49).
    fn bears(&self, deposit: EntityId) -> bool {
        self.belief_int(BELIEF_STOCK, deposit)
            .is_some_and(|n| n > 0)
            || self.loose(deposit).is_some_and(|n| n > 0)
    }

    /// When the mind last learned what `deposit` bears (Amendment A-52).
    fn bears_seen(&self, deposit: EntityId) -> u64 {
        [BELIEF_STOCK, BELIEF_LOOSE]
            .into_iter()
            .filter_map(|f| self.view.read(FactKey::pair(self.me, f, deposit)))
            .map(|f| f.provenance.tick)
            .max()
            .unwrap_or(0)
    }

    /// How many units the mind believes lie loose at `deposit`, if it knows it for a node
    /// (Amendment A-49): worked before taken from.
    fn loose(&self, deposit: EntityId) -> Option<i64> {
        self.belief_int(BELIEF_LOOSE, deposit)
    }

    /// How good a tool the mind believes `thing` makes: as the poorest of what it is believed made
    /// of (Amendment A-49); none, if any of it is no tool.
    fn tool_quality(&self, thing: EntityId) -> i64 {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .map(|m| match m.value {
                Value::Entity(m) => self.belief_int(BELIEF_TOOL_QUALITY, m).unwrap_or(0),
                _ => 0,
            })
            .min()
            .unwrap_or(0)
    }

    /// Whether the mind believes `thing` is a fixture: solid, not a piece to carry off and use
    /// (Amendment A-45).
    fn fixture(&self, thing: EntityId) -> bool {
        self.view
            .read(FactKey::pair(self.me, BELIEF_FIXTURE, thing))
            .is_some_and(|f| f.value == Value::Bool(true))
    }

    /// Whether the mind believes `thing` is made of `material` and nothing else.
    fn made_only_of(&self, thing: EntityId, material: EntityId) -> bool {
        let made = self
            .view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing));
        !made.is_empty() && made.iter().all(|m| m.value == Value::Entity(material))
    }

    /// The openings on the shortest way the mind believes leads from `from` to `to` (empty when
    /// they are the same place), or `None` if it knows no way. Ties go to the lower ids.
    fn route(&self, from: EntityId, to: EntityId) -> Option<Vec<EntityId>> {
        if from == to {
            return Some(Vec::new());
        }
        let ways = self.ways();
        let mut came: BTreeMap<EntityId, (EntityId, EntityId)> = BTreeMap::new();
        let mut seen: BTreeSet<EntityId> = BTreeSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(place) = queue.pop_front() {
            for &(opening, next) in ways.get(&place).into_iter().flatten() {
                if !seen.insert(next) {
                    continue;
                }
                came.insert(next, (place, opening));
                if next == to {
                    let mut path = Vec::new();
                    let mut at = to;
                    while let Some(&(prev, opening)) = came.get(&at) {
                        path.push(opening);
                        at = prev;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(next);
            }
        }
        None
    }

    /// Whether the mind knows `target` as a place one can be in: one it stands in, has felt the
    /// air of, or believes an opening leads to.
    fn knows_as_place(&self, target: EntityId) -> bool {
        self.here() == Some(target)
            || self.belief_int(BELIEF_WARMTH_OF, target).is_some()
            || self
                .view
                .read_about(self.me, BELIEF_LEADS_TO)
                .iter()
                .any(|(_, f)| f.value == Value::Entity(target))
    }

    /// The place the mind must reach to reach `target`: the target itself if it is a place,
    /// else where the mind believes the target is.
    fn place_of(&self, target: EntityId) -> Option<EntityId> {
        if self.knows_as_place(target) {
            Some(target)
        } else {
            self.belief_entity(BELIEF_PLACE_OF, target)
        }
    }

    /// Whether the mind is where `target` would take it: in it, or standing by it.
    fn at(&self, target: EntityId) -> bool {
        self.here() == Some(target) || self.own_entity(AT) == Some(target)
    }

    /// What the mind believes it carries, in ascending id.
    fn carried(&self) -> Vec<EntityId> {
        self.view
            .read_about(self.me, BELIEF_PLACE_OF)
            .into_iter()
            .filter(|(t, p)| *t != self.me && p.value == Value::Entity(self.me))
            .map(|(t, _)| t)
            .collect()
    }

    /// Whether the mind gave up trying to get `thing`, and has learned nothing newer of where it is
    /// since (Amendment A-18).
    fn gave_up_on(&self, thing: EntityId) -> bool {
        let Some(gave_up) = self.belief_int(GAVE_UP_ON, thing) else {
            return false;
        };
        // Of a store, what it holds is news too (Amendment A-50); of a tree, what it bears
        // (Amendment A-52).
        let seen = |fact| {
            self.view
                .read(FactKey::pair(self.me, fact, thing))
                .map_or(0, |f| f.provenance.tick)
        };
        let learned = seen(BELIEF_PLACE_OF)
            .max(seen(BELIEF_STOCK))
            .max(seen(BELIEF_LOOSE))
            .max(self.held(thing).first().map_or(0, |(_, _, t)| *t));
        gave_up >= learned as i64
    }

    /// Whether the mind believes someone else owns `thing` (Amendment A-19): not the mind, and
    /// not its household — what is owned by its home is its own as much as anyone's there
    /// (Amendment A-26).
    fn others(&self, thing: EntityId) -> bool {
        self.belief_entity(BELIEF_OWNER, thing)
            .is_some_and(|owner| owner != self.me && Some(owner) != self.own_entity(HOME))
    }

    /// What `thing` is worth to the mind: how much it likes the best of what it believes the thing
    /// is made of (Amendment A-19).
    fn worth(&self, thing: EntityId) -> i64 {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .into_iter()
            .filter_map(|m| match m.value {
                Value::Entity(m) => self.belief_int(LIKES, m),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    }

    /// Whether the mind believes `thing` is made of `material`.
    fn made_of(&self, thing: EntityId, material: EntityId) -> bool {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_MADE_OF, thing))
            .iter()
            .any(|m| m.value == Value::Entity(material))
    }

    /// What the mind believes `store` holds (Amendment A-50): each material, its whole units,
    /// and the tick it was seen so, the lowest material first.
    fn held(&self, store: EntityId) -> Vec<(EntityId, i64, u64)> {
        self.view
            .read_all(FactKey::pair(self.me, BELIEF_HELD, store))
            .into_iter()
            .filter_map(|f| {
                let [m, units, _] = f.value.as_vec3()?;
                Some((EntityId::from_raw(m as u64), units, f.provenance.tick))
            })
            .collect()
    }

    /// Every store the mind believes holds anything, and what: `(store, material, units)`.
    fn stores(&self) -> Vec<(EntityId, EntityId, i64)> {
        self.view
            .read_about(self.me, BELIEF_HELD)
            .into_iter()
            .filter_map(|(store, f)| {
                let [m, units, _] = f.value.as_vec3()?;
                (units > 0).then_some((store, EntityId::from_raw(m as u64), units))
            })
            .collect()
    }

    /// Whether `store` is someone else's to the mind (Amendment A-50): as a thing is (A-19) — save
    /// a store its own job names, to take from or to keep.
    fn others_store(&self, store: EntityId) -> bool {
        self.others(store)
            && self.own_entity(WORK_FROM) != Some(store)
            && self.own_entity(WORK_TO) != Some(store)
    }

    /// The material the mind would take from `store` to meet a need (Amendment A-50): `about`, if
    /// it believes the store holds some; else the food it believes there that `worth` rates best
    /// (Amendment A-52: what eating it would relieve), the more filling among equals, then the
    /// lower id. `None` if `store` is no store the mind knows of food in.
    fn food_in(
        &self,
        store: EntityId,
        about: Option<EntityId>,
        worth: impl Fn(i64, i64) -> i64,
    ) -> Option<EntityId> {
        let held = self.held(store);
        if let Some(substance) = about {
            return held
                .iter()
                .find(|(m, n, _)| *m == substance && *n > 0)
                .map(|(m, _, _)| *m);
        }
        held.into_iter()
            .filter(|(_, n, _)| *n > 0)
            .filter_map(|(m, n, _)| {
                let fed = self.belief_int(BELIEF_NUTRITION, m)?;
                (fed > 0).then_some((m, worth(fed, n), fed))
            })
            .min_by_key(|(m, w, fed)| (-w, -fed, *m))
            .map(|(m, _, _)| m)
    }
}

/// `2^(x / every) − 1`, in thousandths (Amendment A-52): nothing at 0, a thousand at `every`,
/// three thousand at twice it — exact at whole doublings and straight between them, so it is
/// the same on every machine. Past forty doublings it holds.
fn doubling(x: i64, every: i64) -> i64 {
    if x <= 0 {
        return 0;
    }
    let every = every.max(1);
    let whole = (x / every).min(40);
    let part = if whole == 40 { 0 } else { x % every };
    let low = 1i64 << whole;
    // Between 2^n and 2^(n+1), in a straight line.
    (low * 1000 + low * 1000 * part / every) - 1000
}

/// How urgent a need is `distance` past where it is first felt, doubling every `every`, at
/// `points` one doubling past (Amendment A-52).
fn urgency(distance: i64, every: i64, points: i64) -> i64 {
    (doubling(distance, every) as i128 * points as i128 / 1000).min(i64::MAX as i128) as i64
}

/// Whether `t` (seconds into the day) lies in the window `[from, to)`, which wraps past midnight
/// when `from > to`.
fn in_window(t: i64, from: i64, to: i64) -> bool {
    if from <= to {
        from <= t && t < to
    } else {
        t >= from || t < to
    }
}

/// Whether a reason presses: anything but a want or curiosity, which fill the hours when nothing
/// presses (Amendment A-19). In the sleeping hours only what presses gets a sleeper up
/// (Amendment A-40).
const fn presses(reason: i64) -> bool {
    !matches!(reason, REASON_WANT | REASON_CURIOSITY | REASON_REPAIR)
}

/// A list of proposals from one mind, all from this system.
struct Acts<'a> {
    ctx: &'a TickContext,
    me: EntityId,
    out: &'a mut Vec<Proposal>,
    view: &'a dyn CommittedView,
}

impl Acts<'_> {
    fn push(&mut self, fact: FactType, change: Change, why: &'static str) {
        self.out.push(Proposal::new(
            SystemId::new("minds.think"),
            FactKey::new(self.me, fact),
            self.ctx.basis_tick(),
            change,
            Cause::new(why),
        ));
    }
    fn set(&mut self, fact: FactType, value: Value, why: &'static str) {
        self.push(fact, Change::Set(value), why);
    }
    fn clear(&mut self, fact: FactType, why: &'static str) {
        self.push(fact, Change::Tombstone, why);
    }
    /// One more of a set the act holds: one more thing to put down in one go (Amendment A-48).
    fn add(&mut self, fact: FactType, value: Value, why: &'static str) {
        self.push(fact, Change::Add(value), why);
    }
    /// The trace's parts (Amendment A-51): the set becomes `parts`, value by value.
    fn set_parts(&mut self, parts: &[(i64, i64)], why: &'static str) {
        let now: BTreeSet<Value> = parts
            .iter()
            .map(|&(reason, points)| Value::Vec3([reason, points, 0]))
            .collect();
        let held: BTreeSet<Value> = self
            .view
            .read_all(FactKey::new(self.me, PARTS))
            .into_iter()
            .map(|f| f.value)
            .collect();
        for v in held.difference(&now) {
            self.push(PARTS, Change::Remove(*v), why);
        }
        for v in now.difference(&held) {
            self.push(PARTS, Change::Add(*v), why);
        }
    }
    /// Give up trying to get `thing`, for now (Amendment A-18).
    fn give_up_on(&mut self, thing: EntityId) {
        self.out.push(Proposal::new(
            SystemId::new("minds.think"),
            FactKey::pair(self.me, GAVE_UP_ON, thing),
            self.ctx.basis_tick(),
            Change::Set(Value::Int(self.ctx.tick() as i64)),
            Cause::new("could_not_reach_it"),
        ));
    }
}

impl Think {
    /// How much a belief formed at `formed` is trusted now, in hundredths of a percent:
    /// `H / (H + age)`, half at the world's half-trust age.
    fn trust(&self, now_tick: u64, formed: u64) -> i64 {
        let age = self
            .clock
            .ms_at(now_tick)
            .saturating_sub(self.clock.ms_at(formed)) as i128;
        let half = (self.rules.trust_half_age_seconds as i128 * 1000).max(1);
        (10_000 * half / (half + age)) as i64
    }

    /// What the mind could do, best first, and what staying put is worth (Amendment A-51).
    ///
    /// Each drive offers its candidates, each with its lead need's points and the way there. Every
    /// need's points are weighed by the mind's motives. Then each candidate also scores the
    /// presence needs — warmth, habit, longing — met where it goes; of the candidates for one
    /// target, the best is kept.
    fn options(&self, mind: &Mind, here: EntityId, tick: u64) -> (Vec<Choice>, i64) {
        let r = &self.rules;
        let weights = Weights::of(mind);
        let mut options: Vec<Choice> = Vec::new();
        // Presence needs, by the place where they are met: `(reason, points)`, weighed.
        let mut presence: BTreeMap<EntityId, Vec<(i64, i64)>> = BTreeMap::new();
        let mut stay = 0;
        // The openings on the way to `place`: none to where the mind is, or to its own hand.
        let hops_to = |place: EntityId| -> Option<i64> {
            if place == here || place == mind.me {
                Some(0)
            } else {
                mind.route(here, place).map(|r| r.len() as i64)
            }
        };

        // Warmth: the colder it feels, the more a place remembered warmer than here is worth — a
        // little cold borne, much not: its urgency doubles every so far below the line (Amendment
        // A-52).
        let cold = mind
            .own_int(FELT_BODY_HEAT)
            .map_or(0, |body| (r.cold_below_centi_c - body).max(0));
        let chill = urgency(cold, r.warmth_doubling_centi_c, r.warmth_urgency);
        let air_here = mind.belief_int(BELIEF_WARMTH_OF, here);
        if cold > 0 {
            for (place, felt) in mind.view.read_about(mind.me, BELIEF_WARMTH_OF) {
                let (Some(warm), true) = (felt.value.as_int(), place != here) else {
                    continue;
                };
                let gain = warm - air_here.unwrap_or(warm);
                let Some(route) = mind.route(here, place) else {
                    continue;
                };
                if gain <= 0 {
                    continue;
                }
                let worth = chill as i128 * gain as i128 / 100
                    * self.trust(tick, felt.provenance.tick) as i128
                    / 10_000;
                let points = weights.weigh(REASON_WARMTH, worth as i64);
                presence
                    .entry(place)
                    .or_default()
                    .push((REASON_WARMTH, points));
                let effort = r.hop_cost * route.len() as i64;
                if points > effort {
                    options.push(Choice::new(
                        place,
                        REASON_WARMTH,
                        points,
                        effort,
                        Some(place),
                    ));
                }
            }
        }

        // Routines: where the world says this mind belongs at this hour.
        let time_of_day = (self.clock.ms_at(tick) % self.day_ms / 1000) as i64;
        for (target, routine) in mind.view.read_about(mind.me, ROUTINE) {
            let Some([from, to, _]) = routine.value.as_vec3() else {
                continue;
            };
            if !in_window(time_of_day, from, to) {
                continue;
            }
            let points = weights.weigh(REASON_ROUTINE, r.routine_value);
            if mind.at(target) {
                stay = stay.max(points);
                continue;
            }
            let Some(place) = mind.place_of(target) else {
                continue;
            };
            let Some(route) = mind.route(here, place) else {
                continue;
            };
            if place == target {
                presence
                    .entry(place)
                    .or_default()
                    .push((REASON_ROUTINE, points));
            }
            let effort = r.hop_cost * route.len() as i64;
            options.push(Choice::new(
                target,
                REASON_ROUTINE,
                points,
                effort,
                Some(place),
            ));
        }

        // Needs that arose, met by presence: go where their object is believed to be
        // (Amendment A-11). Believed here already, staying meets them (Amendment A-51).
        for (object, felt) in mind.view.read_about(mind.me, FELT_NEED) {
            let urgency = felt.value.as_int().unwrap_or(0) - r.need_above;
            let met_by = mind.belief_int(FELT_NEED_MET_BY, object);
            if urgency <= 0 || met_by != Some(MET_BY_PRESENCE) {
                continue;
            }
            let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, object) else {
                continue; // it does not know where they are
            };
            let points = weights.weigh(REASON_NEED, urgency * r.need_weight / 100);
            if place == here {
                stay += points;
                continue;
            }
            let Some(route) = mind.route(here, place) else {
                continue;
            };
            presence
                .entry(place)
                .or_default()
                .push((REASON_NEED, points));
            let effort = r.hop_cost * route.len() as i64;
            options.push(Choice::new(place, REASON_NEED, points, effort, Some(place)));
        }

        // Needs that arose, met by a dose: things believed made of the substance, wherever they
        // are believed to be — in hand, or in a place a way is known to (Amendment A-13).
        for (substance, felt) in mind.view.read_about(mind.me, FELT_NEED) {
            let urgency = felt.value.as_int().unwrap_or(0) - r.need_above;
            if urgency <= 0 || mind.belief_int(FELT_NEED_MET_BY, substance) != Some(MET_BY_DOSE) {
                continue;
            }
            let points = weights.weigh(REASON_DOSE, urgency * r.need_weight / 100);
            let mut things: Vec<EntityId> = mind
                .view
                .read_about(mind.me, BELIEF_MADE_OF)
                .into_iter()
                .filter(|(_, m)| m.value == Value::Entity(substance))
                .map(|(t, _)| t)
                .collect();
            things.dedup();
            for thing in things {
                if mind.gave_up_on(thing) || mind.others(thing) {
                    continue;
                }
                let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, thing) else {
                    continue;
                };
                let Some(hops) = hops_to(place) else {
                    continue;
                };
                let choice =
                    Choice::new(thing, REASON_DOSE, points, r.hop_cost * hops, Some(place));
                options.push(choice.about(substance));
            }
            // And stores believed to hold it (Amendment A-50).
            for (store, hops) in self.stores_with(mind, here, |m| m == substance) {
                let place = mind.place_of(store);
                let choice = Choice::new(store, REASON_DOSE, points, r.hop_cost * hops, place);
                options.push(choice.about(substance));
            }
        }

        // Hunger (Amendment A-16): food believed in hand or somewhere a way is known to, and
        // trees believed to bear it. Felt from the hungry line; each is worth what eating it would
        // relieve — the urgency of the hunger now less that of the hunger left after, less a point
        // a percent of it that would go to waste (Amendment A-52).
        let hunger = mind.own_level(FELT_HUNGER, self.clock, tick).unwrap_or(0);
        if hunger > r.hungry_above {
            let feeds = |m: EntityId| mind.belief_int(BELIEF_NUTRITION, m).is_some_and(|n| n > 0);
            let fed_by = |target: EntityId| {
                let material = mind.belief_entity(BELIEF_YIELDS, target).or_else(|| {
                    mind.view
                        .read_all(FactKey::pair(mind.me, BELIEF_MADE_OF, target))
                        .into_iter()
                        .find_map(|m| match m.value {
                            Value::Entity(m) if feeds(m) => Some(m),
                            _ => None,
                        })
                });
                material
                    .and_then(|m| mind.belief_int(BELIEF_NUTRITION, m))
                    .unwrap_or(0)
            };
            let mut food: Vec<EntityId> = mind
                .view
                .read_about(mind.me, BELIEF_MADE_OF)
                .into_iter()
                .filter(|(_, m)| matches!(m.value, Value::Entity(m) if feeds(m)))
                .map(|(t, _)| t)
                .collect();
            food.dedup();
            // Trees and patches: those believed to bear, and those last seen bare — they may have
            // grown again since, worth checking as far as that old sighting has faded.
            let trees = mind
                .view
                .read_about(mind.me, BELIEF_YIELDS)
                .into_iter()
                .filter(|(_, m)| matches!(m.value, Value::Entity(m) if feeds(m)))
                .map(|(d, _)| d);
            for target in food.into_iter().chain(trees) {
                let doubt =
                    if mind.belief_entity(BELIEF_YIELDS, target).is_some() && !mind.bears(target) {
                        10_000 - self.trust(tick, mind.bears_seen(target))
                    } else {
                        10_000
                    };
                if mind.gave_up_on(target) || mind.others(target) {
                    continue;
                }
                let Some(place) = mind.belief_entity(BELIEF_PLACE_OF, target) else {
                    continue;
                };
                let Some(hops) = hops_to(place) else {
                    continue;
                };
                // How many there are to eat: a thing is one; a tree or a patch, what it bears.
                let units = mind
                    .loose(target)
                    .max(mind.belief_int(BELIEF_STOCK, target))
                    .unwrap_or(1);
                let worth = self.relief(hunger, fed_by(target), units) * doubt / 10_000;
                let points = weights.weigh(REASON_HUNGER, worth);
                let effort = r.hop_cost * hops;
                options.push(Choice::new(
                    target,
                    REASON_HUNGER,
                    points,
                    effort,
                    Some(place),
                ));
            }
            // Stores believed to hold food, by the food in each that would do most good
            // (Amendments A-50, A-52).
            for (store, hops) in self.stores_with(mind, here, feeds) {
                let best = mind
                    .held(store)
                    .into_iter()
                    .filter(|(_, n, _)| *n > 0)
                    .filter_map(|(m, n, _)| Some((mind.belief_int(BELIEF_NUTRITION, m)?, n)))
                    .map(|(fed, units)| self.relief(hunger, fed, units))
                    .max()
                    .unwrap_or(0);
                let points = weights.weigh(REASON_HUNGER, best);
                let place = mind.place_of(store);
                let effort = r.hop_cost * hops;
                options.push(Choice::new(store, REASON_HUNGER, points, effort, place));
            }
        }

        // Work (Amendment A-18): the job the mind holds, in its hours, while there is something
        // to do for it — at the worth the world gives work, less the way to where it happens.
        if let Some(job) = mind.own_entity(WORK_ROLE) {
            if let Some((_, place, _)) = self.work_next(mind, here, tick) {
                if let Some(hops) = hops_to(place) {
                    let points = weights.weigh(REASON_WORK, r.work_value);
                    let at = (place != mind.me).then_some(place);
                    options.push(Choice::new(job, REASON_WORK, points, r.hop_cost * hops, at));
                }
            }
        }

        // Curiosity (Amendment A-19): places it knows a way to and has never stood in — it has no
        // feel of their air.
        let curiosity = mind.own_int(CURIOSITY).unwrap_or(0);
        if curiosity > 0 {
            let mut unseen: Vec<EntityId> = mind
                .view
                .read_about(mind.me, BELIEF_LEADS_TO)
                .into_iter()
                .filter_map(|(_, f)| match f.value {
                    Value::Entity(place) => Some(place),
                    _ => None,
                })
                .filter(|p| *p != here && mind.belief_int(BELIEF_WARMTH_OF, *p).is_none())
                .collect();
            unseen.sort_unstable();
            unseen.dedup();
            let points = weights.weigh(REASON_CURIOSITY, curiosity);
            for place in unseen {
                if let Some(route) = mind.route(here, place) {
                    let effort = r.hop_cost * route.len() as i64;
                    options.push(Choice::new(
                        place,
                        REASON_CURIOSITY,
                        points,
                        effort,
                        Some(place),
                    ));
                }
            }
        }

        // Wants (Amendment A-19): what it owns, to keep at home; what no one owns, made of
        // something it likes, to claim.
        if let Some((thing, _, place, worth)) = self.want_next(mind, here) {
            if let Some(hops) = hops_to(place) {
                let points = weights.weigh(REASON_WANT, worth);
                let at = (place != mind.me).then_some(place);
                options.push(Choice::new(
                    thing,
                    REASON_WANT,
                    points,
                    r.hop_cost * hops,
                    at,
                ));
            }
        }

        // Repair (Amendment A-45): what is the mind's own, or its household's — or its home itself
        // — that it believes worn or damaged enough to be worth mending (Amendment A-46), or is
        // mending already and not yet whole, and can reach. Worth half the world's value at the
        // least damage worth mending, rising to all of it at twice that (Amendment A-51).
        let home = mind.own_entity(HOME);
        let mending = (mind.own_int(REASON) == Some(REASON_REPAIR))
            .then(|| mind.own_entity(GOAL))
            .flatten();
        let threshold = (10_000 - r.repair_below).max(1);
        for (thing, whole) in mind.view.read_about(mind.me, BELIEF_INTEGRITY) {
            let below = if mending == Some(thing) {
                10_000
            } else {
                r.repair_below
            };
            let Some(whole) = whole.value.as_int() else {
                continue;
            };
            let owner = mind.belief_entity(BELIEF_OWNER, thing);
            let ours =
                Some(thing) == home || owner == Some(mind.me) || (owner.is_some() && owner == home);
            // Given up for want of a tool or the stuff, it is taken up again once both are to be
            // had (Amendment A-47): a woodpile stacked since, a tool found.
            if whole >= below
                || !ours
                || (mind.gave_up_on(thing) && !self.could_mend(mind, here, thing))
            {
                continue;
            }
            let Some(place) = mind.place_of(thing) else {
                continue;
            };
            let Some(hops) = hops_to(place) else {
                continue;
            };
            let damage = 10_000 - whole;
            let share = (damage * 10_000 / (2 * threshold)).clamp(5_000, 10_000);
            let points = weights.weigh(REASON_REPAIR, r.repair_value * share / 10_000);
            let effort = r.hop_cost * hops;
            options.push(Choice::new(
                thing,
                REASON_REPAIR,
                points,
                effort,
                Some(place),
            ));
        }

        // Presence needs met where each goes (Amendment A-51): warmth, habit, longing, added to
        // whatever else takes the mind there. A choice to go somewhere is led by whichever of
        // them weighs most there. And going somewhere colder while cold counts against it: a
        // share of the warmth the way back would be worth, as far ahead as the mind looks. What
        // pulls a mind out of the cold also holds it out until it has warmed enough.
        let foresight = mind.dial(STYLE, STYLE_FORESIGHT);
        let cold_cost = r.cold_cost_percent * foresight / ORDINARY;
        for o in &mut options {
            if let Some(at) = o.place.filter(|p| *p != here) {
                for &(reason, points) in presence.get(&at).into_iter().flatten() {
                    if !o.parts.iter().any(|(r, _)| *r == reason) {
                        o.parts.push((reason, points));
                    }
                }
                let colder = (cold > 0)
                    .then(|| mind.view.read(FactKey::pair(mind.me, BELIEF_WARMTH_OF, at)))
                    .flatten()
                    .and_then(|felt| {
                        let loss = air_here? - felt.value.as_int()?;
                        let worth = chill as i128 * loss as i128 / 100
                            * self.trust(tick, felt.provenance.tick) as i128
                            / 10_000
                            * cold_cost as i128
                            / 100;
                        (loss > 0).then_some(worth as i64)
                    });
                if let Some(worth) = colder {
                    if !o.parts.iter().any(|(r, _)| *r == REASON_WARMTH) {
                        o.parts
                            .push((REASON_WARMTH, -weights.weigh(REASON_WARMTH, worth)));
                    }
                }
            }
            if matches!(o.reason, REASON_WARMTH | REASON_ROUTINE | REASON_NEED) {
                o.lead_by_points();
            }
            o.rescore();
        }

        // Best first; among equals, the lower id; of the choices for one target, the best.
        options.sort_by(|a, b| b.score.cmp(&a.score).then(a.target.cmp(&b.target)));
        let mut targets: BTreeSet<EntityId> = BTreeSet::new();
        options.retain(|o| targets.insert(o.target));
        (options, stay)
    }

    /// What a meal from a source of `units` things, each easing `fed` of hunger, is worth at
    /// `hunger` (Amendment A-52): as many as the hunger takes, one at least, as many as there are —
    /// the urgency they relieve, less what any part that would go to waste would relieve later:
    /// what the body cannot keep past being full is food not there when it is needed.
    fn relief(&self, hunger: i64, fed: i64, units: i64) -> i64 {
        let r = &self.rules;
        let eaten = fed * (hunger / fed.max(1)).clamp(1, units.max(1));
        let now = urgency(hunger, r.urgency_doubling, r.urgency_points);
        let after = urgency(hunger - eaten, r.urgency_doubling, r.urgency_points);
        let lost = eaten - hunger - r.satiety_reserve.max(0);
        let waste = urgency(lost, r.urgency_doubling, r.urgency_points);
        now - after - waste
    }

    /// The stores the mind believes hold something `wanted`, that are not someone else's and not
    /// given up on, with the openings on the way to each (Amendment A-50); each once, ascending.
    fn stores_with(
        &self,
        mind: &Mind,
        here: EntityId,
        wanted: impl Fn(EntityId) -> bool,
    ) -> Vec<(EntityId, i64)> {
        let mut stores: Vec<EntityId> = mind
            .stores()
            .into_iter()
            .filter(|(_, m, _)| wanted(*m))
            .map(|(store, _, _)| store)
            .collect();
        stores.dedup();
        stores
            .into_iter()
            .filter(|s| !mind.gave_up_on(*s) && !mind.others_store(*s))
            .filter_map(|store| {
                let place = mind.place_of(store)?;
                let hops = if place == here {
                    0
                } else {
                    mind.route(here, place)?.len() as i64
                };
                Some((store, hops))
            })
            .collect()
    }

    fn think(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        me: EntityId,
        out: &mut Vec<Proposal>,
    ) {
        let mind = Mind { view, me };
        // The dead do not think (Amendment A-10).
        if mind.own_int(FELT_HEALTH) == Some(0) {
            return;
        }
        let Some(here) = mind.here() else {
            return; // it does not know where it is: nothing to decide from
        };
        let tick = ctx.tick();
        let (mut options, stay) = self.options(&mind, here, tick);
        let mut acts = Acts { ctx, me, out, view };
        let speed = mind.own_int(WALK_SPEED).unwrap_or(0);

        // Tired, a mind lets its routines and its work wait; the cold still moves it. Already up
        // and about them, it carries on a little past the line (Amendment A-20). In the sleeping
        // hours, at all tired is tired enough to lie down (Amendment A-18).
        let fatigue = mind.own_level(FELT_FATIGUE, self.clock, tick).unwrap_or(0);
        let about_them = matches!(mind.own_int(REASON), Some(REASON_ROUTINE | REASON_WORK));
        let line = if about_them {
            self.rules.tired_above + self.rules.tired_margin
        } else {
            self.rules.tired_above
        };
        let tired = fatigue > line;
        if tired {
            options.retain(|o| o.reason != REASON_ROUTINE && o.reason != REASON_WORK);
        }
        let time = (self.clock.ms_at(tick) % self.day_ms / 1000) as i64;
        let night = in_window(
            time,
            self.rules.sleep_from_seconds,
            self.rules.sleep_to_seconds,
        );
        let sleepy = tired || (night && fatigue > self.rules.rested_below);
        // Staying with what one is doing holds as a choice in hand does (Amendment A-52): a rival
        // must beat it by the switch margin and a share of its worth.
        let persistence = mind.dial(STYLE, STYLE_PERSISTENCE);
        let hold = |worth: i64| {
            if worth <= 0 {
                0
            } else {
                self.rules.switch_margin
                    + worth * self.rules.commitment_percent * persistence / (100 * ORDINARY)
            }
        };
        let best = options
            .first()
            .cloned()
            .filter(|o| o.score > stay + hold(stay));

        if mind.own(RESTING).map(|f| f.value) == Some(Value::Bool(true)) {
            // Resting: get up for something worth more than the tiredness that keeps one down
            // (Amendment A-52), or once rested. In the sleeping hours, only for what presses: not
            // for a want, nor curiosity (Amendment A-40).
            // Held down by tiredness (Amendment A-52): in the sleeping hours as if at least tired —
            // a little hunger waits for morning, what is truly urgent does not; by day, only while
            // still tired.
            let held_by = if night {
                fatigue.max(self.rules.tired_above)
            } else if fatigue > self.rules.tired_above {
                fatigue
            } else {
                0
            };
            let stay = stay
                + urgency(
                    held_by,
                    self.rules.urgency_doubling,
                    self.rules.urgency_points,
                );
            let best = options.first().cloned().filter(|o| o.score > stay);
            let call = if night {
                options
                    .iter()
                    .find(|o| presses(o.reason))
                    .filter(|o| o.score > stay)
                    .cloned()
            } else {
                best
            };
            if let Some(call) = call {
                Self::get_up(&mut acts, "called_away");
                self.adopt(&mut acts, call, speed);
            } else if fatigue < self.rules.rested_below && !night {
                Self::get_up(&mut acts, "rested");
            }
            return;
        }

        let Some(goal) = mind.own_entity(GOAL) else {
            // Uncommitted: take the best option if it beats staying put; else, if tired, rest.
            if let Some(best) = best {
                self.adopt(&mut acts, best, speed);
            } else if sleepy {
                let why = if tired { "tired" } else { "bedtime" };
                acts.set(REST, Value::Bool(true), why);
                acts.set(RESTING, Value::Bool(true), why);
            }
            return;
        };

        // Arrived, the goal is met — but a thing to mend is mended where one stands by it, and a
        // store room one came to eat from is eaten from (Amendment A-50).
        let reason = mind.own_int(REASON);
        let fetching_from_store =
            matches!(reason, Some(REASON_DOSE | REASON_HUNGER)) && !mind.held(goal).is_empty();
        if mind.at(goal) && reason != Some(REASON_REPAIR) && !fetching_from_store {
            Self::settle(&mut acts, "arrived");
            return;
        }
        let Some(kept) = options.iter().find(|o| o.target == goal).cloned() else {
            // No longer wanted, or no way to it believed: let it go, and stop walking for it.
            Self::settle(&mut acts, "no_longer_wanted");
            if mind.own_entity(GOING_TO).is_some() {
                acts.clear(TRAVEL_TO, "no_longer_wanted");
            }
            return;
        };
        // Commitment (Amendment A-51): a rival must beat the choice in hand by the world's margin,
        // and by a share of the choice's own worth, as persistent as the mind is.
        let hold = self.rules.switch_margin
            + kept.score.max(0) * self.rules.commitment_percent * persistence / (100 * ORDINARY);
        if let Some(best) = options
            .first()
            .filter(|b| b.target != goal && b.score > kept.score + hold)
        {
            self.adopt(&mut acts, best.clone(), speed);
            return;
        }
        self.pursue(&mind, &mut acts, here, goal, tick, speed);
    }

    /// Get up from resting.
    fn get_up(acts: &mut Acts, why: &'static str) {
        acts.clear(REST, why);
        acts.clear(RESTING, why);
    }

    /// Commit to `choice`: record the trace, and set off.
    fn adopt(&self, acts: &mut Acts, choice: Choice, speed: i64) {
        let why = match choice.reason {
            REASON_WARMTH => "cold",
            REASON_ROUTINE => "routine",
            REASON_DOSE => "craving",
            REASON_HUNGER => "hungry",
            REASON_WORK => "work",
            REASON_CURIOSITY => "curious",
            REASON_WANT => "wanting",
            REASON_REPAIR => "mending",
            _ => "longing",
        };
        acts.set(GOAL, Value::Entity(choice.target), why);
        acts.set(REASON, Value::Int(choice.reason), why);
        acts.set(SCORE, Value::Int(choice.score), why);
        acts.set_parts(&choice.parts, why);
        acts.clear(AT, why);
        acts.clear(OBJECT, why);
        match choice.about {
            Some(substance) => acts.set(ABOUT, Value::Entity(substance), why),
            None => acts.clear(ABOUT, why),
        }
        if matches!(
            choice.reason,
            REASON_DOSE | REASON_HUNGER | REASON_WORK | REASON_WANT | REASON_REPAIR
        ) {
            // Something to fetch and consume, or work to do: the plan begins on the next thought,
            // from what is believed then (see `fetch` and `work`).
            acts.clear(STEP, why);
            return;
        }
        Self::go(acts, choice.target, speed, why);
    }

    /// Travel toward `target`.
    fn go(acts: &mut Acts, target: EntityId, speed: i64, why: &'static str) {
        acts.set(STEP, Value::Int(STEP_GO), why);
        acts.clear(VIA, why);
        acts.set(TRAVEL_TO, Value::Entity(target), why);
        acts.set(TRAVEL_SPEED, Value::Int(speed), why);
    }

    /// Let go of the goal and its plan.
    fn settle(acts: &mut Acts, why: &'static str) {
        for fact in [GOAL, REASON, SCORE, STEP, VIA, OBJECT, ACT_WORK] {
            acts.clear(fact, why);
        }
        acts.set_parts(&[], why);
    }

    /// Carry the plan for `goal` one step further, once the last step has had time to tell.
    fn pursue(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        if matches!(mind.own_int(REASON), Some(REASON_DOSE | REASON_HUNGER)) {
            self.fetch(mind, acts, here, goal, tick, speed);
        } else if mind.own_int(REASON) == Some(REASON_WORK) {
            self.work(mind, acts, here, tick, speed);
        } else if mind.own_int(REASON) == Some(REASON_WANT) {
            self.want(mind, acts, here, goal, tick, speed);
        } else if mind.own_int(REASON) == Some(REASON_REPAIR) {
            self.repair(mind, acts, here, goal, tick, speed);
        } else {
            self.travel_toward(mind, acts, here, goal, tick, speed);
        }
    }

    /// Fetch something and consume it (Amendments A-13, A-16): whatever is in hand that meets the
    /// need is consumed first; otherwise go to where the target is believed to be — a thing to
    /// walk up to and take, or a tree to walk up to and pick — and once something that meets the
    /// need is felt in hand, consume it. What cannot be taken or picked is given up on; what has
    /// been eaten is gone from the hand, and the next thought finds the goal met or renewed.
    fn fetch(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        target: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let felt = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + FEEL_TICKS);
        // What meets the need: the craved substance, or anything that feeds.
        let about = mind.own_entity(ABOUT);
        let made_of = mind.view.read_about(mind.me, BELIEF_MADE_OF);
        let meets = |thing: EntityId| {
            made_of
                .iter()
                .filter(|(t, _)| *t == thing)
                .any(|(_, m)| match (m.value, about) {
                    (Value::Entity(m), Some(substance)) => m == substance,
                    (Value::Entity(m), None) => {
                        mind.belief_int(BELIEF_NUTRITION, m).is_some_and(|n| n > 0)
                    }
                    _ => false,
                })
        };
        // 1. In hand already: consume it.
        let in_hand = mind
            .view
            .read_about(mind.me, BELIEF_PLACE_OF)
            .into_iter()
            .filter(|(t, p)| *t != mind.me && p.value == Value::Entity(mind.me))
            .map(|(t, _)| t)
            .find(|t| meets(*t));
        if let Some(thing) = in_hand {
            if code != Some(STEP_CONSUME) || felt {
                acts.set(STEP, Value::Int(STEP_CONSUME), "eating");
                acts.set(ACT_CONSUME, Value::Entity(thing), "eating");
            }
            return;
        }
        // 2. Go and get it — one, so wait to feel it before reaching for another. From a store,
        // the craved substance, or the most filling food in it (Amendment A-50).
        let hunger = mind.own_level(FELT_HUNGER, self.clock, tick).unwrap_or(0);
        let of = mind.food_in(target, about, |fed, units| self.relief(hunger, fed, units));
        self.get(mind, acts, here, target, tick, speed, FEEL_TICKS, 1, of);
    }

    /// Get `thing` (Amendments A-13, A-16, A-18): go to where it is believed to be, walk up to it,
    /// and take it — or pick from it, if it bears, `want` units at most, a tick's work a go
    /// (Amendment A-48). A step about something else starts over. What cannot be taken or picked
    /// is given up on; taken or picked, and still wanted, try again `patience` ticks on, once the
    /// last go's yield has been seen.
    ///
    /// From a store, `of` names the material (Amendment A-50): a store room is picked from by one
    /// standing in it, a store thing by one who has walked up to it.
    #[allow(clippy::too_many_arguments)]
    fn get(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        thing: EntityId,
        tick: u64,
        speed: i64,
        patience: u64,
        want: i64,
        of: Option<EntityId>,
    ) {
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let settled = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + SETTLE_TICKS);
        let again = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + patience);
        let place = match of {
            Some(_) => mind.place_of(thing),
            None => mind.belief_entity(BELIEF_PLACE_OF, thing),
        };
        let Some(place) = place else {
            Self::settle(acts, "lost_it");
            return;
        };
        if place != here && place != mind.me {
            self.travel_toward(mind, acts, here, place, tick, speed);
            return;
        }
        // There: walk up to it, then take it — or pick from it, if it bears.
        let going = mind.own_entity(GOING_TO);
        let blocked = mind.own(BLOCKED).map(|f| f.value) == Some(Value::Bool(true));
        let refused = mind.own_entity(REFUSED) == Some(thing);
        let bears = of.is_some() || mind.belief_entity(BELIEF_YIELDS, thing).is_some();
        let same = mind.own_entity(OBJECT) == Some(thing);
        // In the store room: nothing to walk up to (Amendment A-50).
        let in_it = of.is_some() && here == thing;
        // A node with too little loose to take, and more in it: work it first (Amendment A-49).
        let work_first = bears
            && of.is_none()
            && mind.loose(thing).is_some_and(|loose| {
                loose < want.max(1)
                    && (loose == 0 || mind.belief_int(BELIEF_STOCK, thing).is_some_and(|s| s > 0))
            });
        let (get_step, get_act, why) = if bears {
            (STEP_PICK, ACT_PICK, "picking")
        } else {
            (STEP_TAKE, ACT_TAKE, "taking")
        };
        // Take it, or pick from it: so many, and, at a store, of what (Amendments A-48, A-50).
        let reach = |acts: &mut Acts| {
            acts.set(STEP, Value::Int(get_step), why);
            acts.set(get_act, Value::Entity(thing), why);
            if bears {
                acts.set(ACT_PICK_UP_TO, Value::Int(want.max(1)), why);
            }
            if let Some(m) = of {
                acts.set(ACT_PICK_OF, Value::Entity(m), why);
            }
        };
        match code {
            Some(STEP_FETCH) if same && settled && blocked => {
                Self::settle(acts, "could_not_reach_it");
                acts.give_up_on(thing);
                if going.is_some() {
                    acts.clear(TRAVEL_TO, "could_not_reach_it");
                }
            }
            Some(STEP_FETCH) if same && settled && going.is_none() && work_first => {
                acts.set(STEP, Value::Int(STEP_WORK), "working");
                acts.set(ACT_WORK, Value::Entity(thing), "working");
            }
            Some(STEP_FETCH) if same && settled && going.is_none() => reach(acts),
            // Working: refused — no tool fit, or out of reach — give it up; with enough loose,
            // stop and take it (Amendment A-49).
            Some(STEP_WORK) if same && settled && refused => {
                Self::settle(acts, "could_not_work_it");
                acts.give_up_on(thing);
            }
            Some(STEP_WORK) if same && !work_first => {
                acts.clear(ACT_WORK, "enough_loose");
                reach(acts);
            }
            Some(STEP_WORK) if same => {}
            Some(STEP_TAKE | STEP_PICK) if same && settled && refused => {
                Self::settle(acts, "could_not_reach_it");
                acts.give_up_on(thing);
            }
            // Nothing came to hand yet, or more is wanted: again, once patient enough — once the
            // last go's yield has been seen, so no more is fetched than wanted (Amendment A-48).
            Some(STEP_TAKE | STEP_PICK) if same && again => reach(acts),
            Some(STEP_FETCH | STEP_TAKE | STEP_PICK) if same => {}
            // Standing in the store room, take from it at once (Amendment A-50).
            _ if in_it && (settled || code.is_none() || !same) => {
                acts.set(OBJECT, Value::Entity(thing), why);
                reach(acts);
            }
            _ if settled || code.is_none() || !same => {
                acts.set(STEP, Value::Int(STEP_FETCH), "fetching");
                acts.set(OBJECT, Value::Entity(thing), "fetching");
                acts.clear(VIA, "fetching");
                acts.set(TRAVEL_TO, Value::Entity(thing), "fetching");
                acts.set(TRAVEL_SPEED, Value::Int(speed), "fetching");
            }
            _ => {}
        }
    }

    /// What the mind's work asks of it next, and the place where that happens (Amendment A-18).
    ///
    /// The goods are what the job carries, or what its recipe makes. More are wanted in the job's
    /// hours while the store, as the mind believes it, holds fewer than the job keeps — each
    /// believed thing there counted by how far the mind trusts a memory that old, so a store not
    /// seen for a while is looked at again. What more is wanted is got from the job's source, or,
    /// for a recipe, what it needs and the mind does not carry, nearest first; with all of it in
    /// hand, the recipe is made at its workplace. What was made goes to the store at once;
    /// carried goods go once no more are wanted or can be got.
    fn work_next(&self, mind: &Mind, here: EntityId, tick: u64) -> Option<(Work, EntityId, i64)> {
        let store = mind.own_entity(WORK_TO)?;
        let keep = mind.own_int(WORK_KEEP).unwrap_or(0).max(0);
        let time = (self.clock.ms_at(tick) % self.day_ms / 1000) as i64;
        let on_duty = mind
            .own(WORK_HOURS)
            .and_then(|f| f.value.as_vec3())
            .is_some_and(|[from, to, _]| in_window(time, from, to));
        let recipe = mind.own_entity(WORK_MAKES);
        let goods = match (mind.own_entity(WORK_CARRIES), recipe) {
            (Some(material), _) => material,
            (None, Some(r)) => mind.belief_entity(BELIEF_RECIPE_MAKES, r)?,
            (None, None) => return None,
        };
        let held = mind.carried();
        let carrying: Vec<EntityId> = held
            .iter()
            .copied()
            .filter(|t| mind.made_of(*t, goods))
            .collect();
        // How stocked the store is believed to be, in hundredths of a percent of a thing: what it
        // is believed to hold, and things believed lying in it (Amendment A-50), each trusted as
        // far as a memory that old is.
        let lying: i64 = mind
            .view
            .read_about(mind.me, BELIEF_PLACE_OF)
            .into_iter()
            .filter(|(t, p)| p.value == Value::Entity(store) && mind.made_of(*t, goods))
            .map(|(_, p)| self.trust(tick, p.provenance.tick))
            .sum();
        let kept: i64 = mind
            .held(store)
            .into_iter()
            .filter(|(m, _, _)| *m == goods)
            .map(|(_, units, seen)| units * self.trust(tick, seen))
            .sum();
        let stocked = lying + kept;
        let wanted = on_duty && stocked + carrying.len() as i64 * 10_000 < keep * 10_000;
        // How many more the store wants, beyond what is carried (Amendment A-48).
        let short = ((keep * 10_000 - stocked) / 10_000 - carrying.len() as i64).max(1);
        let next = if !wanted {
            None
        } else {
            match recipe {
                None => {
                    let from = mind.own_entity(WORK_FROM);
                    self.source_of(mind, here, goods, from, Some(store))
                        .map(|(work, place)| (work, place, short))
                }
                Some(r) => self.for_recipe(mind, here, r, &held),
            }
        };
        // Refused for its own hands, they are full: take the load to the store (Amendment A-48).
        let full = mind.own_entity(REFUSED) == Some(mind.me);
        if let Some(&thing) = carrying.first() {
            if recipe.is_some() || next.is_none() || full {
                return Some((Work::Deliver(thing), store, 1));
            }
        }
        next
    }

    /// What making `recipe` asks next: the nearest source of the first thing it needs that the
    /// mind does not carry, or, with everything in hand, the making itself, where its workplace
    /// is believed to be. With no source known of something it needs, it waits at the workplace,
    /// where what it needs is brought (Amendment A-52).
    fn for_recipe(
        &self,
        mind: &Mind,
        here: EntityId,
        recipe: EntityId,
        held: &[EntityId],
    ) -> Option<(Work, EntityId, i64)> {
        let workplace = mind.belief_entity(BELIEF_RECIPE_AT, recipe)?;
        let at = mind.belief_entity(BELIEF_PLACE_OF, workplace)?;
        let mut used: BTreeSet<EntityId> = BTreeSet::new();
        for need in mind
            .view
            .read_all(FactKey::pair(mind.me, BELIEF_RECIPE_NEEDS, recipe))
        {
            let Some([material, count, _]) = need.value.as_vec3() else {
                continue;
            };
            let material = EntityId::from_raw(material as u64);
            let count = count.max(0) as usize;
            let have: Vec<EntityId> = held
                .iter()
                .copied()
                .filter(|t| !used.contains(t) && mind.made_of(*t, material))
                .take(count)
                .collect();
            let short = count.saturating_sub(have.len()) as i64;
            used.extend(have);
            if short > 0 {
                return Some(
                    self.source_of(mind, here, material, None, None)
                        .map_or((Work::Await, at, 1), |(work, place)| (work, place, short)),
                );
            }
        }
        Some((Work::Make(recipe), at, 1))
    }

    /// The nearest source of `material` the mind believes in: a deposit believed to bear it and
    /// not bare, a store believed to hold it (Amendment A-50), or a thing believed made of it and
    /// nothing else — a piece, not a fixture, an opening or a place (Amendment A-45) — lying in a
    /// place a way is known to; only at `within` if given, never in `not_in`, and never what the
    /// mind is working on. Ties go to the lower id.
    fn source_of(
        &self,
        mind: &Mind,
        here: EntityId,
        material: EntityId,
        within: Option<EntityId>,
        not_in: Option<EntityId>,
    ) -> Option<(Work, EntityId)> {
        let mut best: Option<(usize, EntityId, EntityId, bool)> = None;
        let mut consider = |thing: EntityId, place: EntityId, store: bool| {
            let theirs = if store {
                mind.others_store(thing)
            } else {
                mind.others(thing)
            };
            if place == mind.me
                || Some(place) == not_in
                || Some(thing) == not_in
                || mind.gave_up_on(thing)
                || theirs
                || mind.own_entity(GOAL) == Some(thing)
            {
                return;
            }
            if within.is_some_and(|w| thing != w && place != w) {
                return;
            }
            let Some(route) = mind.route(here, place) else {
                return; // in someone's hand, or nowhere a way is known to
            };
            let key = (route.len(), thing, place, store);
            if best.map_or(true, |b| (key.0, key.1) < (b.0, b.1)) {
                best = Some(key);
            }
        };
        for (deposit, yields) in mind.view.read_about(mind.me, BELIEF_YIELDS) {
            let bears = yields.value == Value::Entity(material) && mind.bears(deposit);
            if let (true, Some(place)) = (bears, mind.belief_entity(BELIEF_PLACE_OF, deposit)) {
                consider(deposit, place, false);
            }
        }
        for (store, m, _) in mind.stores() {
            if let (true, Some(place)) = (m == material, mind.place_of(store)) {
                consider(store, place, true);
            }
        }
        for (thing, place) in mind.view.read_about(mind.me, BELIEF_PLACE_OF) {
            if let Value::Entity(place) = place.value {
                let piece = thing != mind.me
                    && mind.made_only_of(thing, material)
                    && !mind.fixture(thing)
                    && !mind.knows_as_place(thing)
                    && mind.belief_entity(BELIEF_LEADS_TO, thing).is_none();
                if piece {
                    consider(thing, place, false);
                }
            }
        }
        if let Some((_, thing, place, store)) = best {
            let work = if store {
                Work::Take(thing, material)
            } else {
                Work::Get(thing)
            };
            return Some((work, place));
        }
        // Nothing of it known to take or pick: dig it, where the ground is made of it (Amendment
        // A-45) — the nearest such place a way is known to, the lowest id among equals.
        let mut ground: Option<(usize, EntityId)> = None;
        for (place, made) in mind.view.read_about(mind.me, BELIEF_GROUND) {
            if made.value != Value::Entity(material)
                || Some(place) == not_in
                || within.is_some_and(|w| w != place)
                || mind.gave_up_on(place)
            {
                continue;
            }
            let hops = if place == here {
                Some(0)
            } else {
                mind.route(here, place).map(|r| r.len())
            };
            if let Some(hops) = hops {
                if ground.map_or(true, |g| (hops, place) < g) {
                    ground = Some((hops, place));
                }
            }
        }
        ground.map(|(_, place)| (Work::Dig(place), place))
    }

    /// Whether the mind believes it could mend `thing` now (Amendment A-47): it knows what the
    /// thing is made of, has or knows of a tool fit for it, and carries a piece of its stuff or
    /// knows where to get some.
    fn could_mend(&self, mind: &Mind, here: EntityId, thing: EntityId) -> bool {
        let Some(stuff) = mind.weakest_material(thing) else {
            return false;
        };
        let need = mind.hardness(stuff).unwrap_or(0);
        if matches!(self.tool_for(mind, here, need), Hand::Lacking) {
            return false;
        }
        mind.carried()
            .into_iter()
            .any(|t| mind.made_only_of(t, stuff))
            || self.source_of(mind, here, stuff, None, None).is_some()
    }

    /// What the mind has to work something `need` hard with (Amendment A-45): a bare hand if it is
    /// soft enough; else a tool it carries, believed no softer; else the nearest it knows of that
    /// is not someone else's, to fetch first — lying somewhere, or held in a store (Amendment
    /// A-50).
    fn tool_for(&self, mind: &Mind, here: EntityId, need: i64) -> Hand {
        if need <= self.rules.bare_hand_hardness {
            return Hand::Ready;
        }
        let fits = |t: EntityId| {
            mind.hardness_of(t).is_some_and(|h| h >= need) && mind.tool_quality(t) > 0
        };
        if mind.carried().into_iter().any(fits) {
            return Hand::Ready;
        }
        let mut best: Option<(usize, EntityId, Option<EntityId>)> = None;
        for (store, m, _) in mind.stores() {
            let fit = mind.hardness(m).is_some_and(|h| h >= need)
                && mind
                    .belief_int(BELIEF_TOOL_QUALITY, m)
                    .is_some_and(|q| q > 0);
            if !fit || mind.others_store(store) || mind.gave_up_on(store) {
                continue;
            }
            let Some(place) = mind.place_of(store) else {
                continue;
            };
            let hops = if place == here {
                Some(0)
            } else {
                mind.route(here, place).map(|r| r.len())
            };
            if let Some(hops) = hops {
                if best.map_or(true, |b| (hops, store) < (b.0, b.1)) {
                    best = Some((hops, store, Some(m)));
                }
            }
        }
        for (tool, place) in mind.view.read_about(mind.me, BELIEF_PLACE_OF) {
            let Value::Entity(place) = place.value else {
                continue;
            };
            if tool == mind.me
                || place == mind.me
                || !fits(tool)
                || mind.fixture(tool)
                || mind.others(tool)
                || mind.gave_up_on(tool)
                || mind.knows_as_place(tool)
                || mind.belief_entity(BELIEF_LEADS_TO, tool).is_some()
                || mind.belief_entity(BELIEF_YIELDS, tool).is_some()
            {
                continue;
            }
            let hops = if place == here {
                Some(0)
            } else {
                mind.route(here, place).map(|r| r.len())
            };
            if let Some(hops) = hops {
                if best.map_or(true, |b| (hops, tool) < (b.0, b.1)) {
                    best = Some((hops, tool, None));
                }
            }
        }
        match best {
            Some((_, store, Some(m))) => Hand::Take(store, m),
            Some((_, tool, None)) => Hand::Fetch(tool),
            None => Hand::Lacking,
        }
    }

    /// Carry the mind's work one step further (Amendment A-18): get what it needs, take what it
    /// carries to the store and put it down there, one thing at a time, or make the recipe at its
    /// workplace. With nothing left to do, the goal is let go.
    fn work(&self, mind: &Mind, acts: &mut Acts, here: EntityId, tick: u64, speed: i64) {
        let Some((next, place, want)) = self.work_next(mind, here, tick) else {
            Self::settle(acts, "work_done");
            return;
        };
        self.carry_out(mind, acts, here, next, place, tick, speed, want);
    }

    /// What the mind wants next (Amendment A-19): the thing it concerns, the step, where that
    /// happens, and what the thing is worth to it. In order: put down at home what it owns and
    /// carries; claim what it carries that no one owns and it likes; else the best thing to fetch
    /// — one it owns lying away from home, or one no one owns, made of something it likes — less
    /// the way there. Never what it believes someone else owns, nor an opening, a place, or what
    /// it gave up on.
    fn want_next(&self, mind: &Mind, here: EntityId) -> Option<(EntityId, Work, EntityId, i64)> {
        let home = mind.own_entity(HOME);
        let mine = |t: EntityId| mind.belief_entity(BELIEF_OWNER, t) == Some(mind.me);
        let unowned = |t: EntityId| mind.belief_entity(BELIEF_OWNER, t).is_none();
        for thing in mind.carried() {
            let worth = mind.worth(thing);
            if worth <= 0 {
                continue;
            }
            match home {
                Some(home) if mine(thing) => {
                    return Some((thing, Work::Deliver(thing), home, worth));
                }
                _ if unowned(thing) => return Some((thing, Work::Claim(thing), here, worth)),
                _ => {}
            }
        }
        let mut best: Option<(i64, EntityId, EntityId, i64)> = None;
        // Where the mind believes its openings lead, gathered once: a place it knows as one is
        // never a thing to fetch ([`Mind::knows_as_place`], without reading every opening anew
        // for every thing).
        let led_to: BTreeSet<EntityId> = mind
            .view
            .read_about(mind.me, BELIEF_LEADS_TO)
            .into_iter()
            .filter_map(|(_, f)| match f.value {
                Value::Entity(to) => Some(to),
                _ => None,
            })
            .collect();
        let knows_as_place = |t: EntityId| {
            mind.here() == Some(t)
                || led_to.contains(&t)
                || mind.belief_int(BELIEF_WARMTH_OF, t).is_some()
        };
        for (thing, place) in mind.view.read_about(mind.me, BELIEF_PLACE_OF) {
            let Value::Entity(place) = place.value else {
                continue;
            };
            let wanted = (mine(thing) && home.is_some_and(|h| h != place)) || unowned(thing);
            if thing == mind.me
                || place == mind.me
                || !wanted
                || knows_as_place(thing)
                || mind.belief_entity(BELIEF_LEADS_TO, thing).is_some()
                || mind.gave_up_on(thing)
            {
                continue;
            }
            let worth = mind.worth(thing);
            if worth <= 0 {
                continue;
            }
            let Some(route) = mind.route(here, place) else {
                continue;
            };
            let score = worth - self.rules.hop_cost * route.len() as i64;
            // Best first; among equals, the lower id.
            if best.map_or(true, |b| score > b.0 || (score == b.0 && thing < b.1)) {
                best = Some((score, thing, place, worth));
            }
        }
        best.map(|(_, thing, place, worth)| (thing, Work::Get(thing), place, worth))
    }

    /// Carry the mind's want one step further (Amendment A-19). The want is for one thing, the
    /// goal; once what it wants next concerns another thing, this one is done.
    fn want(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        match self.want_next(mind, here) {
            Some((thing, next, place, _)) if thing == goal => {
                self.carry_out(mind, acts, here, next, place, tick, speed, 1);
            }
            _ => Self::settle(acts, "have_it"),
        }
    }

    /// Carry out one step of work or want (Amendments A-18, A-19): get a thing; carry one to where
    /// it goes and put it down there, one at a time; make a recipe at its workplace; or claim what
    /// is carried.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    fn carry_out(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        next: Work,
        place: EntityId,
        tick: u64,
        speed: i64,
        want: i64,
    ) {
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let settled = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + SETTLE_TICKS);
        let felt = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + FEEL_TICKS);
        let same = |thing: EntityId| mind.own_entity(OBJECT) == Some(thing);
        match next {
            // Gathering, an extra one does no harm: reach again once the last reach has told. What
            // is too hard for a hand is worked only with a tool, fetched first (Amendment A-45).
            Work::Get(thing) => {
                // A tool for working a node; none for taking from a store (Amendment A-49).
                let need = mind
                    .loose(thing)
                    .and(mind.belief_entity(BELIEF_YIELDS, thing))
                    .and_then(|m| mind.hardness(m))
                    .unwrap_or(0);
                match self.tool_for(mind, here, need) {
                    Hand::Ready => self.get(
                        mind,
                        acts,
                        here,
                        thing,
                        tick,
                        speed,
                        SETTLE_TICKS,
                        want,
                        None,
                    ),
                    Hand::Fetch(tool) => {
                        self.get(mind, acts, here, tool, tick, speed, FEEL_TICKS, 1, None)
                    }
                    Hand::Take(store, m) => {
                        self.get(mind, acts, here, store, tick, speed, FEEL_TICKS, 1, Some(m))
                    }
                    Hand::Lacking => {
                        Self::settle(acts, "no_tool");
                        acts.give_up_on(thing);
                    }
                }
            }
            // From a store, by hand, no tool needed (Amendment A-50).
            Work::Take(store, material) => {
                let of = Some(material);
                self.get(mind, acts, here, store, tick, speed, SETTLE_TICKS, want, of);
            }
            // Digging (Amendment A-45): there, with a hand or a tool fit for the ground, again and
            // again until what is dug comes to hand.
            Work::Dig(ground) if ground != here => {
                self.travel_toward(mind, acts, here, ground, tick, speed);
            }
            Work::Dig(ground) => {
                let need = mind
                    .belief_entity(BELIEF_GROUND, ground)
                    .and_then(|m| mind.hardness(m))
                    .unwrap_or(0);
                match self.tool_for(mind, here, need) {
                    // A tick's digging at a time, once the last has told (Amendment A-48).
                    Hand::Ready => {
                        if code != Some(STEP_DIG) || settled {
                            acts.set(STEP, Value::Int(STEP_DIG), "digging");
                            acts.set(OBJECT, Value::Entity(ground), "digging");
                            acts.set(ACT_DIG, Value::Bool(true), "digging");
                            acts.set(ACT_PICK_UP_TO, Value::Int(want.max(1)), "digging");
                        }
                    }
                    Hand::Fetch(tool) => {
                        self.get(mind, acts, here, tool, tick, speed, FEEL_TICKS, 1, None)
                    }
                    Hand::Take(store, m) => {
                        self.get(mind, acts, here, store, tick, speed, FEEL_TICKS, 1, Some(m))
                    }
                    Hand::Lacking => {
                        Self::settle(acts, "no_tool");
                        acts.give_up_on(ground);
                    }
                }
            }
            Work::Deliver(_) | Work::Make(_) | Work::Await if place != here => {
                self.travel_toward(mind, acts, here, place, tick, speed);
            }
            // At the workplace, with nothing yet to make it with: wait, and watch the store.
            Work::Await => {}
            // The whole load at once (Amendment A-48): everything carried made of what this is
            // made of, and held on the same terms.
            Work::Deliver(thing) => {
                if code != Some(STEP_DROP) || !same(thing) || settled {
                    acts.set(STEP, Value::Int(STEP_DROP), "putting_down");
                    acts.set(OBJECT, Value::Entity(thing), "putting_down");
                    let owner = mind.belief_entity(BELIEF_OWNER, thing);
                    let stuff = mind.weakest_material(thing);
                    for t in mind.carried() {
                        let alike = t == thing
                            || (stuff.is_some_and(|m| mind.made_only_of(t, m))
                                && mind.belief_entity(BELIEF_OWNER, t) == owner);
                        if alike {
                            acts.add(ACT_DROP, Value::Entity(t), "putting_down");
                        }
                    }
                }
            }
            Work::Make(recipe) => {
                if code != Some(STEP_MAKE) || felt {
                    acts.set(STEP, Value::Int(STEP_MAKE), "making");
                    acts.set(OBJECT, Value::Entity(recipe), "making");
                    acts.set(ACT_MAKE, Value::Entity(recipe), "making");
                }
            }
            Work::Claim(thing) => {
                if code != Some(STEP_CLAIM) || !same(thing) || felt {
                    acts.set(STEP, Value::Int(STEP_CLAIM), "claiming");
                    acts.set(OBJECT, Value::Entity(thing), "claiming");
                    acts.set(ACT_CLAIM, Value::Entity(thing), "claiming");
                }
            }
        }
    }

    /// Mend `goal` (Amendment A-45): with a tool fit for its weakest material, fetched first; with
    /// a piece of that material in hand, fetched from a store or a source if none is carried; then
    /// standing in it, or walking up to it, and mending, go after go, each go using up what it
    /// takes. Done once the mind believes it whole; given up if there is no tool or no material
    /// to be had.
    fn repair(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let whole = mind
            .belief_int(BELIEF_INTEGRITY, goal)
            .map_or(true, |w| w >= 10_000);
        let Some(stuff) = mind.weakest_material(goal) else {
            Self::settle(acts, "cannot_tell_its_make");
            acts.give_up_on(goal);
            return;
        };
        if whole {
            Self::settle(acts, "mended");
            return;
        }
        let need = mind.hardness(stuff).unwrap_or(0);
        match self.tool_for(mind, here, need) {
            Hand::Ready => {}
            Hand::Fetch(tool) => {
                self.get(mind, acts, here, tool, tick, speed, FEEL_TICKS, 1, None);
                return;
            }
            Hand::Take(store, m) => {
                self.get(mind, acts, here, store, tick, speed, FEEL_TICKS, 1, Some(m));
                return;
            }
            Hand::Lacking => {
                Self::settle(acts, "no_tool");
                acts.give_up_on(goal);
                return;
            }
        }
        let carrying = mind
            .carried()
            .into_iter()
            .any(|t| mind.made_only_of(t, stuff));
        if !carrying {
            match self.source_of(mind, here, stuff, None, None) {
                Some((Work::Get(piece), place)) => {
                    self.carry_out(mind, acts, here, Work::Get(piece), place, tick, speed, 1);
                }
                Some((Work::Dig(ground), place)) => {
                    self.carry_out(mind, acts, here, Work::Dig(ground), place, tick, speed, 1);
                }
                Some((take @ Work::Take(..), place)) => {
                    self.carry_out(mind, acts, here, take, place, tick, speed, 1);
                }
                _ => {
                    Self::settle(acts, "nothing_to_mend_it_with");
                    acts.give_up_on(goal);
                }
            }
            return;
        }
        // To it: in it, if it is a place; else beside it, in the place it stands in.
        let Some(place) = mind.place_of(goal) else {
            Self::settle(acts, "lost_it");
            return;
        };
        if place != here {
            self.travel_toward(mind, acts, here, place, tick, speed);
            return;
        }
        let step = mind.own(STEP);
        let code = step.as_ref().and_then(|s| s.value.as_int());
        let settled = step
            .as_ref()
            .map_or(true, |s| tick >= s.provenance.tick + SETTLE_TICKS);
        let same = mind.own_entity(OBJECT) == Some(goal);
        let going = mind.own_entity(GOING_TO);
        let beside = place == goal || (code == Some(STEP_FETCH) && same && going.is_none());
        let refused = mind.own_entity(REFUSED) == Some(goal);
        if code == Some(STEP_MEND) && same && settled && refused && place != goal {
            // Out of reach, it seems: walk up to it again.
            acts.set(STEP, Value::Int(STEP_FETCH), "to_mend");
            acts.set(OBJECT, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_TO, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_SPEED, Value::Int(speed), "to_mend");
        } else if beside || (code == Some(STEP_MEND) && same) {
            // A tick's mending at a time, once the last has told (Amendment A-48).
            if code != Some(STEP_MEND) || !same || settled {
                acts.set(STEP, Value::Int(STEP_MEND), "mending");
                acts.set(OBJECT, Value::Entity(goal), "mending");
                acts.set(ACT_MEND, Value::Entity(goal), "mending");
            }
        } else if code != Some(STEP_FETCH) || !same || settled {
            acts.set(STEP, Value::Int(STEP_FETCH), "to_mend");
            acts.set(OBJECT, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_TO, Value::Entity(goal), "to_mend");
            acts.set(TRAVEL_SPEED, Value::Int(speed), "to_mend");
        }
    }

    /// Carry the plan to reach `goal` — a place, or a thing in a place — one step further, once
    /// the last step has had time to tell.
    fn travel_toward(
        &self,
        mind: &Mind,
        acts: &mut Acts,
        here: EntityId,
        goal: EntityId,
        tick: u64,
        speed: i64,
    ) {
        let Some(step) = mind.own(STEP) else {
            Self::go(acts, goal, speed, "resume");
            return;
        };
        if tick < step.provenance.tick + SETTLE_TICKS {
            return;
        }
        let blocked = mind.own(BLOCKED).map(|f| f.value) == Some(Value::Bool(true));
        let going = mind.own_entity(GOING_TO);
        let via = mind.own_entity(VIA);
        match step.value.as_int() {
            Some(STEP_GO) if blocked => {
                // The way is shut somewhere. Go to the first opening believed to be on it.
                // The first opening on the way: steps across open ground need no opening.
                let first = mind
                    .place_of(goal)
                    .and_then(|p| mind.route(here, p))
                    .and_then(|r| {
                        r.into_iter()
                            .find(|h| mind.belief_entity(BELIEF_LEADS_TO, *h).is_some())
                    });
                match first {
                    Some(opening) => {
                        acts.set(STEP, Value::Int(STEP_APPROACH), "way_shut");
                        acts.set(VIA, Value::Entity(opening), "way_shut");
                        acts.set(TRAVEL_TO, Value::Entity(opening), "way_shut");
                        acts.set(TRAVEL_SPEED, Value::Int(speed), "way_shut");
                    }
                    None => Self::settle(acts, "no_way"),
                }
            }
            Some(STEP_GO) if going.is_none() => {
                // The walk ended short of the goal — or, for a thing in this place, beside it.
                if mind.place_of(goal) == Some(here) && !mind.knows_as_place(goal) {
                    acts.set(AT, Value::Entity(goal), "arrived");
                    Self::settle(acts, "arrived");
                } else {
                    Self::go(acts, goal, speed, "resume");
                }
            }
            Some(STEP_APPROACH) if blocked => Self::settle(acts, "no_way"),
            Some(STEP_APPROACH) if going.is_none() => {
                if let Some(opening) = via {
                    acts.set(STEP, Value::Int(STEP_OPEN), "opening_the_way");
                    acts.set(ACT_OPEN, Value::Entity(opening), "opening_the_way");
                }
            }
            Some(
                STEP_FETCH | STEP_TAKE | STEP_CONSUME | STEP_PICK | STEP_DROP | STEP_MAKE
                | STEP_CLAIM | STEP_DIG | STEP_MEND | STEP_WORK,
            ) => Self::go(acts, goal, speed, "resume"),
            Some(STEP_OPEN) => {
                if via.is_some() && mind.own_entity(REFUSED) == via {
                    Self::settle(acts, "could_not_open");
                } else {
                    Self::go(acts, goal, speed, "the_way_is_open");
                }
            }
            _ => {}
        }
    }
}

impl System for Think {
    fn id(&self) -> SystemId {
        SystemId::new("minds.think")
    }
    fn reads(&self) -> &'static [FactType] {
        THINK_READS
    }
    fn writes(&self) -> &'static [FactType] {
        THINK_WRITES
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

// What one mind decides does not depend on what another is deciding (Amendment A-53).
impl PerEntity for Think {
    fn subjects(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<EntityId> {
        view.entities_with(WALK_SPEED)
            .into_iter()
            // Staggered: each mind thinks on its own beat of the world's cadence.
            .filter(|me| (ctx.tick() + me.raw()) % self.think_ticks.max(1) == 0)
            // A directed mind stands aside (Amendment A-14).
            .filter(|me| {
                view.read(FactKey::new(*me, DIRECTED)).map(|f| f.value) != Some(Value::Bool(true))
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
            self.think(view, ctx, me, &mut out);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{doubling, urgency};

    #[test]
    fn urgency_doubles_and_is_straight_between() {
        // Nothing at the line; a thousandth-scale 2^n − 1 at whole doublings; straight between.
        assert_eq!(doubling(0, 50), 0);
        assert_eq!(doubling(-10, 50), 0);
        assert_eq!(doubling(50, 50), 1_000);
        assert_eq!(doubling(100, 50), 3_000);
        assert_eq!(doubling(150, 50), 7_000);
        assert_eq!(doubling(25, 50), 500);
        assert_eq!(doubling(75, 50), 2_000);
        // It grows faster the further it goes: a grace, then urgency.
        let steps: Vec<i64> = (0..6).map(|i| urgency(i * 50, 50, 30)).collect();
        assert_eq!(steps, vec![0, 30, 90, 210, 450, 930]);
        // Far past, it holds rather than overflowing.
        assert!(urgency(1_000_000, 1, 1_000_000) > 0);
    }
}
