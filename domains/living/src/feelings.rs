//! What a mind feels about what people did (Vol. III Ch. 2; Amendment A-60).
//!
//! A feeling is about a *believed* deed. Whoever comes to believe that Bob took Alice's lamp may be
//! angry with Bob, whether he did or not; and one who learns nothing feels nothing. How much is the
//! world's to say, in what it holds a deed to be worth (`[norms]`), and the mind's own: whom it was
//! done to, how sure one is, and what one is like.
//!
//! - **Anger** at whoever did wrong; **gratitude** to whoever did good.
//! - **Guilt** over whoever one has wronged; less, the more one was angry with them. **Pride** in
//!   the good one has done.
//! - **Grief** for the dead one was fond of.
//!
//! What is owed between two people is settled first (Amendment A-62): good done to someone eases
//! their anger before it earns their thanks, and one's own guilt before one is proud of it.
//!
//! Each is a level (Amendment A-20) that fades by the world's rules, and is gone when it is spent.

use crate::schema::{
    AFFECTION, ANGER, CULTURE_KEEPS, EXILED, FEAR, GRATITUDE, GRIEF, GUILT, HEALTH, IN_EARSHOT,
    MOTIVE, PRIDE, SHAME, SOCIETY_BOND, STYLE, TALE, TALE_AMID, TALE_BY, TALE_KIND, TALE_OF,
    TALE_TO, TEMPERAMENT, TRUST,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::BTreeMap;

const FULL: i64 = 10_000;

kernel::world_rules! {
    /// What a deed is worth to the one it is done to, in hundredths of a percent of all one can
    /// feel: good above nothing, bad below (Vol. III Ch. 6; Amendment A-60). A world's norms.
    pub struct Norms in "norms" {
        /// Taking what is another's.
        took,
        /// Giving another something.
        gave,
        /// Striking another.
        struck,
        /// Mending what is another's.
        mended,
        /// Setting fire to what is another's.
        burned,
        /// Striking at what is another's.
        broke,
        /// Killing another.
        killed,
        /// Reproaching another (Amendment A-62).
        reproached,
        /// Telling another one is sorry.
        apologised,
        /// Thanking another.
        thanked,
        /// Refusing what another asked (Amendment A-63).
        refused,
        /// Fining another, as the head of their town (Amendment A-67).
        fined,
        /// Casting another out of their town.
        banished,
        /// Not keeping one's word to another (Amendment A-77).
        forsook,
        /// Having the love of someone another is in love with (Amendment A-79).
        won,
        /// Having the place another wanted (Amendment A-80), to one of ordinary ambition.
        outdone,
        /// Insulting another (Amendment A-82).
        insulted,
        /// Speaking up to another for someone they are angry with (Amendment A-83): how much of their
        /// anger it takes away, from one they think the world of.
        pleaded,
        /// Having what another hoped for from someone dead (Amendment A-89), to one who cares for having
        /// things as most do.
        inherited,
        /// Having many times as much as another (Amendment A-90), to one who cares for having things as
        /// most do.
        richer,
        /// Threatening another (Amendment A-91).
        threatened,
        /// Laying what someone did on another, and being caught at it (Amendment A-92).
        lied,
        /// Turning out not to have done it (Amendment A-93): how much anger with them is let go of.
        cleared,
        /// Demanding money of another with threats (Amendment A-96).
        extorted,
        /// Plotting against another, who heads one's town (Amendment A-98).
        plotted,
        /// Comforting another (Amendment A-103).
        comforted,
        /// Keeping one's word to another (Amendment A-106).
        kept,
        /// Telling what another said in confidence (Amendment A-108).
        betrayed,
        /// Turning someone down (Amendment A-109).
        spurned,
        /// Telling someone one loves them, or being sweet to them.
        courted,
        /// Marrying them (Amendment A-110).
        married,
        /// Leaving them (Amendment A-111).
        left,
        /// Being unfaithful to them.
        unfaithful,
        /// Looking after them when they were ill (Amendment A-115).
        tended,
        /// Bearing a child (Amendment A-118).
        bore,
        /// Standing up against another, who heads the town (Amendment A-130).
        rose,
        /// Standing by another in a rising.
        stood_by,
        /// Hearing another out, who has something against one (Amendment A-131).
        heard_out,
        /// Telling another that it was someone else's doing: how much of their anger with whoever says so
        /// goes, from one who trusts them altogether; and half of that is turned on whoever is blamed.
        blamed,
    }
}

impl Norms {
    /// What the kind of deed a tale tells of is worth.
    pub const fn worth(&self, kind: i64) -> i64 {
        match kind {
            1 => self.took,
            2 => self.gave,
            3 => self.struck,
            4 => self.mended,
            5 => self.burned,
            6 => self.broke,
            7 => self.killed,
            REPROACHED => self.reproached,
            10 => self.apologised,
            11 => self.thanked,
            12 => self.refused,
            FINED => self.fined,
            14 => self.banished,
            15 => self.forsook,
            WON => self.won,
            OUTDONE => self.outdone,
            INSULTED => self.insulted,
            PLEADED => self.pleaded,
            INHERITED => self.inherited,
            RICHER => self.richer,
            THREATENED => self.threatened,
            LIED => self.lied,
            CLEARED => self.cleared,
            EXTORTED => self.extorted,
            PLOTTED => self.plotted,
            COMFORTED => self.comforted,
            KEPT => self.kept,
            BETRAYED => self.betrayed,
            SPURNED => self.spurned,
            COURTED => self.courted,
            MARRIED => self.married,
            LEFT => self.left,
            UNFAITHFUL => self.unfaithful,
            36 => self.tended,
            37 => self.bore,
            ROSE => self.rose,
            39 => self.stood_by,
            HEARD_OUT => self.heard_out,
            BLAMED => self.blamed,
            _ => 0,
        }
    }
}

kernel::world_rules! {
    /// How feelings fade, and how far one feels for others (Amendment A-60). Without these and
    /// `[norms]`, no one feels anything about what anyone does.
    pub struct FeelingRules in "rules.feelings" {
        /// How much one takes to heart what is done to a stranger, in percent of what one would if
        /// it were done to oneself. What is done to one's friends, as much more as one is fond.
        stranger_percent,
        /// How much anger fades in a day, in hundredths of a percent.
        anger_fade_per_day,
        /// How much gratitude does.
        gratitude_fade_per_day,
        /// How much guilt does.
        guilt_fade_per_day,
        /// How much pride does.
        pride_fade_per_day,
        /// How much grief does.
        grief_fade_per_day,
        /// The least fondness for the dead that is grieved.
        grief_above,
        /// How much more a wrong weighs, and how much longer one is angry over it, for each other one
        /// remembers being done by the same person, in percent (Amendment A-78).
        again_percent,
        /// How many others count, at most.
        again_most,
        /// How far one blames whoever does wrong to someone who did them as much, or more, in percent of
        /// what one would if they had begun it (Amendment A-127).
        answered_percent,
        /// How much of what one blames someone for one holds against their kin too, in percent, where
        /// it is grave (Amendment A-84).
        kin_percent,
        /// How grave, in hundredths of a percent of all one can feel.
        kin_above,
    }
}

/// Between these are words said to someone, and sentences passed.
const fn said(kind: i64) -> bool {
    (kind >= REPROACHED && kind <= 14)
        || kind == INSULTED
        || kind == PLEADED
        || kind == EXTORTED
        || kind == PLOTTED
        || kind == THREATENED
        || kind == LIED
        || kind == COMFORTED
        || kind == CONFIDED
        || kind == SPURNED
        || kind == COURTED
        || kind == LEFT
        || kind == HEARD_OUT
        || kind == BLAMED
}

kernel::world_rules! {
    /// Whom people come to be afraid of (Amendment A-87). Without these, nobody.
    pub struct FearRules in "rules.fear" {
        /// How afraid one of ordinary boldness is of whoever struck them, in hundredths of a percent.
        struck,
        /// How afraid, of whoever threatened them (Amendment A-91).
        threatened,
        /// How afraid, of whoever demanded money of them (Amendment A-96).
        extorted,
        /// How afraid, of whoever one learns has killed someone.
        killed,
        /// How much of that goes, in percent, when they say they are sorry.
        sorry_percent,
        /// How much fear fades in a day.
        fade_per_day,
    }
}

kernel::world_rules! {
    /// What it is to be slighted when one is proud (Amendment A-104). Without these, no more than
    /// otherwise.
    pub struct SlightRules in "rules.slights" {
        /// How much angrier the proudest are at an insult, a reproach or a refusal, in percent.
        touchy_percent,
        /// How much of what it is worth it takes from one's pride, in percent.
        humbled_percent,
    }
}

kernel::world_rules! {
    /// What it is to be found out (Amendment A-107). Without these, nobody is ashamed.
    pub struct ShameRules in "rules.shame" {
        /// How ashamed one is at being reproached for what one did, with nobody else by, in hundredths
        /// of a percent, to one who cares as much as most for honour and for how one stands.
        reproached,
        /// How ashamed, at being fined, or cast out.
        sentenced,
        /// How ashamed, at being caught in a lie.
        caught,
        /// How much more, for each other person who is by, in percent.
        crowd_percent,
        /// How much of it goes when one says one is sorry, in percent.
        owned_percent,
        /// How much of one's guilt goes when one tells a friend of it, in percent (Amendment A-108).
        confided_percent,
        /// How much shame fades in a day.
        fade_per_day,
    }
}

kernel::world_rules! {
    /// What it is to be let down by someone near (Amendment A-106). Without these, one is always the
    /// slower to blame a friend.
    pub struct BetrayalRules in "rules.betrayal" {
        /// How much worse a lie, a word not kept, a confidence broken or a plot is, from someone one is
        /// as fond of, or trusts as much, as one can, in percent.
        near_percent,
    }
}

kernel::world_rules! {
    /// What it is to lose whom one loves (Amendment A-111): grief, though nobody has died, as much as one
    /// was fond of them. Without these, nothing but anger.
    pub struct HeartbreakRules in "rules.heartbreak" {
        /// How much of that at being turned down, in percent.
        spurned_percent,
        /// How much, at being left.
        left_percent,
        /// How much, at finding they were unfaithful.
        unfaithful_percent,
    }
}

kernel::world_rules! {
    /// What is nursed by whoever is cast out (Amendment A-137): their guilt, with whom they wronged, if they
    /// are humbled by it; their anger, with whoever cast them out, if they are bitter.
    pub struct NursedRules in "rules.nursed" {
        /// How much of it there is, at the least.
        least,
        /// How much of it is gone in a day.
        fade_per_day,
    }
}

kernel::world_rules! {
    /// What it is to see what one holds to broken, or kept (Amendment A-134). Without these, a custom is
    /// only a habit.
    pub struct ShockRules in "rules.shock" {
        /// How much of how strongly one holds that it is not done goes into one's anger with whoever does
        /// it, in percent; and, if it was oneself, into one's shame.
        shock_percent,
        /// How angry one gets with anybody for that, at the most: indignant, and no more, however often it
        /// is. Whoever it was done to minds it as it is.
        indignant,
        /// How much of how strongly one holds that it is a credit goes into one's thanks for it; and, if it
        /// was oneself, into one's pride.
        honour_percent,
    }
}

/// What else moves feelings, where a world has it.
#[derive(Clone, Copy, Debug)]
pub struct Moves {
    /// Whom people come to be afraid of (Amendment A-87).
    pub fear: Option<FearRules>,
    /// How much of their grief a word of comfort takes away, in percent (Amendment A-103).
    pub comfort_percent: i64,
    /// What it is to be found out (Amendment A-107).
    pub shame: Option<ShameRules>,
    /// What it is to be let down by someone near (Amendment A-106).
    pub betrayal: Option<BetrayalRules>,
    /// What it is to lose whom one loves (Amendment A-111).
    pub heartbreak: Option<HeartbreakRules>,
    /// What it is to see what one holds to broken, or kept (Amendment A-134).
    pub shock: Option<ShockRules>,
    /// What the cast out nurse (Amendment A-137).
    pub nursed: Option<NursedRules>,
    /// What it is to be slighted when one is proud (Amendment A-104).
    pub slights: Option<SlightRules>,
}

// Motives, as the mind holds them: `[motive, dial, 0]`, ordinary 50.
const STATUS: i64 = 10;
const POWER: i64 = 11;
const ACQUISITIVENESS: i64 = 6;
/// The style of whoever minds danger little — Minds'.
const BOLDNESS: i64 = 4;
/// How hot anger flares, how readily it is let go of, and how much the rules matter (Amendment
/// A-123) — Minds'.
const TEMPER: i64 = 5;
const FORGIVENESS: i64 = 6;
const LAWFULNESS: i64 = 9;
const IDEALISM: i64 = 13;
const APOLOGISED: i64 = 10;
const STRUCK: i64 = 3;
/// `mind.exiled`: how one takes having been cast out — Minds'.
const HUMBLED: i64 = 1;
const BITTER: i64 = 2;
const KILLED: i64 = 7;
const HONOR: i64 = 12;
const COMPASSION: i64 = 15;
const VENGEANCE: i64 = 16;
const ORDINARY: i64 = 50;

/// Tale kinds from here on are words said to someone, and matter only to the two of them.
const REPROACHED: i64 = 9;
/// And from here on, what the head of a town did about someone (Amendment A-67).
const FINED: i64 = 13;
/// Tales of what one begrudges someone, who may have done nothing wrong (Amendments A-79, A-80).
const WON: i64 = 16;
const OUTDONE: i64 = 17;
const INHERITED: i64 = 20;
const RICHER: i64 = 21;
/// A lie about someone (Amendment A-92).
const LIED: i64 = 23;
/// Whoever the tale is by did not do what was thought (Amendment A-93).
const CLEARED: i64 = 24;
/// Money demanded with threats (Amendment A-96).
const EXTORTED: i64 = 25;
/// A plot against the head of a town (Amendment A-98).
const PLOTTED: i64 = 26;
/// A word of comfort (Amendment A-103).
const COMFORTED: i64 = 27;
/// A word kept (Amendment A-106), and one that was not.
const KEPT: i64 = 28;
const FORSOOK: i64 = 15;
/// A confidence, and one broken (Amendment A-108).
const BETRAYED: i64 = 29;
const CONFIDED: i64 = 30;
/// Turned down, courted, married, left, and deceived (Amendments A-109 to A-111).
const SPURNED: i64 = 31;
const COURTED: i64 = 32;
const MARRIED: i64 = 33;
const LEFT: i64 = 34;
const UNFAITHFUL: i64 = 35;
/// A refusal (Amendment A-63).
const REFUSED: i64 = 12;
/// Words said to frighten someone (Amendment A-91).
const THREATENED: i64 = 22;
/// Words said in anger (Amendment A-82).
const INSULTED: i64 = 18;
/// Cast out of a town (Amendment A-67).
const BANISHED: i64 = 14;
/// Someone spoke up for whoever the tale is of (Amendment A-83).
const PLEADED: i64 = 19;
/// Stood up against the head of a town (Amendment A-130).
const ROSE: i64 = 38;
/// Heard someone out, and laid what they were angry about at someone else's door (Amendment A-131).
const HEARD_OUT: i64 = 40;
const BLAMED: i64 = 41;
/// `society.bond`: kin — Society's.
const KIN: i64 = 2;

const READS: &[FactType] = &[
    EXILED,
    TEMPERAMENT,
    AFFECTION,
    ANGER,
    FEAR,
    STYLE,
    GRATITUDE,
    GRIEF,
    GUILT,
    HEALTH,
    MOTIVE,
    PRIDE,
    SHAME,
    TRUST,
    IN_EARSHOT,
    CULTURE_KEEPS,
    TALE,
    TALE_AMID,
    TALE_BY,
    TALE_KIND,
    TALE_OF,
    TALE_TO,
    SOCIETY_BOND,
];
const WRITES: &[FactType] = &[ANGER, FEAR, GRATITUDE, GRIEF, GUILT, PRIDE, SHAME];

/// Raises feelings as deeds come to be believed, and lets go of those that are spent.
pub struct Feelings {
    clock: SimClock,
    hourly: Step,
    norms: Norms,
    rules: FeelingRules,
    fear: Option<FearRules>,
    comfort_percent: i64,
    slights: Option<SlightRules>,
    shame: Option<ShameRules>,
    betrayal: Option<BetrayalRules>,
    heartbreak: Option<HeartbreakRules>,
    shock: Option<ShockRules>,
    nursed: Option<NursedRules>,
}

impl Feelings {
    /// By `norms` and `rules`; what is spent is let go of as often as `hourly` says.
    pub const fn new(
        clock: SimClock,
        hourly: Step,
        norms: Norms,
        rules: FeelingRules,
        moves: Moves,
    ) -> Self {
        Self {
            clock,
            hourly,
            norms,
            rules,
            fear: moves.fear,
            comfort_percent: moves.comfort_percent,
            slights: moves.slights,
            shame: moves.shame,
            betrayal: moves.betrayal,
            heartbreak: moves.heartbreak,
            shock: moves.shock,
            nursed: moves.nursed,
        }
    }

    fn fade(&self, feeling: FactType) -> i64 {
        let r = &self.rules;
        let per_day = if feeling == ANGER {
            r.anger_fade_per_day
        } else if feeling == GRATITUDE {
            r.gratitude_fade_per_day
        } else if feeling == GUILT {
            r.guilt_fade_per_day
        } else if feeling == PRIDE {
            r.pride_fade_per_day
        } else if feeling == SHAME {
            self.shame.map_or(r.guilt_fade_per_day, |s| s.fade_per_day)
        } else if feeling == FEAR {
            self.fear.map_or(r.anger_fade_per_day, |f| f.fade_per_day)
        } else {
            r.grief_fade_per_day
        };
        -(per_day / 24).max(1)
    }

    /// How `mind` goes about things, by one of its dials of style.
    fn style(view: &dyn CommittedView, mind: EntityId, which: i64) -> i64 {
        let held = view.read_all(FactKey::new(mind, STYLE)).into_iter();
        let mut held = held.filter_map(|f| f.value.as_vec3());
        held.find(|[w, _, _]| *w == which)
            .map_or(ORDINARY, |[_, dial, _]| dial)
    }

    /// How soon `mind` is over its anger, in percent of the ordinary (Amendment A-123): a hot temper
    /// burns out the sooner, and whoever forgives nothing hardly at all.
    fn gets_over_it(view: &dyn CommittedView, mind: EntityId) -> i64 {
        let forgiving = Self::style(view, mind, FORGIVENESS).max(ORDINARY / 5);
        let hot = ORDINARY + Self::style(view, mind, TEMPER);
        forgiving * hot / ORDINARY
    }

    fn held(&self, view: &dyn CommittedView, key: FactKey) -> i64 {
        view.read(key)
            .and_then(|f| Level::from_value(f.value))
            .map_or(0, |l| l.at(self.clock, view.tick(), 0, FULL))
    }

    /// How many more wrongs `mind` knows of that `by` did to `to` than that `to` did to `by`, leaving out
    /// what was only said (Amendment A-127).
    fn unanswered(
        &self,
        view: &dyn CommittedView,
        mind: EntityId,
        by: EntityId,
        to: EntityId,
    ) -> i64 {
        let who = |t, fact| match view.read(FactKey::new(t, fact)).map(|f| f.value) {
            Some(Value::Entity(e)) => Some(e),
            _ => None,
        };
        let mut over = 0;
        for (t, _) in view.read_about(mind, TALE) {
            let way = match (who(t, TALE_BY), who(t, TALE_TO)) {
                (Some(b), Some(o)) if (b, o) == (by, to) => 1,
                (Some(b), Some(o)) if (b, o) == (to, by) => -1,
                _ => continue,
            };
            let kind = view.read(FactKey::new(t, TALE_KIND));
            let kind = kind.and_then(|f| f.value.as_int()).unwrap_or(0);
            if !said(kind) && self.norms.worth(kind) < 0 {
                over += way;
            }
        }
        over
    }

    /// How much more what `by` does to `mind` weighs for what it remembers them doing before and has not
    /// paid them back for, in percent of what it would if it were the first time (Amendments A-78 and
    /// A-127).
    fn again(&self, view: &dyn CommittedView, mind: EntityId, by: EntityId) -> i64 {
        let others = self.unanswered(view, mind, by, mind) - 1;
        100 + others.clamp(0, self.rules.again_most.max(0)) * self.rules.again_percent
    }

    /// How far `mind` blames `by` for a wrong it did `to`, in percent: whoever only pays back what was
    /// done to them, less than whoever began it (Amendment A-127).
    fn blames(&self, view: &dyn CommittedView, mind: EntityId, by: EntityId, to: EntityId) -> i64 {
        match self.unanswered(view, mind, by, to) <= 0 {
            true => self.rules.answered_percent,
            false => 100,
        }
    }

    /// What `mind` holds of a deed of `kind` done amid what `tale` says it was (Amendment A-134): below
    /// nothing, that it is not done; above, that it does one credit.
    fn holds(view: &dyn CommittedView, mind: EntityId, tale: EntityId, kind: i64) -> i64 {
        let kept = view.read_all(FactKey::new(mind, CULTURE_KEEPS));
        if kept.is_empty() {
            return 0;
        }
        // To have killed someone is to have struck them, and worse.
        let struck = if kind == KILLED { STRUCK } else { kind };
        let amid = view.read(FactKey::new(tale, TALE_AMID));
        let amid = amid.and_then(|f| f.value.as_int()).unwrap_or(0);
        let sum: i64 = kept
            .into_iter()
            .filter_map(|f| f.value.as_vec3())
            .filter(|[deed, when, _]| *deed == struck && (*when == 0 || amid & when != 0))
            .map(|[_, _, much]| much)
            .sum();
        sum.clamp(-FULL, FULL)
    }

    /// What `mind` comes to feel, on believing `tale` more surely by `more`: each feeling, about
    /// whom, and by how much.
    fn stirs(
        &self,
        view: &dyn CommittedView,
        mind: EntityId,
        tale: EntityId,
        more: i64,
    ) -> Vec<(FactKey, i64)> {
        let who = |fact| match view.read(FactKey::new(tale, fact)).map(|f| f.value) {
            Some(Value::Entity(e)) => Some(e),
            _ => None,
        };
        let kind = view
            .read(FactKey::new(tale, TALE_KIND))
            .and_then(|f| f.value.as_int());
        let (Some(kind), Some(to), by) = (kind, who(TALE_TO), who(TALE_BY)) else {
            return Vec::new();
        };
        let fond = |of: EntityId| {
            view.read(FactKey::pair(mind, AFFECTION, of))
                .and_then(|f| f.value.as_int())
                .unwrap_or(0)
        };
        let dials: Vec<[i64; 3]> = view
            .read_all(FactKey::new(mind, MOTIVE))
            .into_iter()
            .filter_map(|f| f.value.as_vec3())
            .collect();
        let dial = |which: i64| {
            dials
                .iter()
                .find(|[m, _, _]| *m == which)
                .map_or(ORDINARY, |[_, d, _]| *d)
        };
        let sure = |v: i64| v * more / FULL;
        let worth = self.norms.worth(kind);
        // Another's place is begrudged by how much one wanted it.
        let worth = match kind {
            OUTDONE => worth * (dial(STATUS) + dial(POWER)) / (2 * ORDINARY),
            INHERITED | RICHER => worth * dial(ACQUISITIVENESS) / ORDINARY,
            _ => worth,
        };
        let begrudged = [WON, OUTDONE, INHERITED, RICHER].contains(&kind);
        let mut out = Vec::new();
        let death = kind == 7 || kind == 8;
        if death && mind != to && by != Some(mind) && fond(to) >= self.rules.grief_above {
            out.push((FactKey::pair(mind, GRIEF, to), sure(fond(to))));
        }
        let Some(by) = by else {
            return out;
        };
        if kind == CLEARED {
            let key = FactKey::pair(mind, ANGER, by);
            let eased = self.held(view, key).min(sure(worth));
            if eased > 0 && by != mind {
                out.push((key, -eased));
            }
            return out;
        }
        // What is not done shocks whoever holds to it, whomever it was done to; and nobody sees what is
        // done as it should be without thinking the better of whoever did it (Amendment A-134).
        if let Some(r) = self.shock {
            let held = Self::holds(view, mind, tale, kind);
            let (key, how) = match (held < 0, by == mind) {
                (true, true) => (FactKey::new(mind, SHAME), -held * r.shock_percent),
                (true, false) => (FactKey::pair(mind, ANGER, by), -held * r.shock_percent),
                (false, true) => (FactKey::new(mind, PRIDE), held * r.honour_percent),
                (false, false) => (FactKey::pair(mind, GRATITUDE, by), held * r.honour_percent),
            };
            if how > 0 {
                let how = sure(how / 100);
                // Whoever it was done to minds it already; and if anyone else were more than indignant, a blow
                // would set a whole town at each other's throats.
                let how = match key.fact_type == ANGER {
                    true if to == mind => 0,
                    true => {
                        // As with any blame: less, if they had it coming, or began it.
                        let deserved = self.held(view, FactKey::pair(mind, ANGER, to));
                        let how = (how - deserved).max(0);
                        let how = how * self.blames(view, mind, by, to) / 100;
                        how.min((r.indignant - self.held(view, key)).max(0))
                    }
                    false => how,
                };
                out.push((key, how));
            }
        }
        // It is one thing to have done it, and another that it is known (Amendment A-107): the more who
        // are by, and the more one's honour and one's name are to one. Whoever did nothing has nothing
        // to be ashamed of.
        if let Some(r) = self.shame {
            let key = FactKey::new(mind, SHAME);
            let guilty = || {
                let mut over = view.read_about(mind, GUILT).into_iter();
                over.any(|(whom, _)| self.held(view, FactKey::pair(mind, GUILT, whom)) > 0)
            };
            let how = match kind {
                REPROACHED if to == mind && guilty() => r.reproached,
                FINED | BANISHED if to == mind && guilty() => r.sentenced,
                LIED if by == mind => r.caught,
                _ => 0,
            };
            if how > 0 {
                let others = view.read_all(FactKey::new(mind, IN_EARSHOT)).len() as i64;
                let others = (others - 1).clamp(0, 10);
                let cares = (dial(HONOR) + dial(STATUS)) * how / (2 * ORDINARY);
                out.push((key, sure(cares) * (100 + others * r.crowd_percent) / 100));
            }
            if kind == APOLOGISED && by == mind {
                out.push((key, -self.held(view, key) * r.owned_percent / 100));
            }
            // Told to a friend, it weighs the less.
            if kind == CONFIDED && by == mind {
                for (whom, _) in view.read_about(mind, GUILT) {
                    let key = FactKey::pair(mind, GUILT, whom);
                    out.push((key, -self.held(view, key) * r.confided_percent / 100));
                }
            }
        }
        if let Some(r) = self.heartbreak.filter(|_| to == mind && by != mind) {
            let how = match kind {
                SPURNED => r.spurned_percent,
                LEFT => r.left_percent,
                UNFAITHFUL => r.unfaithful_percent,
                _ => 0,
            };
            if how > 0 {
                out.push((FactKey::pair(mind, GRIEF, by), sure(fond(by) * how / 100)));
            }
        }
        if let Some(afraid) = self.fear.filter(|_| by != mind) {
            let timid = 2 * ORDINARY - Self::style(view, mind, BOLDNESS);
            let key = FactKey::pair(mind, FEAR, by);
            let how = match kind {
                STRUCK if to == mind => afraid.struck,
                THREATENED if to == mind => afraid.threatened,
                EXTORTED if to == mind => afraid.extorted,
                KILLED => afraid.killed,
                _ => 0,
            };
            // Of whom one loves one is not much afraid.
            let how = sure(how) * timid / ORDINARY * (FULL - fond(by)) / FULL;
            if how > 0 {
                out.push((key, how));
            }
            if kind == APOLOGISED && to == mind {
                out.push((key, -self.held(view, key) * afraid.sorry_percent / 100));
            }
        }
        if kind == PLEADED {
            // From someone one thinks much of, it takes some of one's anger away; the vengeful are
            // slower to be talked round (Amendment A-83).
            if let (true, Some(about)) = (to == mind, who(TALE_OF)) {
                let heard = worth * fond(by) / FULL * (2 * ORDINARY - dial(VENGEANCE)) / ORDINARY;
                let key = FactKey::pair(mind, ANGER, about);
                let eased = self.held(view, key).min(sure(heard));
                if eased > 0 {
                    out.push((key, -eased));
                }
            }
            return out;
        }
        if kind == BLAMED {
            // It was not them, they say, but someone else (Amendment A-131).
            if let (true, Some(about)) = (to == mind, who(TALE_OF).filter(|a| *a != mind)) {
                let trust = view.read(FactKey::pair(mind, TRUST, by));
                let trust = trust.and_then(|f| f.value.as_int()).unwrap_or(FULL / 2);
                let key = FactKey::pair(mind, ANGER, by);
                let eased = sure(worth) * trust.max(fond(by)).clamp(0, FULL) / FULL;
                let eased = self.held(view, key).min(eased);
                if eased > 0 {
                    out.push((key, -eased));
                    out.push((FactKey::pair(mind, ANGER, about), eased / 2));
                }
            }
            return out;
        }
        // Done to one, or by one: what is owed between the two is settled first (Amendment A-62).
        // Good done to one by someone one is angry with eases the anger before it earns thanks; done
        // by one to someone one has wronged, it eases the guilt before it is anything to be proud of;
        // and wrong done back is so far quits.
        let owed = |feeling, about, due: i64, out: &mut Vec<(FactKey, i64)>| {
            let key = FactKey::pair(mind, feeling, about);
            let settled = self.held(view, key).min(due);
            if settled > 0 {
                out.push((key, -settled));
            }
            due - settled.max(0)
        };
        if by == mind {
            if begrudged || kind == PLOTTED || kind == ROSE {
                return out; // one has done nothing, or nothing yet
            }
            if worth < 0 {
                // One's conscience: how much honour and other people's pain matter to one. What
                // one thinks was coming to them weighs less.
                let conscience = (dial(HONOR) + dial(COMPASSION)) / 2;
                let deserved = self.held(view, FactKey::pair(mind, ANGER, to));
                owed(ANGER, to, sure(-worth), &mut out);
                if !said(kind) {
                    let guilt = -worth * conscience / ORDINARY * (FULL - deserved) / FULL;
                    // The rules one broke weigh with one as rules do (Amendment A-123).
                    let guilt = match [1, 5, 6].contains(&kind) {
                        true => guilt * Self::style(view, mind, LAWFULNESS) / ORDINARY,
                        false => guilt,
                    };
                    out.push((FactKey::pair(mind, GUILT, to), sure(guilt)));
                }
            } else {
                let rest = owed(GUILT, to, sure(worth), &mut out);
                let pride = rest * dial(STATUS).max(dial(HONOR)) / ORDINARY;
                out.push((FactKey::new(mind, PRIDE), pride));
            }
            return out;
        }
        if to == mind {
            if worth < 0 {
                let rest = owed(GUILT, by, sure(-worth), &mut out);
                // It weighs the more, the more there has been before.
                let rest = match said(kind) {
                    true => rest,
                    false => {
                        let so_far = rest * self.again(view, mind, by) / 100;
                        so_far * self.blames(view, mind, by, mind) / 100
                    }
                };
                // One is slower to blame a friend; but whom one relied on, and could not, one blames the
                // more for it (Amendment A-106).
                let let_down = [FORSOOK, LIED, PLOTTED, BETRAYED, LEFT, UNFAITHFUL].contains(&kind);
                let near = match self.betrayal.filter(|_| let_down) {
                    Some(r) => {
                        let trust = view.read(FactKey::pair(mind, TRUST, by));
                        let trust = trust.and_then(|f| f.value.as_int()).unwrap_or(0);
                        FULL + fond(by).max(trust) * r.near_percent / 100
                    }
                    None => FULL - fond(by) / 2,
                };
                let blamed = rest * dial(VENGEANCE) / ORDINARY * near / FULL;
                // The proud are the quicker to take offence, and it brings them down a little
                // (Amendment A-104).
                let slight = [INSULTED, REPROACHED, REFUSED, SPURNED].contains(&kind);
                let blamed = match self.slights.filter(|_| slight) {
                    Some(r) => {
                        let key = FactKey::new(mind, PRIDE);
                        let proud = self.held(view, key);
                        let less = sure(-worth) * r.humbled_percent / 100;
                        out.push((key, -less.min(proud)));
                        blamed * (100 + r.touchy_percent * proud / FULL) / 100
                    }
                    None => blamed,
                };
                out.push((FactKey::pair(mind, ANGER, by), blamed));
                // What is grave is held against their kin as well, but not one's own, nor much
                // against those one is fond of (Amendment A-84).
                if blamed >= self.rules.kin_above && !begrudged {
                    let kin = |a, b| {
                        view.read(FactKey::pair(a, SOCIETY_BOND, b))
                            .map(|f| f.value)
                            == Some(Value::Int(KIN))
                    };
                    for (one, _) in view.read_about(by, SOCIETY_BOND) {
                        if one != mind && kin(by, one) && !kin(mind, one) && !kin(mind, by) {
                            let share = blamed * self.rules.kin_percent / 100;
                            let share = share * (FULL - fond(one)) / FULL;
                            out.push((FactKey::pair(mind, ANGER, one), share));
                        }
                    }
                }
            } else {
                // Someone one is fond of can take some of one's grief away (Amendment A-103).
                if kind == COMFORTED {
                    for (dead, _) in view.read_about(mind, GRIEF) {
                        let key = FactKey::pair(mind, GRIEF, dead);
                        let share = self.comfort_percent * fond(by) / FULL;
                        out.push((key, -sure(self.held(view, key) * share / 100)));
                    }
                }
                // The vengeful are slow to be made it up to.
                let due = sure(worth) * (2 * ORDINARY - dial(VENGEANCE)) / ORDINARY
                    * Self::style(view, mind, FORGIVENESS)
                    / ORDINARY;
                let rest = owed(ANGER, by, due, &mut out);
                out.push((FactKey::pair(mind, GRATITUDE, by), rest));
            }
            return out;
        }
        if kind == FINED || kind == 14 {
            // What is done about someone one is angry with settles it, and one is glad of whoever
            // did it; done to a friend, one takes it as they would (Amendment A-67).
            let due = sure(-worth);
            let rest = owed(ANGER, to, due, &mut out);
            out.push((FactKey::pair(mind, GRATITUDE, by), (due - rest) / 2));
            let blamed = rest * fond(to) / FULL * (FULL - fond(by) / 2) / FULL;
            out.push((FactKey::pair(mind, ANGER, by), blamed));
            return out;
        }
        if said(kind) {
            return out;
        }
        if begrudged {
            return out; // nobody else thinks it a wrong
        }
        // How near it comes to one: as fond as one is of whom it was done to, and at least as a
        // stranger.
        // What is right matters more to some than whom it was done to (Amendment A-123).
        let right = match worth < 0 {
            true => dial(IDEALISM) + Self::style(view, mind, LAWFULNESS),
            false => 2 * ORDINARY,
        };
        let near = self.rules.stranger_percent * right;
        let near = fond(to).max(near.min(FULL));
        let felt = sure(worth.abs()) * near / FULL;
        if worth < 0 {
            // What is done to someone one is angry with settles that, and one blames whoever did it
            // the less (Amendment A-84).
            let deserved = self.held(view, FactKey::pair(mind, ANGER, to));
            let rest = owed(ANGER, to, felt, &mut out) * (FULL - deserved) / FULL;
            // One is slower to blame a friend.
            let blamed = rest * dial(VENGEANCE) / ORDINARY * (FULL - fond(by) / 2) / FULL;
            let blamed = blamed * self.blames(view, mind, by, to) / 100;
            out.push((FactKey::pair(mind, ANGER, by), blamed));
        } else {
            // Good done to whom one is angry with, more than one is fond of them, is no kindness to
            // oneself (Amendment A-88).
            let foe = self.held(view, FactKey::pair(mind, ANGER, to)) - fond(to);
            if foe > 0 && !said(kind) {
                let blamed = sure(worth) * foe / FULL * dial(VENGEANCE) / ORDINARY;
                let blamed = blamed * (FULL - fond(by) / 2) / FULL;
                out.push((FactKey::pair(mind, ANGER, by), blamed));
            } else {
                out.push((FactKey::pair(mind, GRATITUDE, by), felt));
            }
        }
        out
    }
}

impl System for Feelings {
    fn id(&self) -> SystemId {
        SystemId::new("living.feelings")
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
        let mut out = Vec::new();
        let mut rises: BTreeMap<FactKey, (i64, FactKey)> = BTreeMap::new();
        let minds = match basis {
            0 => None,
            b => view.changed_since(TALE, b - 1),
        }
        .unwrap_or_else(|| view.entities_with(TALE));
        // A beast minds what is done to it; the rest is for people, who are those with a
        // temperament, where anyone has one (Amendment A-68).
        let nobody_has_one = view.entities_with(TEMPERAMENT).is_empty();
        for mind in minds {
            let person = nobody_has_one || view.read(FactKey::new(mind, TEMPERAMENT)).is_some();
            let alive = view
                .read(FactKey::new(mind, HEALTH))
                .and_then(|f| f.value.as_int())
                .is_some_and(|h| h > 0);
            if !alive {
                continue;
            }
            for (tale, f) in view.read_about(mind, TALE) {
                let Some([sure, _, was]) = f.value.as_vec3() else {
                    continue;
                };
                if f.provenance.tick != basis || sure <= was {
                    continue;
                }
                for (key, by) in self.stirs(view, mind, tale, sure - was) {
                    if by != 0 && (person || key.fact_type == ANGER) {
                        let from = FactKey::pair(mind, TALE, tale);
                        rises.entry(key).or_insert((0, from)).0 += by;
                    }
                }
            }
        }
        // Some things people do not let go of (Amendment A-137).
        let nurse = match (self.nursed, basis) {
            (Some(r), b) if b > 0 => {
                let lately = view.changed_since(EXILED, b - 1);
                Some((r, lately.unwrap_or_else(|| view.entities_with(EXILED))))
            }
            _ => None,
        };
        if let Some((r, minds)) = nurse {
            for mind in minds {
                let of = FactKey::new(mind, EXILED);
                let taken = view.read(of).filter(|f| f.provenance.tick == basis);
                let (feeling, about) = match taken.and_then(|f| f.value.as_vec3()) {
                    Some([HUMBLED, _, wronged]) => (GUILT, wronged),
                    Some([BITTER, judge, _]) => (ANGER, judge),
                    _ => continue,
                };
                let key = FactKey::pair(mind, feeling, EntityId::from_raw(about.max(0) as u64));
                let more = rises.remove(&key).map_or(0, |(by, _)| by);
                let now = (self.held(view, key) + more).clamp(r.least, FULL);
                let level = Level::new(now, -(r.fade_per_day / 24).max(1), basis);
                let (set, why) = (Change::Set(level.to_value()), Cause::new("nursed"));
                out.push(Proposal::new(self.id(), key, basis, set, why).because(of));
            }
        }
        for (key, (by, from)) in &rises {
            let held = self.held(view, *key);
            let by = match key.fact_type == ANGER && *by > 0 {
                true => by * (ORDINARY + Self::style(view, key.entity, TEMPER)) / (2 * ORDINARY),
                false => *by,
            };
            let now = (held + by).clamp(0, FULL);
            if now == held {
                continue;
            }
            let (change, why) = if now == 0 {
                (Change::Tombstone, "made_up")
            } else {
                let fade = match (key.fact_type == ANGER, key.about) {
                    (true, Some(by)) => {
                        self.fade(ANGER) * Self::gets_over_it(view, key.entity)
                            / self.again(view, key.entity, by).max(1)
                    }
                    _ => self.fade(key.fact_type),
                };
                let level = Level::new(now, fade.min(-1), basis);
                let why = if now > held { "came_to_know" } else { "eased" };
                (Change::Set(level.to_value()), why)
            };
            out.push(Proposal::new(self.id(), *key, basis, change, Cause::new(why)).because(*from));
        }
        if ctx.tick() % self.hourly.period_ticks.max(1) == 0 {
            for feeling in WRITES {
                for mind in view.entities_with(*feeling) {
                    let mut keys: Vec<FactKey> = view
                        .read_about(mind, *feeling)
                        .into_iter()
                        .map(|(about, _)| FactKey::pair(mind, *feeling, about))
                        .collect();
                    keys.push(FactKey::new(mind, *feeling));
                    for key in keys {
                        if rises.contains_key(&key)
                            || view.read(key).is_none()
                            || self.held(view, key) > 0
                        {
                            continue;
                        }
                        out.push(Proposal::new(
                            self.id(),
                            key,
                            basis,
                            Change::Tombstone,
                            Cause::new("faded"),
                        ));
                    }
                }
            }
        }
        out
    }
}
