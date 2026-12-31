//! The in-memory world-package model (Vol. IV Ch. 1-3).
//!
//! A package is data: a manifest, the domains it selects, the rules each consumes, and the
//! initial content its world begins with (Vol. IV Ch. 1 §1.2). This model is the parsed,
//! validated shape the loader turns into a running world.

use crate::version::{EngineReq, Version};

/// A complete world-package definition (Vol. IV Ch. 1 §1.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WorldPackage {
    /// Identity, version, and engine requirement.
    pub manifest: Manifest,
    /// The world's clock: tick length and day length (Vol. II Ch. 2, Amendment A-1).
    pub clock: ClockRules,
    /// Tunable rules for the physical domain.
    pub physical_rules: PhysicalRules,
    /// Tunable rules for the living domain, present only if the domain is selected.
    pub living_rules: Option<LivingRules>,
    /// Tunable rules for the information layer, present only if it is selected (Amendment
    /// A-8).
    pub information_rules: Option<InformationRules>,
    /// How minds forget (Amendment A-54). Absent, they never do.
    pub memory_rules: Option<information::MemoryRules>,
    /// What is remembered of what people do (Amendment A-59).
    pub tale_rules: Option<information::tales::TaleRules>,
    /// How long one waits for what one was promised (Amendment A-77), if anyone does.
    pub promise_rules: Option<information::grounds::PromiseRules>,
    /// What people begrudge one another (Amendments A-79, A-80), if anything.
    pub rivalry_rules: Option<information::grounds::RivalryRules>,
    /// What a blow does to a body (Amendment A-59).
    pub blow_rules: Option<living::systems::BlowRules>,
    /// How the world regards what people do to one another (Amendment A-60).
    pub norms: Option<living::feelings::Norms>,
    /// How feelings fade, and how far one feels for others (Amendment A-60).
    pub feeling_rules: Option<living::feelings::FeelingRules>,
    /// Whom people come to be afraid of (Amendment A-87), if anyone.
    pub fear_rules: Option<living::feelings::FearRules>,
    /// What moods are made of (Amendment A-101), if anyone has one.
    pub mood_rules: Option<living::mood::MoodRules>,
    /// What it is to be slighted when one is proud (Amendment A-104).
    pub slight_rules: Option<living::feelings::SlightRules>,
    /// How well one can tell how others are (Amendment A-101), if at all.
    pub seeming_rules: Option<information::seeming::SeemingRules>,
    /// What a mood does to one (Amendment A-101), if anything.
    pub spirit_rules: Option<minds::SpiritRules>,
    /// What the grieving do (Amendment A-102), if anything.
    pub mourning_rules: Option<minds::MourningRules>,
    /// Who comforts whom (Amendment A-103), if anyone.
    pub comfort_rules: Option<minds::ComfortRules>,
    /// What pride does (Amendment A-104), if anything.
    pub pride_rules: Option<minds::PrideRules>,
    /// What a deed makes one think of whoever did it (Amendments A-105, A-106).
    pub opinion_rules: Option<information::opinions::OpinionRules>,
    /// What it is to be found out (Amendment A-107), if anything.
    pub shame_rules: Option<living::feelings::ShameRules>,
    /// What it is to be let down by someone near (Amendment A-106).
    pub betrayal_rules: Option<living::feelings::BetrayalRules>,
    /// What one's opinion of someone is worth (Amendment A-105), if anything.
    pub esteem_rules: Option<minds::EsteemRules>,
    /// What shame does (Amendment A-107), if anything.
    pub disgrace_rules: Option<minds::DisgraceRules>,
    /// What becomes of what is better not known (Amendment A-108).
    pub secret_rules: Option<minds::SecretRules>,
    /// How people court each other (Amendments A-109 to A-111), if by their word.
    pub courting_rules: Option<minds::CourtingRules>,
    /// What it is to lose whom one loves (Amendment A-111).
    pub heartbreak_rules: Option<living::feelings::HeartbreakRules>,
    /// What the cast out nurse (Amendment A-137).
    pub nursed_rules: Option<living::feelings::NursedRules>,
    /// Who goes back to a town that cast them out (Amendment A-139).
    pub return_rules: Option<minds::ReturnRules>,
    /// What it takes to have a name in a town (Amendment A-136).
    pub name_rules: Option<culture::names::NameRules>,
    /// What it is worth to those who know it.
    pub renown_rules: Option<information::opinions::RenownRules>,
    /// And to whoever has a bad one.
    pub watched_rules: Option<minds::WatchedRules>,
    /// How customs pass from one to another (Amendment A-135).
    pub passing_rules: Option<culture::passing::PassingRules>,
    /// What it is to see a custom broken, or kept (Amendment A-134).
    pub shock_rules: Option<living::feelings::ShockRules>,
    /// How what people live through changes them (Amendment A-112), if it does.
    pub character_rules: Option<minds::CharacterRules>,
    /// What it comes to that some cannot say no, and some forget (Amendment A-123).
    pub nature_rules: Option<minds::NatureRules>,
    /// What people want of their lives (Amendments A-113, A-114), if anything.
    pub ambition_rules: Option<minds::AmbitionRules>,
    /// The illness that goes about (Amendment A-115), if one does.
    pub sickness_rules: Option<living::illness::SicknessRules>,
    /// What grave wounds leave behind (Amendment A-116), if anything.
    pub injury_rules: Option<living::vigour::InjuryRules>,
    /// What is done about illness (Amendment A-115), if anything.
    pub nursing_rules: Option<minds::NursingRules>,
    /// How long lives are (Amendment A-117), if anyone is of any age.
    pub age_rules: Option<living::ages::AgeRules>,
    /// How families grow (Amendment A-118), if they do.
    pub family_rules: Option<living::birth::FamilyRules>,
    /// What parents and children are to each other (Amendment A-118), if more than others.
    pub kinship_rules: Option<information::systems::KinshipRules>,
    /// How little ones are looked after (Amendment A-119), if they are.
    pub rearing_rules: Option<minds::RearingRules>,
    /// How people come to be thought of (Amendment A-125).
    pub impression_rules: Option<information::impressions::ImpressionRules>,
    /// How what people are like bears on how they get on (Amendment A-124).
    pub affinity_rules: Option<information::systems::AffinityRules>,
    /// How talk carries, and how far it is believed (Amendment A-61).
    pub talk_rules: Option<information::talk::TalkRules>,
    /// How lonely one grows with no one to talk to (Amendment A-61).
    pub company_rules: Option<living::company::CompanyRules>,
    /// What minds say, and how often (Amendment A-61).
    pub speech_rules: Option<minds::SpeechRules>,
    /// When people fall out in words, and when others step in (Amendments A-82, A-83).
    pub quarrel_rules: Option<minds::QuarrelRules>,
    /// How a town comes by its head, and is rid of one (Amendments A-85, A-130), if ever.
    pub head_rules: Option<society::rule::HeadRules>,
    /// How people stand to whoever heads their town, and what they do about it (Amendment A-128).
    pub power_rules: Option<minds::politics::PowerRules>,
    /// When a stranger comes to belong to a town (Amendment A-95), if by staying.
    pub stranger_rules: Option<society::strangers::StrangerRules>,
    /// What people say to get something by it (Amendments A-96 to A-98), if anything.
    pub scheme_rules: Option<minds::SchemeRules>,
    /// What whoever is cast out of a town does (Amendment A-95), if anything.
    pub exile_rules: Option<minds::ExileRules>,
    /// When towns come together (Amendment A-133), if ever.
    pub gathering_rules: Option<society::gatherings::GatheringRules>,
    /// Who goes (Amendment A-133), if anyone.
    pub guest_rules: Option<minds::GuestRules>,
    /// What is owed between people, and what is done about it (Amendment A-62).
    pub regard_rules: Option<minds::RegardRules>,
    /// What people ask of each other, and will do for each other (Amendment A-63).
    pub bidding_rules: Option<minds::BiddingRules>,
    /// How money moves, if there is any (Amendment A-64).
    pub trade_rules: Option<economy::TradeRules>,
    /// What a post nobody holds is worth (Amendment A-65), if any is ever taken up.
    pub post_rules: Option<minds::PostRules>,
    /// How people dress against the cold (Amendment A-66), if they do.
    pub clothes_rules: Option<living::systems::ClothesRules>,
    /// What becomes of the judged (Amendment A-67), if anyone is.
    pub judgement_rules: Option<society::judgement::JudgementRules>,
    /// What wrongs come to before the head of a town (Amendment A-67), if any judges.
    pub judge_rules: Option<minds::judge::JudgeRules>,
    /// How restless those with a craft grow without it (Amendment A-58). Absent, they do not.
    pub purpose_rules: Option<living::purpose::PurposeRules>,
    /// What minds make of danger (Amendment A-57). Absent, nothing.
    pub safety_rules: Option<minds::SafetyRules>,
    /// Tunable rules for decision systems, present only if minds are selected (Amendment A-9).
    pub minds_rules: Option<MindsRules>,
    /// Tunable rules for Society's bonds, present only if Society is selected (Amendment A-11).
    pub society_rules: Option<SocietyRules>,
    /// Tunable rules for deposits, present only if Resources is selected (Amendment A-15).
    pub resources_rules: Option<ResourcesRules>,
    /// What the world calls its people, places, and things (Amendment A-56).
    pub names: crate::names::Names,
    /// The regions the world begins with.
    pub regions: Vec<RegionSpec>,
    /// The organisms the world begins with (living domain), each placed in a region.
    pub organisms: Vec<OrganismSpec>,
    /// Extra containment links seeded at generation (e.g. region within a continent),
    /// beyond the organism-in-region links implied by [`WorldPackage::organisms`].
    pub containment: Vec<ContainmentSpec>,
    /// Undirected adjacency edges between regions -- the world's topology (Vol. III Ch. 1
    /// §1.5), seeded as a cardinality-many physical fact in both directions.
    pub adjacency: Vec<AdjacencySpec>,
    /// Per-region exposure to the open sky (Vol. III Ch. 1 §1.6). A region absent here is
    /// fully exposed.
    pub exposure: Vec<ExposureSpec>,
    /// Local positions of entities within their immediate containers (Vol. III Ch. 1 §1.3).
    pub positions: Vec<PositionSpec>,
    /// Portals -- located connections from a spot in one region to another (Vol. III Ch. 1
    /// §1.5).
    pub portals: Vec<PortalSpec>,
    /// World-pinned danger for specific portals (Vol. III Ch. 1 §1.11). A portal absent here
    /// has its danger derived from height (and, later, weather).
    pub portal_danger: Vec<PortalDangerSpec>,
    /// The materials the world defines, each an entity exposing property facts (Vol. III Ch. 1
    /// §1.9). Referenced by [`WorldPackage::made_of`].
    pub materials: Vec<MaterialSpec>,
    /// Which materials each physical object is composed of (Vol. III Ch. 1 §1.9), seeded as a
    /// cardinality-many `made_of` fact — one entry per object/material link.
    pub made_of: Vec<MadeOfSpec>,
    /// Overlapping region memberships beyond the containment hierarchy (Vol. III Ch. 1 §1.7),
    /// seeded as a cardinality-many `in_region` fact — one entry per location/region link.
    pub in_region: Vec<RegionMembershipSpec>,
    /// Body sizes (Amendment A-3). An entity absent here is a point.
    pub bodies: Vec<BodySpec>,
    /// Facings (Amendment A-3). An entity absent here faces its frame's north.
    pub facing: Vec<FacingSpec>,
    /// Motion already under way when the world begins (Amendment A-3).
    pub motion: Vec<MotionSpec>,
    /// Per-entity constraint flags (Amendment A-4).
    pub flags: Vec<FlagSpec>,
    /// Linked faces of openings (Amendment A-4), each seeded in both directions.
    pub portal_pairs: Vec<(u64, u64)>,
    /// Terrain heightfields (Amendment A-4).
    pub terrain: Vec<TerrainSpec>,
    /// Travel intents under way when the world begins (Ruling 13).
    pub travel: Vec<TravelSpec>,
    /// Places that exist to hold other places — a continent, a city's hinterland, a town — each
    /// with the place it lies in (`None` for the outermost). A place declared here has no climate
    /// of its own; it, and everything in it without one, inherits the nearest enclosing climate
    /// (Amendment A-5).
    pub places: Vec<(u64, Option<u64>)>,
    /// How far each organism can see, in centimetres (Living Systems' sensory capability,
    /// Amendment A-8): `(organism, sight range)`. An organism absent here perceives nothing.
    pub senses: Vec<(u64, i64)>,
    /// How strong each organism is, in hundredths of a percent (Amendment A-27): `(organism,
    /// strength)`. Those absent have the world's default, if it declares one.
    pub strength: Vec<(u64, i64)>,
    /// How old people are at the start, in years, and whether they can bear children (Amendment A-117).
    /// Those absent are of an age, and one or the other, by their id.
    pub ages: Vec<(u64, i64, bool)>,
    /// Fires burning at the start (Amendment A-28): `(thing, fierceness, kept)` — a kept fire is
    /// a tended hearth's, neither consuming nor dying down.
    pub fires: Vec<(u64, i64, bool)>,
    /// Storms the world declares (Amendment A-29): `(region, from hour, hours, wind cm/s)`.
    pub storms: Vec<(u64, i64, i64, i64)>,
    /// Places' latitudes, where they differ from the world's (Amendment A-34): `(place,
    /// hundredths of a degree north)`.
    pub latitudes: Vec<(u64, i64)>,
    /// Climates' normal humidity, where it differs from the world's baseline (Amendment A-35):
    /// `(climate, hundredths of a percent)`.
    pub humidities: Vec<(u64, i64)>,
    /// How wet each climate's ground is when the world begins (Amendment A-41): `(climate,
    /// hundredths of a percent)`.
    pub ground_water: Vec<(u64, i64)>,
    /// How fast each workplace wears while something is in the making at it (Amendment A-46):
    /// `(workplace, hundredths of a percent of its integrity an hour)`.
    pub wear: Vec<(u64, i64)>,
    /// What each place's ground is made of (Amendment A-42): `(place, material)`.
    pub ground: Vec<(u64, u64)>,
    /// What a pit dug in ground of a material holds (Amendment A-42): `(material, units, unit
    /// size, work per unit)`.
    pub quarries: Vec<(u64, i64, [i64; 3], i64)>, // (material, units, unit size, rate an hour)
    /// The world's water (Amendment A-39): ponds, rivers, and the sea.
    pub waters: Vec<WaterSpec>,
    /// Which water each pond or river flows on into: `(from, to)`.
    pub drains: Vec<(u64, u64)>,
    /// The low ground each body of water floods: `(water, places)`.
    pub floods: Vec<(u64, Vec<u64>)>,
    /// What each mind knows at the start (Amendment A-8; Vol. IV Ch. 5): `(mind, things)`.
    /// For each thing, where it is; for an opening, also where it leads and whether it is open;
    /// for a place, also how warm its air is.
    pub knows: Vec<(u64, Vec<u64>)>,
    /// Which entities have minds, and how fast each walks when it chooses to go somewhere
    /// (cm/s): `(mind, walk speed)` (Amendment A-9).
    pub minds: Vec<(u64, i64)>,
    /// Each mind's temperament: `(mind, [three traits])`, each in hundredths of a percent
    /// (Amendment A-11).
    pub temperament: Vec<(u64, [i64; 3])>,
    /// Who is kin to whom (Amendment A-61), and how fond of each other they begin: each pair
    /// once.
    pub kin: Vec<(u64, u64, i64)>,
    /// Each mind's motives (Amendment A-51): `(mind, [(motive code, dial)])`, dials 0 to 100. A
    /// motive not given is ordinary.
    pub motives: Vec<(u64, Vec<(i64, i64)>)>,
    /// Each mind's style (Amendment A-51): `(mind, [(style code, dial)])`, dials 0 to 100.
    pub style: Vec<(u64, Vec<(i64, i64)>)>,
    /// What this world calls people by (Amendment A-122): names for ways their dials may lie.
    pub traits: Vec<minds::traits::Trait>,
    /// Whom it calls what: `(mind, [(trait, how much of it in percent)])`. What that makes of their
    /// dials is in [`motives`](Self::motives) and [`style`](Self::style) already.
    pub characters: Vec<(u64, Vec<(String, i64)>)>,
    /// The kinds of need that can arise (Amendment A-11), each an entity with its rules.
    pub need_kinds: Vec<NeedKindSpec>,
    /// Deposits that regrow and yield items when picked (Amendment A-15): every one a node,
    /// worked at a rate (Amendments A-49, A-50).
    pub deposits: Vec<DepositSpec>,
    /// Stores and what each holds at the start (Amendment A-50): `(store, [(material, units)])` —
    /// a place (a store room) or a thing (a bin, a crate).
    pub stores: Vec<(u64, Vec<(u64, i64)>)>,
    /// The size of a unit of each material kept in stores (Amendment A-50): `(material, [half-width,
    /// half-depth, height])`, cm.
    pub units: Vec<(u64, [i64; 3])>,
    /// Recipes: what makers make, from what, where, and how long it takes (Amendment A-17).
    pub recipes: Vec<RecipeSpec>,
    /// Job kinds: the work the world declares (Amendment A-18).
    pub jobs: Vec<JobSpec>,
    /// Roles: who holds which job, `(person, job)` (Amendment A-18).
    pub roles: Vec<(u64, u64)>,
    /// Who owns what at the start: `(thing, owner)` (Amendment A-19).
    pub owners: Vec<(u64, u64)>,
    /// What a unit of each material is worth, in coin (Amendment A-64): `(material, coin)`.
    pub worth: Vec<(u64, i64)>,
    /// What each purse holds at the start (Amendment A-64): `(person, household or town, coin)`.
    pub purses: Vec<(u64, i64)>,
    /// Who lives together (Amendment A-64): `(household, its members)`.
    pub households: Vec<(u64, Vec<u64>)>,
    /// The towns (Amendment A-64): `(town, its members, people and households, the head first)`.
    pub towns: Vec<(u64, Vec<u64>)>,
    /// The kinds of government people know of (Amendment A-129), by name: `[the way a town comes by its
    /// head, for how many days, how many sit with them]`, as `society.government` is.
    pub governments: Vec<(String, [i64; 3])>,
    /// Where each town comes together, and every how many days (Amendment A-133): `(town, thing or place,
    /// days)`; nought for only when there is something to come together for.
    pub gatherings: Vec<(u64, u64, i64)>,
    /// What the people of each town hold to (Amendment A-134): `(town, [deed, occasion, how strongly])`, as
    /// `culture.keeps` is.
    pub customs: Vec<(u64, [i64; 3])>,
    /// How each town is governed; one that is not here has whoever its people think best of, for life.
    pub government: Vec<(u64, [i64; 3])>,
    /// The rhythm residents at the city tier live by, if the world has any (Amendment A-23).
    pub residents_rules: Option<ResidentsRules>,
    /// People at the city tier: resident records, not organisms (Appendix A, Ruling 19).
    pub residents: Vec<ResidentSpec>,
    /// How many meals each household's larder holds at the start: `(home, meals)`.
    pub larders: Vec<(u64, i64)>,
    /// Each household's pantry: `(home, pantry)`, the entity its larder becomes in the scene
    /// (Amendment A-26). Declared with the larder: `home = meals, pantry:id`.
    pub pantries: Vec<(u64, u64)>,
    /// Places' rungs on the residency ladder at the start: `(place, rung)`, Society's
    /// `CITY` or `SCENE` (Amendment A-24). A place declaring none takes its container's; with
    /// none declared above it, it is in the scene.
    pub residency: Vec<(u64, i64)>,
    /// How curious each mind is: `(mind, worth of seeing a place it has never stood in)`
    /// (Amendment A-19). Absent: incurious.
    pub curiosity: Vec<(u64, i64)>,
    /// What each mind likes: `(mind, material, worth)` (Amendment A-19).
    pub likes: Vec<(u64, u64, i64)>,
    /// Where each mind keeps what it owns: `(mind, place)` (Amendment A-19).
    pub home: Vec<(u64, u64)>,
    /// How hungry each organism is at the start (Amendment A-16): `(organism, hunger)`. Absent:
    /// fed.
    pub hunger: Vec<(u64, i64)>,
    /// The dependences organisms start with (Amendment A-13): `(organism, material, level)`.
    pub dependence: Vec<(u64, u64, i64)>,
    /// How tired each organism is at the start, in hundredths of a percent (Amendment A-10):
    /// `(organism, fatigue)`. An organism absent here starts rested.
    pub fatigue: Vec<(u64, i64)>,
    /// Daily routines: `(mind, from hour, to hour, where)` — where the world says a mind belongs
    /// between those hours (a window that wraps past midnight when `from > to`).
    pub routines: Vec<(u64, i64, i64, u64)>,
}

/// A constraint flag a world may set on an entity (Amendment A-4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flag {
    /// Nothing passes through it.
    Solid,
    /// Blocks sight (on a portal: when closed).
    Opaque,
    /// A walled region, crossed only through its portals.
    Enclosed,
    /// A free body: falls when unsupported, can travel.
    Mobile,
    /// A portal that starts closed.
    Closed,
    /// Ground paved or floored over, not to be dug (Amendment A-42).
    Paved,
}

/// The flags one entity carries.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FlagSpec {
    /// The entity's raw id.
    pub entity_id: u64,
    /// Its flags, as declared.
    pub flags: Vec<Flag>,
}

/// A region's terrain (Amendment A-4): `heights` row by row, `columns` to a row, samples
/// `spacing` centimetres apart in the region's frame, sample `[0, 0]` at its origin.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TerrainSpec {
    /// The region's raw id.
    pub region_id: u64,
    /// Distance between neighbouring samples, in centimetres.
    pub spacing: i64,
    /// Samples per row.
    pub columns: usize,
    /// Heights in centimetres, row-major.
    pub heights: Vec<i64>,
}

/// A travel intent under way at the world's start (Ruling 13): the body is heading for
/// `target` at `speed_cm_s`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TravelSpec {
    /// The traveller's raw id.
    pub entity_id: u64,
    /// Where it is going: a place to enter or a thing to reach.
    pub target: u64,
    /// Its speed, in centimetres per second.
    pub speed_cm_s: i64,
}

/// A body's size (Amendment A-3), in centimetres: it spans `half_width` to either side of its
/// base, `half_depth` fore and aft, and `height` upward.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BodySpec {
    /// The body's raw id.
    pub entity_id: u64,
    /// Half its width (along its own x axis), in centimetres.
    pub half_width: i64,
    /// Half its depth (along its own y axis, front to back), in centimetres.
    pub half_depth: i64,
    /// Its height above its base, in centimetres.
    pub height: i64,
}

/// A body's facing (Amendment A-3): a compass bearing in hundredths of a degree, clockwise
/// from its frame's north.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FacingSpec {
    /// The body's raw id.
    pub entity_id: u64,
    /// Its heading, in hundredths of a degree (any value; it wraps).
    pub heading: i64,
}

/// Motion under way at the world's start (Amendment A-3): the body is travelling in a straight
/// line from its position toward `target` (its container's frame, centimetres) and arrives
/// `seconds` of simulated time after the world begins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MotionSpec {
    /// The body's raw id.
    pub entity_id: u64,
    /// Where it is heading, in centimetres in its container's frame.
    pub target: [i64; 3],
    /// How long until it arrives, in seconds of simulated time.
    pub seconds: u64,
}

/// A seeded region membership (Vol. III Ch. 1 §1.7): `location_id` lies within `region_id`,
/// alongside — not instead of — its place in the containment hierarchy. One location may have
/// many such links (a farmhouse in a watershed, a climate zone, and a territory at once). The
/// region entity needs no facts of its own: a classification region is the places that name it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RegionMembershipSpec {
    /// The member location's (or region's) raw id.
    pub location_id: u64,
    /// The region it lies within (a region entity's raw id).
    pub region_id: u64,
}

/// A property a material may expose (Vol. III Ch. 1 §1.9). Materials expose *characteristics*,
/// never identities; this enum is the closed set of characteristics the loader can seed today.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MaterialProperty {
    /// Density, in kg/m³.
    Density,
    /// Hardness / structural strength, 0..=10000.
    Hardness,
    /// Specific heat capacity, in J/(kg·K).
    ThermalCapacity,
    /// Flammability, 0..=10000.
    Flammability,
    /// Conductivity, 0..=10000.
    Conductivity,
    /// Toxicity, 0..=10000.
    Toxicity,
    /// How far it can be taken into a body, 0..=10000 (Amendment A-12).
    Edible,
    /// How strongly a dose acts on a body, 0..=10000 (Amendment A-13).
    Potency,
    /// How much dependence a dose builds, 0..=10000 (Amendment A-13).
    Habit,
    /// How much a unit feeds a body, 0..=10000 (Amendment A-16).
    Nutrition,
    /// How good a tool made of it is, in hundredths: 100 works a node at its rate
    /// (Amendment A-49).
    ToolQuality,
}

/// One material the world defines (Vol. III Ch. 1 §1.9): a material entity and the properties
/// it exposes. A material exposes only the characteristics it has, so `properties` may be a
/// partial set — the loader seeds exactly what is declared, never a default.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MaterialSpec {
    /// The material entity's raw id.
    pub id: u64,
    /// The properties this material exposes, each with its fixed-point value.
    pub properties: Vec<(MaterialProperty, i64)>,
}

/// A seeded composition link (Vol. III Ch. 1 §1.9): physical object `object_id` is made, in
/// part, of material `material_id`. One object may have several such links (a composite).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MadeOfSpec {
    /// The composed object's raw id.
    pub object_id: u64,
    /// A material it is made of (a material entity's raw id).
    pub material_id: u64,
}

/// A package's identity card (Vol. IV Ch. 1 §1.2, The Manifest).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Manifest {
    /// Namespaced, stable package id (e.g. `"world.wilderness"`).
    pub id: String,
    /// The package's own version.
    pub version: Version,
    /// The range of engine versions this package may run against (enforced, not advisory).
    pub engine: EngineReq,
    /// The domains this package selects. Physical Reality must be present (Vol. IV Ch. 2).
    pub domains: Vec<String>,
}

/// The world's clock rule (Vol. II Ch. 2, *Simulated Duration*, Amendment A-1): how much
/// simulated time a tick lasts and how long a day is. Every rate elsewhere in the package is
/// declared in simulated time, so changing `tick_ms` changes resolution, never behaviour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ClockRules {
    /// Simulated length of one tick, in milliseconds (always positive).
    pub tick_ms: u64,
    /// Simulated length of one day/night cycle, in seconds.
    pub day_seconds: u64,
}

/// Tunable environmental rules the physical domain consumes (Vol. IV Ch. 2 §2.2). Every
/// number here is package data; none is hardcoded in the engine (invariant 5). Rules about
/// change over time are rates or statistics in simulated time (Amendment A-1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PhysicalRules {
    /// How often the environment steps, in seconds of simulated time.
    pub environment_step_seconds: u64,
    /// Peak diurnal temperature swing, in centidegrees Celsius.
    pub diurnal_amplitude_centi_c: i64,
    /// Typical size (standard deviation) of weather's departure from normal temperature, in
    /// centidegrees Celsius.
    pub temperature_variability_centi_c: i64,
    /// How long a spell of weather tends to last, in seconds of simulated time.
    pub weather_persistence_seconds: u64,
    /// Illumination at midday, in hundredths of a percent (0..=10000).
    pub illumination_peak: i64,
    /// Humidity baseline the weather departs from, in hundredths of a percent.
    pub humidity_baseline: i64,
    /// Typical size of weather's departure from baseline humidity, in hundredths of a percent.
    pub humidity_variability: i64,
    /// Baseline atmospheric pressure at the datum, in decapascals.
    pub pressure_sea_level: i64,
    /// Decapascals of pressure lost per metre of elevation.
    pub pressure_elevation_factor: i64,
    /// Typical size of weather's departure from baseline pressure, in decapascals.
    pub pressure_variability: i64,
    /// Divisor scaling wind speed per unit pressure gradient (larger = gentler wind).
    pub wind_per_decapascal: i64,
    /// Danger points added per metre of a portal's height above the ground (fall danger).
    pub fall_danger_per_meter: i64,
    /// Thermal mass — heat stored per unit volume, kJ/(m³·K) — at which a region's temperature
    /// swing is halved (Vol. III Ch. 1 §1.9; Amendment A-6). Governs how strongly thermal mass
    /// resists the day/night swing and the weather, and lengthens an indoor room's lag.
    pub thermal_mass_reference: i64,
    /// Gravitational acceleration, in centimetres per second squared.
    pub gravity_cm_s2: i64,
    /// The highest a body steps up without climbing, in centimetres.
    pub step_height_cm: i64,
    /// The steepest ground a body walks over, as a percentage grade.
    pub max_slope_percent: i64,
    /// The steepest ground a body clambers over where there is no way it can walk, as a percentage
    /// grade (Amendment A-75).
    pub clamber_slope_percent: i64,
    /// How fast it clambers, as a percentage of its walk.
    pub clamber_speed_percent: i64,
    /// The cell size of a travel planning grid, in centimetres.
    pub nav_cell_cm: i64,
    /// How far beyond its own body a body can reach to operate something, in centimetres.
    pub reach_cm: i64,
    /// Time constant of a sheltered room's air following the air outside it, in seconds.
    pub indoor_coupling_seconds: u64,
    /// How often what each sighted body can see is refreshed, in seconds (Amendment A-8).
    pub sight_step_seconds: u64,
    /// The least illumination, in hundredths of a percent, in which a thing can be seen.
    pub sight_min_illumination: i64,
    /// The most a body can carry, in kilograms (Amendment A-12).
    pub carry_limit_kg: i64,
    /// How hard a bare-handed blow lands, as a percentage of strength (Amendment A-27).
    pub hand_strike_percent: i64,
    /// How much harder each kilogram of a tool makes a blow, as a percentage of strength.
    pub tool_strike_percent_per_kg: i64,
    /// Integrity lost per unit a blow lands harder than a thing's weakest material, per kilogram
    /// the thing weighs.
    pub strike_scale: i64,
    /// How tall the wreckage of a broken thing stands at most, in centimetres.
    pub wreckage_height_cm: i64,
    /// Integrity a mending action restores: this × 1000 over the thing's kilograms (A-31).
    pub mend_scale: i64,
    /// How often fire takes its course, in seconds (Amendment A-28).
    pub fire_step_seconds: u64,
    /// How fast a fire grows toward what its material allows, per hour.
    pub fire_grow_per_hour: i64,
    /// How much integrity a full fire eats per hour from a hundred kilograms of fuel.
    pub burn_per_hour: i64,
    /// How far a full fire reaches beyond its extent, in centimetres.
    pub fire_reach_cm: i64,
    /// The heat, times flammability, at which a thing catches fire.
    pub ignition_heat: i64,
    /// How fiercely a fire burns when it first catches.
    pub ignite_intensity: i64,
    /// The humidity at and above which rain falls on what is open to the sky.
    pub rain_above: i64,
    /// How fast rain puts out a fire in the open, per hour.
    pub douse_per_hour: i64,
    /// How thick a walled place's walls, floor, and roof are, in centimetres.
    pub wall_thickness_cm: i64,
    /// How much a full fire warms a hundred cubic metres of walled air, per hour, centidegrees
    /// (Amendment A-32).
    pub fire_warmth_per_hour: i64,
    /// How much smoke a full fire raises in a hundred cubic metres of walled air, per hour.
    pub smoke_per_hour: i64,
    /// How much of a walled place's smoke clears per hour, again as much per open opening.
    pub smoke_clear_per_hour: i64,
    /// The wind, cm/s, that fans a fire in the open to twice what its fuel allows.
    pub fire_fan_wind_cm_s: i64,
    /// The wind's pressure is its speed squared over this, in the units of hardness (A-29).
    pub wind_force_divisor: i64,
    /// Integrity lost per hour per unit of pressure beyond what a structure bears.
    pub wind_damage_scale: i64,
    /// How much pressure each kilogram of a loose thing holds it against (Amendment A-33).
    pub wind_hold_per_kg: i64,
    /// How far, cm an hour, a wind that overwhelms what holds a thing carries it.
    pub wind_carry_cm_per_hour: i64,
    /// How far under normal, in decapascals, pressure must fall before a gale brews.
    pub gale_below: i64,
    /// How much wind, cm/s, each decapascal deeper brings.
    pub gale_per_decapascal: i64,
    /// How many days a year lasts (Amendment A-34); zero, no year and no seasons.
    pub year_days: u64,
    /// How many days after the spring equinox the world begins.
    pub start_day: u64,
    /// The latitude of every place that declares none, hundredths of a degree north.
    pub latitude_centi_deg: i64,
    /// How far north and south of the equator the sun travels over the year, hundredths of a degree.
    pub axial_tilt_centi_deg: i64,
    /// Half the difference between midsummer's and midwinter's normal temperature, centidegrees.
    pub seasonal_amplitude_centi_c: i64,
    /// How many days the year's warmest and coldest lag midsummer and midwinter.
    pub seasonal_lag_days: u64,
    /// How long the moon's month lasts, in seconds; zero, no moon.
    pub lunar_month_seconds: u64,
    /// The moon's phase when the world begins, hundredths of a percent of its month: 0 new, 5000 full.
    pub moon_phase_at_start: i64,
    /// The light of a full moon overhead, hundredths of a percent of full daylight.
    pub moonlight_peak: i64,
    /// The air's humidity past which cloud forms, hundredths of a percent (Amendment A-35);
    /// the sky is overcast by the rain line.
    pub cloud_above: i64,
    /// How much of the day's light a full overcast keeps out.
    pub cloud_shade: i64,
    /// How much of the day/night swing a full overcast holds back.
    pub cloud_damp: i64,
    /// How hard it rains with the air saturated, hundredths of a millimetre an hour.
    pub rain_per_hour: i64,
    /// The air temperature, centidegrees, at and below which what falls is snow.
    pub snow_below_centi_c: i64,
    /// The relative humidity near the ground past which fog forms.
    pub fog_above: i64,
    /// The wind, cm/s, at and above which fog cannot settle.
    pub fog_wind_below_cm_s: i64,
    /// How much the humidity near the ground rises for each degree the air cools below its day's
    /// mean, hundredths of a percent.
    pub humidity_per_degree: i64,
    /// When in the day the air is coldest, seconds after midnight (Amendment A-35).
    pub diurnal_coldest_seconds: u64,
    /// When in the day the air is warmest, seconds after midnight.
    pub diurnal_warmest_seconds: u64,
    /// How long neighbouring climates' weather takes to mix, the time constant in seconds
    /// (Amendment A-36); zero, never.
    pub climate_mixing_seconds: u64,
    /// How far the wind carries weather between neighbouring climates' middles, centimetres; zero,
    /// it carries none.
    pub front_distance_cm: i64,
    /// How fast air moves through an open opening of itself, each way, cm/s (Amendment A-37).
    pub opening_air_speed_cm_s: i64,
    /// What share of the wind outside, hundredths of a percent, blows through an opening onto open air.
    pub draught_percent: i64,
    /// How high over open ground smoke mixes before it is carried off, centimetres.
    pub open_air_height_cm: i64,
    /// How much wetter the ground grows for each millimetre of water that reaches it, hundredths
    /// of a percent (Amendment A-38).
    pub soak_per_mm: i64,
    /// How fast the ground dries per hour in dry, dark, still air; twice as fast in full sun,
    /// faster in wind.
    pub ground_drying_per_hour: i64,
    /// How many millimetres of lying snow melt per hour for each degree above freezing.
    pub snow_melt_mm_per_degree_hour: i64,
    /// How fast a thing in the open soaks in the world's hardest rain, per hour.
    pub wetting_per_hour: i64,
    /// How fast a wet thing dries per hour in dry, dark, still air.
    pub drying_per_hour: i64,
    /// How fast a fire's full heat dries a wet thing, per hour.
    pub dry_by_heat_per_hour: i64,
    /// Half the sea's rise and fall at a spring tide, centimetres (Amendment A-39).
    pub tide_amplitude_cm: i64,
    /// From one high tide to the next, seconds; zero, no tide.
    pub tidal_period_seconds: u64,
    /// Millimetres of ice formed an hour for each degree of frost, melted for each of thaw.
    pub ice_mm_per_degree_hour: i64,
    /// The deepest water, centimetres, one walks through.
    pub wade_depth_cm: i64,
    /// How thick ice must be, millimetres, to bear a walker.
    pub ice_bears_mm: i64,
    /// The hardest material a bare hand works (Amendment A-41); anything harder needs a tool no
    /// softer than it.
    pub bare_hand_hardness: i64,
    /// How far to either side of a digger a pit is broken, centimetres (Amendment A-42).
    pub pit_half_width_cm: i64,
    /// What an hour of work costs the tool that does it, hundredths of a percent of its
    /// integrity, working stuff as hard as itself (Amendments A-46, A-49).
    pub tool_wear: i64,
    /// How good a bare hand is as a tool, where the stuff is soft enough for one, in hundredths
    /// (Amendment A-49).
    pub hand_tool_quality: i64,
    /// How long one go of work takes, seconds: a blow, a handful, a spadeful (Amendment A-48).
    pub go_seconds: i64,
}

/// Tunable rules decision systems decide by (Vol. IV Ch. 2 §2.2; Amendment A-9).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MindsRules {
    /// How often a mind thinks, in seconds of simulated time.
    pub think_step_seconds: u64,
    /// Body heat, in centidegrees, below which a mind feels cold.
    pub cold_below_centi_c: i64,
    /// The age, in seconds, at which a belief is trusted half as much as a fresh one.
    pub trust_half_age_seconds: u64,
    /// How long before a mind tries again a way that proved shut, in seconds (Amendment A-61).
    pub retry_seconds: u64,
    /// What each opening on the way costs a choice.
    pub hop_cost: i64,
    /// What each hour of walking there costs it (Amendment A-70).
    pub walk_cost_per_hour: i64,
    /// What keeping a routine is worth.
    pub routine_value: i64,
    /// How much better a new choice must be before a mind abandons the one it has made.
    pub switch_margin: i64,
    /// Fatigue above which a mind is tired (Amendment A-10).
    pub tired_above: i64,
    /// Fatigue below which a resting mind is rested.
    pub rested_below: i64,
    /// How strongly a need that arose must be felt before it moves a mind (Amendment A-11).
    pub need_above: i64,
    /// What each hundredth of a percent of need beyond that line is worth, in percent.
    pub need_weight: i64,
    /// Hunger past which a mind goes looking for food (Amendment A-16).
    pub hungry_above: i64,
    /// What working one's job is worth, in its hours (Amendment A-18).
    pub work_value: i64,
    /// How far past the tired line a mind up and about its routine or work carries on
    /// (Amendment A-20).
    pub tired_margin: i64,
    /// The world's sleeping hours, `(from, to)` in whole hours; wrapping past midnight when
    /// `from > to` (Amendment A-18).
    pub sleep_hours: (i64, i64),
    /// What mending something of one's own, or one's household's, is worth (Amendment A-45).
    pub repair_value: i64,
    /// How whole, in hundredths of a percent, a thing of one's own must fall below before it is
    /// worth mending (Amendment A-46).
    pub repair_below: i64,
    /// How much more than the switch margin a rival must beat a choice by, as a percent of the
    /// choice's own score, for a mind of ordinary persistence (Amendment A-51).
    pub commitment_percent: i64,
    /// How much going somewhere colder while cold counts against a choice, as a percent of the
    /// warmth the way back would be worth, for a mind of ordinary foresight (Amendment A-51).
    pub cold_cost_percent: i64,
    /// Body heat at which the cold does harm, centidegrees: as urgent as hunger is at its worst
    /// (Amendment A-73).
    pub cold_harms_centi_c: i64,
    /// How far, in hundredths of a percent, hunger's and fatigue's urgency doubles (A-52).
    pub urgency_doubling: i64,
    /// How urgent hunger or fatigue is at one doubling.
    pub urgency_points: i64,
}

/// Tunable rules deposits follow (Amendment A-15).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResourcesRules {
    /// How often deposits regrow, in seconds.
    pub regrow_step_seconds: u64,
}

/// A deposit: a thing in the world holding a stock that regrows, and yields an item per pick
/// (Amendment A-15) — or per so much work, as hard as its make and as poor as its grade, and
/// renewing as its class says (Amendment A-41).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DepositSpec {
    /// The deposit's entity id.
    pub id: u64,
    /// What each unit is made of (a material id).
    pub made_of: u64,
    /// Each unit's size, `[half-width, half-depth, height]`, cm.
    pub size: [i64; 3],
    /// Units regrown per day.
    pub per_day: i64,
    /// The most units it holds.
    pub cap: i64,
    /// Units it holds at the start.
    pub stock: i64,
    /// How it renews: nonrenewable 1, renewable 2, threshold 3, flow 4 (Amendment A-41); `None`,
    /// renewable.
    pub renewal: Option<i64>,
    /// The units below which a threshold deposit collapses.
    pub floor: Option<i64>,
    /// Units a worker with a tool of quality 100 works loose in an hour (Amendment A-49): the
    /// deposit is a node, worked into a pile. Required: what is taken as it is, is a store
    /// (Amendment A-50).
    pub rate: Option<i64>,
    /// How many work a node at once (Amendment A-49); absent, one.
    pub slots: Option<i64>,
    /// That it grows as living things do: `[from, full, water]`.
    pub grows: Option<[i64; 3]>,
}

/// A recipe: what it needs, what it makes, where, and how long the making takes
/// (Amendment A-17).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RecipeSpec {
    /// The recipe's entity id.
    pub id: u64,
    /// What it needs: `(material, how many things made of it)`.
    pub needs: Vec<(u64, i64)>,
    /// What the product is made of (a material id).
    pub makes: u64,
    /// The product's size, `[half-width, half-depth, height]`, cm.
    pub size: [i64; 3],
    /// The workplace it is made at.
    pub at: u64,
    /// How long the product is in the making, in seconds.
    pub takes_seconds: i64,
    /// That its workplace must be burning (Amendment A-43).
    pub heat: bool,
    /// The water that turns its mill.
    pub power: Option<u64>,
    /// The wind, cm/s, that turns its mill.
    pub wind: Option<i64>,
    /// How hard a tool the maker must hold.
    pub tool: Option<i64>,
    /// How many things it makes at once; `None`, one.
    pub count: Option<i64>,
}

/// What a job does (Amendment A-18): one of the engine's closed set of mechanisms.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobWork {
    /// Bring things of a material from a source (a deposit, or a place) to the store.
    Carry {
        /// The material carried.
        material: u64,
        /// Where it is got from.
        from: u64,
    },
    /// Keep the store supplied with what a recipe makes.
    Make {
        /// The recipe.
        recipe: u64,
    },
}

/// A kind of job (Amendment A-18).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct JobSpec {
    /// The job's entity id.
    pub id: u64,
    /// What it does.
    pub work: JobWork,
    /// Its store: the place its goods go to.
    pub to: u64,
    /// How many goods it keeps in the store.
    pub keep: i64,
    /// Its hours, `(from, to)` in whole hours of the day; wrapping past midnight when
    /// `from > to`.
    pub hours: (i64, i64),
}

/// The rhythm of a settlement's residents (Amendment A-23). Their hunger and fatigue rates are
/// Living Systems' (`[rules.living]`): the same person tires at the same pace at every tier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResidentsRules {
    /// The night, `(from, to)` in whole hours.
    pub sleep_hours: (i64, i64),
    /// Working hours, `(from, to)` in whole hours.
    pub work_hours: (i64, i64),
    /// Hunger past which a resident with food at home eats.
    pub hungry_above: i64,
    /// How much a meal eases hunger.
    pub meal_nutrition: i64,
    /// Meals a finished shift earns the household.
    pub meals_per_shift: i64,
    /// How long a meal takes, in minutes.
    pub meal_minutes: i64,
    /// Walking pace, in centimetres a second.
    pub walk_speed_cm_s: i64,
    /// How far, in minutes either side, a resident's own hours may lie from the settlement's.
    pub hours_spread_minutes: i64,
    /// The body a resident is given on crossing into the scene: half-width, half-depth, height,
    /// in centimetres (Amendment A-24).
    pub body: [i64; 3],
    /// How far a resident sees once in the scene, in centimetres.
    pub sight_cm: i64,
    /// What a meal is made of, in a household's pantry in the scene (Amendment A-26): an edible
    /// material feeding exactly a meal's nutrition, a meal a unit of it (Amendment A-50). Required
    /// if any larder has a pantry.
    pub meal_material: Option<u64>,
    /// A pantry's size in the scene, `[half-width, half-depth, height]`, cm.
    pub pantry_body: Option<[i64; 3]>,
}

/// A person at the city tier (Amendment A-23): where they live and work, and how hungry they
/// begin.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResidentSpec {
    /// The resident's entity id.
    pub id: u64,
    /// Their home, a place.
    pub home: u64,
    /// Where they work, if they do.
    pub work: Option<u64>,
    /// How hungry they begin.
    pub hunger: i64,
}

/// Tunable rules Society's bonds follow (Amendment A-11).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SocietyRules {
    /// How often bonds are made and broken, in seconds.
    pub courtship_step_seconds: u64,
    /// Fondness, both ways, past which two persons become lovers.
    pub bond_above: i64,
    /// Fondness, both ways, below which lovers part.
    pub part_below: i64,
}

/// A kind of need that can arise (Amendment A-11): what makes it arise, what meets it, and its
/// rates, from the engine's closed set of mechanisms.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NeedKindSpec {
    /// The kind's entity id.
    pub id: u64,
    /// 1, from a bond; 2, from a dependence.
    pub arises: i64,
    /// 1, by presence; 2, by a dose.
    pub met_by: i64,
    /// Growth per hour unmet, hundredths of a percent.
    pub rise: i64,
    /// Easing per hour met.
    pub ease: i64,
    /// Health lost per hour, felt in full.
    pub harm: i64,
    /// For a kind that arises from dependence, the dependence past which it arises (0 for
    /// others; Amendment A-13).
    pub above: i64,
}

/// Tunable rules the information layer consumes (Vol. IV Ch. 2 §2.2; Amendment A-8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InformationRules {
    /// How often minds perceive, in seconds of simulated time.
    pub perception_step_seconds: u64,
    /// The least change of warmth, in centidegrees, a mind notices.
    pub warmth_resolution_centi_c: i64,
    /// The least change of fatigue or health, in hundredths of a percent, a mind notices.
    pub need_resolution: i64,
    /// How often fondness grows or fades, in seconds (Amendment A-11).
    pub affection_step_seconds: u64,
    /// Fondness gained per hour in another's sight, at full compatibility.
    pub affection_per_hour: i64,
    /// Fondness lost per day out of another's sight.
    pub affection_fade_per_day: i64,
}

/// Tunable metabolic rules the living domain consumes (Vol. IV Ch. 2 §2.2), as time constants
/// in simulated time (Amendment A-1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LivingRules {
    /// How often metabolism steps, in seconds of simulated time.
    pub metabolism_step_seconds: u64,
    /// Metabolic set-point body heat, in centidegrees Celsius.
    pub set_point_centi_c: i64,
    /// Time constant of the pull toward the set point, in seconds (larger = slower).
    pub warm_response_seconds: u64,
    /// Time constant of the pull toward ambient temperature, in seconds (larger = slower).
    pub cold_response_seconds: u64,
    /// Fatigue gathered per waking hour, in hundredths of a percent (Amendment A-10).
    pub tire_per_hour: i64,
    /// Fatigue shed per hour of rest.
    pub rest_per_hour: i64,
    /// Body heat, in centidegrees, below which the cold harms.
    pub hypothermia_below_centi_c: i64,
    /// Health lost per degree below that line, per hour.
    pub cold_harm_per_degree_hour: i64,
    /// The highest fall, in centimetres, that does no harm.
    pub safe_fall_cm: i64,
    /// Health lost per metre fallen beyond the safe drop.
    pub fall_harm_per_metre: i64,
    /// Health recovered per hour while nothing harms.
    pub heal_per_hour: i64,
    /// Dependence lost per day without the substance (Amendment A-13).
    pub dependence_fade_per_day: i64,
    /// Hunger gathered per hour (Amendment A-16).
    pub hunger_per_hour: i64,
    /// How far past not hungry a meal can fill a body (Amendment A-52).
    pub satiety_reserve: i64,
    /// Hunger past which a body is starving.
    pub starving_above: i64,
    /// Health lost per hour while starving.
    pub starving_harm_per_hour: i64,
    /// How strong the world's people are unless declared otherwise, in hundredths of a percent
    /// (Amendment A-27). Absent: only those declared have any strength.
    pub strength: Option<i64>,
    /// Health lost per hour in the full heat of a fire (Amendment A-28).
    pub burn_harm_per_hour: i64,
    /// The heat, of a fire's full heat, that a body bears unharmed (Amendment A-72).
    pub burns_above: i64,
    /// Health lost per hour breathing thick smoke (Amendment A-32).
    pub smoke_harm_per_hour: i64,
    /// The wind on a body, cm/s, that doubles how fast it takes the air's temperature
    /// (Amendment A-38).
    pub chill_wind_cm_s: i64,
    /// How much faster again a soaked body takes it, hundredths of a percent.
    pub wet_chill_percent: i64,
}

/// One region the world begins with (Vol. IV Ch. 4, generation): an id, a starting
/// temperature, and an optional elevation, in fixed-point centi-units.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RegionSpec {
    /// The region entity's raw id.
    pub id: u64,
    /// Its initial temperature, in centidegrees Celsius.
    pub temperature_centi_c: i64,
    /// Its elevation in centimetres above the datum, if the package specifies one.
    pub elevation: Option<i64>,
}

/// One organism the world begins with (Vol. IV Ch. 4, generation): an id, the region it
/// inhabits (seeded as a containment fact), and its starting body heat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OrganismSpec {
    /// The organism entity's raw id.
    pub id: u64,
    /// The raw id of the region it inhabits (seeded as `contained_in`).
    pub region_id: u64,
    /// Its initial body heat, in centidegrees Celsius.
    pub body_heat_centi_c: i64,
}

/// A seeded containment link (Vol. III Ch. 1 §1.8): `child` exists within `parent`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ContainmentSpec {
    /// The contained entity's raw id.
    pub child_id: u64,
    /// The container entity's raw id.
    pub parent_id: u64,
}

/// A seeded undirected adjacency edge (Vol. III Ch. 1 §1.5): regions `a` and `b` border each
/// other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AdjacencySpec {
    /// One region's raw id.
    pub a: u64,
    /// The neighbouring region's raw id.
    pub b: u64,
}

/// A body of water the world declares (Amendment A-39).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WaterSpec {
    /// The place that is water.
    pub id: u64,
    /// Pond 1, river 2, sea 3.
    pub kind: i64,
    /// How deep it stands at rest, in centimetres.
    pub depth_cm: i64,
    /// How deep it may stand before it tops its banks.
    pub bank_cm: i64,
    /// How much land drains into it, in square metres.
    pub catchment_m2: i64,
    /// How fast it drains what stands above its rest, the time constant in seconds.
    pub drain_seconds: i64,
}

/// A region's seeded exposure to the open sky (Vol. III Ch. 1 §1.6), in hundredths of a
/// percent (0..=10000): sealed chamber 0, cave mouth or canopy partial, open ground full.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ExposureSpec {
    /// The region entity's raw id.
    pub region_id: u64,
    /// Its exposure, 0..=10000.
    pub exposure: i64,
}

/// A seeded local position of an entity within its immediate container (Vol. III Ch. 1 §1.3),
/// in centimetres. Z is optional (absent = 0, ground level).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PositionSpec {
    /// The entity's raw id.
    pub entity_id: u64,
    /// Local X in centimetres.
    pub x: i64,
    /// Local Y in centimetres.
    pub y: i64,
    /// Local Z (height) in centimetres, if specified.
    pub z: Option<i64>,
}

/// A seeded portal (Vol. III Ch. 1 §1.5): a located connection from a spot in `host_region`
/// to `dest_region`. The portal is an entity placed in its host at (x, y[, z]); it leads to
/// its destination. Z optional.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PortalSpec {
    /// The portal entity's raw id.
    pub portal_id: u64,
    /// The region the portal is located in.
    pub host_region: u64,
    /// The region the portal leads to.
    pub dest_region: u64,
    /// Local X of the portal within its host, in centimetres.
    pub x: i64,
    /// Local Y of the portal within its host, in centimetres.
    pub y: i64,
    /// Local Z of the portal within its host, if specified.
    pub z: Option<i64>,
}

/// A world-pinned danger value for a portal (Vol. III Ch. 1 §1.11), 0..=10000 -- overrides
/// the height-derived default.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PortalDangerSpec {
    /// The portal entity's raw id.
    pub portal_id: u64,
    /// Its fixed danger, 0..=10000.
    pub danger: i64,
}
