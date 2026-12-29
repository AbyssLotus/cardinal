# Cardinal Architecture Specification
# Volume III
# Domains of Reality
## Chapter 1
# Physical Reality

> *Reality is not defined by physics. It is defined by the existence of consistent relationships.*

---

# Chapter Overview

Volumes I and II established the philosophical and architectural foundations of Cardinal.

They answered questions such as:

- Why does Cardinal exist?
- What distinguishes a simulation engine from a game engine?
- How should information be represented?
- Why are facts, systems, persistence, and domains the fundamental building blocks of reality?

Those questions intentionally stopped just before describing reality itself.

Volume III begins where the previous volumes ended.

Instead of discussing the architecture **of the engine**, this volume discusses the architecture **of existence**.

Every simulation, regardless of its purpose or setting, ultimately consists of interacting domains.

Physical Reality is the first of those domains.

It is the substrate upon which every other domain depends.

Life cannot exist without a place to live.

Economies cannot function without movement of goods.

Societies cannot form without geography.

Conflict cannot occur without distance.

Knowledge cannot spread without communication paths.

Every higher-order phenomenon is constrained by the characteristics of the physical world beneath it.

For this reason, Physical Reality occupies a unique position within Cardinal's architecture.

It is simultaneously one of the simplest domains conceptually and one of the most influential architecturally.

---

# 1.1 Purpose

The purpose of the Physical Reality domain is not to simulate physics.

This distinction is important.

Physics engines simulate rigid bodies, collision detection, gravity, and motion.

Physical Reality is considerably broader.

It defines the **shared language** through which every domain reasons about existence.

When another domain asks questions such as:

- Where is this object?
- Can these entities interact?
- What surrounds this organism?
- How far must this resource travel?
- Is this settlement isolated?

those questions are answered here.

Physical Reality therefore owns the representation of space itself.

It provides the context in which all other simulation occurs.

---

# Designer Note
## Physics Is A Consumer

Many simulation engines place the physics engine at the center of their architecture.

Cardinal deliberately does not.

Physics is simply one consumer of Physical Reality.

Navigation consumes Physical Reality.

Weather consumes Physical Reality.

Ecology consumes Physical Reality.

Combat consumes Physical Reality.

Rendering consumes Physical Reality.

No single subsystem owns reality.

Reality exists independently.



---

# 1.2 Architectural Goals

The Physical Reality domain is designed around a small number of enduring architectural goals. These goals intentionally describe *what* the domain should accomplish rather than *how* a particular implementation should accomplish it.

Implementations will evolve over time. Hardware will change. New algorithms will be discovered. World Packages will introduce novel requirements.

The architectural intent, however, should remain stable.

## Generality

Physical Reality should support worlds of radically different scales and characteristics.

Examples include:

- A single laboratory simulation
- A procedurally generated dungeon
- A living medieval kingdom
- An ocean ecosystem
- A Dyson swarm
- An abstract graph-based economy
- A magical universe where gravity is optional

None of these worlds should require changing the architectural contracts of the domain.

Instead, each World Package specializes the implementation while preserving the same conceptual model.

## Determinism

Given identical state and identical inputs, Physical Reality should produce identical results.

Determinism enables replay, debugging, rollback networking, scientific experimentation, reproducible testing, and historical analysis.

Determinism is therefore treated as an architectural objective rather than an optimization.

## Scalability

The architecture should scale independently of implementation.

Whether simulating one room or one billion square kilometers, the conceptual model should remain unchanged.

Scaling is an implementation concern.

Architectural consistency is not.

---

# 1.3 Domain Ownership

One of the recurring ideas throughout Cardinal is that every fact has exactly one authoritative owner.

Physical Reality owns physical facts.

This includes:

- Position
- Orientation
- Adjacency
- Containment
- Elevation
- Material composition
- Environmental conditions
- Physical regions
- Spatial connectivity

Every other domain consumes these facts.

For example:

Living Systems consumes temperature but does not define temperature.

Economy consumes distance but does not define distance.

Society consumes settlements but does not define terrain.

Conflict consumes line-of-sight but does not define visibility.

This separation dramatically reduces duplication throughout the engine.

## What This Domain Does Not Own

Physical Reality intentionally does not own:

- biological processes
- intelligence
- decision making
- ownership
- economics
- governments
- culture
- rendering
- networking

If another domain wishes to reason about a physical fact, it references the authoritative source rather than maintaining its own copy.

---

# Designer Note
## Reality Before Gameplay

Many engines quietly allow gameplay requirements to reshape the underlying simulation.

A weapon might ignore walls because "it feels better."

A resource might teleport because pathfinding is expensive.

A creature may know about another creature despite having no possible means of perception.

Cardinal intentionally separates simulation from gameplay.

Gameplay systems are free to simplify, hide, exaggerate, or reinterpret reality.

Reality itself should remain internally consistent.

Consistency is what allows emergence.

Without consistency, surprising behavior is impossible because every exception must be handcrafted.



---

# 1.4 The Nature of Space

Space is one of the few concepts that nearly every other domain depends upon.

Cardinal intentionally treats space as a first-class architectural concern rather than an implementation detail.

Space answers a deceptively simple question:

> "Where can something exist?"

Everything else follows from that answer.

Movement becomes possible because space exists.

Distance becomes measurable because locations exist.

Boundaries become meaningful because regions exist.

Interaction becomes possible because entities occupy neighboring locations.

Without space, there is no notion of "next to," "inside," "above," or "far away."

These relationships form the vocabulary of reality.

## Space Is Not Coordinates

Perhaps the most common mistake made when designing simulations is confusing space with coordinates.

Coordinates are merely one representation of space.

A two-dimensional grid is a representation.

Latitude and longitude are a representation.

Hexagonal tiles are a representation.

Voxel coordinates are a representation.

Continuous floating-point coordinates are a representation.

A graph of connected rooms is also a representation.

Even a social network may be interpreted as a form of abstract space.

Cardinal deliberately separates the concept of space from the mathematical system used to describe it.

This separation allows different World Packages to select the representation most appropriate for their simulation without changing the architectural contracts of the engine.

## Physical Space versus Logical Space

Many simulations contain multiple overlapping notions of space.

Physical space describes where something exists.

Logical space describes how something is connected.

These are not always identical.

A mountain village may be geographically close while remaining several days away because only one dangerous pass connects them.

Two spacecraft may be visually adjacent while existing in different orbital transfer windows.

Two rooms separated by a locked vault door are physically adjacent yet effectively disconnected.

Cardinal therefore encourages systems to distinguish geometric proximity from navigational connectivity.

The distinction produces more realistic emergent behavior while avoiding assumptions that every nearby object is easily reachable.

---

# 1.5 Topology

Geometry answers:

"Where?"

Topology answers:

"Connected how?"

This distinction becomes increasingly important as simulations grow.

Road networks, cave systems, river basins, sewer systems, air routes, tunnels, and wormholes are fundamentally topological structures.

They cannot be fully understood through coordinates alone.

A world may therefore expose multiple overlapping topologies simultaneously.

Examples include:

- Road topology
- River topology
- Political topology
- Electrical topology
- Communication topology
- Underground tunnel topology
- Shipping lane topology

Each represents a different interpretation of connectivity.

No single topology is considered authoritative for every system.

Instead, each consuming domain selects whichever topology best represents its own reasoning.

For example:

An economy may optimize around shipping lanes.

Predators may optimize around terrain accessibility.

Birds may largely ignore road topology altogether.

This flexibility allows radically different behaviors to emerge from the same underlying world.



---

# 1.6 Spatial Relationships

Coordinates by themselves have very little meaning.

Meaning emerges from relationships between locations.

The Physical Reality domain exists primarily to maintain these relationships in a consistent and queryable form.

Almost every simulation question can ultimately be reduced to a spatial relationship.

Examples include:

- What is nearby?
- What contains this object?
- What can be seen?
- What can be reached?
- What blocks movement?
- What shares a boundary?
- What lies upstream?
- What is sheltered from the wind?

Notice that none of these questions ask for raw coordinates.

They ask about relationships.

Coordinates are merely one possible implementation detail used to answer them.

## Cardinal Spatial Primitives

Every implementation should be capable of expressing a small vocabulary of relationships.

These include, but are not limited to:

- Adjacent
- Connected
- Contains
- Intersects
- Overlaps
- Above
- Below
- Enclosed
- Exposed
- Reachable
- Visible
- Occupied

World Packages may introduce additional relationships without modifying the engine itself.

For example:

An orbital simulation may define "shares orbit."

A naval simulation may define "same watershed."

A magical world may define "arcanely linked."

The architecture should accommodate these additions naturally.

## Relative Position

Most intelligent actors reason in relative terms rather than absolute coordinates.

A wolf does not know it is standing at (1832.4, 927.1).

It knows that prey is:

- uphill
- across the river
- behind the rocks
- downwind
- inside the forest

Cardinal therefore encourages higher domains to reason using relative spatial concepts whenever practical.

Doing so naturally produces behavior that is easier to understand, more portable across representations, and more closely aligned with how real organisms perceive their environment.

---

# 1.7 Regions

Reality is easier to understand when individual locations can be grouped into larger structures.

These structures are referred to collectively as regions.

A region represents an area that shares one or more meaningful characteristics.

Examples include:

- Forests
- Lakes
- Cities
- Counties
- Biomes
- Watersheds
- Climate zones
- Kingdoms
- Cave systems

Importantly, a region is not required to be geometric.

A region may be discontinuous.

An island nation may consist of hundreds of separate islands.

A trade district may span multiple cities.

A fungal network may connect forests separated by many kilometers.

The defining characteristic of a region is semantic coherence rather than geometric simplicity.

## Overlapping Regions

Locations frequently belong to many regions simultaneously.

A single farmhouse might exist within:

- Earth
- North America
- United States
- Pennsylvania
- Lancaster County
- Amish farmland
- Temperate climate
- Limestone watershed
- Fox territory

Each of these regions answers a different class of questions.

Cardinal intentionally avoids forcing locations into a single hierarchy.

Instead, overlapping regional classifications are expected and encouraged.

This allows different domains to interpret the same world through their own lens without duplicating physical information.



---

# 1.8 Containment

Not every physical relationship is measured by distance.

Some are defined by enclosure.

Containment answers questions such as:

- What is inside this building?
- Which inventory contains this tool?
- Which room contains this person?
- Which valley contains this village?
- Which planet contains this ecosystem?

Containment establishes context.

Every entity should be able to answer not only *where* it exists, but also *within what* it exists.

## Hierarchical Containment

Containment often forms natural hierarchies.

For example:

```
Planet
└── Continent
    └── Region
        └── City
            └── Building
                └── Room
                    └── Cabinet
                        └── Drawer
                            └── Object
```

This hierarchy is conceptual rather than prescriptive.

World Packages are free to introduce different containment structures while preserving the same architectural intent.

A spacecraft, coral reef, ant colony, or fantasy dungeon may each expose very different hierarchies.

The important property is that containment provides increasingly refined context.

## Dynamic Containment

Containment is not always static.

A crate loaded onto a wagon changes containment.

A fish caught in a net changes containment.

Passengers boarding a train become part of a moving container.

Clouds envelop mountains.

Floodwaters temporarily contain roads.

The Physical Reality domain should therefore treat containment as state rather than immutable structure.

## Bodies, Facing, and Motion

*Amendment A-3 (2026-10), see [AMENDMENTS.md](../AMENDMENTS.md).*

Containment says *within what*; three further facts say *where, how big, which way, and going where* — enough to hold a person, an item, or a place's position meaningfully at any moment.

**Position is one fact.** An entity's position is a single three-component value in its container's local frame: where its **base** sits (the point on which it stands or rests). One fact, written atomically — never three axes that could disagree.

**Size.** A body may declare its extent: a half-width and a half-depth across its footprint, and a height above its base. A thing without a size is a point. Size is what lets space answer *does it fit*, *what does it overlap*, and *what is it standing on*.

**Facing.** A body may declare a heading — a compass bearing, clockwise from its frame's north. Facing is what makes *ahead*, *to the left*, and *behind* answerable (§1.6, Relative Position). A container's heading orients the frame of everything inside it: when a ship turns, its deck turns with it, and the crew's positions *on the deck* do not change. Pitch and roll are not yet represented; they join when a world needs a tilted frame.

**Motion is a segment, not a stream.** A moving body carries one straight segment: the target it is heading for, the tick it set out, and the tick it will arrive. Its position at any tick in between is *derived* — exactly, by every consumer, the same way — and nothing is written while it travels. Facts change only when motion changes: when a body sets out, changes course, or arrives. Its speed and its direction of travel are consequences of the segment, asked for, never stored. This keeps a world of walking people from writing every footstep into history, and lets anyone ask where a body *will* be.

Consumers never interpolate for themselves; they ask Physical Reality where a body is at a tick (representation independence, §1.14). Who *decides* to move is never Physical Reality's concern (Appendix A, Ruling 4); how motion unfolds, and what stops it, is.

---

# 1.9 Materials

Space describes where reality exists.

Materials describe what reality is composed of.

Every physical object ultimately exists because some collection of materials occupies space.

Cardinal intentionally avoids prescribing a universal material catalog.

Instead, materials are expected to expose characteristics rather than identities.

Examples include:

- Density
- Hardness
- Elasticity
- Conductivity
- Transparency
- Porosity
- Flammability
- Thermal capacity
- Toxicity
- Brittleness

Higher-level domains reason about these properties instead of hardcoded names.

A bridge does not fail because it is "wood."

It fails because the material cannot support the required stress.

A cave floods because its permeability allows water movement.

Fire spreads because nearby materials satisfy ignition conditions.

*As built (Amendments A-27, A-28):* a structure takes damage until its integrity is gone, and a blow no harder than its weakest material leaves no mark. A fire grows toward what its most flammable material allows, eats what it burns in, and heats what it has a line to. A thing catches when that heat, times its flammability, reaches the world's ignition line. Granite and glass never catch; straw catches first.

This property-oriented approach naturally supports future materials without changing engine behavior.

## Composite Materials

Real objects rarely consist of one substance.

A house contains timber, glass, steel, insulation, wiring, and concrete.

A tree contains bark, sap, leaves, water, and air pockets.

Composite materials should therefore be expected rather than treated as exceptional.

Simulation fidelity can increase over time without requiring architectural redesign.

---

# Designer Note
## Properties Over Names

Architectures that reason about named materials eventually accumulate endless special cases.

Architectures that reason about properties naturally generalize.

A future World Package may invent crystal, mithril, graphene, living stone, or programmable matter.

If those materials expose meaningful properties, the rest of Cardinal should require little or no modification to interact with them.



---

# 1.10 Environmental State

Space alone is static.

Reality is not.

Every location in the world exists within an ever-changing environmental context. Temperature shifts, humidity rises, rivers flood, seasons change, sunlight moves across the landscape, and storms reshape the conditions experienced by every living thing.

Rather than treating these as isolated systems, Cardinal views them as facets of a shared environmental state.

Environmental state describes the measurable conditions associated with a location at a particular moment in time.

Examples include:

- Temperature
- Atmospheric pressure
- Humidity
- Wind
- Illumination
- Water level
- Soil moisture
- Air quality
- Radiation
- Magical influence (for fantasy worlds)

Physical Reality owns these values because they are properties of locations rather than properties of organisms.

A deer experiences cold.

The forest owns the temperature.

## Environmental Fields

Many environmental values are best understood as continuous fields rather than discrete objects.

Temperature does not belong to individual tiles.

It varies across space.

Wind flows.

Smoke diffuses.

Sound propagates.

Radiation diminishes with distance.

Implementations may choose grids, voxels, graphs, sparse samples, mathematical functions, or entirely different techniques to represent these fields.

The architecture only requires that higher domains can consistently query environmental conditions.

## Time and Change

Environmental state is expected to evolve continuously.

Some changes are predictable.

- Sunrise
- Sunset
- Seasons
- Tides

Others are emergent.

- Wildfires
- Dust storms
- Volcanic eruptions
- Floods

Still others are entirely dependent on the World Package.

The Physical Reality domain should therefore avoid assuming fixed update rates or specific simulation models.

Instead it provides the shared context upon which specialized systems operate.

*As built (Amendment A-34):* a world may declare a year, a latitude, and a moon. The sun's height follows the season and the place's latitude, so days lengthen toward midsummer, noon stands lower in winter, and the far north has midnight sun. Every climate open to the sky warms and cools with the seasons, a lag behind the sun. A moon with phases lights the night by the world's measure.

*As built (Amendment A-35):* the air is coldest about dawn and warmest in the afternoon, as the world declares. Each climate has its own normal humidity. Cloud gathers in humid air, dims the day, and holds back the day's swing. Saturated air rains, and below the snow line it snows. The air near the ground is damper as it cools, and in still air near saturation fog lies, shortening sight as smoke does.

*As built (Amendment A-36):* the wind blows down the difference in neighbouring climates' pressure brought to sea level, so it follows the weather, not the lie of the land. Each climate's weather mixes slowly with its neighbours' and rides the wind into the climate it blows toward, so a cold spell on the moor is felt in the valley downwind.

*As built (Amendment A-37):* air trades through every open opening, by its size and the draught through it. An open door lets the night into a room; a hearth's warmth climbs an open stair; smoke drifts from room to room, and from a fire in a still yard in at an open door, until the wind carries it off.

*As built (Amendment A-38):* rain soaks the ground and sun, dry air, and wind dry it; snow lies in frost and melts into the ground in a thaw. Whatever stands in the rain is soaked and dries after; wet things burn less readily, and a fire's heat dries them first. Wind and wet hurry a body toward the air's temperature, but not behind walls.

*As built (Amendment A-39):* a world declares its water — ponds, rivers, and the sea. The sea keeps the tide, highest at springs. Rain on wet land runs into the rivers, which flow on downhill into one another and, over their banks, flood the low ground beside them. Water freezes in frost. No one walks into water or flood deeper than they can wade, unless the ice bears them, and what stands in water is soaked.

---

# 1.11 Physical Constraints

Reality is defined as much by limitations as by possibilities.

Physical constraints describe what cannot occur.

Examples include:

- Solid objects cannot occupy the same space.
- Mountains obstruct direct travel.
- Water flows downhill.
- Walls block vision.
- Closed doors prevent movement.
- Thick fog limits visibility.
- Vacuum prevents unprotected respiration.

These constraints are not gameplay rules.

They are consequences of the world's physical state.

Higher-level domains should discover these constraints through queries against Physical Reality rather than embedding assumptions of their own.

## Constraint Composition

Constraints frequently overlap.

A traveler may be blocked simultaneously by:

- terrain
- political borders
- darkness
- flooding
- hostile wildlife

Each constraint originates from a different domain, yet all contribute to the final outcome.

This illustrates one of Cardinal's central architectural principles:

No domain should need complete knowledge of another.

Each contributes its own facts.

Emergent behavior arises from their composition.

## Constraints Made Concrete

*Amendment A-4 (2026-10), see [AMENDMENTS.md](../AMENDMENTS.md).*

Physical Reality's own constraints are facts about bodies and places, and every consumer asks about them the same way:

- **Solid** bodies cannot be passed through or stood inside; **opaque** ones block sight. A glass pane is solid and not opaque; fog is a field, not a body.
- An **enclosed** region is walled: movement and sight cross its boundary only through its portals. A field within a farm is not enclosed; a room is.
- A portal may be **closed**. A closed portal lets nothing through; it lets sight through only if it is not opaque — a shut window can be seen through, a shut door cannot. An opening's two faces are **linked**, so whatever passes through one emerges at the other.
- A body **fits** through a portal only if it is no wider and no taller than the opening.
- **Ground** is where a place's floor is: a terrain surface where the place declares one (a heightfield in its own frame), and its frame's level floor where it does not. A body is **supported** by the ground or by the top of a solid body beneath it within a step's height.
- A **mobile** body that is not supported falls, under the world's gravity, until it is. (Falling is kinematic — a body drops to its support in the time gravity takes — not a rigid-body simulation; Physics remains a consumer, §1.1.)
- **Line of sight** between two bodies holds when the straight line from the observer's eye to the other's centre crosses no opaque body, no rising ground, and no enclosed boundary except through an opening that lets sight through.

**Shelter** *(Amendment A-5)*. An enclosed region is out of the weather: the sun does not shine into it and the sky's weather does not fall on it, unless the world declares how exposed it is. Daylight reaches it only through openings that let light through, in proportion to their area against its floor — a room with one small window is dim at noon. Its temperature follows the air outside it (the region it stands in) with a lag the world declares, so a cottage warms through a summer afternoon and keeps some of that warmth into the night.

**Thermal mass** *(Amendment A-6)* is the heat a region's material stores per unit volume — its density times its specific heat. The more it stores, the less the day and the weather move the region's temperature, and the longer an indoor room takes to follow the air outside: a granite hall answers the afternoon later than a timber kitchen, though timber holds more heat per kilogram.

**What is in view** *(Amendment A-8)*. For every body with sight (a sensory capability Living Systems declares), Physical Reality publishes what it could see: everything within its sight range along a clear line (see *What can be seen?*) that stands in light enough to see by. The light is the ambient illumination of the place where the seen thing stands, against a threshold the world declares. The report is refreshed on a cadence the world declares, and written only where it changes. It is a fact about space and light, owned here. What a mind *makes* of it is the information layer's (Vol. II Ch. 4). For light to bound sight, **night is dark**: the sun's light follows its height in the sky, full at noon and nothing from sunset to sunrise.

**Shut eyes** *(Amendment A-40)*. A body at rest has its eyes shut. Physical Reality reads Living Systems' rest intent by its id (Appendix A, Ruling 15). A body asked to rest that is still, neither moving nor setting off, sees nothing: its view holds only what it carries, known by touch. Light reaches no one through shut eyes. When the body gets up or is moved, it sees again.

**A place seen whole** *(Amendment A-40)*. With what is in view, Physical Reality publishes the place a body took in whole at the last sight step, if any. That is the place it stands in, when the place is lit, every corner of its floor is within the body's sight as far as the air allows, and nothing in it (no wall, nothing opaque, no rising ground) could hide anything. A place with no size is never seen whole. The report names the place the view was taken in, so the information layer can tell a view taken here from one taken on the way in.

**Handling things** *(Amendment A-12; Appendix A, Ruling 16)*.

*Between bodies (Amendment A-59).* One may put what one holds into another's hands, if they are within reach and have room for it. A blow lands on a body as on a thing; what it does to one is Living Systems' to judge. What a body does to another, or to what is someone's, is reported for those who see it. Physical Reality says only what was done, never what it was: that taking a lamp is theft is nothing it can know.
- **Taking.** A body takes a thing within its reach by holding it: the thing is then contained in
  the body, and goes where the body goes.
- **Weight.** A thing can be taken only if its weight is known and within what the world says a
  body can carry. Its weight is its size times the density of what it is made of.
- **Dropping** puts a held thing down where the holder stands.
- **Consuming** a held thing made of something a body can take in removes it from the world. It
  is nowhere afterwards, though its identity and history remain. The consumer is told what it
  consumed, so Living Systems can judge what that does to it.
- **Used up** *(Amendment A-54)*. A thing eaten, spent in making or mending, worn out, or put into a
  store is gone: every owner lets go of it, and nothing in the world still speaks of it. Its history
  is the chronicle's. What a body last consumed stays described until it consumes something else.

**Potency and habit** *(Amendment A-13)* are material properties. Potency is how strongly a dose of the material acts on a body; habit is how much dependence each dose builds. Like every material property they are characteristics, not names. What they do to a body is Living Systems' to judge.

**Height above the ground** *(Amendment A-5)* is measured from the ground directly beneath — the terrain of the nearest enclosing place that has terrain, or the outermost frame's floor where none does. A door at the foot of a hillside cottage is at ground level, however high the hill; the loft is a storey above the hillside, not a storey above sea level.

**Travel** obeys all of these. A body given somewhere to go — a place to enter or a thing to reach — is moved by Physical Reality: from region to region through openings it fits and that are open, and within a region around whatever is solid, at the speed it was asked to travel, one straight segment at a time. A journey takes the time it takes, whatever the length of a tick *(Amendment A-69)*: it is carried out in moments, a second long or a tick where that is shorter, and in one tick a body walks, passes openings and walks on for as many moments as the tick holds. Two bodies cannot squeeze through one opening at the same moment; the one with the lower id goes first. When no way exists, the travel is reported blocked — a fact a decider can read and reconsider — rather than silently abandoned or impossibly completed.

*Steep ground (Amendment A-75).* A body walks over ground up to a grade the world sets. Where no way can be walked, it clambers over steeper ground, up to a second grade and far more slowly; past that, nobody goes.

*The way it came (Amendment A-71).* Physical Reality reports what a body last passed on its way: both faces of each opening, and each place without walls whose edge it crossed.

*Standing clear (Amendment A-57).* A body may be asked to stand clear of a thing in its own place, by so much, instead of beside it. It goes to the nearest spot so far off that it can walk straight to, or as far as the place allows.

---

# Designer Note
## Reality as Shared Context

The purpose of the Physical Reality domain is not to answer every question.

Its purpose is to provide a trustworthy foundation from which other domains can answer their own questions.

Living Systems asks:

"Can I survive here?"

Economy asks:

"Can I transport goods here?"

Society asks:

"Can people settle here?"

Conflict asks:

"Can I attack from here?"

Each domain sees the same reality through a different lens.

That shared foundation is what allows independently developed systems to interact without bespoke integrations.



---

# 1.12 Querying Reality

The Physical Reality domain exists primarily to answer questions.

Contrary to intuition, most simulation systems do not spend the majority of their time updating the world.

They spend it asking questions about the world.

Examples include:

- Which predators are nearby?
- Which buildings can this citizen reach?
- What is the closest source of fresh water?
- Can this signal travel between two settlements?
- Is this tree exposed to sunlight?
- Which villages are downstream?
- What objects occupy this room?

The architecture should therefore optimize for answering questions rather than merely storing information.

## Read-Mostly Architecture

Reality changes continuously, but it is observed far more often than it is modified.

Thousands of organisms may query the same forest before a single tree falls.

Millions of visibility calculations may occur before sunrise changes the lighting.

This asymmetry suggests an important architectural principle:

> The world should be inexpensive to observe.

Implementations are encouraged to organize spatial data in ways that accelerate common queries while remaining free to choose the underlying structures that best fit the simulation.

No particular indexing strategy is mandated.

*Amendment A-2:* the reference implementation answers proximity through a store-maintained spatial index (Volume V Chapter 2 §2.1), one coordinate frame per container — a room, a ship, a region — so the contents of a moving container never need re-indexing when the container moves. Physical Reality registers the placement rule and owns the exact answers: **what lies within a distance of an entity** (across frames, measured in the frame of their common ancestor), **the nearest few**, **what a container holds**, and **what lies in a box of a frame**. Every answer is identical with or without the index.

Future implementations may employ spatial trees, graphs, sparse fields, hierarchical partitions, procedural generators, distributed storage, or techniques not yet invented.

The contract remains the same:

Reality must answer questions consistently.

## Query Composition

Powerful simulations emerge from composing simple questions.

For example, "Find the safest campsite" is not a primitive operation.

Instead, it may be derived from a series of independent queries:

- Is the terrain flat?
- Is fresh water nearby?
- Is the location dry?
- Is fuel available?
- Is predator activity low?
- Is the area sheltered from wind?
- Is ownership permitted?

Each answer originates from one or more domains.

No domain needs explicit knowledge of the final decision.

This pattern appears repeatedly throughout Cardinal.

Complex behavior should emerge from combining simple truths.

---

# 1.13 Domain Interaction Contracts

Physical Reality serves as one of the primary providers of shared context across Cardinal.

Rather than exposing implementation details, it exposes stable concepts that other domains can depend upon.

## Living Systems

Consumes:

- terrain
- environmental state
- material properties
- shelter
- water
- climate
- containment

Provides:

- organisms
- biomass
- ecological modification

## Economy

Consumes:

- distance
- transport networks
- regions
- resources
- accessibility

Provides:

- infrastructure
- extraction sites
- construction

## Society

Consumes:

- geography
- settlement locations
- barriers
- climate
- regional identity

Provides:

- cities
- borders
- ownership
- infrastructure

## Conflict

Consumes:

- visibility
- terrain
- cover
- movement constraints
- fortifications

Provides:

- destruction
- fortifications
- environmental damage

Notice the recurring pattern.

Physical Reality rarely owns the actors.

It owns the stage upon which they act.

---

# Designer Note
## The Stage Never Leaves

Actors come and go.

Civilizations rise and collapse.

Species evolve.

Governments disappear.

Roads decay.

Wars reshape borders.

Yet the mountain remains.

The river continues to flow.

The valley continues to collect rain.

One of the defining characteristics of the Physical Reality domain is its relative permanence.

It provides continuity across generations of simulated history.

That continuity allows history itself to emerge as something more than a sequence of disconnected events.



---

# 1.14 Engineering Invariants

As implementations evolve, certain architectural truths should remain stable. These invariants are not implementation requirements but guiding principles that preserve interoperability between domains.

## Single Source of Physical Truth

A physical fact should have one authoritative owner.

If elevation is represented in multiple locations, one representation must be considered canonical while the others are treated as derived or cached views.

Duplicating authority inevitably creates divergence.

## Representation Independence

No consumer should depend on whether space is represented internally as:

- grids
- quadtrees
- octrees
- graphs
- voxels
- procedural functions
- sparse chunks

Consumers ask questions.

Physical Reality decides how those answers are obtained.

This separation allows implementations to evolve without cascading changes throughout the engine.

## Stable Identity

Places are more than coordinates.

A mountain pass that shifts internally because of chunk streaming is still the same mountain pass.

Regions, landmarks, rivers, and other persistent features should possess identities independent of their storage representation whenever practical.

Doing so enables history, storytelling, navigation, and long-lived references across simulation time.

---

# 1.15 Performance Philosophy

Performance should emerge from architecture rather than shortcuts.

Cardinal intentionally avoids recommending premature optimization techniques as architectural requirements.

Instead, implementations are encouraged to identify expensive questions and optimize the mechanisms used to answer them.

The architecture should never require sacrificing correctness merely to achieve acceptable performance.

Caching, spatial partitioning, asynchronous generation, procedural reconstruction, streaming, and approximation are all implementation strategies.

They are not architectural concepts.

If a faster implementation is discovered in ten years, the architecture should remain valid.

## Scale Through Locality

Reality is overwhelmingly local.

A squirrel rarely needs to know conditions on another continent.

A farmer generally reasons about neighboring fields rather than global geography.

Implementations should exploit this locality whenever possible.

The architecture neither requires nor forbids global knowledge.

It merely recognizes that most meaningful interactions occur within constrained neighborhoods.

---

# 1.16 Future Evolution

The Physical Reality domain is intentionally incomplete.

Future versions of Cardinal may introduce concepts such as:

- relativistic space
- orbital mechanics
- deformable terrain
- plate tectonics
- volumetric oceans
- fluid dynamics
- erosion
- magnetic fields
- subterranean geology
- programmable materials

None of these additions should require redefining the architectural purpose of the domain.

Instead, they extend the richness of reality while preserving the same conceptual responsibilities established in this chapter.

The measure of a healthy architecture is not whether it predicts every future feature.

It is whether future features can be added without rewriting its foundations.



---

# 1.17 Closing Thoughts

Every simulated world, regardless of genre or fidelity, ultimately rests upon an answer to one deceptively simple question:

**"What does it mean for something to exist?"**

Within Cardinal, existence begins with Physical Reality.

Before organisms evolve, there must be an environment in which evolution is possible.

Before civilizations emerge, there must be geography capable of supporting settlement.

Before economies arise, there must be distance, resources, and movement.

Before history can unfold, there must be a world capable of remembering where events occurred.

For this reason, Physical Reality should be viewed as the foundation of every other domain rather than merely another subsystem.

It provides the stable frame of reference that allows independently developed systems to cooperate without direct knowledge of one another.

The Physical Reality domain deliberately avoids solving every problem.

Instead, it provides the vocabulary with which every other domain can express its own problems.

This distinction is subtle but fundamental.

A robust architecture does not answer every question.

It ensures that every question can be asked consistently.

As Cardinal evolves, individual implementations of terrain, materials, environmental simulation, and spatial indexing will undoubtedly change.

Some will become faster.

Some will become more accurate.

Some will be replaced entirely.

Those changes should leave the architectural contracts described in this chapter intact.

The map may change.

Reality should not.

---

## Preparing for the Next Domain

With a coherent physical world established, Cardinal can introduce its first dynamic inhabitants.

The next chapter explores **Living Systems**: the domain responsible for organisms, survival, growth, adaptation, reproduction, and the emergence of ecosystems.

Where Physical Reality answers **where** existence occurs, Living Systems begins answering **what** exists and **how it persists**.

---

# END OF CHAPTER 1
