//! Decision systems' fact types, the beliefs they read, and the intents they propose (Appendix
//! A, Ruling 14; Amendment A-9).
//!
//! A mind's reads are the information layer's facts and its own — nothing else. The test at the
//! bottom of `lib.rs` holds every system here to that.

use kernel::fact::FactType;

// ---- Owned: what a mind is committed to, and why.

/// How fast a mind walks when it chooses to go somewhere, cm/s. Having one is having a mind.
pub const WALK_SPEED: FactType = FactType::new("mind.walk_speed");

/// A routine the world gives a mind: a fact about a pair — the mind, and where the routine takes
/// it — whose value is `[from, to, 0]`, seconds into the day (a window that wraps past midnight
/// when `from > to`).
pub const ROUTINE: FactType = FactType::new("mind.routine");

/// Where the mind has committed to go (an entity reference): a place, or a thing in a place.
pub const GOAL: FactType = FactType::new("mind.goal");

/// Why: the lead need, [`REASON_WARMTH`] to [`REASON_REPAIR`]. Part of the decision trace; the
/// rest of the needs it meets are in [`PARTS`] (Amendment A-51).
pub const REASON: FactType = FactType::new("mind.goal.reason");

/// How strongly: the decisive score the goal won with. Part of the decision trace.
pub const SCORE: FactType = FactType::new("mind.goal.score");

/// The plan's current step toward the goal: [`STEP_GO`], [`STEP_APPROACH`], or [`STEP_OPEN`].
/// Its provenance tick is when the step was taken.
pub const STEP: FactType = FactType::new("mind.step");

/// The opening the plan's step concerns (an entity reference), when it concerns one.
pub const VIA: FactType = FactType::new("mind.step.via");

/// The thing the mind last arrived at and stands by (an entity reference).
pub const AT: FactType = FactType::new("mind.at");

/// Whether the mind has lain down to rest (Amendment A-10): its own record of the rest it asked
/// its body for, and part of the trace.
pub const RESTING: FactType = FactType::new("mind.resting");

/// A mind's temperament (Amendment A-11): three traits, each in hundredths of a percent, as
/// `[a, b, c]`. How compatible two minds are — 100% less the mean difference of their traits —
/// bounds how fond they can grow of each other.
pub const TEMPERAMENT: FactType = FactType::new("mind.temperament");

/// Whether an outside controller — a player, a recorded model, a test — is directing this entity
/// (Amendment A-14). While true, its own mind stands aside and proposes nothing. Anyone may set it.
pub const DIRECTED: FactType = FactType::new("mind.directed");

/// What the plan's current step acts on (an entity reference): the thing to take or pick from, the
/// thing to put down, the recipe to make (Amendment A-18). A step about something else starts
/// over.
pub const OBJECT: FactType = FactType::new("mind.step.object");

/// What the mind tried to get and could not (Amendment A-18): a fact about a pair — the mind,
/// and the thing — holding the tick it gave up. Until it learns something newer of where the thing
/// is, it does not try again.
pub const GAVE_UP_ON: FactType = FactType::new("mind.gave_up_on");

/// The places the mind found no way to (Amendment A-74): a fact about a pair — the mind, and the
/// place — holding the tick it found none. For a while it leaves be whatever it believes is there.
pub const NO_WAY_TO: FactType = FactType::new("mind.no_way_to");

/// How much seeing a place it has never stood in is worth to a mind (Amendment A-19): its
/// curiosity, a disposition the world declares. Absent: incurious.
pub const CURIOSITY: FactType = FactType::new("mind.curiosity");

/// How much a mind likes a material (Amendment A-19): a fact about a pair — the mind, and the
/// material — holding the worth to it of a thing made of it.
pub const LIKES: FactType = FactType::new("mind.likes");

/// Where a mind keeps what it owns: its home, a place (Amendment A-19).
pub const HOME: FactType = FactType::new("mind.home");

/// A mind's motives (Amendment A-51): how much each kind of need matters to it, a set of
/// `[motive, dial, 0]`, each dial from 0 to 100, ordinary [`ORDINARY`]. A motive not held is
/// ordinary. See `docs/audits/needs-matrix.md` §5.
pub const MOTIVE: FactType = FactType::new("mind.motive");

/// A mind's style (Amendment A-51): how it goes after what it wants, a set of `[style, dial, 0]`,
/// each dial from 0 to 100, ordinary [`ORDINARY`].
pub const STYLE: FactType = FactType::new("mind.style");

/// The parts of the decision trace (Amendment A-51): every need the goal meets and the points it
/// scored, a set of `[reason, points, 0]`. [`REASON`] is the lead; [`SCORE`] the sum, less the way
/// there.
pub const PARTS: FactType = FactType::new("mind.goal.parts");

/// An ordinary dial: a motive weighs its needs at 100%, a style tunes as the world's rule says.
pub const ORDINARY: i64 = 50;

/// Weighs hunger.
pub const MOTIVE_APPETITE: i64 = 1;
/// Weighs warmth and rest.
pub const MOTIVE_COMFORT: i64 = 2;
/// Weighs longing for one bonded.
pub const MOTIVE_ROMANCE: i64 = 3;
/// Weighs belonging (to come).
pub const MOTIVE_SOCIABILITY: i64 = 4;
/// Weighs curiosity.
pub const MOTIVE_CURIOSITY: i64 = 5;
/// Weighs possessions, and security (to come).
pub const MOTIVE_ACQUISITIVENESS: i64 = 6;
/// Weighs habit and upkeep.
pub const MOTIVE_ORDER: i64 = 7;
/// Weighs work, and the want of it (Amendment A-58).
pub const MOTIVE_INDUSTRY: i64 = 8;
/// Weighs safety (Amendment A-57).
pub const MOTIVE_CAUTION: i64 = 9;
/// Weighs standing (to come).
pub const MOTIVE_STATUS: i64 = 10;
/// Weighs power (to come).
pub const MOTIVE_POWER: i64 = 11;
/// Weighs one's code and loyalty (to come).
pub const MOTIVE_HONOR: i64 = 12;
/// Weighs ideals (to come).
pub const MOTIVE_IDEALISM: i64 = 13;
/// Weighs care for one's own (to come).
pub const MOTIVE_KINDNESS: i64 = 14;
/// Weighs care for strangers (to come).
pub const MOTIVE_COMPASSION: i64 = 15;
/// Weighs anger at whom one blames (to come).
pub const MOTIVE_VENGEANCE: i64 = 16;
/// Weighs resisting roles and orders put on one (to come).
pub const MOTIVE_INDEPENDENCE: i64 = 17;

/// Every motive by the name a world package gives it.
pub const MOTIVES: &[(&str, i64)] = &[
    ("appetite", MOTIVE_APPETITE),
    ("comfort", MOTIVE_COMFORT),
    ("romance", MOTIVE_ROMANCE),
    ("sociability", MOTIVE_SOCIABILITY),
    ("curiosity", MOTIVE_CURIOSITY),
    ("acquisitiveness", MOTIVE_ACQUISITIVENESS),
    ("order", MOTIVE_ORDER),
    ("industry", MOTIVE_INDUSTRY),
    ("caution", MOTIVE_CAUTION),
    ("status", MOTIVE_STATUS),
    ("power", MOTIVE_POWER),
    ("honor", MOTIVE_HONOR),
    ("idealism", MOTIVE_IDEALISM),
    ("kindness", MOTIVE_KINDNESS),
    ("compassion", MOTIVE_COMPASSION),
    ("vengeance", MOTIVE_VENGEANCE),
    ("independence", MOTIVE_INDEPENDENCE),
];

/// Tunes commitment: how much better a rival must be than the action in hand.
pub const STYLE_PERSISTENCE: i64 = 1;
/// Tunes how far ahead a mind plans (to come).
pub const STYLE_FORESIGHT: i64 = 2;
/// Tunes whether a mind will deceive (to come).
pub const STYLE_CANDOUR: i64 = 3;
/// Tunes how much danger a mind bears (Amendment A-57).
pub const STYLE_BOLDNESS: i64 = 4;

/// How hot one's anger flares, and how soon it burns out (Amendment A-123).
pub const STYLE_TEMPER: i64 = 5;
/// How readily one lets go of what was done to one.
pub const STYLE_FORGIVENESS: i64 = 6;
/// How long one remembers what people did, how rightly one takes in what one is told, and whether one
/// thinks of what one said one would do.
pub const STYLE_MEMORY: i64 = 7;
/// Whether one can say no: low, one is easily talked into things, and swallows what one has against
/// people; high, one is not, and does not.
pub const STYLE_FIRMNESS: i64 = 8;
/// How much it matters to one that the rules are kept, by oneself and by everyone.
pub const STYLE_LAWFULNESS: i64 = 9;
/// Whether one can keep a thing to oneself.
pub const STYLE_DISCRETION: i64 = 10;
/// How readily one believes what one is told.
pub const STYLE_TRUSTFULNESS: i64 = 11;
/// How bright a view one takes of things, all in all.
pub const STYLE_CHEER: i64 = 12;

/// Every style by the name a world package gives it.
pub const STYLES: &[(&str, i64)] = &[
    ("persistence", STYLE_PERSISTENCE),
    ("foresight", STYLE_FORESIGHT),
    ("candour", STYLE_CANDOUR),
    ("boldness", STYLE_BOLDNESS),
    ("temper", STYLE_TEMPER),
    ("forgiveness", STYLE_FORGIVENESS),
    ("memory", STYLE_MEMORY),
    ("firmness", STYLE_FIRMNESS),
    ("lawfulness", STYLE_LAWFULNESS),
    ("discretion", STYLE_DISCRETION),
    ("trustfulness", STYLE_TRUSTFULNESS),
    ("cheer", STYLE_CHEER),
];

/// Every fact type decision systems own.
pub const OWNED: &[FactType] = &[
    EXILED,
    TOLD,
    STANDING,
    SIDED,
    MEANS,
    MADE_UP,
    SOUNDED_OUT,
    HUSHED,
    AMBITION,
    PAST_AMBITION,
    YEARNING,
    FULFILMENT,
    LEAVING,
    NATURE,
    MOURNED,
    NURSED,
    PACE,
    SWORN,
    JUDGED,
    ASKED,
    ASKED_FOR,
    DUTY,
    LACKS,
    MOTIVE,
    STYLE,
    PARTS,
    OBJECT,
    GAVE_UP_ON,
    NO_WAY_TO,
    CURIOSITY,
    LIKES,
    HOME,
    WALK_SPEED,
    ROUTINE,
    GOAL,
    REASON,
    SCORE,
    STEP,
    VIA,
    AT,
    RESTING,
    TEMPERAMENT,
    DIRECTED,
    ABOUT,
];

/// The goal is warmth: a place remembered warmer than here.
pub const REASON_WARMTH: i64 = 1;
/// The goal is a routine the world gives the mind for this hour.
pub const REASON_ROUTINE: i64 = 2;
/// The goal answers a need that arose — to be with someone, for instance (Amendment A-11).
pub const REASON_NEED: i64 = 3;
/// The goal is a thing to fetch and consume, for a need met by a dose of what it is made of
/// (Amendment A-13).
pub const REASON_DOSE: i64 = 4;
/// The goal is something to eat: food, or a tree that bears it (Amendment A-16).
pub const REASON_HUNGER: i64 = 5;

/// The goal is the mind's work: the job it holds (Amendment A-18).
pub const REASON_WORK: i64 = 6;
/// The goal is a place the mind knows a way to but has never stood in (Amendment A-19).
pub const REASON_CURIOSITY: i64 = 7;
/// The goal is a thing the mind wants: one it owns, to keep at home, or one no one owns, made of
/// something it likes, to claim (Amendment A-19).
pub const REASON_WANT: i64 = 8;
/// The goal is to mend something of the mind's own, or its household's, that is damaged
/// (Amendment A-45).
pub const REASON_REPAIR: i64 = 9;

/// The goal is to be out of danger: away from a fire, or out of a place (Amendment A-57).
pub const REASON_SAFETY: i64 = 10;
/// [`REASON`]: to have someone to talk to (Amendment A-61).
pub const REASON_COMPANY: i64 = 11;
/// [`REASON`]: to look for food, or for someone who knows of any (Amendment A-61).
pub const REASON_FORAGE: i64 = 12;
/// [`REASON`]: to make amends to whom the goal is, about what it took from them if anything
/// (Amendment A-62).
pub const REASON_AMENDS: i64 = 13;
/// [`REASON`]: to have it out with whom the goal is.
pub const REASON_GRIEVANCE: i64 = 14;
/// [`REASON`]: to strike whom the goal is, for what they did.
pub const REASON_REVENGE: i64 = 15;
/// [`REASON`]: to bring whom the goal is what they asked for (Amendment A-63).
pub const REASON_ERRAND: i64 = 16;
/// [`REASON`]: to go along with whom the goal is, who asked it.
pub const REASON_FOLLOW: i64 = 17;
/// [`REASON`]: to strike whom the goal is, because another asked it.
pub const REASON_BIDDING: i64 = 18;
/// [`REASON`]: to bring whom the goal is something to eat.
pub const REASON_KINDNESS: i64 = 19;
/// [`REASON`]: a post nobody holds (Amendment A-65).
pub const REASON_POST: i64 = 20;
/// [`REASON`]: another town, being cast out of one's own (Amendment A-95).
pub const REASON_LEAVING: i64 = 21;
/// [`REASON`]: to strike whom the goal is, who would not pay (Amendment A-96).
pub const REASON_MENACE: i64 = 22;
/// [`REASON`]: keeping someone dead company (Amendment A-102).
pub const REASON_MOURN: i64 = 23;
/// [`REASON`]: a kind word for a friend who is low (Amendment A-103).
pub const REASON_COMFORT: i64 = 24;
/// [`REASON`]: to look after someone who is ill (Amendment A-115).
pub const REASON_NURSE: i64 = 25;
/// [`REASON`]: to see to a child too young to walk (Amendment A-119).
pub const REASON_REAR: i64 = 26;
/// [`REASON`]: one's town is gathered (Amendment A-133).
pub const REASON_GATHER: i64 = 27;
/// [`REASON`]: home, to a town that cast one out and would have one back (Amendment A-139).
pub const REASON_RETURN: i64 = 28;
/// When one last sat with someone dead (Amendment A-102), a tick: of the pair (mind, them).
pub const MOURNED: FactType = FactType::new("mind.mourned");
/// Information: how proud one is.
pub const FELT_PRIDE: FactType = FactType::new("info.self.pride");
/// Information: how one's days have been, from −10,000 to 10,000 (Amendment A-101).
pub const FELT_MOOD: FactType = FactType::new("info.self.mood");
/// Information: how someone seemed when one last had them by, as [`FELT_MOOD`].
pub const SEEMS: FactType = FactType::new("info.belief.seems");
/// Information: how ill someone seemed then (Amendment A-115).
pub const SEEMS_ILL: FactType = FactType::new("info.belief.seems_ill");
/// Information: how ill one feels.
pub const FELT_SICKNESS: FactType = FactType::new("info.self.sickness");
/// Information: how much of one's strength and pace one feels one has (Amendment A-116).
pub const FELT_VIGOUR: FactType = FactType::new("info.self.vigour");
/// Information: how far one is from grown, if at all (Amendment A-117): past 10,000, too young to walk.
pub const FELT_YOUTH: FactType = FactType::new("info.self.youth");
/// Information: the same, of someone one has met; nought, of whom one, being grown, knew as a child.
pub const SEEMS_YOUNG: FactType = FactType::new("info.belief.seems_young");
/// Information: whose child one is (a fact about a pair).
pub const BORN_OF: FactType = FactType::new("info.self.born_of");
/// Living Systems' intent: to look after someone (a fact about a pair).
pub const ACT_TEND: FactType = FactType::new("living.act.tend");
/// When a mind last looked after someone (a fact about a pair).
pub const NURSED: FactType = FactType::new("mind.nursed");
/// How fast one walks with all one's vigour, in centimetres a second (Amendment A-116).
pub const PACE: FactType = FactType::new("mind.pace");
/// Information: what one makes of the kind of person someone is (Amendment A-105).
pub const RESPECT: FactType = FactType::new("info.respect");
/// Information: what one takes someone to be like (Amendment A-125): `[dial, where one thinks it stands,
/// 0]`, each.
pub const IMPRESSION: FactType = FactType::new("info.belief.character");
/// Information: what one makes of someone's word (Amendment A-106).
pub const TRUST: FactType = FactType::new("info.trust");
/// Information: how ashamed one is (Amendment A-107).
pub const FELT_SHAME: FactType = FactType::new("info.self.shame");
/// Information: how one is bound to another (Amendment A-109).
pub const BONDED: FactType = FactType::new("info.self.bond");
/// [`BONDED`]: lovers.
pub const LOVERS: i64 = 1;
/// [`BONDED`]: married.
pub const SPOUSES: i64 = 3;
/// [`BONDED`]: kin.
pub const KIN: i64 = 2;
/// Information: who told one a tale in confidence (Amendment A-108).
pub const CONFIDED: FactType = FactType::new("info.belief.confided");
/// What a mind wants of its life (Amendment A-113): `[what, how much or where, 0]`, of the kinds in
/// [`crate::ambition`].
pub const AMBITION: FactType = FactType::new("mind.ambition");
/// What it wanted before that: had, or given up.
pub const PAST_AMBITION: FactType = FactType::new("mind.past_ambition");
/// How much it wants it: a level, rising for as long as it has not got it.
pub const YEARNING: FactType = FactType::new("mind.yearning");
/// How content it is still to have got what it wanted: a level, falling.
pub const FULFILMENT: FactType = FactType::new("mind.fulfilment");
/// The town a mind is leaving for good (Amendment A-114).
pub const LEAVING: FactType = FactType::new("mind.leaving");
/// Society's intent: to be of one's town no longer.
pub const ACT_LEAVE_TOWN: FactType = FactType::new("society.act.leave_town");
/// What a mind was like before what happened to it (Amendment A-112): a set of `[dial, value, 0]`, a
/// dial of its style being a hundred more.
pub const NATURE: FactType = FactType::new("mind.nature");
/// Whom one has offered to keep a tale quiet for, for money (Amendment A-108): of the pair (mind,
/// tale).
pub const HUSHED: FactType = FactType::new("mind.hushed");

/// A need met by its object's presence (Living Systems' mechanism code, Amendment A-11).
pub const MET_BY_PRESENCE: i64 = 1;
/// A need met by a dose of its object (Living Systems' mechanism code, Amendment A-13).
pub const MET_BY_DOSE: i64 = 2;

/// Travelling toward the goal.
pub const STEP_GO: i64 = 0;
/// Walking to an opening on the way, to open it.
pub const STEP_APPROACH: i64 = 1;
/// Opening it.
pub const STEP_OPEN: i64 = 2;
/// Walking up to a thing, in its place, to take it (Amendment A-13).
pub const STEP_FETCH: i64 = 3;
/// Taking it.
pub const STEP_TAKE: i64 = 4;
/// Consuming it.
pub const STEP_CONSUME: i64 = 5;
/// Picking from a deposit — a tree (Amendment A-16).
pub const STEP_PICK: i64 = 6;
/// Putting something down where the mind stands — in a store (Amendment A-18).
pub const STEP_DROP: i64 = 7;
/// Making a recipe at its workplace (Amendment A-18).
pub const STEP_MAKE: i64 = 8;
/// Claiming a thing no one owns (Amendment A-19).
pub const STEP_CLAIM: i64 = 9;
/// Digging the ground where the mind stands (Amendment A-45).
pub const STEP_DIG: i64 = 10;
/// Mending a thing (Amendment A-45).
pub const STEP_MEND: i64 = 11;
/// Working a node until enough lies loose to take (Amendment A-49).
pub const STEP_WORK: i64 = 12;
/// Backing away from what burns one (Amendment A-57).
pub const STEP_BACK_OFF: i64 = 13;
/// [`STEP`]: strike someone (Amendment A-62).
pub const STEP_STRIKE: i64 = 14;

/// What a consuming goal is for: the substance a craving wants (an entity reference). Absent for
/// hunger, which any food meets.
pub const ABOUT: FactType = FactType::new("mind.goal.about");

// ---- Read: the information layer's beliefs, by their published ids (never imported).

/// Where the mind believes something is (a fact about a pair).
pub const BELIEF_PLACE_OF: FactType = FactType::new("info.belief.place_of");
/// How hungry the mind feels (Amendment A-16).
pub const FELT_HUNGER: FactType = FactType::new("info.self.hunger");
/// How much the mind believes a material feeds (a fact about a pair).
pub const BELIEF_NUTRITION: FactType = FactType::new("info.belief.nutrition");
/// What the mind believes a deposit yields (a fact about a pair).
pub const BELIEF_YIELDS: FactType = FactType::new("info.belief.yields");
/// How many units the mind believes a deposit holds (a fact about a pair).
pub const BELIEF_STOCK: FactType = FactType::new("info.belief.stock");
/// What the mind believes a thing is made of (a fact about a pair; a set of materials).
pub const BELIEF_MADE_OF: FactType = FactType::new("info.belief.made_of");
/// Where the mind believes an opening leads (a fact about a pair).
pub const BELIEF_LEADS_TO: FactType = FactType::new("info.belief.leads_to");
/// Where the mind believes an opening, or a place, lies within the place that holds it (Amendment
/// A-70; a fact about a pair).
pub const BELIEF_LIES_AT: FactType = FactType::new("info.belief.lies_at");
/// How warm the mind found a place (a fact about a pair).
pub const BELIEF_WARMTH_OF: FactType = FactType::new("info.belief.warmth_of");
/// How warm the mind's body feels.
pub const FELT_BODY_HEAT: FactType = FactType::new("info.self.body_heat");
/// How tired the mind feels (Amendment A-10).
pub const FELT_FATIGUE: FactType = FactType::new("info.self.fatigue");
/// How well the mind feels; zero is dead (Amendment A-10).
pub const FELT_HEALTH: FactType = FactType::new("info.self.health");
/// How strongly the mind feels a need that arose, about its object (a fact about a pair).
pub const FELT_NEED: FactType = FactType::new("info.self.need");
/// How that need is met, as the mind knows it — [`MET_BY_PRESENCE`] or [`MET_BY_DOSE`] (a fact
/// about a pair).
pub const FELT_NEED_MET_BY: FactType = FactType::new("info.self.need_met_by");
/// How lonely the mind feels (Amendment A-61): a level.
pub const FELT_LONELINESS: FactType = FactType::new("info.self.loneliness");
/// How angry it feels with someone (Amendment A-60): a level, as the rest are.
pub const FELT_FEAR: FactType = FactType::new("info.self.fear");
/// How angry the mind feels with someone (Amendment A-60).
pub const FELT_ANGER: FactType = FactType::new("info.self.anger");
/// How grateful it feels to someone.
pub const FELT_GRATITUDE: FactType = FactType::new("info.self.gratitude");
/// How guilty it feels over someone.
pub const FELT_GUILT: FactType = FactType::new("info.self.guilt");
/// How it grieves for someone.
pub const FELT_GRIEF: FactType = FactType::new("info.self.grief");
/// Who could hear it, were it to speak (Amendment A-61).
pub const IN_EARSHOT: FactType = FactType::new("info.in_earshot");
/// What a mind sees now — **Information's**: whoever it longs for is with it only if it can see or
/// hear them (Amendment A-68).
pub const IN_SIGHT: FactType = FactType::new("info.in_sight");
/// The last thing someone said to it.
pub const HEARD: FactType = FactType::new("info.heard");
/// How fond it is of someone (Amendment A-11).
pub const AFFECTION: FactType = FactType::new("info.affection");
/// A tale it believes (Amendment A-59).
pub const TALE: FactType = FactType::new("info.belief.tale");
/// What a tale says was done.
pub const TALE_KIND: FactType = FactType::new("info.tale.kind");
/// Who did it, in a tale.
pub const TALE_BY: FactType = FactType::new("info.tale.by");
/// To whom, in a tale.
pub const TALE_TO: FactType = FactType::new("info.tale.to");
/// Information: with or to what thing (Amendment A-59).
pub const TALE_OF: FactType = FactType::new("info.tale.of");
/// [`TALE_KIND`]: took what is another's.
pub const TALE_TOOK: i64 = 1;
/// When what a tale tells of was done, in milliseconds — **Information's**.
pub const TALE_WHEN: FactType = FactType::new("info.tale.when");
/// [`TALE_KIND`]: struck another.
pub const TALE_STRUCK: i64 = 3;
/// [`TALE_KIND`]: set fire to what is another's.
pub const TALE_BURNED: i64 = 5;
/// [`TALE_KIND`]: broke what is another's.
pub const TALE_BROKE: i64 = 6;
/// [`TALE_KIND`]: gave another something.
pub const TALE_GAVE: i64 = 2;
/// [`TALE_KIND`]: mended what is another's.
pub const TALE_MENDED: i64 = 4;
/// The kinds of tale that are of a wrong: taking, striking, burning, breaking, killing.
pub const WRONGS: &[i64] = &[1, 3, 5, 6, 7, 15, 16, 23, 25, 26, 29, 35];
/// The kinds of tale that are of no wrong, but may be held against whoever did it by whom it was done to
/// (Amendment A-127): sentencing them, having what they wanted, insulting, threatening, turning down or
/// leaving them.
pub const SLIGHTS: &[i64] = &[13, 14, 17, 18, 20, 21, 22, 31, 34, 38];
/// [`TALE_KIND`]: insulted (Amendment A-82).
pub const TALE_INSULTED: i64 = 18;
/// [`TALE_KIND`]: threatened (Amendment A-91).
pub const TALE_THREATENED: i64 = 22;
/// [`TALE_KIND`]: lied about them (Amendment A-92).
pub const TALE_LIED: i64 = 23;
/// [`TALE_KIND`]: demanded money of them with threats (Amendment A-96).
pub const TALE_EXTORTED: i64 = 25;
/// [`TALE_KIND`]: plotted against them, who head the town (Amendment A-98).
pub const TALE_PLOTTED: i64 = 26;
/// A tale of a word kept — Information's.
pub const TALE_KEPT: i64 = 28;
/// A tale of someone looked after when they were ill — Information's.
pub const TALE_TENDED: i64 = 36;
/// [`TALE_KIND`]: said a word of comfort to them (Amendment A-103).
pub const TALE_COMFORTED: i64 = 27;
/// [`TALE_KIND`]: refused what was asked (Amendment A-63).
pub const TALE_REFUSED: i64 = 12;
/// [`TALE_KIND`]: spoke up for someone (Amendment A-83).
pub const TALE_PLEADED: i64 = 19;
/// [`TALE_KIND`]: killed.
pub const TALE_KILLED: i64 = 7;
/// [`TALE_KIND`]: died.
pub const TALE_DIED: i64 = 8;
/// [`TALE_KIND`]s from the first of these to the last are words said, and sentences passed.
pub const TALE_REPROACHED: i64 = 9;
/// [`TALE_KIND`]: cast out.
pub const TALE_BANISHED: i64 = 14;
/// [`TALE_KIND`]: fined, as the head of a town (Amendment A-67).
pub const TALE_FINED: i64 = 13;
/// [`TALE_KIND`]: stood up against the head of the town (Amendment A-130).
pub const TALE_ROSE: i64 = 38;
/// [`TALE_KIND`]: heard them out (Amendment A-131).
pub const TALE_HEARD_OUT: i64 = 40;
/// [`TALE_KIND`]: told them it was someone else's doing (Amendment A-131).
pub const TALE_BLAMED: i64 = 41;
/// The intent to say something (Amendment A-61).
pub const ACT_SAY: FactType = FactType::new("info.act.say");
/// To whom.
pub const ACT_SAY_TO: FactType = FactType::new("info.act.say_to");
/// Of what.
pub const ACT_SAY_OF: FactType = FactType::new("info.act.say_of");
/// On whom a tale is laid.
pub const ACT_SAY_AS: FactType = FactType::new("info.act.say_as");
/// [`ACT_SAY`]: passes the time.
pub const SAY_GREET: i64 = 1;
/// [`ACT_SAY`]: tells a tale.
pub const SAY_TELL: i64 = 2;
/// [`ACT_SAY`]: says where a thing is.
pub const SAY_WHERE: i64 = 3;
/// [`ACT_SAY`]: is hungry, and asks where there is food.
pub const SAY_HUNGRY: i64 = 4;
/// [`ACT_SAY`]: reproaches them with a tale of what they did (Amendment A-62).
pub const SAY_REPROACH: i64 = 5;
/// [`ACT_SAY`]: is sorry for what a tale says one did to them.
pub const SAY_SORRY: i64 = 6;
/// [`ACT_SAY`]: thanks them for what a tale says they did.
pub const SAY_THANKS: i64 = 7;
/// [`ACT_SAY`]: asks them to bring one something (Amendment A-63).
pub const SAY_BRING: i64 = 8;
/// [`ACT_SAY`]: asks them to come along.
pub const SAY_FOLLOW: i64 = 9;
/// [`ACT_SAY`]: asks them to strike someone.
pub const SAY_STRIKE: i64 = 10;
/// [`ACT_SAY`]: asks nothing more of them.
pub const SAY_STOP: i64 = 11;
/// [`ACT_SAY`]: will not do what they asked.
pub const SAY_REFUSE: i64 = 12;
/// [`ACT_SAY`]: will do what they asked.
pub const SAY_AGREE: i64 = 13;
/// [`ACT_SAY`]: insults them (Amendment A-82).
pub const SAY_INSULT: i64 = 14;
/// [`ACT_SAY`]: threatens them (Amendment A-91).
pub const SAY_THREATEN: i64 = 17;
/// [`ACT_SAY`]: demands money of them with threats (Amendment A-96).
pub const SAY_DEMAND: i64 = 18;
/// [`ACT_SAY`]: tells of a blow that nobody struck (Amendment A-97).
pub const SAY_SLANDER: i64 = 19;
/// [`ACT_SAY`]: asks them to help be rid of the head of the town (Amendment A-98).
pub const SAY_PLOT: i64 = 20;
/// [`ACT_SAY`]: comforts them (Amendment A-103).
pub const SAY_COMFORT: i64 = 21;
/// [`ACT_SAY`]: tells them in confidence of what one did (Amendment A-108).
pub const SAY_CONFIDE: i64 = 22;
/// [`ACT_SAY`]: tells them one loves them (Amendment A-109).
pub const SAY_CONFESS: i64 = 23;
/// [`ACT_SAY`]: asks them to marry one (Amendment A-110).
pub const SAY_PROPOSE: i64 = 24;
/// [`ACT_SAY`]: is sweet to them (Amendment A-109).
pub const SAY_ENDEAR: i64 = 25;
/// [`ACT_SAY`]: tells them it is over (Amendment A-111).
pub const SAY_PART: i64 = 26;
/// [`ACT_SAY`]: makes them a present of some coin (Amendment A-131).
pub const SAY_FAVOUR: i64 = 27;
/// [`ACT_SAY`]: hears them out.
pub const SAY_HEAR_OUT: i64 = 28;
/// [`ACT_SAY`]: says it was someone else's doing.
pub const SAY_BLAME: i64 = 29;
/// How one stands to the head of one's town (Amendment A-128): a fact about the pair (mind, head), `[how
/// far for them, or below nought against; what grudge one bears them; what being used to them counts
/// for]`.
pub const STANDING: FactType = FactType::new("mind.standing");
/// With whom one has come out in a rising (Amendment A-130).
pub const SIDED: FactType = FactType::new("mind.sided");
/// How one who heads a town goes about staying its head (Amendment A-131): one of the means in
/// [`crate::politics`].
pub const MEANS: FactType = FactType::new("mind.means");
/// Information: how one's town is governed (Amendment A-129): `[the way it comes by its head, for how
/// many days, how many sit with them]`.
pub const TOWN_GOVERNMENT: FactType = FactType::new("info.self.town_government");
/// Information: by what right its head has it, since what tick, and since what tick they have headed it.
pub const TOWN_TERM: FactType = FactType::new("info.self.town_term");
/// Information: how many grown people it has (Amendment A-130).
pub const TOWN_PEOPLE: FactType = FactType::new("info.self.town_people");
/// Information: who has risen against its head, and how many stand with either.
pub const TOWN_RISING: FactType = FactType::new("info.self.town_rising");
/// That one's town is gathered, what for, and about whom (Amendment A-133): `[kind, whom, whom else]`.
pub const TOWN_GATHERING: FactType = FactType::new("info.self.town_gathering");
/// Where one's town comes together (Amendment A-133).
pub const TOWN_GATHERS_AT: FactType = FactType::new("info.self.town_gathers_at");
/// Whom one's town mourns (Amendment A-134).
pub const TOWN_MOURNS: FactType = FactType::new("info.self.town_mourns");
/// What one's town knows someone for, for them or against (Amendment A-136): of oneself too.
pub const NAME: FactType = FactType::new("info.belief.name");
/// What one holds is done, and is not (Amendment A-134): a set of `[deed, occasion, how strongly]`.
pub const KEEPS: FactType = FactType::new("info.self.keeps");
/// That someone is not of the town they are in (Amendment A-134).
pub const SEEMS_GUEST: FactType = FactType::new("info.belief.seems_guest");
/// Information: the town on whose council one sits (Amendment A-129).
pub const FELT_SEAT: FactType = FactType::new("info.self.seat");
/// Society: call on one's town to be rid of its head, who is named (Amendment A-130).
pub const ACT_RISE: FactType = FactType::new("society.act.rise");
/// Society: stand with them, in a rising.
pub const ACT_SIDE: FactType = FactType::new("society.act.side");
/// Society: be head of one's town no longer.
pub const ACT_YIELD: FactType = FactType::new("society.act.yield");
/// Society: whom one would have at the head of one's town (Amendment A-129).
pub const ACT_VOTE: FactType = FactType::new("society.act.vote");
/// Society: how one would have the town one heads governed (Amendment A-132).
pub const ACT_GOVERN: FactType = FactType::new("society.act.govern");
/// [`TALE_KIND`]: turned them down (Amendment A-109).
pub const TALE_SPURNED: i64 = 31;
/// [`TALE_KIND`]: courted them.
pub const TALE_COURTED: i64 = 32;
/// [`TALE_KIND`]: married them (Amendment A-110).
pub const TALE_MARRIED: i64 = 33;
/// [`TALE_KIND`]: bore them (Amendment A-118).
pub const TALE_BORE: i64 = 37;
/// [`TALE_KIND`]: left them (Amendment A-111).
pub const TALE_LEFT: i64 = 34;
/// [`TALE_KIND`]: was unfaithful to them.
pub const TALE_UNFAITHFUL: i64 = 35;
/// [`TALE_KIND`]: told what they had said in confidence (Amendment A-108).
pub const TALE_BETRAYED: i64 = 29;
/// Of whom one has made something up (Amendment A-97): a fact about the pair (mind, whom), whoever it
/// was said to be done to.
pub const MADE_UP: FactType = FactType::new("mind.made_up");
/// Whom one has asked into a plot (Amendment A-98): a fact about the pair (mind, whom), and against whom.
pub const SOUNDED_OUT: FactType = FactType::new("mind.sounded_out");
/// With whom one is in a plot against the head of one's town: a fact about the pair (mind, head). The
/// one whose plot it is, is in it with themself.
pub const SWORN: FactType = FactType::new("mind.sworn");
/// Information: how much coin one has on one (Amendment A-96).
pub const FELT_PURSE: FactType = FactType::new("info.self.purse");
/// Information: who heads one's town, if someone else does (Amendment A-98).
pub const TOWN_HEAD: FactType = FactType::new("info.self.town_head");
/// Economy: how much one gives whoever [`ACT_PAY`] names (Amendment A-96).
pub const ACT_PAY_MUCH: FactType = FactType::new("economy.act.pay_much");
/// [`ACT_SAY`]: speaks up for someone they are angry with (Amendment A-83).
pub const SAY_PLEAD: i64 = 15;
/// [`ACT_SAY`]: would, but does not know how (Amendment A-81).
pub const SAY_CANNOT: i64 = 16;
/// Whom a mind has told a tale (Amendment A-61): a fact about the pair (mind, tale), a set.
pub const TOLD: FactType = FactType::new("mind.told");
/// Whom a mind last asked where there is food, and by its tick when (Amendment A-61).
pub const ASKED: FactType = FactType::new("mind.asked");
/// Whom the mind last asked for something, by what it asked for (Amendment A-63).
pub const ASKED_FOR: FactType = FactType::new("mind.asked_for");
/// What another asked of the mind, by who asked (Amendment A-63): `[what is asked, of what, how much
/// it thinks of them]`, the last nought if it refused.
pub const DUTY: FactType = FactType::new("mind.duty");
/// The material the mind's work waits for (Amendment A-63).
pub const LACKS: FactType = FactType::new("mind.lacks");
/// How restless the mind feels for want of its craft (Amendment A-58): a level.
pub const FELT_RESTLESSNESS: FactType = FactType::new("info.self.restlessness");
/// How hot a fire feels on the mind's body (Amendment A-57).
pub const FELT_HEAT: FactType = FactType::new("info.self.heat");
/// The fire the mind feels burning it most.
pub const FELT_HEAT_FROM: FactType = FactType::new("info.self.heat_from");
/// How dangerous the mind believes a place is (a fact about a pair).
pub const BELIEF_PERIL_OF: FactType = FactType::new("info.belief.peril_of");
/// Where the mind knows it is trying to go.
pub const GOING_TO: FactType = FactType::new("info.self.going_to");
/// Whether the mind knows its way is blocked.
pub const BLOCKED: FactType = FactType::new("info.self.blocked");
/// What the mind last could not do.
pub const REFUSED: FactType = FactType::new("info.self.refused");
/// Whom the mind believes owns a thing (a fact about a pair; Amendment A-19).
pub const BELIEF_OWNER: FactType = FactType::new("info.belief.owner");
/// The job the mind holds (Amendment A-18).
pub const WORK_ROLE: FactType = FactType::new("info.self.work.role");
/// The material its work carries.
pub const WORK_CARRIES: FactType = FactType::new("info.self.work.carries");
/// The recipe its work makes.
pub const WORK_MAKES: FactType = FactType::new("info.self.work.makes");
/// Where its work gets its goods.
pub const WORK_FROM: FactType = FactType::new("info.self.work.from");
/// The store its work keeps.
pub const WORK_TO: FactType = FactType::new("info.self.work.to");
/// How many goods its work keeps in the store.
pub const WORK_KEEP: FactType = FactType::new("info.self.work.keep");
/// Its working hours, seconds into the day `[from, to, 0]`.
pub const WORK_HOURS: FactType = FactType::new("info.self.work.hours");
/// What the mind believes a recipe needs: a set of `[material id, how many, 0]` (a fact about a
/// pair).
pub const BELIEF_RECIPE_NEEDS: FactType = FactType::new("info.belief.recipe.needs");
/// What the mind believes a recipe makes (a fact about a pair).
pub const BELIEF_RECIPE_MAKES: FactType = FactType::new("info.belief.recipe.makes");
/// Where the mind believes a recipe is made (a fact about a pair).
pub const BELIEF_RECIPE_AT: FactType = FactType::new("info.belief.recipe.at");

// ---- Written: Physical Reality's intents, open to every decider (Ruling 13).

/// Where to travel.
pub const TRAVEL_TO: FactType = FactType::new("physical.travel.to");
/// How fast.
pub const TRAVEL_SPEED: FactType = FactType::new("physical.travel.speed");
/// How far to stand clear of what one travels to, instead of beside it (Amendment A-57).
pub const TRAVEL_CLEAR: FactType = FactType::new("physical.travel.clear");
/// What to open.
pub const ACT_OPEN: FactType = FactType::new("physical.act.open");
/// What to take hold of (Appendix A, Ruling 16).
pub const ACT_TAKE: FactType = FactType::new("physical.act.take");
/// What to consume.
pub const ACT_CONSUME: FactType = FactType::new("physical.act.consume");
/// What to pick from (Amendment A-15).
pub const ACT_PICK: FactType = FactType::new("physical.act.pick");
/// How many units to bring to hand from a deposit, at most — **Physical Reality's** intent
/// (Amendment A-48).
pub const ACT_PICK_UP_TO: FactType = FactType::new("physical.act.pick_up_to");
/// What node to work — **Physical Reality's** intent, standing until cleared (Amendment A-49).
pub const ACT_WORK: FactType = FactType::new("physical.act.work");
/// What to put down (Appendix A, Ruling 16).
pub const ACT_DROP: FactType = FactType::new("physical.act.drop");
/// Physical: what to put it into, or whose hands (Amendments A-50, A-59).
pub const ACT_DROP_INTO: FactType = FactType::new("physical.act.drop_into");
/// Economy: pay the store one takes from, or this person (Amendment A-64).
pub const ACT_PAY: FactType = FactType::new("economy.act.pay");
/// Society: take up this job (Amendment A-65).
pub const ACT_TAKE_POST: FactType = FactType::new("society.act.take_post");
/// Society: judge someone of one's town (Amendment A-67).
pub const ACT_JUDGE: FactType = FactType::new("society.act.judge");
/// Information: the town one is the head of (Amendment A-67).
pub const FELT_HEADS: FactType = FactType::new("info.self.heads");
/// That a head has judged a deed (Amendment A-67): a fact about the pair (mind, tale).
pub const JUDGED: FactType = FactType::new("mind.judged");
/// Information: a post one believes nobody holds, and the store it is worked for (Amendment A-65).
pub const OPEN_POST: FactType = FactType::new("info.belief.open_post");
/// Information: that one has been cast out of a town (Amendment A-95), of the pair (mind, town).
pub const CAST_OUT: FactType = FactType::new("info.self.cast_out");
/// Information: that a town that cast one out would have one back (Amendment A-139), of the pair (mind,
/// town).
pub const LET_BACK: FactType = FactType::new("info.self.let_back");
/// What one makes of having been cast out, till one has it behind one (Amendment A-137): `[how one takes
/// it, by whom, whom one wronged, if one did]`; as [`crate::road`] has it.
pub const EXILED: FactType = FactType::new("mind.exiled");
/// Information: another town one could go to, of the pair (mind, town).
pub const REFUGE: FactType = FactType::new("info.belief.refuge");
/// Information: the town one belongs to (Amendment A-64).
pub const FELT_TOWN: FactType = FactType::new("info.self.town");
/// Information: how much coin one has to spend (Amendment A-64).
pub const FELT_COIN: FactType = FactType::new("info.self.coin");
/// Information: the household one belongs to (Amendment A-64).
pub const FELT_HOUSEHOLD: FactType = FactType::new("info.self.household");
/// Physical: strike this.
pub const ACT_STRIKE: FactType = FactType::new("physical.act.strike");
/// What recipe to make — **Economy's** intent (Appendix A, Ruling 17).
pub const ACT_MAKE: FactType = FactType::new("economy.act.make");
/// What to claim — **Economy's** intent (Appendix A, Ruling 18).
pub const ACT_CLAIM: FactType = FactType::new("economy.act.claim");
/// To lie down and rest — **Living Systems'** intent (Appendix A, Ruling 15).
pub const REST: FactType = FactType::new("living.act.rest");
/// To dig the ground where one stands — **Physical Reality's** intent (Amendment A-42).
pub const ACT_DIG: FactType = FactType::new("physical.act.dig");
/// What to mend — **Physical Reality's** intent (Amendment A-31).
pub const ACT_MEND: FactType = FactType::new("physical.act.mend");

/// How hard the mind believes a material is (a fact about a pair; Amendment A-45).
pub const BELIEF_HARDNESS: FactType = FactType::new("info.belief.hardness");
/// Whether the mind believes a place is walled (a fact about a pair).
pub const BELIEF_WALLED: FactType = FactType::new("info.belief.walled");
/// What the mind believes a place's ground is made of (a fact about a pair).
pub const BELIEF_GROUND: FactType = FactType::new("info.belief.ground");
/// How whole the mind believes a thing is (a fact about a pair); absent, whole.
pub const BELIEF_INTEGRITY: FactType = FactType::new("info.belief.integrity");
/// Whether the mind believes a thing is a fixture, not a piece to carry off (a fact about a
/// pair).
pub const BELIEF_FIXTURE: FactType = FactType::new("info.belief.fixture");
/// How many units the mind believes lie loose at a node; present, it knows the deposit for a
/// node (a fact about a pair; Amendment A-49).
pub const BELIEF_LOOSE: FactType = FactType::new("info.belief.loose");
/// How good a tool the mind believes a material makes (a fact about a pair; Amendment A-49).
pub const BELIEF_TOOL_QUALITY: FactType = FactType::new("info.belief.tool_quality");
/// What the mind believes a store holds: a set of `[material, whole units, 0]` (a fact about a
/// pair; Amendment A-50).
pub const BELIEF_HELD: FactType = FactType::new("info.belief.held");
/// Which material a pick at a store is to take — **Physical Reality's** intent (Amendment A-50).
pub const ACT_PICK_OF: FactType = FactType::new("physical.act.pick_of");
