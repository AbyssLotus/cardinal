//! Thinking (Vol. I Ch. 4 §11; Vol. V Ch. 9 §9.3; Amendment A-9): pressures, candidates,
//! evaluation against beliefs, commitment, action through intents, and a trace.
//!
//! Every input is a belief or the mind's own commitment; nothing here reads reality. A mind that
//! has never seen or been told of a place cannot choose it, because it is not among the
//! candidates: candidates are drawn from beliefs alone.

use crate::schema::{
    ABOUT, ACT_CLAIM, ACT_CONSUME, ACT_DROP, ACT_MAKE, ACT_OPEN, ACT_PICK, ACT_PICK_UP_TO,
    ACT_TAKE, AT, BELIEF_LEADS_TO, BELIEF_LIES_AT, BELIEF_MADE_OF, BELIEF_NUTRITION, BELIEF_OWNER,
    BELIEF_PLACE_OF, BELIEF_RECIPE_AT, BELIEF_RECIPE_MAKES, BELIEF_RECIPE_NEEDS, BELIEF_STOCK,
    BELIEF_WARMTH_OF, BELIEF_YIELDS, BLOCKED, CURIOSITY, DIRECTED, FELT_BODY_HEAT, FELT_FATIGUE,
    FELT_HEALTH, FELT_HUNGER, FELT_NEED, FELT_NEED_MET_BY, GAVE_UP_ON, GOAL, GOING_TO, HOME, LIKES,
    MET_BY_DOSE, MET_BY_PRESENCE, NO_WAY_TO, OBJECT, REASON, REASON_CURIOSITY, REASON_DOSE,
    REASON_HUNGER, REASON_NEED, REASON_ROUTINE, REASON_WANT, REASON_WARMTH, REASON_WORK, REFUSED,
    REST, RESTING, ROUTINE, SCORE, STEP, STEP_APPROACH, STEP_CLAIM, STEP_CONSUME, STEP_DROP,
    STEP_FETCH, STEP_GO, STEP_MAKE, STEP_OPEN, STEP_PICK, STEP_TAKE, TEMPERAMENT, TRAVEL_SPEED,
    TRAVEL_TO, VIA, WALK_SPEED, WORK_CARRIES, WORK_FROM, WORK_HOURS, WORK_KEEP, WORK_MAKES,
    WORK_ROLE, WORK_TO,
};
use crate::schema::{
    ACT_DIG, ACT_MEND, ACT_PICK_OF, ACT_WORK, BELIEF_FIXTURE, BELIEF_GROUND, BELIEF_HARDNESS,
    BELIEF_HELD, BELIEF_INTEGRITY, BELIEF_LOOSE, BELIEF_TOOL_QUALITY, BELIEF_WALLED, REASON_REPAIR,
    STEP_DIG, STEP_MEND, STEP_WORK,
};
use crate::schema::{
    ACT_DROP_INTO, ACT_PAY, ACT_STRIKE, ACT_TAKE_POST, AFFECTION, ASKED, DUTY, FELT_ANGER,
    FELT_COIN, FELT_GUILT, FELT_HOUSEHOLD, FELT_LONELINESS, HEARD, IN_EARSHOT, IN_SIGHT, LACKS,
    MOTIVE_SOCIABILITY, MOTIVE_STATUS, MOTIVE_VENGEANCE, OPEN_POST, REASON_AMENDS, REASON_BIDDING,
    REASON_COMFORT, REASON_COMPANY, REASON_ERRAND, REASON_FOLLOW, REASON_FORAGE, REASON_GRIEVANCE,
    REASON_KINDNESS, REASON_LEAVING, REASON_MENACE, REASON_MOURN, REASON_POST, REASON_REVENGE,
    STEP_STRIKE, TALE, TALE_BY, TALE_KIND, TALE_OF, TALE_TO, TOLD,
};
use crate::schema::{
    BELIEF_PERIL_OF, FELT_HEAT, FELT_HEAT_FROM, MOTIVE_CAUTION, REASON_SAFETY, STEP_BACK_OFF,
    STYLE_BOLDNESS, TRAVEL_CLEAR,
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
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod acts;
mod choice;
mod dealings;
mod mind;
mod needs;
mod plans;

use acts::Acts;
use choice::{in_window, presses, urgency, Choice, Hand, Weights, Work};
use mind::Mind;
use needs::Weighing;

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
    /// What a mind makes of danger (Amendment A-57), if anything.
    pub safety: Option<crate::SafetyRules>,
    /// What minds say (Amendment A-61), if anything.
    pub speech: Option<crate::SpeechRules>,
    /// When people fall out in words, and when others step in (Amendments A-82, A-83).
    pub quarrels: Option<crate::QuarrelRules>,
    /// What minds do about what is owed between people (Amendment A-62), if anything.
    pub regard: Option<crate::RegardRules>,
    /// What minds make of being asked things (Amendment A-63), if anything.
    pub bidding: Option<crate::BiddingRules>,
    /// What wrongs come to before the head of a town (Amendment A-67), if any judges.
    pub judging: Option<crate::judge::JudgeRules>,
    /// What a post nobody holds is worth (Amendment A-65), if any is ever taken up.
    pub posts: Option<crate::PostRules>,
    /// What whoever is cast out does (Amendment A-95), if anything.
    pub exile: Option<crate::ExileRules>,
    /// Who goes when the town comes together (Amendment A-133), if anyone.
    pub guests: Option<crate::GuestRules>,
    /// Who goes back to a town that cast them out (Amendment A-139), if anyone.
    pub returning: Option<crate::ReturnRules>,
    /// What it is to be known for no good (Amendment A-136), if anything.
    pub watched: Option<crate::WatchedRules>,
    /// How people stand to whoever heads their town, and what they do about it (Amendment A-128).
    pub power: Option<crate::politics::PowerRules>,
    /// What people say to get something by it (Amendments A-96 to A-98), if anything.
    pub schemes: Option<crate::SchemeRules>,
    /// What a mood does to one (Amendment A-101), if anything.
    pub spirits: Option<crate::SpiritRules>,
    /// What the grieving do (Amendment A-102), if anything.
    pub mourning: Option<crate::MourningRules>,
    /// Who comforts whom (Amendment A-103), if anyone.
    pub comfort: Option<crate::ComfortRules>,
    /// How little ones are looked after (Amendment A-119), if they are.
    pub rearing: Option<crate::RearingRules>,
    /// What is done about illness (Amendment A-115), if anything.
    pub nursing: Option<crate::NursingRules>,
    /// What it comes to that some cannot say no, and some forget (Amendment A-123), if anything.
    pub nature: Option<crate::NatureRules>,
    /// How what they live through changes people (Amendment A-112), if it does.
    pub character: Option<crate::CharacterRules>,
    /// What people want of their lives (Amendment A-113), if anything.
    pub ambitions: Option<crate::AmbitionRules>,
    /// How people court each other (Amendment A-109), if they do.
    pub courting: Option<crate::CourtingRules>,
    /// What one's opinion of someone is worth (Amendment A-105), if anything.
    pub esteem: Option<crate::EsteemRules>,
    /// What shame does (Amendment A-107), if anything.
    pub disgrace: Option<crate::DisgraceRules>,
    /// What becomes of what is better not known (Amendment A-108).
    pub secrets: Option<crate::SecretRules>,
    /// What pride does (Amendment A-104), if anything.
    pub pride: Option<crate::PrideRules>,
    /// How often a mind thinks, in seconds of simulated time.
    pub think_step_seconds: u64,
    /// Body heat, in centidegrees, below which a mind feels cold; the further below, the more
    /// it wants warmth.
    pub cold_below_centi_c: i64,
    /// The age, in seconds, at which a belief is trusted half as much as a fresh one.
    pub trust_half_age_seconds: u64,
    /// How long before a mind tries again a way that proved shut, in seconds (Amendment A-61).
    pub retry_seconds: u64,
    /// What each opening on the way costs a choice: the effort of going somewhere.
    pub hop_cost: i64,
    /// And what each hour of walking there does (Amendment A-70).
    pub walk_cost_per_hour: i64,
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
    /// Body heat at which the cold does harm, centidegrees: as urgent as hunger is at its worst
    /// (Amendment A-73).
    pub cold_harms_centi_c: i64,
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
    TEMPERAMENT,
    FELT_LONELINESS,
    FELT_ANGER,
    crate::schema::FELT_FEAR,
    FELT_GUILT,
    crate::schema::FELT_GRIEF,
    crate::schema::FELT_PRIDE,
    crate::schema::FELT_MOOD,
    crate::schema::FELT_SHAME,
    crate::schema::AMBITION,
    crate::schema::YEARNING,
    crate::schema::LEAVING,
    crate::schema::SEEMS,
    crate::schema::SEEMS_ILL,
    crate::schema::SEEMS_YOUNG,
    crate::schema::FELT_YOUTH,
    crate::schema::BONDED,
    crate::schema::FELT_SICKNESS,
    crate::schema::NURSED,
    crate::schema::MOURNED,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    DUTY,
    LACKS,
    HEARD,
    FELT_COIN,
    FELT_HOUSEHOLD,
    crate::schema::FELT_TOWN,
    crate::schema::CAST_OUT,
    crate::schema::LET_BACK,
    crate::schema::EXILED,
    crate::schema::TOWN_GATHERING,
    crate::schema::TOWN_GATHERS_AT,
    crate::schema::TOWN_MOURNS,
    crate::schema::KEEPS,
    crate::schema::NAME,
    crate::schema::SEEMS_GUEST,
    crate::schema::FELT_PURSE,
    crate::schema::TALE_WHEN,
    crate::schema::REFUGE,
    OPEN_POST,
    TOLD,
    ASKED,
    IN_EARSHOT,
    IN_SIGHT,
    AFFECTION,
    crate::schema::FELT_RESTLESSNESS,
    FELT_HEAT,
    FELT_HEAT_FROM,
    BELIEF_PERIL_OF,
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
    NO_WAY_TO,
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
    BELIEF_LIES_AT,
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
    TRAVEL_CLEAR,
    PARTS,
    ACT_PICK_OF,
    ACT_DIG,
    ACT_MEND,
    ACT_CLAIM,
    OBJECT,
    GAVE_UP_ON,
    NO_WAY_TO,
    ACT_DROP,
    ACT_DROP_INTO,
    ACT_STRIKE,
    ACT_PAY,
    crate::schema::ACT_PAY_MUCH,
    ACT_TAKE_POST,
    DUTY,
    crate::schema::NURSED,
    crate::schema::ACT_TEND,
    crate::schema::MOURNED,
    LACKS,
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

impl Think {
    /// How much a belief formed at `formed` is trusted now, in hundredths of a percent:
    /// `H / (H + age)`, half at the world's half-trust age.
    pub(crate) fn trust(&self, now_tick: u64, formed: u64) -> i64 {
        let age = self
            .clock
            .ms_at(now_tick)
            .saturating_sub(self.clock.ms_at(formed)) as i128;
        let half = (self.rules.trust_half_age_seconds as i128 * 1000).max(1);
        (10_000 * half / (half + age)) as i64
    }

    /// The last tick whose memories are, at `now_tick`, trusted no more than half (Amendment A-68).
    fn tries_again(&self, now_tick: u64) -> u64 {
        let half = self.rules.trust_half_age_seconds * 1000;
        let then = self.clock.ms_at(now_tick).saturating_sub(half);
        then / self.clock.tick_ms().max(1)
    }

    pub(crate) fn think(
        &self,
        view: &dyn CommittedView,
        ctx: &TickContext,
        me: EntityId,
        out: &mut Vec<Proposal>,
    ) {
        let lately = |fact| {
            let all = view.read_about(me, fact).into_iter();
            all.map(|(thing, _)| thing)
                .filter(|t| self.lately(view, FactKey::pair(me, fact, *t), ctx.tick()))
                .collect()
        };
        let (shut, no_way_to) = (lately(GAVE_UP_ON), lately(NO_WAY_TO));
        let mind = Mind {
            view,
            me,
            shut,
            no_way_to,
            tries_again: self.tries_again(ctx.tick()),
            hop_cost: self.rules.hop_cost,
            walk_cost_per_hour: self.rules.walk_cost_per_hour,
            reach: OnceCell::new(),
        };
        // The dead do not think (Amendment A-10).
        if mind.own_int(FELT_HEALTH) == Some(0) {
            return;
        }
        let Some(here) = mind.here() else {
            return; // it does not know where it is: nothing to decide from
        };
        let tick = ctx.tick();
        let (mut options, stay, had_here) = self.options(&mind, here, tick);
        let mut acts = Acts {
            ctx,
            me,
            out,
            view,
            from: [Some(FactKey::new(me, GOAL)), None],
        };
        let speed = mind.own_int(WALK_SPEED).unwrap_or(0);
        if self.hand_over(&mind, &mut acts) {
            return;
        }

        // Tired, a mind lets its routines and its work wait; the cold still moves it. Already up
        // and about them, it carries on a little past the line (Amendment A-20). In the sleeping
        // hours, at all tired is tired enough to lie down (Amendment A-18).
        let fatigue = mind.own_level(FELT_FATIGUE, self.clock, tick).unwrap_or(0);
        // Whoever is ill feels as if they were tired, and takes to their bed (Amendment A-115).
        let ill = mind.own_int(crate::schema::FELT_SICKNESS).unwrap_or(0);
        // But not so tired that hunger would not get them up: there may be nobody to bring them
        // anything (Amendment A-121).
        let bed = self.rules.nursing;
        let ill = bed.map_or(0, |r| (ill * r.bed_percent / 100).min(r.bed_most));
        let fatigue = fatigue.max(ill);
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
        // must beat it by the switch margin and a share of its worth. What is done right here gives
        // up nothing of it (Amendment A-73).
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
            .iter()
            .find(|o| {
                let kept = if o.place == Some(here) { had_here } else { 0 };
                o.score > stay + hold(stay - kept)
            })
            .cloned();

        if mind.own(RESTING).map(|f| f.value) == Some(Value::Bool(true)) {
            // One sleeps on what one gave up on: what is long past counting is let go of
            // (Amendment A-86).
            let long = 2 * self.rules.retry_seconds * 1000;
            for fact in [GAVE_UP_ON, NO_WAY_TO] {
                for (thing, f) in view.read_about(me, fact) {
                    let since = self.clock.ms_at(f.provenance.tick.min(tick));
                    if self.clock.ms_at(tick) - since > long {
                        acts.clear_about(fact, thing, "slept_on_it");
                    }
                }
            }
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
            // What hurts one gets one up, however tired (Amendment A-57).
            let hurt = options.first().filter(|o| o.reason == REASON_SAFETY);
            if let Some(call) = hurt.cloned().or(call) {
                Self::get_up(&mut acts, "called_away");
                self.adopt(&mut acts, call, speed);
            } else if fatigue < self.rules.rested_below && !night {
                Self::get_up(&mut acts, "rested");
            }
            return;
        }

        let Some(goal) = mind.own_entity(GOAL) else {
            // Uncommitted: take the best option if it beats staying put; else, if tired, rest.
            // One who set off and thought better of it at once is still walking (Amendment A-64):
            // nobody rests, nor does anything else, on the way to where they no longer mean to go.
            if best.is_none() && mind.own_entity(GOING_TO).is_some() {
                acts.clear(TRAVEL_TO, "no_longer_wanted");
            }
            if let Some(best) = best {
                self.adopt(&mut acts, best, speed);
            } else if sleepy {
                let why = if tired { "tired" } else { "bedtime" };
                acts.from = [Some(FactKey::new(me, FELT_FATIGUE)), None];
                acts.set(REST, Value::Bool(true), why);
                acts.set(RESTING, Value::Bool(true), why);
            }
            return;
        };

        // Arrived, the goal is met — but a thing to mend is mended where one stands by it, and a
        // store room one came to eat from is eaten from (Amendment A-50).
        let reason = mind.own_int(REASON);
        // What one took to eat, one eats, though it was the last there was (Amendment A-58):
        // carrying food is work to some, and putting it back is not a meal.
        let step = mind.own(STEP);
        let got =
            step.filter(|s| matches!(s.value.as_int(), Some(STEP_PICK | STEP_TAKE | STEP_CONSUME)));
        let hurt = options.first().is_some_and(|o| o.reason == REASON_SAFETY);
        if let (Some(REASON_DOSE | REASON_HUNGER), Some(got), false) = (reason, got, hurt) {
            // One goes on eating while another does some good, however much is in hand: whoever
            // carries a catch does not eat it all at a sitting (Amendment A-64).
            let more = |thing| {
                let fed = mind.fed_by(thing);
                let hunger = mind.own_level(FELT_HUNGER, self.clock, tick).unwrap_or(0);
                got.value != Value::Int(STEP_CONSUME)
                    || reason != Some(REASON_HUNGER)
                    || tick < got.provenance.tick + FEEL_TICKS
                    || self.relief(hunger, fed, 1) > 0
            };
            if mind
                .to_eat_in_hand(mind.own_entity(ABOUT))
                .is_some_and(more)
            {
                self.fetch(&mind, &mut acts, here, goal, tick, speed);
                return;
            }
            // What was just picked is not yet felt in hand.
            if tick < got.provenance.tick + FEEL_TICKS && mind.own_entity(REFUSED) != Some(goal) {
                return;
            }
        }
        let fetching_from_store =
            matches!(reason, Some(REASON_DOSE | REASON_HUNGER)) && !mind.held(goal).is_empty();
        let backing_off = mind.own_int(STEP) == Some(STEP_BACK_OFF);
        if mind.at(goal) && reason != Some(REASON_REPAIR) && !fetching_from_store && !backing_off {
            // One has looked here now.
            if reason == Some(REASON_FORAGE) {
                acts.give_up_on(goal);
            }
            if reason == Some(REASON_COMPANY) {
                Self::nobody_here(&mind, &mut acts, goal);
            }
            if reason == Some(REASON_NEED) {
                Self::not_there(&mind, &mut acts, goal);
            }
            Self::unheard(&mind, &mut acts, goal);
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
    pub(crate) fn get_up(acts: &mut Acts, why: &'static str) {
        acts.clear(REST, why);
        acts.clear(RESTING, why);
    }

    /// Commit to `choice`: record the trace, and set off.
    pub(crate) fn adopt(&self, acts: &mut Acts, choice: Choice, speed: i64) {
        let why = match choice.reason {
            REASON_WARMTH => "cold",
            REASON_ROUTINE => "routine",
            REASON_DOSE => "craving",
            REASON_HUNGER => "hungry",
            REASON_WORK => "work",
            REASON_CURIOSITY => "curious",
            REASON_WANT => "wanting",
            REASON_REPAIR => "mending",
            REASON_COMPANY => "lonely",
            REASON_FORAGE => "foraging",
            REASON_AMENDS if choice.about.is_some() => "giving_back",
            REASON_AMENDS => "sorry",
            REASON_GRIEVANCE => "aggrieved",
            REASON_REVENGE => "vengeful",
            REASON_ERRAND => "errand",
            REASON_FOLLOW => "following",
            REASON_BIDDING => "bidden",
            REASON_KINDNESS => "kindness",
            REASON_POST => "a_post",
            REASON_LEAVING => "leaving",
            REASON_MENACE => "menacing",
            REASON_MOURN => "mourning",
            REASON_COMFORT => "comforting",
            crate::schema::REASON_NURSE => "nursing",
            crate::schema::REASON_REAR => "minding_a_child",
            crate::schema::REASON_GATHER => "gathering",
            crate::schema::REASON_RETURN => "going_back",
            REASON_SAFETY if choice.about.is_some() => "backing_off",
            REASON_SAFETY => "fleeing",
            _ => "longing",
        };
        acts.from = Self::behind(
            &Mind {
                view: acts.view,
                me: acts.me,
                shut: BTreeSet::new(),
                no_way_to: BTreeSet::new(),
                tries_again: 0,
                hop_cost: 0,
                walk_cost_per_hour: 0,
                reach: OnceCell::new(),
            },
            &choice,
        );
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
            acts.done_backing_off(why);
            acts.clear(STEP, why);
            return;
        }
        // Whoever goes to someone goes by where they believe them to be, and so begins on the next
        // thought too (Amendment A-100). Only who comes along with them keeps them in view.
        if matches!(
            choice.reason,
            REASON_ERRAND
                | REASON_KINDNESS
                | REASON_POST
                | REASON_REVENGE
                | REASON_MENACE
                | REASON_BIDDING
                | REASON_GRIEVANCE
                | REASON_AMENDS
                | REASON_MOURN
                | REASON_COMFORT
                | crate::schema::REASON_NURSE
                | crate::schema::REASON_REAR
        ) {
            acts.done_backing_off(why);
            acts.clear(STEP, why);
            return;
        }
        if choice.reason == REASON_SAFETY && choice.about.is_some() {
            self.back_off(acts, choice.target, speed);
            return;
        }
        acts.done_backing_off(why);
        Self::go(acts, choice.target, speed, why);
    }

    /// What a choice follows from (Amendment A-55): what is felt, or believed, that the need is
    /// about, and where the mind believes the thing is.
    fn behind(mind: &Mind, choice: &Choice) -> [Option<FactKey>; 2] {
        let me = mind.me;
        let target = choice.target;
        let felt = match choice.reason {
            REASON_WARMTH => FactKey::new(me, FELT_BODY_HEAT),
            REASON_ROUTINE => FactKey::pair(me, ROUTINE, target),
            // Whoever it longs for that it believes is there.
            REASON_NEED => mind
                .view
                .read_about(me, FELT_NEED)
                .into_iter()
                .filter(|(o, _)| mind.belief_entity(BELIEF_PLACE_OF, *o) == Some(target))
                .max_by_key(|(_, f)| f.value.as_int())
                .map_or(FactKey::new(me, GOAL), |(o, _)| {
                    FactKey::pair(me, FELT_NEED, o)
                }),
            REASON_DOSE => FactKey::pair(me, FELT_NEED, choice.about.unwrap_or(target)),
            REASON_HUNGER | REASON_FORAGE => FactKey::new(me, FELT_HUNGER),
            REASON_COMPANY => FactKey::new(me, FELT_LONELINESS),
            REASON_POST => FactKey::pair(me, OPEN_POST, target),
            REASON_LEAVING => FactKey::pair(me, crate::schema::REFUGE, target),
            REASON_AMENDS => FactKey::pair(me, FELT_GUILT, target),
            REASON_GRIEVANCE | REASON_REVENGE => FactKey::pair(me, FELT_ANGER, target),
            REASON_ERRAND | REASON_FOLLOW => FactKey::pair(me, DUTY, target),
            REASON_BIDDING => FactKey::pair(me, DUTY, choice.about.unwrap_or(target)),
            REASON_KINDNESS | REASON_MENACE => FactKey::pair(me, HEARD, target),
            REASON_MOURN => FactKey::pair(me, crate::schema::FELT_GRIEF, target),
            REASON_COMFORT => FactKey::pair(me, crate::schema::SEEMS, target),
            crate::schema::REASON_NURSE => FactKey::pair(me, crate::schema::SEEMS_ILL, target),
            crate::schema::REASON_REAR => FactKey::pair(me, crate::schema::SEEMS_YOUNG, target),
            crate::schema::REASON_GATHER => FactKey::new(me, crate::schema::TOWN_GATHERING),
            crate::schema::REASON_RETURN => FactKey::pair(me, crate::schema::LET_BACK, target),
            REASON_WORK => {
                let restless = FactKey::new(me, crate::schema::FELT_RESTLESSNESS);
                if mind.view.read(restless).is_some() {
                    restless
                } else {
                    FactKey::new(me, WORK_ROLE)
                }
            }
            REASON_REPAIR => FactKey::pair(me, BELIEF_INTEGRITY, target),
            REASON_SAFETY => {
                let heat = FactKey::new(me, FELT_HEAT);
                match mind.here() {
                    Some(here) if mind.view.read(heat).is_none() => {
                        FactKey::pair(me, BELIEF_PERIL_OF, here)
                    }
                    _ => heat,
                }
            }
            _ => FactKey::pair(me, BELIEF_OWNER, target),
        };
        [Some(felt), Some(FactKey::pair(me, BELIEF_PLACE_OF, target))]
    }

    /// Travel toward `target`.
    pub(crate) fn go(acts: &mut Acts, target: EntityId, speed: i64, why: &'static str) {
        acts.set(STEP, Value::Int(STEP_GO), why);
        acts.clear(VIA, why);
        acts.set(TRAVEL_TO, Value::Entity(target), why);
        acts.set(TRAVEL_SPEED, Value::Int(speed), why);
    }

    /// Let go of `goal`, which there proved to be no way to, and leave it be for a while; and with
    /// it the place it is in, and all else there (Amendment A-74).
    pub(crate) fn no_way(mind: &Mind, acts: &mut Acts, goal: EntityId) {
        acts.give_up_on(goal);
        if let Some(place) = mind.place_of(goal).filter(|p| mind.here() != Some(*p)) {
            let found_none = Value::Int(acts.ctx.tick() as i64);
            acts.set_about(NO_WAY_TO, place, found_none, "no_way");
        }
        Self::settle(acts, "no_way");
    }

    /// Whether `key`, what a mind gave up, was written lately enough to hold.
    fn lately(&self, view: &dyn CommittedView, key: FactKey, tick: u64) -> bool {
        view.read(key).is_some_and(|f| {
            let since = self.clock.ms_at(tick) - self.clock.ms_at(f.provenance.tick.min(tick));
            since < self.rules.retry_seconds * 1000
        })
    }

    /// Let go of the goal and its plan.
    pub(crate) fn settle(acts: &mut Acts, why: &'static str) {
        acts.done_backing_off(why);
        for fact in [GOAL, REASON, SCORE, STEP, VIA, OBJECT, ACT_WORK] {
            acts.clear(fact, why);
        }
        acts.set_parts(&[], why);
    }

    /// Carry the plan for `goal` one step further, once the last step has had time to tell.
    pub(crate) fn pursue(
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
        } else if let (Some(REASON_AMENDS | REASON_ERRAND | REASON_KINDNESS), Some(thing)) =
            (mind.own_int(REASON), mind.own_entity(ABOUT))
        {
            self.bring(mind, acts, here, goal, thing, tick, speed);
        } else if matches!(
            mind.own_int(REASON),
            Some(REASON_REVENGE | REASON_BIDDING | REASON_MENACE)
        ) {
            self.strike(mind, acts, here, goal, tick, speed);
        } else if let Some(because) = match mind.own_int(REASON) {
            Some(crate::schema::REASON_NURSE) => Some(crate::schema::SEEMS_ILL),
            Some(crate::schema::REASON_REAR) => Some(crate::schema::SEEMS_YOUNG),
            _ => None,
        } {
            if !Self::not_here(mind, acts, here, goal, tick)
                && self.beside(mind, acts, here, goal, tick, speed)
            {
                Self::nurse(mind, acts, goal, because);
            }
        } else if mind.own_int(REASON) == Some(REASON_MOURN) {
            if !Self::not_here(mind, acts, here, goal, tick)
                && self.beside(mind, acts, here, goal, tick, speed)
            {
                Self::keep_vigil(mind, acts, goal);
            }
        } else if matches!(
            mind.own_int(REASON),
            Some(REASON_GRIEVANCE | REASON_AMENDS | REASON_COMFORT)
        ) {
            if !Self::not_here(mind, acts, here, goal, tick)
                && self.beside(mind, acts, here, goal, tick, speed)
            {
                Self::unheard(mind, acts, goal);
                Self::settle(acts, "arrived");
            }
        } else if mind.own_int(REASON) == Some(REASON_POST) {
            self.take_post(mind, acts, here, goal, tick, speed);
        } else if mind.own_int(REASON) == Some(REASON_SAFETY) {
            self.keep_safe(mind, acts, here, goal, tick, speed);
        } else {
            self.travel_toward(mind, acts, here, goal, tick, speed);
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
    use super::choice::{doubling, urgency};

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
