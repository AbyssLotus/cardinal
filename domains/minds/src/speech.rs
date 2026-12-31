//! Speech (Vol. V Ch. 9 §9.3; Amendment A-61): what a mind says, to whom, and when.
//!
//! One speaks while about something else: a mind with company in earshot, and something worth
//! saying, says it. What is worth saying is what one feels, what one knows that others may not, and
//! what one wants. Like every decision, it is made from beliefs, and carried out by an intent any
//! player could use.

use crate::schema::*;
use crate::traits::OF_STYLE;
use crate::{
    AmbitionRules, BiddingRules, ComfortRules, CourtingRules, DisgraceRules, EsteemRules,
    NatureRules, PrideRules, QuarrelRules, SchemeRules, SecretRules, SpeechRules, SpiritRules,
};
use kernel::fact::{Cause, Fact, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, PerEntity, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use std::collections::BTreeSet;

const FULL: i64 = 10_000;

const READS: &[FactType] = &[
    WALK_SPEED,
    DIRECTED,
    RESTING,
    FELT_HEALTH,
    FELT_HUNGER,
    FELT_LONELINESS,
    FELT_ANGER,
    FELT_FEAR,
    FELT_GRATITUDE,
    FELT_GRIEF,
    FELT_GUILT,
    FELT_PRIDE,
    FELT_MOOD,
    FELT_SHAME,
    SEEMS,
    RESPECT,
    IMPRESSION,
    TRUST,
    CONFIDED,
    HUSHED,
    SEEMS_YOUNG,
    FELT_YOUTH,
    BONDED,
    KEEPS,
    EXILED,
    SEEMS_GUEST,
    TOWN_GATHERING,
    TOWN_GATHERS_AT,
    TOWN_MOURNS,
    AMBITION,
    YEARNING,
    IN_EARSHOT,
    HEARD,
    AFFECTION,
    TALE,
    TALE_WHEN,
    MADE_UP,
    SOUNDED_OUT,
    SWORN,
    TOWN_HEAD,
    STANDING,
    MEANS,
    FELT_HEADS,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    BELIEF_HELD,
    BELIEF_STOCK,
    BELIEF_YIELDS,
    BELIEF_MADE_OF,
    BELIEF_NUTRITION,
    BELIEF_OWNER,
    BELIEF_PLACE_OF,
    GOAL,
    REASON,
    TOLD,
    DUTY,
    LACKS,
    GOAL,
    FELT_COIN,
    FELT_PURSE,
    FELT_HOUSEHOLD,
    ASKED_FOR,
    MOTIVE,
    STYLE,
];
const WRITES: &[FactType] = &[
    ACT_SAY,
    ACT_SAY_TO,
    ACT_SAY_OF,
    ACT_SAY_AS,
    TOLD,
    ASKED,
    ASKED_FOR,
    DUTY,
    HUSHED,
    MADE_UP,
    SOUNDED_OUT,
    SWORN,
];

/// Every mind with company, speaking when it has something to say.
pub struct Speech {
    clock: SimClock,
    every: u64,
    rules: SpeechRules,
    bidding: Option<BiddingRules>,
    quarrels: Option<QuarrelRules>,
    schemes: Option<SchemeRules>,
    bearing: Bearing,
    hungry_above: i64,
}

/// What one's mood and pride make of what one says, and who has a kind word for whom (Amendments A-101,
/// A-103, A-104).
#[derive(Clone, Copy, Debug)]
pub struct Bearing {
    /// What a mood does.
    pub spirits: Option<SpiritRules>,
    /// Who comforts whom.
    pub comfort: Option<ComfortRules>,
    /// What pride does.
    pub pride: Option<PrideRules>,
    /// What people want of their lives (Amendment A-113).
    pub ambitions: Option<AmbitionRules>,
    /// How people court each other (Amendment A-109).
    pub courting: Option<CourtingRules>,
    /// What one's opinion of someone is worth (Amendment A-105).
    pub esteem: Option<EsteemRules>,
    /// What shame does (Amendment A-107).
    pub disgrace: Option<DisgraceRules>,
    /// What becomes of what is better not known (Amendment A-108).
    pub secrets: Option<SecretRules>,
    /// What it comes to that some cannot say no (Amendment A-123).
    pub nature: Option<NatureRules>,
    /// What a head does to stay one (Amendment A-131).
    pub power: Option<crate::politics::PowerRules>,
}

mod bearing;
mod power;
mod romance;
mod schemes;
mod secrets;

/// What wants an answer, or an end to what was asked.
const ASKS: &[i64] = &[
    SAY_BRING,
    SAY_FOLLOW,
    SAY_STRIKE,
    SAY_STOP,
    SAY_DEMAND,
    SAY_CONFESS,
    SAY_PROPOSE,
    SAY_PLOT,
];
/// How long before one asks for the same thing again, in seconds: four hours.
const ASK_AGAIN: i64 = 4 * 3600;
/// How long before one insults, or speaks up to, the same person again, in seconds: a day.
const SAY_AGAIN: i64 = 24 * 3600;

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
    /// Its tales, once it has gone over them.
    tales: std::cell::OnceCell<Vec<Known>>,
    /// Whom it loves, and what it is like, once looked up.
    loves: std::cell::OnceCell<Vec<(EntityId, i64)>>,
    motives: std::cell::OnceCell<Vec<[i64; 3]>>,
    styles: std::cell::OnceCell<Vec<[i64; 3]>>,
}

/// A tale someone has, and all they know of it.
#[derive(Clone, Debug)]
struct Known {
    tale: EntityId,
    /// What kind of deed it tells of, by whom, and to whom.
    kind: Option<i64>,
    by: Option<EntityId>,
    to: Option<EntityId>,
    /// How sure of it they are, and whom they have it from.
    believed: Option<[i64; 3]>,
    /// When they last heard or saw it.
    tick: u64,
    /// Whom they have told.
    told: Vec<Value>,
    /// Who told them in confidence, and whom they had pay to have it kept quiet, if anyone.
    confided: Option<Fact>,
    hushed: Option<Fact>,
}

impl Speaker<'_> {
    /// Its tales, by their ids. Whoever speaks weighs each of them for each listener, and against the
    /// others, so they are read once, not once each time.
    fn tales(&self) -> &[Known] {
        self.tales.get_or_init(|| {
            let whom = |tale, fact| match self.view.read(FactKey::new(tale, fact))?.value {
                Value::Entity(e) => Some(e),
                _ => None,
            };
            let tales = self.view.read_about(self.me, TALE).into_iter();
            let mut tales: Vec<Known> = tales
                .map(|(tale, f)| {
                    let kind = self.view.read(FactKey::new(tale, TALE_KIND));
                    let told = self.view.read_all(FactKey::pair(self.me, TOLD, tale));
                    Known {
                        tale,
                        kind: kind.and_then(|f| f.value.as_int()),
                        by: whom(tale, TALE_BY),
                        to: whom(tale, TALE_TO),
                        believed: f.value.as_vec3(),
                        tick: f.provenance.tick,
                        told: told.into_iter().map(|f| f.value).collect(),
                        confided: self.about(CONFIDED, tale),
                        hushed: self.about(HUSHED, tale),
                    }
                })
                .collect();
            tales.sort_by_key(|k| k.tale);
            tales
        })
    }
    /// `tale`, if it is one of its own.
    fn known(&self, tale: EntityId) -> Option<&Known> {
        let tales = self.tales();
        let at = tales.binary_search_by_key(&tale, |k| k.tale).ok()?;
        tales.get(at)
    }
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
        let all = || {
            let dials = self.view.read_all(FactKey::new(self.me, fact));
            dials.into_iter().filter_map(|f| f.value.as_vec3())
        };
        let found = if fact == MOTIVE || fact == STYLE {
            let held = if fact == MOTIVE {
                &self.motives
            } else {
                &self.styles
            };
            let dials = held.get_or_init(|| all().collect());
            dials.iter().copied().find(|[w, _, _]| *w == which)
        } else {
            all().find(|[w, _, _]| *w == which)
        };
        found.map_or(ORDINARY, |[_, v, _]| v.clamp(0, 100))
    }
    fn of_tale(&self, tale: EntityId, fact: FactType) -> Option<EntityId> {
        match self.known(tale) {
            Some(k) if fact == TALE_BY => return k.by,
            Some(k) if fact == TALE_TO => return k.to,
            _ => {}
        }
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
            // Nobody wishes a child ill (Amendment A-117).
            .filter(|(who, _)| !self.a_child(*who))
            .map(|(who, f)| (self.level(Some(f)), std::cmp::Reverse(who)))
            .max()
            .filter(|(angry, _)| *angry > 0)
            .map(|(_, who)| who.0)
    }
    /// Whether `who` is a child, as far as it knows (Amendment A-117).
    fn a_child(&self, who: EntityId) -> bool {
        let seems = self.about(SEEMS_YOUNG, who);
        seems.is_some_and(|f| f.value.as_int() > Some(0))
    }
    /// Whether it knows that it was caught lying about `whom` (Amendment A-92).
    fn caught_lying_about(&self, whom: EntityId) -> bool {
        self.tales()
            .iter()
            .any(|t| t.kind == Some(TALE_LIED) && t.by == Some(self.me) && t.to == Some(whom))
    }
    fn seconds_since(&self, tick: u64) -> i64 {
        let now = self.clock.ms_at(self.view.tick());
        (now.saturating_sub(self.clock.ms_at(tick)) / 1000) as i64
    }

    /// Whether it knows where `what` is, or where there is some of it that it may have or can pay for:
    /// one gives one's word only for what one could do (Amendment A-81).
    fn could_bring(&self, what: EntityId) -> bool {
        let placed = |t: EntityId| self.about(BELIEF_PLACE_OF, t).is_some();
        let ours = self.own(FELT_HOUSEHOLD).map(|f| f.value);
        let free = |t: EntityId| {
            let owner = self.about(BELIEF_OWNER, t).map(|f| f.value);
            owner.is_none() || owner == ours || owner == Some(Value::Entity(self.me))
        };
        let coin = self.own(FELT_COIN).and_then(|f| f.value.as_int());
        let coin = coin.unwrap_or(0);
        let stores = self.view.read_about(self.me, BELIEF_HELD).into_iter();
        let yields = self.view.read_about(self.me, BELIEF_YIELDS).into_iter();
        let mut made = self.view.read_about(self.me, BELIEF_MADE_OF).into_iter();
        let bare = |t: EntityId| {
            let stock = self.about(BELIEF_STOCK, t).and_then(|f| f.value.as_int());
            stock.is_some_and(|n| n <= 0)
        };
        placed(what)
            || stores
                .filter_map(|(store, f)| Some((store, f.value.as_vec3()?)))
                .any(|(store, [m, units, price])| {
                    m as u64 == what.raw()
                        && units > 0
                        && placed(store)
                        && (free(store) || (price > 0 && price <= coin))
                })
            || yields
                .filter(|(_, f)| f.value == Value::Entity(what))
                .any(|(d, _)| placed(d) && free(d) && !bare(d))
            || made.any(|(t, f)| {
                f.value == Value::Entity(what)
                    && placed(t)
                    && free(t)
                    && self.about(BELIEF_YIELDS, t).is_none()
            })
    }

    /// Food the mind knows of that is no one's, or that is sold, by what it believes: the most of it
    /// first. For itself, only what it can pay for (Amendment A-64).
    fn food(&self, for_itself: bool) -> Option<EntityId> {
        let feeds = |m: EntityId| {
            self.about(BELIEF_NUTRITION, m)
                .and_then(|f| f.value.as_int())
                .is_some_and(|n| n > 0)
        };
        let mut known: Vec<(i64, std::cmp::Reverse<EntityId>)> = Vec::new();
        for (store, f) in self.view.read_about(self.me, BELIEF_HELD) {
            if let Some([m, units, price]) = f.value.as_vec3() {
                let ours = self.own(FELT_HOUSEHOLD).map(|f| f.value);
                let owner = self.about(BELIEF_OWNER, store).map(|f| f.value);
                let free =
                    owner.is_none() || owner == ours || owner == Some(Value::Entity(self.me));
                let coin = self.own(FELT_COIN).and_then(|f| f.value.as_int());
                let sold = price > 0 && (!for_itself || price <= coin.unwrap_or(0));
                let open = if for_itself {
                    free || sold
                } else {
                    owner.is_none() || sold
                };
                if open && units > 0 && feeds(EntityId::from_raw(m as u64)) {
                    known.push((units, std::cmp::Reverse(store)));
                }
            }
        }
        for (plant, f) in self.view.read_about(self.me, BELIEF_STOCK) {
            let yields = self.about(BELIEF_YIELDS, plant).map(|y| y.value);
            let units = f.value.as_int().unwrap_or(0);
            if let (Some(Value::Entity(m)), true) = (yields, units > 0) {
                if feeds(m) && self.about(BELIEF_OWNER, plant).is_none() {
                    known.push((units, std::cmp::Reverse(plant)));
                }
            }
        }
        known
            .into_iter()
            .filter(|(_, at)| self.about(BELIEF_PLACE_OF, at.0).is_some())
            .max()
            .map(|(_, at)| at.0)
    }
}

impl Speech {
    /// Speaking by `rules`, on `clock`; hungry past `hungry_above`.
    pub fn new(
        clock: SimClock,
        rules: SpeechRules,
        bidding: Option<BiddingRules>,
        quarrels: Option<QuarrelRules>,
        schemes: Option<SchemeRules>,
        bearing: Bearing,
        hungry_above: i64,
    ) -> Self {
        let every = clock
            .step(rules.gap_seconds.max(1) as u64 * 1000)
            .period_ticks
            .max(1);
        Self {
            clock,
            every,
            rules,
            bidding,
            quarrels,
            schemes,
            bearing,
            hungry_above,
        }
    }

    /// What `s` could tell of `tale` to `to`, if it is worth telling.
    fn tell(&self, s: &Speaker, known: &Known, to: EntityId) -> Option<Saying> {
        let (tale, by, whom) = (known.tale, known.by, known.to?);
        let [sure, from, _] = known.believed?;
        if by == Some(to) || from as u64 == to.raw() {
            return None;
        }
        // Not to one already told.
        let times = known.told.len() as i64;
        if times >= self.tells(s) || known.told.contains(&Value::Entity(to)) {
            return None;
        }
        // Of a plot, nobody tells who is in it; nor whoever is fonder of the one whose it is than of
        // the one it is against (Amendment A-98).
        let kind = s.view.read(FactKey::new(tale, TALE_KIND));
        if kind.map(|f| f.value) == Some(Value::Int(TALE_PLOTTED))
            && (s.sworn(whom).is_some()
                || by.map_or(true, |b| {
                    // Whoever is for the head, all in all, warns them, though it is of a friend (Amendment
                    // A-128).
                    b == s.me || s.fond(b) > s.is_for(whom)
                }))
        {
            return None;
        }
        // That one was cast out one tells, if one is honest or has thought better of it; or else it is what
        // one came here to get away from (Amendment A-138).
        let cast_out = kind.map(|f| f.value) == Some(Value::Int(TALE_BANISHED)) && whom == s.me;
        if cast_out && !s.owns_up() {
            return None;
        }
        // Some things one keeps to oneself (Amendment A-108).
        if self.keeps_quiet(s, tale, by, whom) || self.hides_love(s, tale) {
            return None;
        }
        // Nor to one who has just told it oneself.
        let from_them = s.about(HEARD, to).and_then(|f| f.value.as_vec3());
        if from_them == Some([SAY_TELL, tale.raw() as i64, 0]) {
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
            .is_some_and(|k| [TALE_KILLED, TALE_DIED, TALE_MARRIED, TALE_BORE].contains(&k));
        // Whoever it was done to has the best right to hear it; and a death is everyone's news, and a
        // marriage.
        let mut worth = (self.rules.tale_points + moved / 10) * self.spite(s, tale) / 100
            * self.scandal(s, tale)
            / 100;
        // What was only said is less of a tale than what was done.
        let words = s.kind_of(tale)?;
        let words = (TALE_REPROACHED..=TALE_BANISHED).contains(&words)
            || [TALE_COMFORTED, TALE_COURTED, TALE_SPURNED].contains(&words);
        if words && !cast_out {
            worth /= 3;
        }
        // Some cannot keep anything to themselves; and to some, a wrong is a thing to be told of
        // (Amendment A-123).
        if by != Some(s.me) {
            worth = worth * self.chatter(s) / 100;
            if s.kind_of(tale).is_some_and(|k| WRONGS.contains(&k)) {
                worth = worth * (ORDINARY + s.dial(STYLE, STYLE_LAWFULNESS)) / (2 * ORDINARY);
            }
        }
        let mut laid_on = None;
        if whom == to || death {
            worth *= 2;
        }
        // What one did oneself one keeps quiet about if it was wrong, and is glad to mention if not.
        if by == Some(s.me) {
            let kind = s.kind_of(tale)?;
            if WRONGS.contains(&kind) {
                // But one with little honour may lay it on whoever one bears a grudge (Amendment
                // A-62).
                let honour = s.honesty();
                let other = s.grudge().filter(|g| *g != to && *g != whom)?;
                if honour >= ORDINARY / 2 + self.cornered(s) {
                    return None;
                }
                laid_on = Some(other);
                worth /= 2;
            } else {
                worth = worth * s.dial(MOTIVE, MOTIVE_STATUS) / 100;
                // And the prouder of it one is, the gladder (Amendment A-104).
                worth = worth * self.boast(s) / 100;
            }
        }
        // And lays what others did on whom they are angrier with than that (Amendment A-92).
        let deed = s.kind_of(tale)?;
        let done = [TALE_TOOK, TALE_STRUCK, TALE_BURNED, TALE_BROKE, TALE_KILLED].contains(&deed);
        if done && by != Some(s.me) && s.honesty() < ORDINARY / 2 {
            let anger = |who| s.feels(FELT_ANGER, who);
            let other = s
                .grudge()
                .filter(|g| *g != to && *g != whom && Some(*g) != by);
            laid_on = other.filter(|g| anger(*g) > by.map_or(0, anger));
        }
        // Caught lying about someone, one does not try it with them again while one remembers.
        if laid_on.is_some_and(|other| s.caught_lying_about(other)) {
            laid_on = None;
            if by == Some(s.me) {
                return None;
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
    fn settle(&self, s: &Speaker, known: &Known, to: EntityId) -> Option<Saying> {
        let (tale, kind) = (known.tale, known.kind?);
        let (by, whom) = (known.by?, known.to?);
        // Nothing is owed over it, between these two.
        let owed = [by, whom].contains(&to) && (by == to || by == s.me);
        if !owed {
            return None;
        }
        if known.told.contains(&Value::Entity(to)) {
            return None;
        }
        let points = self.rules.tale_points;
        let (kind, worth) = if by == to && WRONGS.contains(&kind) {
            // A stickler has a word for whoever does wrong, whomever they do it to; and whoever cannot
            // stand up for themself swallows it (Amendment A-123).
            let minds = (s.dial(STYLE, STYLE_LAWFULNESS) - ORDINARY).max(0) * FULL / ORDINARY;
            let near = match whom == s.me {
                true => FULL * s.dial(STYLE, STYLE_FIRMNESS) / ORDINARY,
                false => s.fond(whom).max(minds),
            };
            let anger = s.feels(FELT_ANGER, to);
            let worth = (points + anger / 10) * s.dial(STYLE, STYLE_CANDOUR) / ORDINARY;
            (
                SAY_REPROACH,
                if anger > 0 { worth * near / FULL } else { 0 },
            )
        } else if by == s.me && whom == to && WRONGS.contains(&kind) {
            // Owning up: the more it weighs on one, and the more honour matters to one.
            let guilt = s.feels(FELT_GUILT, to) * s.dial(MOTIVE, MOTIVE_HONOR) / ORDINARY;
            // The stubborn are slow to say it, and the soft are quick to.
            let soft = 3 * ORDINARY - s.dial(STYLE, STYLE_FIRMNESS);
            (
                SAY_SORRY,
                guilt * self.contrite(s) / 1000 * soft / (2 * ORDINARY),
            )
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

    /// How much `s` thinks of `of`, for what they may ask of it (Amendment A-63): how kind it is to
    /// anyone, how fond of them, and how grateful to them; less twice its anger with them.
    fn standing(&self, s: &Speaker, of: EntityId) -> i64 {
        let kind = s.dial(MOTIVE, MOTIVE_KINDNESS) * 20;
        let warm = s.fond(of) + s.feels(FELT_GRATITUDE, of);
        (kind + warm + self.willing(s) + self.looks_up_to(s, of) - 2 * s.feels(FELT_ANGER, of))
            .clamp(0, FULL)
    }

    /// What `to` asked of `s` and has had no answer to: `[what is asked, of what]`.
    fn unanswered(&self, s: &Speaker, to: EntityId) -> Option<[i64; 2]> {
        let heard = s.about(HEARD, to)?;
        let [kind, of, _] = heard.value.as_vec3()?;
        let fresh = s.seconds_since(heard.provenance.tick) <= 2 * self.rules.gap_seconds;
        let answered = s
            .about(DUTY, to)
            .is_some_and(|d| d.provenance.tick >= heard.provenance.tick);
        (ASKS.contains(&kind) && fresh && !answered).then_some([kind, of])
    }

    /// Whether `s` will do what `to` asks, and what it says to that: with how much it thinks of them,
    /// or nought if it will not.
    fn answer(&self, s: &Speaker, to: EntityId, [kind, of]: [i64; 2]) -> Option<i64> {
        let r = self.bidding?;
        match kind {
            SAY_DEMAND => {
                let over = EntityId::from_raw(of.max(0) as u64);
                return Some(self.yields(s, to, over));
            }
            SAY_CONFESS | SAY_PROPOSE => return Some(self.accepts(s, to, kind)),
            SAY_PLOT => return Some(self.joins(s, to, EntityId::from_raw(of.max(0) as u64))),
            _ => {}
        }
        // Whom one fears one does as one is told by (Amendment A-91).
        let standing = self.standing(s, to) + s.feels(FELT_FEAR, to);
        // And some can say no to nobody (Amendment A-123).
        let standing = (standing + self.soft(s)).clamp(0, FULL);
        let conscience = s.dial(MOTIVE, MOTIVE_HONOR) + s.dial(MOTIVE, MOTIVE_COMPASSION);
        // The independent like being told less.
        let own_way = s.dial(MOTIVE, MOTIVE_INDEPENDENCE);
        let asks = match kind {
            SAY_BRING => r.bring_above,
            SAY_FOLLOW => r.follow_above * own_way / ORDINARY,
            _ => {
                let lawful = ORDINARY + s.dial(STYLE, STYLE_LAWFULNESS);
                r.strike_above * conscience / (2 * ORDINARY) * lawful / (2 * ORDINARY)
            }
        };
        Some(if standing >= asks { standing } else { 0 })
    }

    /// What `s` could ask of `to` (Amendment A-63): what its work waits for; or, set on revenge, and
    /// among friends, their help. Not what it asked anyone for lately.
    fn ask(&self, s: &Speaker, to: EntityId) -> Option<Saying> {
        self.bidding?;
        let one = |fact| match s.own(fact).map(|f| f.value) {
            Some(Value::Entity(e)) => Some(e),
            _ => None,
        };
        let reason = s.own(REASON).and_then(|f| f.value.as_int());
        let (kind, of) = if let (Some(REASON_WORK), Some(material)) = (reason, one(LACKS)) {
            (SAY_BRING, material)
        } else if reason == Some(REASON_REVENGE) && s.fond(to) > FULL / 2 {
            (SAY_STRIKE, one(GOAL).filter(|g| *g != to)?)
        } else {
            return None;
        };
        // Nobody asks for help of someone they take to have none to give, or to forget (Amendment A-125).
        let help = s.thinks(to, MOTIVE_KINDNESS) + s.thinks(to, OF_STYLE + STYLE_MEMORY);
        if help < ORDINARY {
            return None;
        }
        let lately = s
            .about(ASKED_FOR, of)
            .is_some_and(|f| s.seconds_since(f.provenance.tick) < ASK_AGAIN);
        (!lately).then_some(Saying {
            worth: self.rules.ask_points + self.standing(s, to) / 100 + help - 2 * ORDINARY,
            to,
            kind,
            of: Some(of),
            laid_on: None,
        })
    }

    /// Whether `s` has done `kind` to `to` within the day, by its own tales.
    fn lately(s: &Speaker, kind: i64, to: EntityId) -> bool {
        s.tales().iter().any(|t| {
            t.kind == Some(kind)
                && t.by == Some(s.me)
                && t.to == Some(to)
                && s.seconds_since(t.tick) < SAY_AGAIN
        })
    }

    /// An insult or a threat for `to`, if `s` is roused enough and has not lately given them one (Amendment A-82).
    fn insult(&self, s: &Speaker, to: EntityId) -> Option<Saying> {
        let r = self.quarrels?;
        let angry = s.feels(FELT_ANGER, to);
        let roused = angry * s.dial(MOTIVE, MOTIVE_VENGEANCE) / ORDINARY
            * (2 * ORDINARY - s.dial(MOTIVE, MOTIVE_HONOR))
            / ORDINARY
            * (ORDINARY + s.dial(STYLE, STYLE_FIRMNESS))
            / (2 * ORDINARY);
        // Low, one is the shorter with people (Amendment A-101).
        let roused = roused * self.temper(s) / 100 - s.feels(FELT_FEAR, to);
        if angry == 0 {
            return None;
        }
        // Whoever cares for power, and little for others, would sooner frighten them (Amendment A-91).
        let menace = roused * s.dial(MOTIVE, MOTIVE_POWER) / ORDINARY
            * (2 * ORDINARY - s.dial(MOTIVE, MOTIVE_COMPASSION))
            / ORDINARY;
        let threat = menace >= r.threaten_above && !Self::lately(s, TALE_THREATENED, to);
        let insult = roused >= r.insult_above && !Self::lately(s, TALE_INSULTED, to);
        (threat || insult).then_some(Saying {
            worth: self.rules.tale_points + roused.max(0) / 20,
            to,
            kind: if threat { SAY_THREATEN } else { SAY_INSULT },
            of: None,
            laid_on: None,
        })
    }

    /// A word to `to` for someone else, if `s` is fond of both and has a tale of `to` having been
    /// wronged by them, or having gone for them (Amendment A-83).
    fn plead(&self, s: &Speaker, to: EntityId) -> Option<Saying> {
        let r = self.quarrels?;
        if Self::lately(s, TALE_PLEADED, to) {
            return None;
        }
        if s.fond(to) < r.plead_above {
            return None;
        }
        let quarrels = s
            .view
            .read_about(s.me, TALE)
            .into_iter()
            .filter_map(|(t, _)| {
                // By when it was done: to be told of it again does not make it new.
                let when = s.view.read(FactKey::new(t, TALE_WHEN));
                let when = when.and_then(|f| f.value.as_int()).unwrap_or(0);
                let now = s.clock.ms_at(s.view.tick()) as i64;
                if (now - when) / 1000 > SAY_AGAIN {
                    return None; // it has blown over, for all one knows
                }
                let kind = s.view.read(FactKey::new(t, TALE_KIND))?.value.as_int()?;
                let (by, whom) = (s.of_tale(t, TALE_BY)?, s.of_tale(t, TALE_TO)?);
                let other = match kind {
                    // A reproach is only a complaint: it is what it is for that one steps in over.
                    TALE_INSULTED | TALE_THREATENED if by == to => whom,
                    _ if WRONGS.contains(&kind) && whom == to => by,
                    _ => return None,
                };
                let fond = s.fond(other);
                (other != s.me && other != to && fond >= r.plead_above).then_some((fond, other))
            });
        let (fond, other) = quarrels.max()?;
        // The kind and the feeling step in; the rest let them be.
        let kind = s.dial(MOTIVE, MOTIVE_KINDNESS) + s.dial(MOTIVE, MOTIVE_COMPASSION);
        Some(Saying {
            worth: self.rules.tale_points * kind / (2 * ORDINARY) * (fond + s.fond(to)) / FULL,
            to,
            kind: SAY_PLEAD,
            of: Some(other),
            laid_on: None,
        })
    }

    /// `said`, for what `s` holds of saying such things to them, here and now (Amendment A-134).
    fn as_is_done(&self, s: &Speaker, said: Saying) -> Saying {
        let deed = match said.kind {
            SAY_INSULT => TALE_INSULTED,
            SAY_THREATEN => TALE_THREATENED,
            SAY_DEMAND => TALE_EXTORTED,
            SAY_REPROACH => TALE_REPROACHED,
            SAY_CONFESS | SAY_PROPOSE | SAY_ENDEAR => TALE_COURTED,
            _ => return said,
        };
        let here = s.whom(s.about(BELIEF_PLACE_OF, s.me));
        let held = crate::customs::holds(s.view, s.me, deed, said.to, here);
        let worth = crate::customs::tempered(said.worth, held);
        Saying { worth, ..said }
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
        if let (true, false, Some(to)) = (hunger > self.asks_above(s), eating, friend) {
            if s.food(true).is_none() {
                said.push(say(
                    self.rules.ask_points + hunger / 10,
                    to,
                    SAY_HUNGRY,
                    None,
                ));
            }
        }
        for &to in near {
            // Asked something, one answers first.
            if let Some([kind, of]) = self
                .unanswered(s, to)
                .filter(|[k, _]| *k != SAY_STOP && self.bidding.is_some())
            {
                let yes = self.answer(s, to, [kind, of])? > 0;
                let coin = || s.own(FELT_PURSE).and_then(|f| f.value.as_int());
                let could = match kind {
                    SAY_BRING => {
                        // Whoever cannot say no does not say that they cannot, either (A-123).
                        let what = EntityId::from_raw(of.max(0) as u64);
                        self.says_yes_to_anything(s) || s.could_bring(what)
                    }
                    SAY_DEMAND => coin().unwrap_or(0) > 0,
                    _ => true,
                };
                let kind = match (yes, could) {
                    (true, true) => SAY_AGREE,
                    (true, false) => SAY_CANNOT,
                    (false, _) => SAY_REFUSE,
                };
                return Some(say(FULL, to, kind, None));
            }
            said.extend(self.ask(s, to));
            // What is between the grown is not for children, on either side (Amendment A-117).
            let between_grown = s.own(FELT_YOUTH).is_none() && !s.a_child(to);
            said.extend(self.plead(s, to));
            said.extend(self.comfort(s, to));
            if between_grown {
                said.extend(self.insult(s, to));
                said.extend(self.demand(s, near, to));
                said.extend(self.hold(s, near, to));
                said.extend(self.slander(s, near, to));
                said.extend(self.sound_out(s, near, to));
                said.extend(self.confide(s, near, to));
                said.extend(self.confess(s, near, to));
                said.extend(self.propose(s, to));
                said.extend(self.endear(s, near, to));
                said.extend(self.part(s, to));
            }
            let angry = s.feels(FELT_ANGER, to);
            let asked = s.about(HEARD, to).filter(|f| {
                f.value.as_vec3().is_some_and(|[k, _, _]| k == SAY_HUNGRY)
                    && s.seconds_since(f.provenance.tick) <= 2 * self.rules.gap_seconds
            });
            if asked.is_some() && angry < FULL / 4 {
                if let Some(food) = s.food(false) {
                    said.push(say(2 * self.rules.ask_points, to, SAY_WHERE, Some(food)));
                }
            }
            for known in s.tales() {
                said.extend(self.tell(s, known, to));
                said.extend(self.settle(s, known, to));
            }
        }
        // Nothing to say but that one is glad of the company.
        if let Some(to) = friend {
            let lonely = s.level(s.own(FELT_LONELINESS));
            let worth = (self.rules.greet_points + lonely / 20) * self.at_ease(s) / 100
                * s.dial(MOTIVE, MOTIVE_SOCIABILITY)
                / ORDINARY;
            said.push(say(worth, to, SAY_GREET, None));
        }
        said.into_iter()
            .map(|said| self.as_is_done(s, said))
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
        // Whoever has just been spoken to answers without waiting for their turn (Amendment A-63).
        let asked: BTreeSet<EntityId> = match (self.bidding, ctx.basis_tick()) {
            (None, _) | (_, 0) => BTreeSet::new(),
            (_, basis) => view
                .changed_since(HEARD, basis - 1)
                .unwrap_or_default()
                .into_iter()
                .filter(|me| {
                    view.read_about(*me, HEARD).iter().any(|(_, f)| {
                        let kind = f.value.as_vec3().map_or(0, |[kind, _, _]| kind);
                        f.provenance.tick == basis && ASKS.contains(&kind)
                    })
                })
                .collect(),
        };
        view.entities_with(IN_EARSHOT)
            .into_iter()
            .filter(|me| (ctx.tick() + me.raw()) % self.every == 0 || asked.contains(me))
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
                tales: std::cell::OnceCell::new(),
                loves: std::cell::OnceCell::new(),
                motives: std::cell::OnceCell::new(),
                styles: std::cell::OnceCell::new(),
            };
            let over = self.let_go(&speaker).into_iter();
            for key in over.chain(self.no_longer_hushed(&speaker)) {
                let (gone, why) = (Change::Tombstone, Cause::new("came_to_nothing"));
                out.push(Proposal::new(self.id(), key, ctx.basis_tick(), gone, why));
            }
            // Told to stop, one is asked nothing more.
            for (to, _) in view.read_about(me, DUTY) {
                if self
                    .unanswered(&speaker, to)
                    .is_some_and(|[k, _]| k == SAY_STOP)
                {
                    out.push(Proposal::new(
                        self.id(),
                        FactKey::pair(me, DUTY, to),
                        ctx.basis_tick(),
                        Change::Tombstone,
                        Cause::new("let_off"),
                    ));
                }
            }
            let saying = self.choose(&speaker, &near);
            // One lets go of what was asked, and answered, a day ago (Amendment A-86): but not, just
            // now, of what is between one and whoever one is speaking to, nor of what one speaks of.
            for fact in [ASKED_FOR, DUTY] {
                for (about, f) in view.read_about(me, fact) {
                    let speaking = |s: &Saying| s.to == about || s.of == Some(about);
                    let speaking = saying.as_ref().is_some_and(speaking);
                    if !speaking && speaker.seconds_since(f.provenance.tick) > SAY_AGAIN {
                        let key = FactKey::pair(me, fact, about);
                        let (gone, why) = (Change::Tombstone, Cause::new("long_past"));
                        out.push(Proposal::new(self.id(), key, ctx.basis_tick(), gone, why));
                    }
                }
            }
            let Some(saying) = saying else {
                continue;
            };
            let because = match (saying.kind, saying.of) {
                (SAY_TELL | SAY_REPROACH | SAY_SORRY | SAY_THANKS, Some(tale)) => {
                    FactKey::pair(me, TALE, tale)
                }
                // One says yes to someone's love for love of them.
                (SAY_AGREE, _)
                    if self
                        .unanswered(&speaker, saying.to)
                        .is_some_and(|[k, _]| [SAY_CONFESS, SAY_PROPOSE].contains(&k)) =>
                {
                    FactKey::pair(me, AFFECTION, saying.to)
                }
                (SAY_WHERE | SAY_AGREE | SAY_REFUSE | SAY_CANNOT, _) => {
                    FactKey::pair(me, HEARD, saying.to)
                }
                (SAY_BRING, Some(what)) => FactKey::pair(me, BELIEF_PLACE_OF, what),
                (SAY_STRIKE, Some(whom)) => FactKey::pair(me, FELT_ANGER, whom),
                (SAY_THREATEN | SAY_FAVOUR | SAY_HEAR_OUT | SAY_BLAME, _)
                    if speaker.feels(FELT_ANGER, saying.to) == 0 =>
                {
                    FactKey::new(me, MEANS)
                }
                (SAY_FAVOUR | SAY_HEAR_OUT | SAY_BLAME, _) => FactKey::new(me, MEANS),
                (SAY_INSULT | SAY_THREATEN, _) => FactKey::pair(me, FELT_ANGER, saying.to),
                (SAY_SLANDER, _) => {
                    FactKey::pair(me, FELT_ANGER, saying.laid_on.unwrap_or(saying.to))
                }
                (SAY_PLOT, Some(head)) => FactKey::pair(me, FELT_ANGER, head),
                (SAY_ENDEAR | SAY_PART | SAY_PROPOSE, _) => FactKey::pair(me, BONDED, saying.to),
                (SAY_PLEAD | SAY_CONFESS, _) => FactKey::pair(me, AFFECTION, saying.to),
                (SAY_CONFIDE, Some(tale)) => FactKey::pair(me, TALE, tale),
                (SAY_COMFORT, _) => FactKey::pair(me, SEEMS, saying.to),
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
            if let (SAY_BRING | SAY_STRIKE, Some(what)) = (saying.kind, saying.of) {
                push(FactKey::pair(me, ASKED_FOR, what), Value::Entity(saying.to));
            }
            // What one is up to, one keeps in mind (Amendments A-97, A-98).
            if let (SAY_SLANDER, Some(whom), Some(other)) = (saying.kind, saying.of, saying.laid_on)
            {
                push(FactKey::pair(me, MADE_UP, other), Value::Entity(whom));
            }
            if let (SAY_DEMAND, Some(tale)) = (saying.kind, saying.of) {
                push(FactKey::pair(me, HUSHED, tale), Value::Entity(saying.to));
            }
            if let (SAY_PLOT, Some(head)) = (saying.kind, saying.of) {
                push(
                    FactKey::pair(me, SOUNDED_OUT, saying.to),
                    Value::Entity(head),
                );
                if speaker.sworn(head).is_none() {
                    push(FactKey::pair(me, SWORN, head), Value::Entity(me));
                }
            }
            if let (SAY_AGREE, Some([SAY_PLOT, head])) =
                (saying.kind, self.unanswered(&speaker, saying.to))
            {
                let head = EntityId::from_raw(head.max(0) as u64);
                if speaker.sworn(head).is_none() {
                    push(FactKey::pair(me, SWORN, head), Value::Entity(saying.to));
                }
            }
            // A present is paid out of one's own purse (Amendment A-131).
            if let (SAY_FAVOUR, Some(r)) = (saying.kind, self.bearing.power) {
                let owed = Value::Vec3([SAY_FAVOUR, 0, r.favour]);
                push(FactKey::pair(me, DUTY, saying.to), owed);
            }
            if saying.kind == SAY_HUNGRY {
                push(FactKey::new(me, ASKED), Value::Entity(saying.to));
            }
            // What one agrees to is a duty; what one refused, one remembers having answered.
            if let (SAY_AGREE | SAY_REFUSE | SAY_CANNOT, Some([kind, of])) =
                (saying.kind, self.unanswered(&speaker, saying.to))
            {
                let much = self.answer(&speaker, saying.to, [kind, of]).unwrap_or(0);
                let (much, why) = match saying.kind {
                    SAY_CANNOT => (0, "cannot"),
                    _ if much > 0 => (much, "agreed"),
                    _ => (0, "refused"),
                };
                out.push(
                    Proposal::new(
                        self.id(),
                        FactKey::pair(me, DUTY, saying.to),
                        ctx.basis_tick(),
                        Change::Set(Value::Vec3([kind, of, much])),
                        Cause::new(why),
                    )
                    .because(because),
                );
            }
            let tells =
                [SAY_TELL, SAY_REPROACH, SAY_SORRY, SAY_THANKS, SAY_CONFIDE].contains(&saying.kind);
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
