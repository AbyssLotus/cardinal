//! The sentences (Amendment A-56): for each kind of event — a fact, and the cause it changed for —
//! what to say of it, and how much it weighs.
//!
//! In a sentence, `{s}` is whom or what the fact is of; `{a}` the second of a pair; `{v}` whom or
//! what it came to name; `{m}` a length in metres. No one's sex is a fact of the world, so
//! no sentence says it.

/// How much an event weighs in the telling.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Weight {
    /// Said only to explain something else.
    Reason,
    /// Everyday: getting up, eating, going to work.
    Everyday,
    /// Worth telling.
    Telling,
    /// What a town remembers: a death, a love, a fire.
    Great,
}

/// What to say of one kind of event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Line {
    /// The fact that changes.
    pub fact: &'static str,
    /// The cause it changes for; empty for any not listed.
    pub cause: &'static str,
    /// The sentence.
    pub say: &'static str,
    /// Its weight.
    pub weight: Weight,
    /// Something that goes on: told when it begins, and not again until a day has gone by without
    /// it.
    pub once: bool,
    /// Held both ways: told of one of the two.
    pub mutual: bool,
}

const fn line(weight: Weight, fact: &'static str, cause: &'static str, say: &'static str) -> Line {
    Line {
        fact,
        cause,
        say,
        weight,
        once: false,
        mutual: false,
    }
}

const fn once(line: Line) -> Line {
    Line { once: true, ..line }
}

const fn mutual(line: Line) -> Line {
    Line {
        mutual: true,
        ..line
    }
}

use Weight::{Everyday, Great, Reason, Telling};

const HEALTH: &str = "living.vital.health";
const SICKNESS: &str = "living.vital.sickness";
const PLACE: &str = "physical.space.contained_in";
const GOAL: &str = "mind.goal";
const INTEGRITY: &str = "physical.body.integrity";
const BURNING: &str = "physical.fire.burning";
const BROKEN: &str = "physical.body.broken";

/// What was done, by the kind of a tale (Amendment A-59): `{by}` whom, to `{to}`, or to something of
/// theirs.
pub const DEEDS: &[(i64, &str)] = &[
    (1, "{by} took {theirs}"),
    (2, "{by} gave something to {to}"),
    (3, "{by} struck {to}"),
    (4, "{by} mended {theirs}"),
    (5, "{by} set fire to {theirs}"),
    (6, "{by} struck at {theirs}"),
    (7, "{by} killed {to}"),
    (8, "{to} was dead"),
    (9, "{by} reproached {to}"),
    (10, "{by} told {to} they were sorry"),
    (11, "{by} thanked {to}"),
    (12, "{by} refused {to}"),
    (13, "{by} fined {to}"),
    (14, "{by} cast {to} out"),
    (15, "{by} broke their word to {to}"),
    (16, "{by} had the love {to} longed for"),
    (17, "{by} had the place {to} wanted"),
    (18, "{by} insulted {to}"),
    (19, "{by} spoke up to {to} for someone"),
    (20, "{by} came into what {to} had hoped for"),
    (21, "{by} has so much more than {to}"),
    (22, "{by} threatened {to}"),
    (23, "{by} lied about {to}"),
    (24, "{by} had done {to} no wrong after all"),
    (25, "{by} demanded money of {to}, or else"),
    (26, "{by} plotted against {to}"),
    (27, "{by} comforted {to}"),
    (28, "{by} kept their word to {to}"),
    (29, "{by} told what {to} had said in confidence"),
    (30, "{by} told {to} something in confidence"),
    (31, "{by} turned {to} down"),
    (32, "{by} was courting {to}"),
    (33, "{by} married {to}"),
    (34, "{by} left {to}"),
    (35, "{by} was unfaithful to {to}"),
    (36, "{by} looked after {to} when they were ill"),
    (37, "{by} had a child, {to}"),
    (38, "{by} rose against {to}"),
    (39, "{by} stood by {to}"),
    (40, "{by} heard {to} out"),
    (41, "{by} told {to} it was all someone else's doing"),
];

/// Every sentence.
pub const LINES: &[Line] = &[
    // Bodies.
    line(Great, HEALTH, "died_of_burns", "{s} died in the fire"),
    line(
        Great,
        HEALTH,
        "died_of_illness",
        "{s} died of their illness",
    ),
    line(Reason, HEALTH, "ill", "{s} was gravely ill"),
    line(Great, HEALTH, "died_of_age", "{s} died of old age"),
    line(Great, "living.birth", "born", "{s} was born to {v}"),
    line(
        Great,
        "living.vital.expecting",
        "expects_a_child",
        "{s} was expecting a child",
    ),
    line(
        Great,
        "living.vital.youth",
        "came_of_age",
        "{s} came of age",
    ),
    line(
        Telling,
        "living.vital.infant",
        "found_their_feet",
        "{s} took their first steps",
    ),
    line(Great, "society.household", "taken_in", "{s} was taken in"),
    line(Telling, SICKNESS, "fell_ill", "{s} fell ill"),
    line(Telling, SICKNESS, "caught_it", "{s} fell ill too"),
    line(Telling, SICKNESS, "well_again", "{s} was well again"),
    line(
        Great,
        "living.vital.injury",
        "never_came_right",
        "{s} was never quite whole again",
    ),
    line(Great, HEALTH, "died_of_blows", "{s} was beaten to death"),
    line(Reason, HEALTH, "blows", "{s} was hurt"),
    line(Reason, "physical.body.blow", "", "{s} was struck"),
    // What people do to one another (Amendment A-59).
    line(Telling, "info.tale.kind", "", "{s}"),
    line(
        Telling,
        "info.tale.kind",
        "made_up",
        "it was put about, falsely, that {s}",
    ),
    line(
        Telling,
        "info.tale.kind",
        "misheard",
        "word went round, wrongly, that {s}",
    ),
    once(line(
        Telling,
        "living.feeling.anger",
        "came_to_know",
        "{s} was angry with {a}",
    )),
    once(line(
        Telling,
        "living.feeling.fear",
        "came_to_know",
        "{s} was afraid of {a}",
    )),
    once(line(
        Telling,
        "living.feeling.gratitude",
        "came_to_know",
        "{s} was grateful to {a}",
    )),
    once(line(
        Telling,
        "living.feeling.guilt",
        "came_to_know",
        "{s} felt guilty about {a}",
    )),
    once(line(
        Telling,
        "living.feeling.grief",
        "came_to_know",
        "{s} grieved for {a}",
    )),
    line(Telling, "info.belief.tale", "told", "{s} heard that {a}"),
    line(Reason, "info.act.say", "", "{s} spoke"),
    once(line(
        Everyday,
        GOAL,
        "lonely",
        "{s} went looking for company at {v}",
    )),
    once(line(
        Telling,
        "mind.asked",
        "speaks",
        "{s} asked {v} where there was food",
    )),
    once(line(
        Telling,
        GOAL,
        "foraging",
        "{s} went looking for something to eat",
    )),
    once(line(
        Telling,
        GOAL,
        "giving_back",
        "{s} set out to give {v} back what they took",
    )),
    once(line(
        Telling,
        GOAL,
        "sorry",
        "{s} set out to tell {v} they were sorry",
    )),
    once(line(
        Telling,
        GOAL,
        "aggrieved",
        "{s} went to have it out with {v}",
    )),
    line(Great, GOAL, "vengeful", "{s} went after {v}"),
    line(
        Great,
        GOAL,
        "menacing",
        "{s} went after {v}, who would not pay",
    ),
    once(line(
        Telling,
        "living.feeling.shame",
        "came_to_know",
        "{s} was ashamed",
    )),
    once(line(
        Telling,
        GOAL,
        "comforting",
        "{s} went to {v}, who was low, with a kind word",
    )),
    once(line(
        Telling,
        GOAL,
        "nursing",
        "{s} went to look after {v}, who was ill",
    )),
    once(line(
        Telling,
        "mind.mourned",
        "keeps_vigil",
        "{s} sat with {a}, who was dead",
    )),
    line(
        Telling,
        "mind.duty",
        "paid_up",
        "{s} was afraid, and paid {a}",
    ),
    // Cast out, and coming to belong (Amendment A-95).
    once(line(Great, GOAL, "leaving", "{s} left for {v}")),
    line(
        Great,
        "society.member_of",
        "settled",
        "{s} came to be one of {v}",
    ),
    line(
        Everyday,
        "mind.asked_for",
        "speaks",
        "{s} asked {v} for {a}",
    ),
    once(line(
        Telling,
        "mind.duty",
        "agreed",
        "{s} agreed to do as {a} asked",
    )),
    line(
        Telling,
        "mind.duty",
        "refused",
        "{s} would not do as {a} asked",
    ),
    line(
        Everyday,
        "mind.duty",
        "cannot",
        "{s} did not know how to do as {a} asked",
    ),
    once(line(
        Telling,
        GOAL,
        "errand",
        "{s} set out to bring {v} what they asked for",
    )),
    once(line(Telling, GOAL, "following", "{s} went along with {v}")),
    line(
        Great,
        GOAL,
        "bidden",
        "{s} went after {v}, as they were asked",
    ),
    once(line(
        Telling,
        GOAL,
        "kindness",
        "{s} set out to bring {v} something to eat",
    )),
    line(
        Telling,
        "living.feeling.anger",
        "made_up",
        "{s} forgave {a}",
    ),
    line(Reason, "info.belief.tale", "heard_it", "{s} heard it"),
    line(Reason, "info.belief.tale", "saw_it", "{s} saw that {a}"),
    line(Great, HEALTH, "died_of_a_fall", "{s} was killed by a fall"),
    line(Great, HEALTH, "died_of_cold", "{s} froze to death"),
    line(Great, HEALTH, "died_of_hunger", "{s} starved to death"),
    line(Great, HEALTH, "died_of_need", "{s} died of want"),
    once(line(Telling, HEALTH, "burns", "{s} was burned")),
    once(line(Telling, HEALTH, "fall", "{s} was hurt in a fall")),
    once(line(Telling, HEALTH, "cold", "{s} was so cold it did harm")),
    once(line(Telling, HEALTH, "starving", "{s} was starving")),
    once(line(Telling, HEALTH, "need", "{s} was ill with want")),
    line(Telling, "physical.body.fall_height", "", "{s} fell {m}"),
    line(
        Reason,
        "physical.body.impact",
        "",
        "falling walls struck {s}",
    ),
    once(line(
        Reason,
        "physical.body.heat_exposure",
        "heat",
        "{s} stood too near a fire",
    )),
    line(
        Reason,
        "living.vital.hunger",
        "ate",
        "{s} had last eaten then",
    ),
    line(
        Reason,
        "living.vital.hunger",
        "",
        "{s} had not eaten since the beginning",
    ),
    line(Everyday, "physical.body.consumed", "", "{s} ate {v}"),
    line(
        Great,
        "living.dependence",
        "free_of_it",
        "{s} was free of {a}",
    ),
    line(Telling, "living.dependence", "dosed", "{s} took {a}"),
    line(
        Telling,
        "living.need.kind",
        "arose",
        "{s} began to feel {v} for {a}",
    ),
    line(Everyday, "mind.resting", "tired", "{s} lay down, worn out"),
    line(Everyday, "mind.resting", "bedtime", "{s} went to sleep"),
    line(Everyday, "mind.resting", "rested", "{s} got up"),
    // What they want of their lives.
    line(
        Great,
        "mind.ambition",
        "wants_to_lead",
        "{s} set their heart on leading the town",
    ),
    line(
        Great,
        "mind.ambition",
        "wants_a_trade",
        "{s} set their heart on having a trade",
    ),
    line(
        Great,
        "mind.ambition",
        "wants_riches",
        "{s} set their heart on being rich",
    ),
    line(
        Great,
        "mind.ambition",
        "wants_a_family",
        "{s} set their heart on having a family",
    ),
    line(
        Great,
        "mind.ambition",
        "wants_away",
        "{s} set their heart on living somewhere else",
    ),
    line(
        Great,
        "mind.ambition",
        "led_at_last",
        "{s} led the town, as they had always wanted",
    ),
    line(
        Great,
        "mind.ambition",
        "has_a_trade",
        "{s} had a trade at last",
    ),
    line(Great, "mind.ambition", "is_rich", "{s} was rich at last"),
    line(
        Great,
        "mind.ambition",
        "has_a_family",
        "{s} had the family they had wanted",
    ),
    line(
        Great,
        "mind.ambition",
        "got_away",
        "{s} had made a home in another town, as they had wanted",
    ),
    line(
        Great,
        "mind.ambition",
        "gave_it_up",
        "{s} gave up on what they had wanted of their life",
    ),
    line(
        Great,
        "mind.leaving",
        "leaves_for_good",
        "{s} left the town for good",
    ),
    // One another.
    mutual(line(
        Great,
        "society.bond",
        "fell_in_love",
        "{s} and {a} fell in love",
    )),
    mutual(line(Great, "society.bond", "parted", "{s} and {a} parted")),
    mutual(line(
        Great,
        "society.bond",
        "married",
        "{s} and {a} were married",
    )),
    mutual(line(
        Great,
        "society.bond",
        "broke_it_off",
        "it was over between {s} and {a}",
    )),
    mutual(line(
        Great,
        "society.bond",
        "outlived",
        "death had parted {s} and {a}",
    )),
    line(
        Reason,
        "info.affection",
        "time_together",
        "{s} had grown fond of {a}",
    ),
    line(
        Reason,
        "info.affection",
        "time_apart",
        "{s} had not been with {a} for a while",
    ),
    // Fire, and what breaks.
    line(Great, BURNING, "caught_fire", "{s} caught fire"),
    line(Great, BURNING, "set_alight", "{s} was set alight"),
    line(
        Telling,
        BURNING,
        "burnt_out",
        "the fire in {s} burnt itself out",
    ),
    line(
        Telling,
        BURNING,
        "rained_out",
        "the rain put out the fire in {s}",
    ),
    line(Great, BROKEN, "broke", "{s} broke"),
    line(Telling, BROKEN, "mended", "{s} was made whole again"),
    once(line(Telling, INTEGRITY, "struck", "{s} was struck")),
    once(line(Reason, INTEGRITY, "wind", "the wind tore at {s}")),
    once(line(Telling, INTEGRITY, "mended", "{s} was mended")),
    once(line(Reason, INTEGRITY, "worn", "{s} was wearing out")),
    once(line(
        Reason,
        INTEGRITY,
        "worn_in_use",
        "{s} was wearing with use",
    )),
    once(line(Reason, INTEGRITY, "burning", "{s} was burning away")),
    // Things, and whose they are.
    line(
        Telling,
        "physical.body.picked",
        "dug",
        "{s} broke ground, and opened {v}",
    ),
    line(Telling, "economy.owner", "claimed", "{v} claimed {s}"),
    line(Telling, "society.sentence", "fined", "{s} fined {a}"),
    line(Great, "society.sentence", "banished", "{s} cast {a} out"),
    line(Great, "society.sentence", "let_back", "{s} let {a} back in"),
    line(Great, "society.head", "chosen", "{s} chose {v} as its head"),
    line(Great, "society.head", "elected", "{s} voted {v} its head"),
    line(
        Great,
        "society.head",
        "inherited",
        "{v} came into the headship of {s}",
    ),
    line(
        Great,
        "society.head",
        "took_their_turn",
        "it was {v}'s turn to head {s}",
    ),
    line(
        Great,
        "society.head",
        "feared_most",
        "{s} had {v} for its head, and nobody dared say otherwise",
    ),
    line(
        Great,
        "society.head",
        "richest",
        "{v}, who had the most of anyone in {s}, became its head",
    ),
    line(
        Great,
        "society.head",
        "eldest",
        "{v}, the eldest of {s}, became its head",
    ),
    line(
        Great,
        "society.head",
        "stepped_down",
        "the head of {s} stepped down, and {v} took their place",
    ),
    line(
        Great,
        "society.head",
        "gave_way",
        "the head of {s} gave way to {v}, who had risen against them",
    ),
    line(
        Great,
        "society.head",
        "overthrown",
        "{s} rose against its head, and {v} took their place",
    ),
    line(
        Great,
        "society.head",
        "dismissed",
        "the council of {s} would have its head no longer, and chose {v}",
    ),
    line(
        Great,
        "society.mourns",
        "a_death",
        "{s} went into mourning for {v}",
    ),
    line(Great, "society.mourns", "over", "{s} was done mourning"),
    line(
        Great,
        "culture.custom",
        "took_hold",
        "it came to be the custom in {s} to mind something that it had not",
    ),
    line(
        Great,
        "culture.custom",
        "died_out",
        "a custom of {s} died out",
    ),
    line(
        Great,
        "culture.name",
        "ill_famed",
        "{a} had an ill name in {s}",
    ),
    line(
        Great,
        "culture.name",
        "well_known",
        "{a} had a good name in {s}",
    ),
    line(
        Great,
        "culture.name",
        "lived_down",
        "{s} no longer spoke of what it had known {a} for",
    ),
    line(
        Great,
        "mind.exiled",
        "cast_out",
        "{s} was not the same after being cast out",
    ),
    line(
        Great,
        "mind.exiled",
        "behind_them",
        "{s} had it behind them that they were cast out",
    ),
    line(
        Great,
        "society.gathering",
        "feast",
        "{s} came together, as it does",
    ),
    line(
        Great,
        "society.gathering",
        "wedding",
        "{s} came together for a wedding",
    ),
    line(
        Great,
        "society.gathering",
        "wake",
        "{s} came together over one of its dead",
    ),
    line(
        Great,
        "society.gathering",
        "naming",
        "{s} came together over a child that was born",
    ),
    line(
        Great,
        "society.gathering",
        "welcome",
        "{s} came together to see who headed it now",
    ),
    line(
        Great,
        "society.rising",
        "rose",
        "someone in {s} called on the rest to rise against its head",
    ),
    line(
        Great,
        "society.rising",
        "put_down",
        "the rising in {s} was put down",
    ),
    line(
        Great,
        "society.rising",
        "came_to_nothing",
        "the rising in {s} came to nothing",
    ),
    line(
        Great,
        "society.government",
        "granted",
        "the head of {s} gave the rest a say in it, and was left in peace",
    ),
    line(
        Great,
        "society.government",
        "seized",
        "the head of {s} said that it was theirs to rule, and nobody else's",
    ),
    line(
        Great,
        "society.government",
        "ordained",
        "{s} was to be governed another way",
    ),
    line(Telling, "society.role", "took_up", "{s} took up {v}"),
    line(
        Great,
        "society.member_of",
        "joined",
        "{s} came to belong to {v}",
    ),
    line(
        Telling,
        "society.job.open",
        "fell_open",
        "{s} was left undone",
    ),
    line(Telling, "society.job.open", "left", "{s} was left undone"),
    once(line(Telling, GOAL, "a_post", "{s} set out to take up {v}")),
    line(Telling, "economy.owner", "inherited", "{s} went to {v}"),
    line(Everyday, "economy.deal", "sold", "{s} sold {a}"),
    line(Everyday, "economy.deal", "bought", "{s} bought {a}"),
    line(
        Telling,
        "economy.unpaid",
        "not_paid_for",
        "{s} took {v} from {a} without paying",
    ),
    line(
        Telling,
        "economy.relief",
        "relief",
        "{a} gave {s} coin to live on",
    ),
    line(
        Everyday,
        "economy.dues",
        "gathered",
        "{s} gathered its dues",
    ),
    line(
        Everyday,
        "economy.making",
        "making",
        "{s} set about making {v}",
    ),
    line(Everyday, "economy.made", "made", "{s} made {v}"),
    line(Everyday, PLACE, "taken", "{v} took {s}"),
    line(Everyday, PLACE, "dropped", "{s} was put down in {v}"),
    line(Everyday, PLACE, "entered", "{s} went into {v}"),
    line(Everyday, PLACE, "left", "{s} went out into {v}"),
    line(Reason, PLACE, "consumed", "{s} was eaten"),
    line(Reason, PLACE, "arrived", "{s} came to {v}"),
    line(Reason, PLACE, "used_in_mending", "{s} was used in mending"),
    line(Telling, PLACE, "spilled", "{s} spilled out into {v}"),
    line(
        Great,
        "resources.collapsed",
        "",
        "{s} was taken too low ever to come back",
    ),
    // What people set out to do.
    line(Everyday, GOAL, "cold", "{s} set out for {v}, to get warm"),
    line(
        Everyday,
        GOAL,
        "hungry",
        "{s} was hungry and thought of {v}",
    ),
    line(Everyday, GOAL, "craving", "{s} craved {v}"),
    line(Everyday, GOAL, "work", "{s} set to work"),
    line(
        Everyday,
        GOAL,
        "routine",
        "{s} set out for {v}, as at that hour every day",
    ),
    line(
        Everyday,
        GOAL,
        "longing",
        "{s} set out for {v}, missing someone there",
    ),
    line(Everyday, GOAL, "curious", "{s} wondered what was in {v}"),
    line(Telling, GOAL, "wanting", "{s} wanted {v}"),
    line(Everyday, GOAL, "mending", "{s} set about mending {v}"),
    once(line(
        Telling,
        GOAL,
        "backing_off",
        "{s} backed away from {v}",
    )),
    once(line(Telling, GOAL, "fleeing", "{s} fled for {v}")),
    once(line(Reason, "mind.gave_up_on", "", "{s} gave up on {a}")),
    once(line(
        Reason,
        "mind.no_way_to",
        "",
        "{s} found no way to {a}",
    )),
    // The world around them.
    once(line(
        Telling,
        "physical.environment.storm",
        "storm",
        "a storm rose over {s}",
    )),
    once(line(
        Telling,
        "physical.water.flood_depth",
        "",
        "{s} flooded",
    )),
];

/// Facts whose changes explain nothing anyone would tell: where a walker is each step, how warm the
/// air is, what is in sight.
pub const IGNORED: &[&str] = &[
    "physical.body.heat_from",
    "physical.travel.clear",
    "info.belief.held",
    "info.belief.loose",
    "info.belief.made_of",
    "info.belief.stock",
    "info.belief.warmth_of",
    "info.belief.yields",
    "info.heard",
    "info.in_earshot",
    "info.in_sight",
    "info.self.talked",
    "mind.told",
    "info.self.blocked",
    "mind.goal.about",
    "mind.goal.parts",
    "mind.goal.reason",
    "mind.goal.score",
    "mind.step",
    "mind.step.object",
    "mind.step.via",
    "physical.body.heading",
    "physical.body.size",
    "physical.body.wetness",
    "physical.environment.cloud",
    "physical.environment.fog",
    "physical.environment.ground_water",
    "physical.environment.humidity",
    "physical.environment.humidity_anomaly",
    "physical.environment.humidity_normal",
    "physical.environment.illumination",
    "physical.environment.pressure",
    "physical.environment.pressure_anomaly",
    "physical.environment.temperature",
    "physical.environment.temperature_anomaly",
    "physical.environment.wind_speed",
    "physical.environment.wind_toward",
    "physical.motion.end",
    "physical.motion.start",
    "physical.motion.target",
    "physical.sense.in_view",
    "physical.sense.seen_whole",
    "physical.space.portal_danger",
    "physical.space.position",
    "physical.travel.speed",
    "physical.water.level",
    "resources.loose",
    "info.belief.open_post",
    "society.job.last",
    "info.self.heads",
    "mind.judged",
    "physical.body.stored",
    "economy.act.pay",
    "economy.coin",
    "economy.price",
    "info.self.coin",
    "info.self.household",
    "info.self.town",
];
