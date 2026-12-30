//! Fact-type declarations owned by the Physical Reality domain (Appendix A; Vol. III Ch. 1).
//!
//! Physical Reality owns the stage: space (position, containment, elevation), connectivity,
//! and environmental state (Vol. III Ch. 1 §1.3). Every fact type appears exactly once, in
//! its owner's schema — one fact, one owner (Appendix A). Values are fixed-point integers,
//! never floats, so committed state carries no floating-point nondeterminism (Vol. V Ch. 4);
//! scales are this domain's convention. Consumers read these facts freely, by id
//! (Vol. III Ch. 12 §12.1).
//!
//! Both cardinalities are represented here. Cardinality-one facts (immediate containment,
//! scalar fields) hold at most one value per entity; cardinality-many facts — a region's
//! several neighbours in a topology ([`ADJACENT_TO`], §1.5) and the several portals a region
//! hosts ([`HAS_PORTAL`], §1.5), and a location's several overlapping regions ([`IN_REGION`],
//! §1.7) — are set-valued, which the store and the owning [`crate::PhysicalDomain`]'s
//! cardinality declaration support directly.

use kernel::fact::FactType;

// ---- Space -----------------------------------------------------------------------------

/// An entity's immediate container — the region or container it exists *within*
/// (Vol. III Ch. 1 §1.8). Single-valued: the innermost enclosing entity. Hierarchical
/// containment (planet ⊃ continent ⊃ region ⊃ …) is walked by following this link upward;
/// it is state, not immutable structure (§1.8, Dynamic Containment). Value is an entity ref.
pub const CONTAINED_IN: FactType = FactType::new("physical.space.contained_in");

/// The regions an entity belongs to *beyond* its containment chain — its overlapping
/// classifications (Vol. III Ch. 1 §1.7). A **cardinality-many** relationship: one farmhouse
/// lies in a county (its container) and also in a watershed, a climate zone, and a fox's
/// territory, none of which nest inside one another. Value is an entity ref to a region.
///
/// Membership means *lies wholly within*, and it is inherited: whatever an entity contains
/// lies in that entity's regions too, and a region that is itself a member of a larger region
/// passes that membership on (see [`crate::regions`]). Containment stays the single hierarchy
/// that gives a location its coordinate frame (§1.8); this fact carries every other
/// grouping, so "Cardinal intentionally avoids forcing locations into a single hierarchy"
/// (§1.7) without a second frame to reconcile. A region need not be geometric or contiguous:
/// an island nation is the islands that name it here (§1.7). Membership is state, not
/// structure — a herd entering a territory is an Add, leaving it a Remove (§1.8, Dynamic
/// Containment).
pub const IN_REGION: FactType = FactType::new("physical.space.in_region");

/// A location's elevation, as fixed-point centimetres above a world datum (Vol. III Ch. 1
/// §1.3, elevation). May be negative (below the datum). A spatial property of place.
pub const ELEVATION: FactType = FactType::new("physical.space.elevation");

/// An entity's position within its immediate container: a three-component value
/// ([`Value::Vec3`](kernel::value::Value::Vec3)) of fixed-point centimetres `[x, y, z]` in the
/// container's local frame — `+x` to the container's right (east, if it faces north), `+y`
/// ahead (north), `+z` up (Vol. III Ch. 1 §1.3; Amendment A-3). It is where the entity's
/// **base** sits: the point it stands or rests on. One fact, written atomically.
///
/// Space is representation-independent (§1.4) — coordinates are one representation a world may
/// choose; consumers ask spatial questions (`crate::space`, `crate::nearby`) rather than reading
/// this directly, not least because while an entity is in motion this fact holds where its
/// current segment *began* ([`MOTION_TARGET`]). Positions compose up the containment hierarchy,
/// rotated by each container's [`HEADING`], to give the relative position of any two entities
/// in the same hierarchy. Absent means the container's origin.
pub const POSITION: FactType = FactType::new("physical.space.position");

/// A body's size, as a three-component value of centimetres `[half_width, half_depth, height]`
/// (Amendment A-3): it spans `half_width` to either side of its base along its own x axis,
/// `half_depth` fore and aft along its y axis, and `height` upward from its base. Turned by the
/// body's [`HEADING`]. Absent means the body is a point. Size is what answers *does it fit*,
/// *what does it overlap*, and *what is it resting on*.
pub const BODY_SIZE: FactType = FactType::new("physical.body.size");
/// How big a body will be when it is grown (Amendment A-118).
pub const GROWN_SIZE: FactType = FactType::new("physical.body.grown_size");

/// A body's facing, in hundredths of a degree, as a compass bearing within its container's
/// frame: 0 faces `+y` (north), 9000 faces `+x` (east), increasing clockwise; always in
/// `0..36000` (Amendment A-3). A container's heading also orients the frame of everything in it
/// — when a ship turns, its deck turns with it. Absent means 0. Pitch and roll are not yet
/// represented.
pub const HEADING: FactType = FactType::new("physical.body.heading");

/// Where a moving body is heading: the end of its current straight segment, as a
/// three-component value of centimetres in its container's frame (Amendment A-3). Its
/// [`POSITION`] holds where the segment began. Present only while the body has a segment;
/// cleared when it settles.
pub const MOTION_TARGET: FactType = FactType::new("physical.motion.target");

/// The tick a body's current segment began (it was at its [`POSITION`] then).
pub const MOTION_START: FactType = FactType::new("physical.motion.start");

/// The tick a body's current segment ends (it is at its [`MOTION_TARGET`] from then on).
/// Between the two ticks its position is interpolated along the segment — derived, never
/// stored, so nothing is written while it travels.
pub const MOTION_END: FactType = FactType::new("physical.motion.end");

/// The regions directly connected to this one in a topology (Vol. III Ch. 1 §1.5). A
/// **cardinality-many** relationship: a region has several neighbours. Value is an entity
/// ref; seed both directions for an undirected edge. Distinct topologies (roads, rivers)
/// would be distinct fact types layered over the same regions, not a single graph
/// (Vol. III Ch. 1 §1.5, No Single Topology).
pub const ADJACENT_TO: FactType = FactType::new("physical.space.adjacent_to");

/// The destination a portal leads to -- the region on its far side (Vol. III Ch. 1 §1.5,
/// spatial connectivity; "Connected", §1.6). A portal is any located connection between
/// regions: a door, window, hatch, staircase, or a magical gate into a pocket region. The
/// portal is an entity, located in its host region (contained_in + position); this fact is
/// its far side. Single-valued and changeable -- a gangplank or a re-targetable gate just
/// Sets a new destination. This is CONNECTIVITY, distinct from adjacency: two rooms may
/// border yet be disconnected if no portal joins them (§1.5, "adjacent yet effectively
/// disconnected").
pub const LEADS_TO: FactType = FactType::new("physical.space.leads_to");

/// The set of portals a region hosts -- its exits (Vol. III Ch. 1 §1.5). A **cardinality-many**
/// relationship: a region may have several portals (a room with two doors and a window). Each
/// value is a portal entity, itself located within the region and carrying a [`LEADS_TO`]
/// destination.
pub const HAS_PORTAL: FactType = FactType::new("physical.space.has_portal");

/// How dangerous it is to traverse a portal, 0..=10000 (Vol. III Ch. 1 §1.11, physical
/// constraints). The *effective* danger, written every tick by the danger system: if a world
/// pins [`PORTAL_DANGER_OVERRIDE`] the system echoes it; otherwise it derives danger from the
/// portal's height above the ground (a 3rd-storey window is perilous, a ground-floor door is
/// not) -- with room for weather to raise it later (a storm-lashed ledge). Consumers read
/// this fact.
pub const PORTAL_DANGER: FactType = FactType::new("physical.space.portal_danger");

/// A world-authored fixed danger for a portal, 0..=10000 (optional). When present it pins
/// [`PORTAL_DANGER`] to this value regardless of height or weather -- a magically warded gate
/// that is always deadly, or a padded chute that never is.
pub const PORTAL_DANGER_OVERRIDE: FactType = FactType::new("physical.space.portal_danger_override");

/// How open a location is to the outside sky, in hundredths of a percent (0..=10000)
/// (Vol. III Ch. 1 §1.6, Enclosed / Exposed; §1.11, sheltered). Full is open ground under
/// open sky; a forest floor or cave mouth is partial; a sealed chamber is 0. Surface-weather
/// systems scale their effect by this, so enclosed places get muted swings, no rain, and
/// darkness. A location with no exposure fact is treated as fully exposed.
pub const EXPOSURE: FactType = FactType::new("physical.space.exposure");

/// How far north of the equator a place lies, in hundredths of a degree (negative is south;
/// Amendment A-34): how high the sun stands there, and when the seasons fall. World data,
/// inherited down the nesting; a place with none lies at the world's latitude.
pub const LATITUDE: FactType = FactType::new("physical.space.latitude");

// ---- Constraints, ground, and travel (Vol. III Ch. 1 §1.11; Amendment A-4) --------------

/// Whether a body is **solid**: nothing may pass through it or stand inside it (Vol. III Ch. 1
/// §1.11, "Solid objects cannot occupy the same space"). Boolean; absent means not solid. A
/// solid body with a size is an obstacle to travel, and its top is something to stand on.
pub const SOLID: FactType = FactType::new("physical.body.solid");

/// Whether a body is **opaque**: it blocks sight (§1.11, "Walls block vision"). Boolean; absent
/// means transparent. Independent of [`SOLID`]: a glass pane is solid and not opaque. On a
/// portal it means "opaque when closed" — a shut door hides, a shut window does not.
pub const OPAQUE: FactType = FactType::new("physical.body.opaque");

/// Whether a region is **enclosed**: walled, so movement and sight cross its boundary only
/// through its portals (Amendment A-4). Boolean; absent means open — a field within a farm,
/// a glade within a forest.
pub const ENCLOSED: FactType = FactType::new("physical.space.enclosed");

/// Whether a portal is open (§1.11, "Closed doors prevent movement"). Boolean; absent means
/// open. A closed portal passes nothing, and passes sight only if it is not [`OPAQUE`].
pub const PORTAL_OPEN: FactType = FactType::new("physical.space.portal_open");

/// The other face of the same opening: the portal on the far side that whatever passes through
/// this one emerges from (Amendment A-4). An entity reference; absent means the far side is
/// found by nearness (the destination's portal back, closest to this one).
pub const PORTAL_FAR_SIDE: FactType = FactType::new("physical.space.portal_far_side");

/// Whether a body is **mobile**: a free body that falls when unsupported and can travel
/// (Amendment A-4). Boolean; absent means fixed in place — a room, a wall, a tree, a portal.
pub const MOBILE: FactType = FactType::new("physical.body.mobile");

/// A region's terrain grid spacing, in centimetres: the distance between neighbouring height
/// samples along each axis of the region's frame (Amendment A-4). Present only on a region with
/// terrain; together with [`TERRAIN_SAMPLE`] it is a heightfield whose sample `[column, row]`
/// stands at `(column × spacing, row × spacing)` in the region's frame.
pub const TERRAIN_SPACING: FactType = FactType::new("physical.terrain.spacing");

/// A region's terrain heights: a **cardinality-many** set of three-component samples
/// `[column, row, height]` (height in centimetres in the region's frame). Ground between samples
/// is interpolated; where a region has no sample, its ground is its frame's level floor. Stored
/// as a set so each sample is its own fact — terrain can be dug or raised one sample at a time —
/// and read by value range, never whole (`CommittedView::read_range`).
pub const TERRAIN_SAMPLE: FactType = FactType::new("physical.terrain.sample");

/// Where a body has been asked to go (Appendix A, Ruling 13): an entity reference — a region to
/// enter, or a thing to reach. Proposed by whatever decides (a player's action, an NPC's
/// choice); carried out by Physical Reality's travel system, which clears it on arrival.
pub const TRAVEL_TO: FactType = FactType::new("physical.travel.to");

/// How fast a body has been asked to travel, in centimetres per simulated second (Ruling 13).
pub const TRAVEL_SPEED: FactType = FactType::new("physical.travel.speed");

/// How far to stand clear of a thing, in centimetres (Amendment A-57): with this, a body asked to
/// travel to a thing in its own place goes instead to where it stands at least so far from it, or
/// as far as the place allows. Cleared with the journey, by Physical Reality on arrival.
pub const TRAVEL_CLEAR: FactType = FactType::new("physical.travel.clear");

/// Whether a body's travel is currently **blocked**: no open way it fits through leads where
/// it was asked to go (Ruling 13). Boolean, written by the travel system — set when the way
/// closes, cleared when it opens — so a decider can notice and reconsider. Absent means not
/// blocked.
pub const TRAVEL_BLOCKED: FactType = FactType::new("physical.travel.blocked");

/// The way a body last came (Amendment A-71): a cardinality-many set of entity references — both
/// faces of every opening it passed, and every place without walls whose edge it crossed, in the
/// last tick in which it passed or crossed any. Where ticks are long that is several, and it
/// stands in none of the places between. Written by Physical Reality only when a body changes
/// places; the information layer reads it while it is fresh.
pub const CAME_BY: FactType = FactType::new("physical.travel.came_by");

/// A decider's intent that a body open a door (Appendix A, Ruling 13 as amended by A-5): an
/// entity reference to the portal. Carried out by Physical Reality only if the body is within
/// reach of it — both faces of the opening then open together — and cleared either way.
pub const ACT_OPEN: FactType = FactType::new("physical.act.open");

/// A decider's intent that a body shut a door; as [`ACT_OPEN`].
pub const ACT_CLOSE: FactType = FactType::new("physical.act.close");

/// A decider's intent that a body turn to face a compass bearing (hundredths of a degree, as
/// [`HEADING`]). Carried out for a mobile body; cleared either way.
pub const ACT_FACE: FactType = FactType::new("physical.act.face");

/// What a body with sight could see at the last sight step (Amendment A-8): a cardinality-many
/// set of entity references — everything within its sight range, along a clear line, standing
/// in light enough to see by. Written by Physical Reality, only where it changes; read by the
/// information layer, which decides what becomes observation and belief (Vol. II Ch. 4).
pub const IN_VIEW: FactType = FactType::new("physical.sense.in_view");

/// The place a body with sight took in whole at the last sight step (Amendment A-40): the place
/// it stood in, lit, every corner of its floor within its sight, and nothing in it that could
/// hide anything. Absent when it could not — in the dark, in a yard with a house standing in it,
/// with its eyes shut. Written by Physical Reality only where it changes, with [`IN_VIEW`]. It
/// names the place the view was taken in, so a mind just arrived somewhere does not judge its new
/// place by the view from its old one.
pub const SEEN_WHOLE: FactType = FactType::new("physical.sense.seen_whole");

/// How far a body can see, in centimetres — **Living Systems'** fact (its sensory capability,
/// Appendix A), consumed here by its stable id to bound what is in view. Naming an id is not
/// importing code (Vol. III Ch. 12 §12.1).
pub const SIGHT_RANGE: FactType = FactType::new("living.sense.sight_range");

/// A decider's intent that a body rest — **Living Systems'** fact (Appendix A, Ruling 15),
/// consumed here by its stable id: a body asked to rest that is still has its eyes shut
/// (Amendment A-40).
pub const REST: FactType = FactType::new("living.act.rest");

/// What a body last tried and could not do (Amendment A-5): an entity reference to the door it
/// could not reach, or to itself if it could not turn. Written by Physical Reality so a decider
/// can notice and reconsider; cleared by the body's next act that succeeds.
pub const ACT_REFUSED: FactType = FactType::new("physical.act.refused");

/// How far a body fell in its most recent fall, in centimetres (Amendment A-4): written when the
/// fall begins, so a consumer — Living Systems judging an injury (Appendix A, Ruling 9) — can
/// read what gravity did without Physical Reality deciding what it meant.
pub const FALL_HEIGHT: FactType = FactType::new("physical.body.fall_height");

// ---- Environmental state (facets of one shared environment, Vol. III Ch. 1 §1.10) ------

/// Ambient temperature of a location, as fixed-point centidegrees Celsius. Owned by Physical
/// Reality; consumed by Living Systems, Ecology, Economy (Appendix A). "A deer experiences
/// cold; the forest owns the temperature" (Vol. III Ch. 1 §1.10).
pub const TEMPERATURE: FactType = FactType::new("physical.environment.temperature");

/// Illumination at a location, as fixed-point hundredths of a percent (0..=10000). A field
/// that moves across the landscape with the sun (Vol. III Ch. 1 §1.10, Time and Change).
pub const ILLUMINATION: FactType = FactType::new("physical.environment.illumination");

/// Relative humidity at a location, as fixed-point hundredths of a percent (0..=10000)
/// (Vol. III Ch. 1 §1.10, environmental state).
pub const HUMIDITY: FactType = FactType::new("physical.environment.humidity");

/// A climate's normal humidity — what its weather departs from — in hundredths of a percent
/// (Amendment A-35). World data: a fen is wetter than a dry valley. Absent, the world's baseline.
pub const HUMIDITY_NORMAL: FactType = FactType::new("physical.environment.humidity_normal");

/// How much of a climate's sky is cloud, in hundredths of a percent (Amendment A-35): it forms as
/// the air grows humid, dims the day, and holds back the day's warmth and the night's cold.
/// Absent, a clear sky.
pub const CLOUD: FactType = FactType::new("physical.environment.cloud");

/// How hard it is raining on a climate, in hundredths of a millimetre of water an hour
/// (Amendment A-35). Absent, it is not.
pub const RAIN: FactType = FactType::new("physical.environment.rain");

/// How hard it is snowing on a climate, in hundredths of a millimetre of water an hour
/// (Amendment A-35): what would have been rain, falling below the world's snow line. Absent, it
/// is not.
pub const SNOW: FactType = FactType::new("physical.environment.snow");

/// How thick the fog is over a climate, in hundredths of a percent (Amendment A-35): it forms in
/// still air near saturation and shortens sight, as smoke does. Absent, there is none.
pub const FOG: FactType = FactType::new("physical.environment.fog");

/// How wet a climate's ground is, in hundredths of a percent of what it holds (Amendment A-38):
/// rain and melting snow soak in; dry air, sun, and wind dry it. Absent, dry.
pub const GROUND_WATER: FactType = FactType::new("physical.environment.ground_water");

/// How deep snow lies over a climate, in millimetres (Amendment A-38). Absent, none.
pub const SNOW_DEPTH: FactType = FactType::new("physical.environment.snow_depth");

/// How wet a thing or a body is, in hundredths of a percent (Amendment A-38): soaked by rain and
/// snow in the open, dried by the air. Wet things burn less readily. Open to anyone — a bucket of
/// water may be thrown. Absent, dry.
pub const WETNESS: FactType = FactType::new("physical.body.wetness");

/// That a place is water, and what kind (Amendment A-39): [`crate::water::POND`], `RIVER`, or
/// `SEA`. World data.
pub const WATER_KIND: FactType = FactType::new("physical.water.kind");

/// How deep a body of water stands at rest, in centimetres. World data.
pub const WATER_NORMAL: FactType = FactType::new("physical.water.normal");

/// How deep a body of water may stand before it tops its banks, in centimetres. World data.
pub const WATER_BANK: FactType = FactType::new("physical.water.bank");

/// How fast a body of water drains what stands above its normal depth: the time constant, in
/// seconds. World data.
pub const WATER_DRAIN_SECONDS: FactType = FactType::new("physical.water.drain_seconds");

/// How much land drains into a body of water, in square metres. World data.
pub const CATCHMENT: FactType = FactType::new("physical.water.catchment");

/// The water a pond or river flows on into (an entity reference). World data.
pub const DRAINS_TO: FactType = FactType::new("physical.water.drains_to");

/// The low ground a body of water floods when it tops its banks: a set of places. World data.
pub const FLOODS: FactType = FactType::new("physical.water.floods");

/// How deep a body of water stands now, in centimetres (Amendment A-39).
pub const WATER_LEVEL: FactType = FactType::new("physical.water.level");

/// How deep floodwater stands over a place, in centimetres (Amendment A-39). Absent, dry.
pub const FLOOD_DEPTH: FactType = FactType::new("physical.water.flood_depth");

/// How thick the ice on a body of water is, in millimetres (Amendment A-39). Absent, none.
pub const ICE: FactType = FactType::new("physical.water.ice");

/// Atmospheric pressure at a location, in decapascals (hPa x 10) as fixed-point
/// (Vol. III Ch. 1 §1.10). Falls with elevation and drifts with weather; the pressure
/// gradient between adjacent regions is what drives wind.
pub const PRESSURE: FactType = FactType::new("physical.environment.pressure");

/// Wind speed at a location, in centimetres per second (Vol. III Ch. 1 §1.10, "Wind flows").
/// Magnitude only; direction is [`WIND_TOWARD`].
pub const WIND_SPEED: FactType = FactType::new("physical.environment.wind_speed");

/// That an entity is a place one can be in, rather than a thing (Amendment A-30): a climate, a
/// declared place, a room. World data. A place without walls — open ground, a street, a ruin — can
/// be walked into and out of anywhere along its edge, not only through its openings.
pub const PLACE: FactType = FactType::new("physical.space.place");

/// A storm the world declares over a region (Amendment A-29): a set of `[from, to, wind]` — the
/// seconds since the world began that it blows between, and its wind in centimetres per second.
/// While it blows, the region's wind is at least the storm's.
pub const STORM: FactType = FactType::new("physical.environment.storm");

/// The neighbouring region the wind blows toward — wind's direction expressed *in the
/// graph* rather than as a compass bearing, since space is representation-independent
/// (Vol. III Ch. 1 §1.4; "downwind" is a spatial relation, §1.6). An entity ref to the
/// downwind region; absent when the air is calm.
pub const WIND_TOWARD: FactType = FactType::new("physical.environment.wind_toward");

/// Weather's current departure from a region's normal temperature, in **sub-units**:
/// [`ANOMALY_SCALE`] × centidegrees (i.e. millionths of a degree). A mean-reverting quantity
/// the weather system steps (Vol. III Ch. 1 §1.10; Amendment A-1); temperature carries its
/// rounded, damped effect. Kept at fine resolution so the small per-step change at a short tick
/// length is never rounded away. Absent means "normal" (zero).
pub const TEMPERATURE_ANOMALY: FactType = FactType::new("physical.environment.temperature_anomaly");

/// Weather's current departure from a region's baseline humidity, in sub-units
/// ([`ANOMALY_SCALE`] × hundredths of a percent). See [`TEMPERATURE_ANOMALY`].
pub const HUMIDITY_ANOMALY: FactType = FactType::new("physical.environment.humidity_anomaly");

/// Weather's current departure from a region's baseline pressure, in sub-units
/// ([`ANOMALY_SCALE`] × decapascals). See [`TEMPERATURE_ANOMALY`].
pub const PRESSURE_ANOMALY: FactType = FactType::new("physical.environment.pressure_anomaly");

// ---- Materials (Vol. III Ch. 1 §1.9) ---------------------------------------------------
//
// Materials describe what reality is *composed of*. Cardinal never prescribes a material
// catalogue: a material is an entity that exposes *properties*, not a name (§1.9, Designer
// Note "Properties Over Names"). A physical object references the materials it is made of
// through [`MADE_OF`]; higher domains (Resources, Conflict, Knowledge — Appendix A) reason
// about the properties, never about "wood" or "steel". Composites are expected, not
// exceptional, so [`MADE_OF`] is cardinality-many. Each property below is optional: a
// material exposes only the characteristics it has, and a consumer asks through
// [`crate::materials`] rather than depending on which facts are present.

/// The materials a physical object is composed of (Vol. III Ch. 1 §1.9). A **cardinality-many**
/// relationship: an object may be a composite of several materials (a house of timber, glass,
/// and steel). Each value is a material entity — itself carrying the property facts below.
pub const MADE_OF: FactType = FactType::new("physical.material.made_of");

/// A material's density, in kilograms per cubic metre (Vol. III Ch. 1 §1.9). A property of the
/// material entity, read by consumers that reason about mass and buoyancy.
pub const MATERIAL_DENSITY: FactType = FactType::new("physical.material.density");

/// A material's hardness / structural strength, 0..=10000 (a normalized property, hundredths
/// of a percent). Governs whether it survives applied stress: a structure fails at its
/// weakest material, not because of what it is named (§1.9, the bridge that "fails because the
/// material cannot support the required stress").
pub const MATERIAL_HARDNESS: FactType = FactType::new("physical.material.hardness");

/// How good a tool made of a material is, in hundredths (Amendment A-49): a worker with a tool of
/// quality 100 works a node at its rate. Absent, the material is no tool.
pub const MATERIAL_TOOL_QUALITY: FactType = FactType::new("physical.material.tool_quality");

/// A material's specific heat capacity, in joules per kilogram-kelvin (Vol. III Ch. 1 §1.9).
/// How much energy it takes to change the material's temperature — its thermal inertia. Read
/// by environmental simulation; a high-capacity mass resists the diurnal swing.
pub const MATERIAL_THERMAL_CAPACITY: FactType = FactType::new("physical.material.thermal_capacity");

/// A material's flammability, 0..=10000 (normalized). Zero is inert; higher ignites more
/// readily. Fire spreads where nearby materials satisfy ignition conditions (§1.9), so a
/// composite's fire behaviour follows its most flammable constituent.
pub const MATERIAL_FLAMMABILITY: FactType = FactType::new("physical.material.flammability");

/// A material's conductivity, 0..=10000 (normalized) — thermal/electrical transport
/// (Vol. III Ch. 1 §1.9). Read by consumers reasoning about heat flow or current.
pub const MATERIAL_CONDUCTIVITY: FactType = FactType::new("physical.material.conductivity");

/// A material's toxicity, 0..=10000 (normalized). Zero is inert; higher is more hazardous to
/// living systems (Vol. III Ch. 1 §1.9). A composite is as hazardous as its most toxic part.
pub const MATERIAL_TOXICITY: FactType = FactType::new("physical.material.toxicity");

/// How far a material can be taken into a body, 0..=10000 (Amendment A-12): zero is not food,
/// drink, or anything else a body can consume. Only a thing made entirely of edible materials can
/// be consumed.
pub const MATERIAL_EDIBLE: FactType = FactType::new("physical.material.edible");

/// How much a unit of a material feeds a body, 0..=10000 — how far eating one thing made of it
/// lowers hunger (Amendment A-16).
pub const MATERIAL_NUTRITION: FactType = FactType::new("physical.material.nutrition");

/// How strongly a dose of a material acts on a body, 0..=10000 (Amendment A-13).
pub const MATERIAL_POTENCY: FactType = FactType::new("physical.material.potency");

/// How much dependence each dose of a material builds, 0..=10000 (Amendment A-13).
pub const MATERIAL_HABIT: FactType = FactType::new("physical.material.habit");

/// How whole a thing or a walled place is, in hundredths of a percent (Amendment A-27): absent
/// means whole, so only what has been damaged carries it. Changes add up — damage and repair in one
/// tick both apply (Vol. III Ch. 12) — held within nothing and whole. Open to any proposer
/// (Appendix A, Ruling 9); Physical Reality breaks what reaches nothing.
pub const INTEGRITY: FactType = FactType::new("physical.body.integrity");

/// That a thing or a walled place is broken (Amendment A-27): a thing is its own wreckage — flat,
/// not solid, not opaque, still its materials — a walled place a ruin, its walls down, a door
/// broken open. Only Physical Reality's own systems record it.
pub const BROKEN: FactType = FactType::new("physical.body.broken");

/// What a broken thing was, to be again if mended whole (Amendment A-31): `[height, flags, 0]`,
/// its height in centimetres and, in `flags`, whether it was solid (1), opaque (2), and walled (4).
pub const WHOLE_SHAPE: FactType = FactType::new("physical.body.whole_shape");

/// Grams of a thing's stuff laid by for mending it (Amendment A-44): what was brought to it and
/// not yet worked in. Absent, none.
pub const MEND_MATERIAL: FactType = FactType::new("physical.body.mend_material");

/// How fast a workplace wears while something is in the making at it, in hundredths of a percent
/// of its integrity an hour (Amendment A-46): world data. Absent, it does not wear.
pub const WEAR_PER_HOUR: FactType = FactType::new("physical.body.wear_per_hour");

/// The recipe a maker has in the making — **Economy's** fact, read by its published id to wear
/// the workplace it is made at (Amendment A-46).
pub const ECON_MAKING: FactType = FactType::new("economy.making");

/// Where a recipe is made — **Economy's** fact, read by its published id (Amendment A-46).
pub const ECON_RECIPE_AT: FactType = FactType::new("economy.recipe.at");

/// A decider's intent that a body mend a thing (Amendment A-31): an entity reference. Carried out
/// only with a tool in hand no softer than the thing's weakest material, on a thing within reach
/// — or the place one stands in. Cleared either way.
pub const ACT_MEND: FactType = FactType::new("physical.act.mend");

/// How hard a body was struck by something falling on it, as the height of a fall that would
/// strike as hard, in centimetres — a report, with the tick it happened (Amendment A-31), for
/// whoever judges what it does to a body.
pub const IMPACT: FactType = FactType::new("physical.body.impact");

/// How hard blows landed on a body the last time any did (Amendment A-59), in the units of hardness,
/// all of a tick's together. Living Systems judges what they do to it.
pub const BLOW: FactType = FactType::new("physical.body.blow");

/// What a body last did to someone, or to what is someone's (Amendment A-59): one of the `DID_*`
/// codes, written each time it does. Who thinks what of it is for those who see it.
pub const DID: FactType = FactType::new("physical.body.did");

/// To whom, or to what, a body did what [`DID`] says.
pub const DID_TO: FactType = FactType::new("physical.body.did_to");

/// What a body last put into a store (Amendment A-64): a fact about the pair (body, material),
/// `[store, units, 0]`.
pub const STORED: FactType = FactType::new("physical.body.stored");

/// [`DID`]: took the thing up.
pub const DID_TAKE: i64 = 1;
/// [`DID`]: put something into the hands of the body.
pub const DID_GIVE: i64 = 2;
/// [`DID`]: struck the body or the thing.
pub const DID_STRIKE: i64 = 3;
/// [`DID`]: mended the thing.
pub const DID_MEND: i64 = 4;
/// [`DID`]: set the thing alight.
pub const DID_LIGHT: i64 = 5;

/// A decider's intent that a body strike a thing (Amendment A-27): an entity reference. Carried out
/// only within reach, on a thing made of something with a known weight; a blow no harder than the
/// thing's weakest material leaves no mark and is refused. Cleared either way.
pub const ACT_STRIKE: FactType = FactType::new("physical.act.strike");

/// How fiercely a thing or a walled place burns, in hundredths of a percent (Amendment A-28):
/// absent means it is not burning. It grows toward what its most flammable material allows,
/// consumes its integrity, heats what lies near it, and lights its place. Only Physical
/// Reality's own systems write it.
pub const BURNING: FactType = FactType::new("physical.fire.burning");

/// A push given a thing (Amendment A-33): how far to move it, `[x, y, 0]` centimetres in its
/// place's frame. Open to anyone — the wind, a shove. Pushes in one tick add up; Physical
/// Reality moves the thing, if nothing else has hold of it this tick, and clears the push.
pub const ACT_PUSH: FactType = FactType::new("physical.act.push");

/// How thick the smoke is in a walled place, in hundredths of a percent (Amendment A-32): it
/// rises from what burns there and clears through the place's open openings. Absent, or in the
/// open, there is none. It shortens sight and harms breathing.
pub const SMOKE: FactType = FactType::new("physical.environment.smoke");

/// That a fire is kept (Amendment A-28): a hearth's fire, tended — it neither consumes what it
/// burns in nor dies down. Declared by the world.
pub const KEPT_FIRE: FactType = FactType::new("physical.fire.kept");

/// A decider's intent that a body set fire to a thing (Amendment A-28): an entity reference.
/// Carried out only with a flame to hand — something burning held, or within reach — on a thing
/// within reach or in hand that can burn. Cleared either way.
pub const ACT_IGNITE: FactType = FactType::new("physical.act.ignite");

/// How much heat from fire a body is taking, in hundredths of a percent (Amendment A-28): a
/// report, absent when none, for whoever judges what heat does to a body.
pub const HEAT_EXPOSURE: FactType = FactType::new("physical.body.heat_exposure");

/// The fire a body takes most of its heat from (Amendment A-57): an entity reference, reported and
/// cleared with [`HEAT_EXPOSURE`].
pub const HEAT_FROM: FactType = FactType::new("physical.body.heat_from");

/// How strong an organism is, in hundredths of a percent — **Living Systems'** capability, read
/// by its published id to judge a blow (Amendment A-27).
pub const STRENGTH: FactType = FactType::new("living.capability.strength");

/// A decider's intent that a body take hold of a thing (Appendix A, Ruling 16): an entity
/// reference. Carried out only within reach and for a thing whose weight is known and bearable;
/// cleared either way.
pub const ACT_TAKE: FactType = FactType::new("physical.act.take");

/// A decider's intent that a body put down things it holds, where it stands: a set of entity
/// references, all put down in one go (Amendment A-48).
pub const ACT_DROP: FactType = FactType::new("physical.act.drop");

/// A decider's intent that a body consume a thing it holds — eat it, drink it.
pub const ACT_CONSUME: FactType = FactType::new("physical.act.consume");

/// A request that a thing arrive in the world (Amendment A-15): an entity reference to where — a
/// place, or a holder, into whose hand it comes. Made by whatever brought the thing into being;
/// carried out by Physical Reality, which places it at the origin of where, and clears the request.
pub const ACT_ARRIVE: FactType = FactType::new("physical.act.arrive");

/// A request that a thing leave the world (Amendment A-15): used up. Physical Reality clears its
/// place; its identity and history remain.
pub const ACT_LEAVE: FactType = FactType::new("physical.act.leave");

/// A decider's intent that a body pick from a deposit — a fruit tree (Amendment A-15): an entity
/// reference, carried out within reach and reported in [`PICKED`].
pub const ACT_PICK: FactType = FactType::new("physical.act.pick");

/// The deposit a body last picked from (Amendment A-15): what the pick yields is Resources' to
/// judge (Appendix A, Ruling 16).
pub const PICKED: FactType = FactType::new("physical.body.picked");

/// A decider's intent that a body work a node (Amendment A-49): an entity reference that stands,
/// tick after tick, until the decider clears it or Physical Reality refuses it — out of reach, or
/// with no tool fit for what the node yields.
pub const ACT_WORK: FactType = FactType::new("physical.act.work");

/// The node a body is working (Amendment A-49), while it is: for Resources to count.
pub const WORKING_AT: FactType = FactType::new("physical.body.working_at");

/// The quality of the tool a body works its node with, in hundredths (Amendment A-49): a bare
/// hand's, or its best tool's fit for the work.
pub const WORK_QUALITY: FactType = FactType::new("physical.body.work_quality");

/// A node's rate — **Resources'** fact, read by id (Amendment A-49): that a deposit is a node, to
/// be worked.
pub const RESOURCE_RATE: FactType = FactType::new("resources.rate");

/// How many goes of work a body's last report at a deposit covers (Amendment A-48): a go lasts
/// the world's `go_seconds`, and a tick holds as many as fit. Reported with [`PICKED`].
pub const PICK_GOES: FactType = FactType::new("physical.body.pick_goes");

/// How many more units of what a deposit yields the body's hands have room for (Amendment A-48),
/// at most as many as its decider asked for: reported with [`PICKED`].
pub const PICK_ROOM: FactType = FactType::new("physical.body.pick_room");

/// A decider's limit on how many units a body's work at a deposit is to bring to hand (Amendment
/// A-48): absent, as many as the work and the hands allow.
pub const ACT_PICK_UP_TO: FactType = FactType::new("physical.act.pick_up_to");

/// The size of each unit a deposit yields — **Resources'** fact, read by id (Amendment A-48): the
/// room it takes in the hand.
pub const YIELD_SIZE: FactType = FactType::new("resources.yield.size");

/// What a deposit yields — **Resources'** fact, read by id (Amendment A-41): what a go at it
/// must be hard enough to work.
pub const YIELD_MADE_OF: FactType = FactType::new("resources.yield.made_of");

/// How many hundredths of a unit a deposit holds — **Resources'** fact, read by id (Amendment
/// A-42): a pit dug bare is passed over for a new one.
pub const RESOURCE_STOCK: FactType = FactType::new("resources.stock");

/// A decider's intent that a body's pick at a store take a material (Amendment A-50): an entity
/// reference, lasting the go it was asked with. Absent, the first the store holds.
pub const ACT_PICK_OF: FactType = FactType::new("physical.act.pick_of");

/// The material a body's last pick at a store took (Amendment A-50): reported with [`PICKED`],
/// for Resources to judge.
pub const PICK_OF: FactType = FactType::new("physical.body.pick_of");

/// A decider's intent that what a body puts down this tick go into a store thing within its
/// reach — a bin, a crate (Amendment A-50): an entity reference, lasting the tick it was asked
/// in. Absent, things are put down where the body stands.
pub const ACT_DROP_INTO: FactType = FactType::new("physical.act.drop_into");

/// That a place or a thing is a store — **Resources'** fact, read by id (Amendment A-50): a unit
/// put down in it goes into what it holds.
pub const RESOURCE_STORE: FactType = FactType::new("resources.store");

/// How much of a material a store holds — **Resources'** fact about the pair (store, material),
/// read by id (Amendment A-50).
pub const RESOURCE_HELD: FactType = FactType::new("resources.held");

/// The size of a unit of a material kept in stores — **Resources'** fact, read by id (Amendment
/// A-50): what is put into a store must be that size, and what comes out of it is.
pub const RESOURCE_UNIT: FactType = FactType::new("resources.unit");

/// Units of a material delivered to a store — **Resources'** intent about the pair (store,
/// material), open to anyone (Amendments A-26, A-50): what Physical Reality proposes for each
/// unit put into a store.
pub const RESOURCE_RESTOCK: FactType = FactType::new("resources.act.restock");

/// Who owns a thing — **Economy's** fact, read by id (Amendment A-19): what is someone's is put
/// down as itself, never into a store (Amendment A-50).
pub const OWNER: FactType = FactType::new("economy.owner");

/// What a place's ground is made of (Amendment A-42): a material. World data, inherited down
/// the nesting, as climate is: a quarry on the Hill is cut from the Hill's granite.
pub const GROUND: FactType = FactType::new("physical.space.ground");

/// That a place's ground is paved, floored, or otherwise not to be broken (Amendment A-42).
/// World data, for the place itself.
pub const PAVED: FactType = FactType::new("physical.space.paved");

/// That a thing is a pit dug in the ground (Amendment A-42): made of the ground's material, it
/// is a deposit of it, which Resources keeps.
pub const PIT: FactType = FactType::new("physical.space.pit");

/// A decider's intent that a body dig the ground where it stands (Amendment A-42): `true`. Open
/// to anyone. Carried out where there is ground to dig and the body has a hand or a tool fit for
/// it; cleared either way.
pub const ACT_DIG: FactType = FactType::new("physical.act.dig");

/// What a body last consumed (Amendment A-12): an entity reference to the thing, which has left
/// the world. Written by Physical Reality so Living Systems can judge what it does to the body
/// (Appendix A, Ruling 9).
pub const CONSUMED: FactType = FactType::new("physical.body.consumed");

/// That a thing has left the world for good, and nothing more will be asked of it (Amendment
/// A-54): the tick it was found so. On the next tick every owner that keeps facts about things
/// retires it from its keeping, this one included, so what is used up leaves nothing behind. What a
/// body last consumed is gone once it consumes something else: until then [`CONSUMED`] names it,
/// and what it was made of is still there to be judged.
pub const GONE: FactType = FactType::new("physical.body.gone");

// ---- Physical constants (laws of the mechanism, not tunable world rules) ----------------

/// How many sub-units make one unit of a field, for the weather anomaly facts
/// ([`TEMPERATURE_ANOMALY`] and friends). A representation constant, not a world rule: it sets
/// how finely the anomaly is carried, never how weather behaves.
pub const ANOMALY_SCALE: i64 = 10_000;

/// Absolute zero in centidegrees Celsius (−273.15 °C) — the floor below which temperature is
/// physically meaningless. The Validate stage rejects any resolved temperature beneath it.
pub const ABSOLUTE_ZERO_CENTI_C: i64 = -27315;

/// The maximum value of a percentage field (illumination, humidity): 100.00%.
pub const PERCENT_FULL: i64 = 10000;

/// Ceiling for atmospheric pressure (decapascals) — clamps the field to a sane range, well
/// above any real surface pressure (~1013 hPa = 10130 decapascals).
pub const MAX_PRESSURE: i64 = 20000;

/// Ceiling for wind speed (centimetres/second) — clamps the field well above any real wind.
pub const MAX_WIND: i64 = 100000;

/// Ceiling for a portal's danger value (0 = harmless, 10000 = as dangerous as the model goes).
pub const MAX_DANGER: i64 = 10000;

/// Ceiling for material density (kg/m³) — clamps the field well above any real or exotic
/// material (osmium ≈ 22 600; room left for programmable matter, Vol. III Ch. 1 §1.9).
pub const MAX_DENSITY: i64 = 1_000_000;

/// Ceiling for a body size component, in centimetres (10 000 km) — clamps the field well above
/// any body a world might declare, from a grain of sand to a planet's crust.
pub const MAX_SIZE: i64 = 1_000_000_000;

/// Ceiling for a travel speed, in centimetres per second (10 km/s) — well above anything a world
/// moves by walking, riding, or sailing.
pub const MAX_SPEED: i64 = 1_000_000;

/// Ceiling for material specific heat capacity (J/(kg·K)) — clamps well above any real value
/// (water ≈ 4184, hydrogen ≈ 14 300).
pub const MAX_THERMAL_CAPACITY: i64 = 1_000_000;
