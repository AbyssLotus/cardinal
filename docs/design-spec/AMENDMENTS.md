# Specification Amendments

The amendment record required by Vol. V Ch. 10 §10.3: every change to an invariant, a
ruling, or a contract is written here, with its rationale, *before* the implementation that
depends on it. Each entry names the chapters it edits; the edited passages carry the
amendment's id inline.

---

## A-1 — Time has units (2026-10)

**Edits:** Vol. II Ch. 2 (new *Simulated Duration* section; invariant 11), Vol. V Ch. 3 §3.2
(cadence in simulated time).

**Change.** A tick is a declared length of simulated time (a world clock rule). Every rate is
declared per unit of simulated time; cadences are declared in simulated time and converted to
ticks by the clock. Tick length becomes a resolution choice that changes no rate. Stochastic
rules are declared by their statistics (spread and memory) and must revert toward a normal.

**Rationale.** Volume II defined time as `Year → Day → Tick` with no physical unit, so every
rule was written per tick. The 3D-readiness audit (`docs/audits/3d-world-readiness.md` §4.1)
measured the consequence: at one-minute ticks a sheltered region lost its day/night swing to
integer rounding; at one-second ticks a day's weather drift grew from 1.6 °C to 136 °C; and at
the shipped hourly ticks, temperature — an unbounded random walk — spread regions that started
at 15 °C to between −55 °C and +74 °C within a simulated year. A world that needs fine ticks
(anything where people walk through rooms) could not keep its climate, and no world could keep
it for long.

---

## A-2 — Spatial queries through a derived index (2026-10)

**Edits:** Vol. V Ch. 2 §2.1 (spatial index under clause 5; conformance and no-opinions rules),
§2.4 (common queries); Vol. III Ch. 1 §1.12 (Physical Reality's proximity queries).

**Change.** The store may keep a spatial index, registered at bootstrap by Physical Reality
as a placement rule (entity → frame + bounding box, from the entity's own facts) and
maintained by `apply()`. The index answers candidate questions; Physical Reality answers
exact ones. Indexed and scanned answers must be identical (conformance), and the index is
never a second source of truth (no opinions; readers declare the watched facts).

**Rationale.** Vol. V Ch. 2 invariant 8 made spatial queries contract surface but the
contract offered only per-fact reads and a by-type roster, so "who is within 10 m" was a
scan of everyone against everyone: 375 ms for 1,000 agents and 3.8 s for 3,000 (audit §4.2),
growing with the square of the agent count. A world of people in rooms needs that question
answered thousands of times a tick.

---

## A-3 — Bodies, facing, and motion (2026-10)

**Edits:** Vol. III Ch. 1 (new *Bodies, Facing, and Motion* section after §1.8).

**Change.** Position is one three-component fact (the body's base, in its container's frame).
Bodies may declare a size (half-width, half-depth, height) and a heading (compass bearing); a
container's heading orients its contents' frame. Motion is a single straight segment (target,
departure tick, arrival tick) from which position at any tick is derived; facts change only
when motion changes, and speed and direction are derived queries. The kernel gains a
three-component integer value so a position or target is one atomic fact.

**Rationale.** The audit (§4.3) measured motion written as per-tick position facts: every
mover wrote two or three facts and chronicle entries every tick, about 48 MB of chronicle per
second for 50,000 movers at 10 Hz. Position split across three facts also made each move three
writes that could, in principle, be proposed inconsistently. Without size there was no
"does it fit" or "what is it on"; without facing, no "to your left". A text world needs all of
these answered precisely — where the player stands, which way they face, what the sword is
lying on.

---

## A-4 — Constraints, ground, sight, and travel (2026-10)

**Edits:** Vol. III Ch. 1 §1.11 (new *Constraints Made Concrete* section); Appendix A
(new Ruling 13 — Travel).

**Change.** Bodies may be solid (block movement) and opaque (block sight); regions may be
enclosed (crossed only through portals); portals may be closed and have linked faces; a body
fits a portal only if no wider and no taller than it. Ground is a place's terrain heightfield
or its level floor; mobile bodies without support fall, kinematically, under the world's
gravity. Line of sight is a defined query. Travel is an intent a decider proposes and Physical
Reality carries out — routing through open, fitting portals and around solid bodies — with
blocked travel reported as a fact (Ruling 13).

**Rationale.** §1.11 listed what constraints *are* ("walls block vision", "closed doors prevent
movement") without making any of them a fact or a query, and nothing moved bodies at all: the
3D-readiness audit's building test had to use a stand-in walker that could teleport anywhere.
A world that responds to its own actions needs the world itself — not each decider — to say
whether a way is open, what can be seen, and what happens when a body steps off a ledge.

---

## A-5 — Authority, shelter, and ground-relative height (2026-10)

**Edits:** Vol. V Ch. 3 §3.1 (*Owners may refuse writers*); Appendix A Ruling 13 (operating
and turning are intents; restricted facts); Vol. III Ch. 1 *Constraints Made Concrete*
(*Shelter*; *Height above the ground*).

**Change.** An owner may restrict a fact type to writes from its own registered systems, and
the kernel enforces it, refusing duplicate system ids. Physical Reality restricts position,
containment, motion, facing, door state, and its derived reports; deciders open, shut, and
turn through intents that are carried out only within reach (a world rule), with both faces of
a door moving together. Enclosed regions are sheltered: no direct sun or sky weather unless
declared exposed, daylight through light-passing openings in proportion to their area, and a
temperature that follows the outside air with a declared lag. Height above the ground is
measured from the ground beneath, not from the world datum.

**Rationale.** The systems sweep (`docs/audits/system-sweep.md`) verified that any system could
teleport a body or open a door from anywhere (D2), that a walled kitchen got full noon sun and
its own outdoor weather (D4), and that terrain made a ground-level door on a hillside rate as
a 3 m fall (D3).

---

## A-6 — Thermal mass is heat stored per volume (2026-10)

**Edits:** Vol. III Ch. 1 *Materials* and *Constraints Made Concrete* (*Thermal mass*).

**Change.** How strongly a region's material resists changes of temperature — damping its
day/night swing and its weather, and lengthening an indoor room's lag behind the outside air —
is the heat its material stores per unit volume: density × specific heat, kJ/(m³·K). Before,
it was specific heat alone. As with the other composite aggregates, a composite uses its
dominant constituent; a material that declares no density has no thermal mass. The world rule
`thermal_mass_reference` is restated in the same unit: the thermal mass at which a swing is
halved.

**Rationale.** A wall holds heat in proportion to its volume, not its weight. Per kilogram,
timber (1700 J/(kg·K)) stores twice what granite (790) does; per cubic metre granite stores
nearly twice what timber does (2133 against 1190 kJ/(m³·K)). Measured per kilogram, the Ashford
reference world's timber kitchen lagged the weather *more* than its granite manor — the
opposite of A-5's promise that a stone cottage keeps the afternoon's warmth into the night.

---

## A-7 — A fact may be about a pair (2026-10)

**Edits:** Vol. V Ch. 2 §2.1 (*A fact may be about a pair*).

**Change.** A fact is addressed by an entity and a fact type, and — optionally — a second entity
it is *about*. `(Erin, belief.place_of, about Bob) = the kitchen` is one fact: owned, with
provenance and cardinality like any other, written only through `apply()`. The store reads one
such fact by its full address, and all of a holder's facts of one type in order of what they are
about. Facts without a second entity are unchanged, in meaning and in their committed digest.

**Rationale.** The agents plan (`docs/audits/agents.md`, §4.1) needs a place for beliefs, and a
belief is about a pair: who holds it and what it is about. The spec needs the same shape next for
one person's opinion of another (Appendix A, Ruling 2), relationships in several dimensions
(Vol. I Ch. 4 §12), and debts. The alternatives were a new entity per belief, which needs a
runtime id allocator and an index of its own, or a record-shaped value, which would teach the
kernel the shapes of domain data.

---

## A-8 — Perception and belief (2026-10)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*)
- Vol. III Ch. 1 *Constraints Made Concrete* (*What is in view*)
- Vol. III Ch. 2 §2.2 (sight range)
- Appendix A (in view)
- Vol. V Ch. 1 §1.1 (the information layer in the domain layer)

**Change.**
- **Sight range.** Living Systems declares how far each organism can see.
- **In view.** On a cadence the world declares, Physical Reality publishes what each body with sight could see: within range, along a clear line, and lit above a threshold the world declares.
- **Night is dark.** Daylight follows the sun's height, zero from sunset to sunrise. It was a triangle wave from midnight to noon, which left Ashford above the sight threshold for all but about fourteen minutes of the night.
- **Perception.** The information layer is a new owner of facts with no imports. It turns what is in view into beliefs, held as facts about a pair (A-7):
  - where things were seen, and what openings were seen to lead to and whether they were open;
  - how warm the places one has stood in felt;
  - what one feels of oneself: one's place, one's body heat, where one is going, whether one's way was blocked, and what one was refused.
- **Memory.** A belief stays current while its subject is in sight. When the subject leaves sight, the belief is stamped with when it was last seen, and is otherwise left alone.
- **Starting knowledge.** What each mind knows at the start is package data (`[knows]`).

**Rationale.** The agents plan (`docs/audits/agents.md`, §4.3–4.4). Domains never import each other, and sight is Physical's geometry, so Physical publishes the geometric fact and the information layer makes the observation. Confidence derived from age keeps memory exact under replay and free to store.

---

## A-9 — Minds (2026-10)

**Edits:**
- Appendix A (goals, commitments, routines, traces; Ruling 14)
- Vol. V Ch. 9 §9.3 (*The reference mind, as built*)
- Vol. V Ch. 1 §1.1 (decision systems in the domain layer)

**Change.** Decision systems are a new owner of facts with no imports (`domains/minds`).
- **Reads.** A mind reads only the information layer's facts and its own commitments.
- **Choosing.** On a cadence the world declares, it scores each place it knows by:
  - the warmth it remembers there against the cold it feels (its body heat below the world's
    comfort line), trusted less the older the memory;
  - the routine the world gives it for the hour;
  - the number of openings it believes lie on the way.
- **Commitment.** It keeps a choice until it arrives, unless another beats it by a margin the
  world declares.
- **Acting.** It acts by travel and open intents. When its travel is blocked, it walks to the
  first opening on the way it believes in and opens it.
- **Tracing.** It records its goal, its reason, and the decisive score.
- **Package data.** Which entities have minds, how fast they walk, and their daily routines.
- **A fresh intent outlives the clearing of the old.** If a decider asks for a new destination,
  or a door opened or shut, in the tick Physical Reality clears the intent it just fulfilled,
  the new one stands. This is Physical's composition rule for intents. Two deciders asking for
  different things at once remains a conflict.

**Rationale.** The agents plan (`docs/audits/agents.md`, §4.5), and the project owner's choice
of warmth and routines as the first goals.

---

## A-10 — Fatigue, health, and death (2026-10)

**Edits:**
- Vol. III Ch. 2 §2.4 (*Needs*)
- Appendix A (Ruling 15)
- Vol. II Ch. 4 (perceiving one's own needs)
- Vol. V Ch. 9 §9.3 (minds that rest)

**Change.**
- **Fatigue.** Living Systems tracks fatigue. It rises while awake and falls while resting, at
  rates the world declares.
- **Resting** is an intent any decider may propose. Living carries it out only for a still body.
- **Health** falls under harm from:
  - cold, as body heat below the world's line;
  - falls, beyond a safe drop.

  It recovers slowly when unharmed.
- **Death** is health reaching zero, chronicled with its cause. Metabolism, fatigue, and healing
  stop. The senses go and travel is cancelled, so perception and thought stop too.
- **The information layer** lets a mind feel its fatigue and its health.
- **Minds rest.** A mind with nowhere it wants to go rests when tired, and wakes when rested.
  Cold wakes it. So does a routine, once it is no longer tired.

**Rationale.** The sweep's D7 (body heat had no consequences) and the agents plan's phase 4
(competing needs). Vol. III Ch. 2 asks that organisms die of cold through the same architecture
as wounds, and that life be maintained state, never a flag. So death is an event on a continuous
measure, not a stored truth.

---

## A-11 — Needs that arise, and love (2026-10)

**Edits:**
- Vol. III Ch. 2 §2.4 (*Needs that arise*)
- Vol. III Ch. 5 §5.4 (*Lovers*)
- Vol. II Ch. 4 (*Absence can be seen*; *Fondness is an opinion*)
- Appendix A (temperament, needs that arise, bonds)

**Change.**
- **Needs that arise** (Living Systems).
  - A need may come into being from what happens, as a fact about a pair: the holder, and what
    the need is about.
  - A world declares kinds of need from a closed set of mechanisms. A kind arises from a bond or
    a dependence, is met by presence or a dose, and has rates of growth and easing, and a harm.
  - A need ends when what made it arise is gone.
- **Temperament** (minds). Three traits, declared per mind. Compatibility between two minds is
  100% less the mean difference of their traits.
- **Fondness** (information).
  - It grows while the other is in sight, at the world's rate times their compatibility, and never
    past their compatibility. It fades while they are apart.
  - Absence can be seen: in a lit place, a mind lets go of its belief that a person or movable
    thing is there when it cannot see it.
  - To know its place is lit, a mind's view now includes the place it stands in when that place
    is lit (Physical Reality).
- **Lovers** (Society). A bond forms when fondness is mutual past the world's line. It ends when
  both have cooled below a lower one.
- **Minds** feel their arisen needs and are moved by them on the same scale as warmth and routines.
  A need met by presence takes a mind to where it *believes* its object is.

**Rationale.** The project owner asked that new needs be able to arise, for instance wanting to be
with a lover, and that love grow from time together, limited by compatibility so not everyone
falls for everyone (`docs/audits/needs-that-arise.md`).

---

## A-12 — Items: taking, carrying, dropping, consuming (2026-10)

**Edits:**
- Vol. III Ch. 1 *Constraints Made Concrete* (*Handling things*)
- Appendix A (Ruling 16)
- Vol. II Ch. 4 (believing what things are made of)

**Change.**
- **Intents.** Take, drop, and consume are intents any decider may propose. Physical Reality
  carries them out within reach, as it does opening a door.
- **Carrying.** A taken thing is held, contained in its holder.
- **Weight.** It is size times the densest material the thing is made of, against a carrying
  limit the world declares. A thing whose weight the world does not know is not taken.
- **Dropping** puts the thing where the holder stands.
- **Consuming.** Only something held and made entirely of materials a body can take in (a new
  material property, *edible*) can be consumed. The thing leaves the world: its placement is
  cleared, and its identity and composition remain. Physical reports what the body consumed.
- **Perception** believes what seen things are made of.

**Rationale.** The project owner asked for drugs and addiction, and chose to build items first so
that what is consumed truly leaves the world (Vol. III Ch. 2: consumption is conservative). These
are also the sweep's M6 and M7, the core verbs of a text game.

---

## A-13 — Substances and addiction (2026-10)

**Edits:**
- Vol. III Ch. 2 §2.4 (*Dependence*)
- Vol. III Ch. 1 (*Potency and habit*)
- Vol. V Ch. 9 §9.3 (minds that seek a dose)

**Change.**
- **Material properties.** Two new ones: *potency* and *habit*.
- **Dependence.** When a body consumes something, Living Systems judges the dose from
  Physical's report. For each habit-forming material in it, the body's dependence on that
  material (a fact about a pair) rises by the material's habit. Dependence fades at a daily rate
  the world declares.
- **Craving.** A need kind that arises from dependence has a line:
  - past the line, the need comes into being;
  - it grows at the kind's rate, scaled by how deep the dependence is;
  - a dose of the material eases it by the kind's measure;
  - it harms while unmet, as the kind declares;
  - it ends when dependence falls below the line.
- **Starting state.** A world may declare the dependences its people start with.
- **Minds.** A mind that craves looks for things it believes are made of the substance. It goes to
  where it believes they are, takes one, and consumes it. A mind feels when what it held is gone.

**Rationale.** The project owner asked that needs be able to arise from taking a drug and becoming
addicted (`docs/audits/needs-that-arise.md`, step 3), built on real items (A-12) so each dose leaves
the world.

---

## A-14 — Everyone acts, unless directed (2026-10)

**Edits:** Vol. V Ch. 9 §9.3 (*Direction*); Appendix A (direction, under decision systems).

**Change.**
- **Every organism may have a mind,** and acts on its own.
- **Direction.** A controller (a player, a recorded model, a test) may *direct* an entity: a mind
  fact anyone may set.
- **A directed mind stands aside.** It proposes nothing, so the controller's intents are the
  entity's only ones. The entity still perceives, its needs still run, and the world still judges
  its acts.
- **Timing.** A controller first directs, then commands on the following tick, so a mind and its
  controller never propose at once.
- **Release.** A released mind decides for itself again, from what it now believes.

**Rationale.** The project owner asked that agents act autonomously on their needs, wants, and jobs,
and that everyone be one (`docs/audits/autonomous-agents.md`, phase 1). Direction is how the
player character, and tests that need someone to do something, coexist with a city of minds.

---

## A-15 — Things come into being (2026-10)

**Edits:**
- Vol. V Ch. 2 §2.1 (*New identities*)
- Appendix A (Ruling 16, arriving, leaving, picking)
- Vol. III Ch. 3 §3.4 (deposits that regrow; picking)
- Vol. II Ch. 4 (believing a deposit's stock)

**Change.**
- **New ids.** The kernel issues them to systems. Each is `floor + tick·2²⁴ + slot·2¹⁴ + n`: the
  slot is the system's place among all systems sorted by id, and `n` counts its requests this
  tick. That makes ids deterministic, disjoint, and permanent.
- **Arriving and leaving.** Physical Reality carries out arrival (in a place, or in a hand) and
  leaving (out of the world) on request. *(A-18: or at a fixture, set down just in front of it,
  in its place, where one can walk up to it.)*
- **Picking.** Physical carries out picking within reach of a deposit, and reports it.
- **Deposits** (Resources). A deposit's stock regrows at a declared rate up to a cap. A reported
  pick takes one unit and brings a new item into the picker's hand.
- **Perception** believes how much a seen deposit holds.

**Rationale.** The project owner chose that production create real things
(`docs/audits/autonomous-agents.md`, phase 2). This is the sweep's M7, which also opens the way
to births and building.

---

## A-16 — Hunger (2026-10)

**Edits:**
- Vol. III Ch. 2 §2.4 (*Hunger*)
- Vol. III Ch. 1 (nutrition, a material property)
- Vol. II Ch. 4 (believing what is food, and what a deposit yields)
- Vol. V Ch. 9 §9.3 (minds that eat)
- Vol. IV Ch. 4 (tick zero is lit as the sun stands)

**Change.**
- **Hunger** (Living Systems). It rises hourly at the world's rate. Each judged consumption lowers
  it by the nutrition of what was eaten. Past the world's starvation line it harms health.
- **Nutrition** is a material property.
- **Perception** believes:
  - one's own hunger;
  - the nutrition of materials seen in things;
  - what a seen deposit yields.
- **Minds.** Hungry past the world's line, a mind weighs eating on the same scale as everything
  else. It considers food in hand, food it believes lies somewhere it knows a way to, and deposits
  it believes bear food. It goes, takes or picks, and eats.
- **Generalised.** The fetch-and-consume plan of A-13 now serves any need met by consuming.
- **A world begins with its light.** Tick zero is a complete initial reality (Vol. IV Ch. 4), and
  that includes the light it is seen by. The loader seeds each region's
  illumination as the sun stands at the first moment, from the same rule the day/night cycle
  follows. Before this, the first tick had no light committed, and unlit counts as lit, so a world
  that opened at midnight was seen whole for one tick.
- **Starting knowledge sees deposits.** Deposits are seeded before minds' starting knowledge, so
  a mind that knows a tree knows what it bears and how much.

**Rationale.** `docs/audits/autonomous-agents.md`, phase 3: the first need met by things that come
into being.


---

## A-17 — Making things (2026-10)

**Edits:**
- Vol. III Ch. 4 §4.4 (*Production*: recipes, the make intent, time in the making)
- Appendix A (Ruling 17, making)

**Change.**
- **Recipes** (Economy) are package data. A recipe names:
  - what it needs: so many things of each material;
  - what it makes: a material, and the size of the thing;
  - where it is made: a workplace, such as a hearth;
  - how long the thing is in the making.
- **Making.** A decider proposes that a maker *make* a recipe. Economy judges it:
  - The maker must stand in the place where the workplace is.
  - The maker must carry what the recipe needs, and must have nothing else in the making.
  - If so, the inputs are used up: Economy asks Physical Reality for them to leave the world.
  - When the time in the making has passed, the product arrives: in the maker's hand if they
    stand where the workplace is, and otherwise at the workplace, set down in front of it. The
    maker need not wait.
  - Otherwise the request is refused, and the refusal is recorded for the decider to notice.
- **Conservation.** Nothing is made without its inputs, and the inputs are gone before the product
  exists (Vol. III Ch. 4, invariant 6).

**Rationale.** `docs/audits/autonomous-agents.md`, phase 4. The cook's job (A-18) needs a way to
turn the orchard's apples into something more. A pie is worth more to the hungry than the apples
and flour it took.

---

## A-18 — Jobs (2026-10)

**Edits:**
- Vol. III Ch. 5 §5.4 (*Role*: job kinds, and who holds them)
- Vol. II Ch. 4 (knowing one's own work; knowing a recipe)
- Vol. V Ch. 9 §9.3 (minds that work)

**Change.**
- **Job kinds** (Society) are package data, built from a closed set of mechanisms:
  - *carry*: bring things of a material from a source (a deposit, or a place) to a store;
  - *make*: keep a store supplied with what a recipe makes.

  Each job names its store, how many of its goods to keep there, and its hours.
- **Roles** (Society). A role says who holds which job. Others can plan around it.
- **Knowing one's work** (Information). A person knows the job they hold, and what it asks, as
  they know their own body. A mind told of a recipe knows what it needs, what it makes, and where.
- **Working** (Minds). In its hours, a mind weighs its work on the same scale as everything else,
  at a worth the world declares. The work is wanted while the store, as the mind believes it,
  holds fewer goods than the job keeps there, and the mind knows where to get what the work
  needs. Its plan is reactive, recomputed from beliefs at every step:
  - *carry*: gather goods from the source until the store would be stocked, take them to the
    store, and put them down there, one at a time;
  - *make*: put down any product it carries in the store; otherwise get what the recipe needs
    that it is not carrying, nearest first; then make the recipe at its workplace.

  Hunger, cold, longing and tiredness still outrank work when they press hard enough.
- **Sleep.** In the world's sleeping hours, a mind with nothing better to do lies down once at
  all tired, and stays down until they end unless something calls it. A day's waking and a
  night's rest then balance as the world's rates intend, instead of everyone tiring at noon.
- **Giving up.** A mind that tries to get a thing and cannot (the act refused, or the way to it
  blocked) gives up on it until it learns something newer of where it is. In the dark, a pie
  someone else has eaten is not sought all night.
- **The hungry prefer what fills them.** A food's worth to a hungry mind includes how much it is
  believed to feed, so a pie a room away beats an apple at hand.
- **Perception, by touch and by eye.**
  - One knows where one put something down, even in the dark.
  - One feels how much is left on what one has just picked from.
  - Standing in a lit place, one notices that a thing one could carry off is no longer there.

**Rationale.** `docs/audits/autonomous-agents.md`, phase 5. The project owner chose
farm-and-stock and cook as the first jobs. Roles are Society's (Appendix A). The minds read only
beliefs (Ruling 14), so a person's job reaches its mind the way its hunger does: through what it
knows of itself.

---

## A-19 — Wants (2026-10)

**Edits:**
- Vol. III Ch. 4 §4.4 (*Holding*: owners, and claiming what no one owns)
- Appendix A (Ruling 18, claiming)
- Vol. II Ch. 4 (believing who owns a thing)
- Vol. V Ch. 9 §9.3 (minds that want)

**Change.**
- **Curiosity** (Minds, a disposition). A curious mind is drawn to places it knows a way to but
  has never stood in. A place it has stood in, or was told of at the start, it knows the feel of,
  and is no longer curious about. Each mind's curiosity is declared by the world; most have
  none.
- **Owners** (Economy). A thing may have an owner. The world declares who owns what at the start.
- **Claiming.** A decider proposes that someone *claim* a thing. Economy judges it: the claimant
  must carry the thing, and no one may own it already. Then the claimant owns it. Otherwise the
  claim is refused, and the refusal recorded.
- **Believing who owns a thing** (Information). Seen, a thing's owner is believed, as its material
  is.
- **Likes and home** (Minds, dispositions). A mind may like some materials, each with a worth, and
  may have a home: a place.
- **Wanting** (Minds). When nothing presses, a mind:
  - carries home what it owns and puts it down there;
  - fetches what it owns that lies elsewhere;
  - picks up a thing no one owns, made of something it likes, and claims it.

  A thing's worth to it is how much it likes what the thing is made of. Wants score low, so
  they fill idle hours.
- **What is someone else's** is never taken, by any want, hunger, or work: a mind does not reach
  for a thing it believes another owns.

**Rationale.** `docs/audits/autonomous-agents.md`, phase 6. The project owner chose curiosity and
possessions as the first wants. Holdings are Economy's (Appendix A); likes and a home are a mind's
own, as its temperament is (A-11).

---

## A-20 — Levels: quantities that move at a steady rate (2026-10)

**Edits:**
- Vol. V Ch. 2 §2.2 (*Levels*, beside motion segments)
- Vol. III Ch. 2 §2.4 (hunger and fatigue are levels)
- Vol. II Ch. 4 (feeling one's own levels)

**Change.**
- **A level** is a quantity that moves at a steady rate between events: hunger between meals,
  fatigue between lying down and getting up. It is one three-component fact, `[value, rate per
  hour, since tick]`: where it stood, how fast it moves, and since when. Its value at any later
  tick is derived exactly from the simulated time elapsed, held within the quantity's bounds. It is
  never stored per tick.
- **Writing a level.** A level is written only when its rate or its value jumps:
  - eating lowers hunger by the food's nutrition, from wherever it had reached;
  - lying down, getting up, or moving changes the rate of fatigue;
  - death stops both.

  Between such events nothing is written and nothing is chronicled.
- **Reading a level.** Any domain reads a level the same way, through the kernel's one
  definition, so every reader agrees on its value at every tick.
- **Feeling one's levels** (Information). One knows one's own hunger and fatigue as they are: the
  felt level is the body's level, copied when it changes.
- **Exact at any tick length.** The value at a moment of simulated time is the same whether the
  world ticks by the second or by the hour (A-1), with no rounding carried from tick to tick.
- **A change of course holds from the committed tick.** A meal, lying down, or getting up
  changes a level from the tick whose state showed it, as a step's rate always held over the
  step after the state it read.
- **Tiredness has a margin** (Minds). A felt level is exact, where it used to be noticed only in
  steps of the world's resolution, and those steps had given a mind getting up for its routine
  some slack before it felt tired again. That slack is now a world rule: a mind already up and
  about its routine or work carries on until it is `tired_margin` past the tired line.

**Rationale.** `docs/audits/world-scale.md`, phase 1. Rewriting hunger and fatigue for every
organism every tick was about a third of everything the chronicle recorded. A city of a million
cannot afford a write per person per tick for numbers anyone could compute. Motion already works
this way (A-3).

---

## A-21 — What changed, and what it cost (2026-10)

**Edits:**
- Vol. V Ch. 2 §2.1 (the store answers what changed)
- Vol. V Ch. 3 §3.1 (the tick meters its systems)
- Vol. V Ch. 8 (per-system meters)

**Change.**
- **What changed.** The committed view answers one more question: *which entities had facts of
  this type written in the ticks after `t`?*
  - The answer is sorted, and costs time in proportion to its size.
  - A store may remember only a window of recent ticks. Asked about something older, it answers
    *unknown*, never a guess.
  - A system given *unknown* does all the work it would do without the answer. A system's first
    evaluation always does all of it, since nothing it computed before can be standing yet.
  - So no committed fact may depend on how far back a store remembers. That is tested by running a
    world with the window and without it, and comparing every tick.
  - A system reads changes only to fact types it declares it reads.
- **What it cost.** The tick records, for each system it evaluates, how long it took and how many
  proposals it made. The figures sit outside the simulation: no system reads them and no fact
  depends on them, so they cannot touch determinism. They are the first of Vol. V Ch. 8's meters.

**Rationale.** `docs/audits/world-scale.md`, phase 1, and §7: work done only for what changed is
how a world of a million does a city's work, not a million people's. Finding where a tick's time
goes took an outside profiler; the engine should say.

---

## A-22 — The agenda (2026-10)

**Edits:**
- Vol. V Ch. 2 §2.1 (the store answers who is due)
- Vol. V Ch. 3 §3.2 (scheduling by what is due)
- Vol. I Ch. 4 §7.2 (advance to the next due boundary: built)

**Change.**
- **Agenda facts.** A domain may declare fact types whose value is a tick: the tick at which an
  entity is next due for that domain's attention.
  - A resident's plan step ends then.
  - A level reaches its line then.
  - A making is ready then.
- **Who is due.** The committed view answers *which entities are due, by this fact type, at or
  before tick t?*, in ascending order of id.
  - A store may keep an index of agenda facts, so the answer costs time in proportion to its
    size, not to how many entities hold the fact.
  - The answer must be the same with the index or without it; it is tested both ways.
- **Using it.** A system that finds everything it must do through what is due (and, A-21, what
  changed) does no work for entities with nothing due. The world goes on for them: their levels
  move, their plans run (A-20), and what is not computed until it matters is computed exactly
  then.

**Rationale.** `docs/audits/world-scale.md` §8: the city tier's million residents must cost nothing
until something is due. The spec has asked for this since Vol. I ("the scheduler should advance
directly to the next due boundary"); this is its kernel primitive.

---

## A-23 — The city tier: residents (2026-10)

**Edits:**
- Appendix A (Ruling 19, one person, one tier at a time)
- Vol. III Ch. 5 (residents, households, and the rhythm of a settlement)
- Vol. I Ch. 4 §7.3 (Tier 1, individual simulation for loaded settlements: built)

**Change.**
- **Residents** (Society). At the city tier a person is a resident record, and nothing else:
  - home and workplace, both places;
  - what they are doing (sleeping, at home, walking, working, eating);
  - where, and until which tick, an agenda fact (A-22);
  - how hungry and how tired they are, as levels (A-20).

  A household's larder, a count of meals, belongs to its home.
- **The rhythm** (Society). A resident is attended to only when the thing they are doing ends.
  Then the next thing is chosen from the hour and their state:
  - **at night,** sleep at home, resting;
  - **hungry, with food at home,** eat a meal: the larder gives one, hunger falls by its
    nutrition;
  - **in working hours,** walk to work, taking the time the distance takes at the world's walking
    pace, and work until the hours end;
  - **otherwise,** home, until the next of these is due.

  Every rule and rate comes from the package.
- **Everyone keeps the hours a little their own way.** Each resident's night and working hours
  are the settlement's, shifted by a personal offset of up to the world's `hours_spread_minutes`
  either side. The offset is fixed for each resident, derived from who they are. A city does not
  all wake in the same minute, and its work is spread across the hour as people are.
- **Earning the keep.** A finished shift adds the world's meals per shift to the worker's
  household larder: an explicit boundary process (Vol. I, *Conservation*), standing in for the
  economy the city tier does not simulate in detail.
- **Cost.** A resident with nothing ending costs nothing. A day is a handful of segments, each a
  few writes.

**Not yet** (the next slice): promotion into the scene and demotion back across the seam; harm and
death at the city tier; buying and selling.

**Rationale.** `docs/audits/world-scale.md` §8, step 2: a city of a million on a desktop, every
resident an individual who costs nothing until something is due.

---

## A-24 — Crossing the seam: promotion (2026-10)

**Edits:**
- Appendix A (Ruling 19: how a person crosses; Ruling 14: a mind is made from a record)
- Vol. V Ch. 5 §5.2 (the residency ladder, per place: built for promotion)
- Vol. V Ch. 2 (who holds a value: the agenda indexes entities too)
- Vol. I, Law 14 (scale must not change truth: the promotion side, tested)

**Change.**
- **Residency** (Society) is a place's rung: *city* or *scene*.
  - A place takes the rung of the nearest place holding it that declares one. With none
    declared, it is in the scene.
  - Residency is policy: whoever directs attention may set it (a player's frontend, a tool, a
    test). It changes what is computed, never what is true.
  - A package declares the rungs it starts with. A resident's home must be at the city tier at
    load: a person the world means to be in the scene is declared as an organism.
- **Marking a crossing** (Society). A resident in the scene is marked *crossing*, naming the place
  they cross into. There are two ways in:
  - **Attention arrives.** When a place's rung becomes *scene*, everyone not walking who is at
    that place, or at a place within it, is marked. A place within it that keeps the city tier
    keeps its people.
  - **Walking in.** A resident's place changes only by walking. When a walk ends at a place in the
    scene, the rhythm marks them instead of choosing their next segment.
- **Crossing.** On the next tick every domain acts on the mark at once. Each reads the same
  committed record, so the person changes tier in a single commit:
  - **Physical Reality** gives them a body of the world's resident size, able to move, in the
    place they cross into;
  - **Living Systems** copies their hunger and fatigue exactly, levels and all (A-20). It gives
    them full health, body heat at the world's set point, the world's resident sight, and rest
    if they were asleep;
  - **the information layer** gives them what a resident knows: where they are, where their home
    and work are, the openings of each and into each from where it lies, and their hunger and
    fatigue as felt;
  - **decision systems** give them the residents' walking pace, their home, and lying down if
    they were asleep. One with work gets two routines in their own hours: to work in working
    hours, home for the rest. These are the same personal hours the city tier kept (A-23);
  - **Society** retires the record's state and the mark. It keeps only who they are: home and
    work.
- **Never both.** No tick holds both a resident's state and an organism's: Ruling 19 holds through
  the crossing. Hunger and fatigue are continuous across it.
- **Who is at a place** (kernel). An agenda fact (A-22) whose value is an entity is indexed by the
  entity it names, so `holding(fact, value)` finds who is at a place in proportion to how many
  are. Attention arriving at a district costs what its residents cost, not what the city costs.
  Without an index the answer comes from a scan, and is the same.
- **A fixed trait from an id** (kernel). `EntityId::jitter(by)` gives an offset within `±by`
  derived from the id alone. Society and decision systems both compute a resident's hours with
  it, so the two tiers agree without either importing the other.

**Measured** (`examples/city.rs`, minute ticks; Ryzen-class desktop figures are the target, these
are from the development machine): a district of 3,000 residents crosses in about 50 ms, the
same at a city of 100,000 as at a city of a million. A million residents still average 28 ms a tick,
and peak at 2.7 GB.

**Not yet** (the next slice):
- demotion back to the city tier, which must retire facts other systems may be writing in the
  same tick;
- carrying held things across;
- a household's larder becoming food one can take in the scene. Until then, a resident in the
  scene grows hungry as anyone does, and eats only what they find.

**Rationale.** `docs/audits/world-scale.md` §9: the player turns into a street of the city, and its
people are there, as themselves.

---

## A-25 — Crossing back: demotion, and retirement (2026-10)

**Edits:**
- Appendix A (Ruling 19: how a person leaves the scene)
- Vol. V Ch. 3 §3.1 (Resolve: retirement)
- Vol. V Ch. 5 §5.2 (the residency ladder: both directions built; the round trip tested)
- Vol. I, Law 14 (scale must not change truth: tested to the bit)

**Change.**
- **Retirement** (kernel). A new kind of change, `Retire`. It is proposed on any fact of an
  entity, and retires the entity from the keeping of that fact type's owner:
  - every fact the entity holds whose type that owner owns ends this tick, those about a pair
    included;
  - every other change proposed this tick to such a fact is moot, and is dropped before
    resolution;
  - a fact the owner keeps for its own systems (Amendment A-5) is retired only by one of them;
  - each fact retired is chronicled under the retirement's cause;
  - facts other owners keep for the entity, and facts others hold *about* it, are untouched.

  The kernel carries it out; an owner's composition never sees it. This is how a domain lets go
  of a person at once, whatever its other systems were about to write about them that tick,
  without every system having to know that people leave.
- **Leaving the scene** (Society). A resident in the scene who stands in a place at the city tier,
  alive and carrying nothing, is marked *leaving*. On the next tick:
  - Physical Reality, Living Systems, the information layer, and decision systems each retire
    them;
  - Society takes up their record again. Their hunger and fatigue are their body's, exactly. If
    they were lying down at home in their own night, they are asleep until their own morning, as
    the rhythm would have had them. At home or at work they have otherwise just arrived, and the
    rhythm takes them up on the next tick. Anywhere else they walk on from where they stand: to
    work in their working hours, otherwise home, taking the time the distance takes.

  A resident in the scene is recorded as such (`society.resident.in_scene`), so finding who might
  leave costs what the scene costs.
- **What the city tier keeps and does not.** It keeps who a person is (home and work), how hungry
  and tired they are, and where they are going. It keeps no memory, needs that arose, or
  dependence: these end at the seam. A person who returns to the scene knows what a resident
  knows.
- **Away from home and work, in working hours** (the rhythm). A resident who is at neither,
  having just come out of the scene, walks to work in working hours. Before this amendment no
  resident could be anywhere else, so the rule changes nothing that was.
- **Knowing the way across a city** (the information layer). A resident crossing in knows the
  openings of their home, their work, and where they stand, and of every place holding each,
  between it and the next out: the door onto the street, and the street's gate onto the city. So
  one who lives in one district and works in another can walk between them in the scene.

**Law 14, tested.** Ashford's Lanes brought into the scene at three in the morning and let go at
half past leave the whole world's state hash identical, a day later, to a run where no one looked
(`crossing.rs`).

**A day of crossings** (`commute.rs`). In a generated town of four districts, with attention on
two, people cross the seam all day as they commute:
- at every tick each resident is exactly one thing, a record or an organism;
- at every crossing, either way, their hunger is the same to the unit;
- at eleven, every worker is at work, at whichever tier their workshop is;
- at day's end, everyone is home.

**The scene, cheaper and exact.** Generated districts showed the scene's systems doing work that
grew with the city, not the scene. Each fix keeps every answer the same.
- **Clear frames** (sight). Each evaluation works out once which frames hold nothing that could
  block a line: no ground, and nothing walled or opaque anywhere within. A line through such a
  frame is never tested inside it, and such a place is never scanned as an obstacle. A frame is
  judged by looking over at most 16,384 things within it. One holding more — a city's open
  ground — is looked into near each line instead, and the frames within it finished on the way
  stay known.
- **Bare places near a line** (sight). The places with no body of their own that a line could meet
  are found by one search of the index, widened by the farthest any of them reaches, not by
  scanning every such place in the frame for every line.
- **Once per evaluation** (sight). Each thing's chain of containers, where it stands in each
  frame, and each place's light are worked out once and shared by every line.
- **Which branches a search enters** (kernel). The spatial index answers which subframes of a
  frame could hold something within a box (`subframes_meeting`). Each frame keeps a bound on its
  subframes' reach, so the answer is one search of the index widened by it, not a look at every
  subframe. "What is within 30 m", asked by someone on a city's open ground, no longer looks at
  every district in the city. Without the index, a scan gives the same answer.
- **Routes once per tick** (travel). The way from one region to another, through openings a body
  of a given size can use, is searched once per tick and shared: a crowd leaving one street for
  another searches the city's openings once, not once each.
- **Known places once per decision** (minds). Where a mind believes its openings lead is gathered
  once per decision, not once per thing it knows of.

In the commuting town, sight fell from 9.0 to 3.3 ms a tick. In the village bench, a tick at a
thousand agents fell from 51 to 40 ms.

**A gate for every district.** The city bench (`examples/city.rs`) now builds its city with the same
generator as the test, with attention on its first districts and people crossing all day. Its first
run found a gap: people in the scene who worked in a district without doors never left. Every
generated district now has its gate onto the city's ground; only districts meant for the scene
have doors on every home. A mind that knows no door into its workshop heads for the district it
is in, and leaves the scene at the gate.

**Not yet:**
- carrying held things across (one carrying something stays in the scene until they set it down);
- households' larders as food in the scene;
- the economy's and resources' facts for a person crossing.

**Rationale.** `docs/audits/world-scale.md` §10: the player walks out of the district, and its
people go back to being the city's, costing nothing; walks back in, and there they are.

---

## A-26 — Larders in the scene: pantries (2026-10)

**Edits:**
- Appendix A (Ruling 19: a household's larder crosses the seam as its people do)
- Vol. III Ch. 3 (deposits: deliveries)
- Vol. III Ch. 5 (households: the larder in the scene; work in the scene earns)
- Vol. I, *Conservation* (the larder's meals are counted across the seam, both ways)

**Change.**
- **A pantry** (Society, declared by the package). A household's larder may have a pantry: an
  entity, declared with the larder (`home = meals, pantry:id`), that the larder becomes in the
  scene. At the city tier it has no facts but its owner (Economy): the household, named by its
  home.
- **Setting the larder out.** When attention brings a home into the scene, its larder crosses as
  its people do (A-24):
  - Society marks the pantry crossing;
  - on the next tick Physical Reality stands it in the home, at the world's pantry size;
  - Resources makes it a deposit holding the larder's meals. It does not regrow. Each meal is the
    world's meal material, which must feed exactly what a meal feeds at the city tier (Law 14,
    validated);
  - the rhythm lets the count go.
- **Counting it back.** When the home is at the city tier again, the pantry is marked leaving. On the
  next tick Physical Reality and Resources retire it (A-25). The rhythm counts the larder back:
  the pantry's stock, plus any delivery not yet taken in.
- **One book-keeper.** The rhythm keeps every larder's count across the seam. It lets the count go,
  sends what is earned meanwhile to the pantry, and counts the pantry back in. No two systems ever
  write one larder in one tick.
- **Deliveries** (Resources). `resources.act.restock`, an intent open to anyone, carries whole units
  to a deposit. Deliveries in one tick add up, and the deposit takes them in on the next.
- **Work in the scene earns.** A resident in the scene standing at their work as their own hours
  end earns their household its meals, as a finished shift does at the city tier. With the pantry
  out, the meals are delivered to it.
- **Knowing one's pantry.** A resident crossing in knows their household's pantry: where it is,
  that it is theirs, how many meals it holds, and how filling a meal is. Those who are hungry fetch
  a meal from it and eat it, as anyone eats from a tree they know (A-16).
- **A household's things are its own.** A mind does not count as someone else's what its own
  household owns (A-19). People in the scene, who can see into their neighbours' homes, leave
  their neighbours' pantries alone.

**Measured.**
- Ashford's Lanes, a day in the scene: people eat from their pantries, a shift restocks one, and
  nobody passes 90% hungry. When attention leaves, every larder is counted back exactly
  (`crossing.rs`).
- In the generated town, those living in the scene districts eat at home in the scene
  (`commute.rs`).

**Not yet:**
- a meal picked but not eaten when its pantry leaves is not counted back;
- one carrying something stays in the scene until they set it down (A-25).

**Rationale.** Without this, a household whose home is in the scene could eat only at the city tier,
at home, where its people never are while the home is in the scene. Within two days the scene
would starve the people the city tier kept fed.

---

## A-27 — Integrity: things that break (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (materials: what a structure bears) and §1.11 (bodies: integrity, breaking)
- Vol. III Ch. 2 (capability: strength)
- Appendix A (Ruling 9, built: damage proposed by anyone, applied by Physical Reality; Ruling 13:
  breaking is Physical Reality's)

**Change.**
- **Integrity** (Physical). How whole a thing or a walled place is, in hundredths of a percent.
  - Absent means whole, so only what has been damaged carries it.
  - Changes add up: damage and repair proposed in one tick both apply (Vol. III Ch. 12). The
    result is held within nothing and whole; whole again, it is no longer stored.
  - Open to any proposer (Ruling 9): a blow, a fire, a storm, a battle.
- **Breaking** (Physical). When a thing's integrity reaches nothing, Physical Reality breaks it in the
  next tick. Being broken is recorded, and only Physical Reality's own systems may record it.
  - **A thing becomes its wreckage.** It is the same entity, still its materials and still its
    owner's (Conservation). It lies flat, no taller than the world's wreckage height. It is no
    longer solid or opaque. What it held spills where it stood.
  - **A walled place becomes a ruin.** It is the same place, with its walls down. It is open to
    sight and to the sky (no longer sheltered), and its doors are broken open.
  - **A door breaks open:** both its faces broken, open, and no longer opaque.
  - What stood on a broken thing is no longer held up. A thing that cannot move by itself (a
    bottle on a table) falls as the thing breaks, taking the time gravity takes. A body that can
    move by itself is gravity's on the next tick (A-4). What stood on it is found by looking
    over the thing's place, so the answer is the same with or without the spatial index.
- **Strength** (Living). An organism's physical capability, 0–100% (Vol. III Ch. 2: "strength,
  speed, stamina as biological facts"). Declared per organism, or the world's default for its
  people. A resident crossing into the scene is given the default.
- **Striking** (Physical; Ruling 13). A decider proposes that a body strike a thing (`act.strike`).
  Physical Reality carries out the blow if the thing is within reach, and is made of something with
  a known weight. How hard it lands:
  - **Bare-handed:** the body's strength, times the world's `hand_strike_percent`.
  - **With a tool in hand:** a tool adds the world's `tool_strike_percent_per_kg` of strength for
    each kilogram it weighs. It never strikes harder than its own weakest material: a wooden
    club does not dent iron. The best thing in hand is used.
  - **What it does:** a blow no harder than the target's weakest material leaves no mark, and is
    refused, so the striker can notice. A harder blow costs the target integrity: how much
    harder, times the world's `strike_scale`, over its weight in kilograms. One blow is one
    action, the same at any tick length.

**In Ashford:**
- A packing crate stands in the yard with an apple in it, and a two-kilogram hammer lies by it.
- People are 40% strong; Carol, who hauls the harvest, 70%.
- Erin's fists cannot break the crate. Carol's can, in a few blows. Erin with the hammer can, in
  two. The broken crate lies flat and timber in the yard, and the apple rolls out.

**Not yet:**
- rebuilding what is broken;
- harm to those inside a ruin as it falls;
- breaking a body (harm to the living is Living's);
- deciders that choose to strike (A-30).

**Rationale.** `docs/audits/mutable-world.md` §3.1: the foundation fire, wind, and conflict all
propose to.

---

## A-28 — Fire (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 ("fire spreads because nearby materials satisfy ignition conditions": built)
  and §1.10 (environment: rain on what is open to the sky)
- Vol. III Ch. 2 §2.4 (harm: burns)
- Appendix A (Ruling 9: Physical Reality reports heat, Living Systems judges burns)

**Change.**
- **Burning** (Physical; only its own systems write it). How fiercely a thing or a walled place
  burns. Absent means not burning. On the world's fire cadence:
  - **Its course.** It grows toward what the thing's most flammable material allows, at the
    world's rate. It eats the thing's integrity: at full fierceness, the world's `burn_per_hour`
    from a hundred kilograms of fuel, more slowly by the cube root of how much more there is. A
    walled place's fuel is its walls, floor, and roof, at the world's `wall_thickness_cm`. With
    nothing left the fire goes out, and what burned is broken (A-27): wreckage, or a ruin. In the
    open, while humidity is at the world's `rain_above` or more, rain puts it out. A fire the
    world declares *kept*, a tended hearth's, neither grows, nor eats, nor dies down.
  - **Its heat.** It heats everything within its reach that it has a line to. Its reach is the
    world's `fire_reach_cm` at full fierceness, beyond its own extent, measured to the nearest
    edge of what it heats. It gives more the nearer and the fiercer it is. The line is drawn from
    the fire's middle (heat radiates from its whole body), and walls, opaque bodies, and rising
    ground stop it as they stop a gaze. Walls keep heat out until they burn themselves.
  - **What it holds and what holds it.** A fire inside a walled place heats its walls, as near as
    it is to the nearest of them or the ceiling. A walled place on fire heats everything inside it.
  - **Catching.** A thing that can burn catches when the heat it is given, times its flammability,
    reaches the world's `ignition_heat`. It catches at the world's `ignite_intensity`. Fires set to
    one thing in one tick burn as fiercely as the fiercest.
- **Heat exposure** (Physical, a report). How much heat each body that moves by itself is taking,
  written only where it changed.
- **Burns** (Living). Health lost at the world's `burn_harm_per_hour`, in proportion to heat
  exposure. Death by fire is chronicled as such.
- **Firelight** (Physical: sight). What burns can be seen, and so can everything in the place it
  burns in, whatever the daylight.
- **Setting fire** (Physical; Ruling 13). A decider proposes that a body set fire to a thing
  (`act.ignite`). It is carried out if the body has a flame to hand (something burning that it
  holds, or within its reach), and the thing is in hand or in reach and can burn. Otherwise it is
  refused.
- **Fires the world declares.** `[fires] thing = fierceness[, kept]`.

**In Ashford** (`tests/reference/tests/fire.rs`):
- The hay wagon is straw. Set alight against Alice's house, it takes the timber kitchen and the
  bedroom over it, which burn down to ruins open to the sky; the granite cellar does not burn.
  Bob, who has no mind of his own in that test to flee with, is burned.
- A kept fire in the hearth lights the kitchen at midnight, so Bob can see the table, and in half
  an hour sets nothing near it alight.
- Erin cannot set the crate alight with nothing burning to hand. She lights the torch at the
  hearth and sets the crate alight with it. The crate burns down to wreckage; its apple, too wet
  to burn, rolls out.
- Under rain, the burning hay wagon goes out; the kitchen table burning under the roof does not.

**Not yet:**
- smoke;
- fire warming the air (it reports heat to bodies; the climate's temperature is untouched);
- minds that flee fire or put it out;
- fire at the city tier.

**Rationale.** `docs/audits/mutable-world.md` §3.2.

---

## A-29 — Wind (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (a structure fails because its material cannot bear the stress: built for
  wind) and §1.10 (storms the world declares)
- Vol. IV (the world package: `[storms]`)

**Change.**
- **Storms** (Physical; world data). A world may declare storms over its regions:
  `[storms] region = from hour, hours, wind cm/s`. While one blows, the region's wind is at
  least the storm's. Otherwise wind is the pressure gradient's, as before.
- **Wind load** (Physical). On the environment's cadence, every structure in the open bears the
  wind of the region it stands in. A structure is a thing made of something, or a walled place's
  outer walls. "In the open" means:
  - it stands in a place, not inside another thing that shelters it (an apple in a crate, a
    hammer in a hand); a ruin counts as a place;
  - no walled place is around it.

  The wind presses with its speed squared, over the world's `wind_force_divisor`, in the units of
  hardness. Where that exceeds what the structure's weakest material bears, the structure loses
  integrity: the world's `wind_damage_scale` per hour for each unit it exceeds by, more slowly by
  the cube root of how much of it there is, as fire eats (A-28). Breaking is as any breaking
  (A-27): a shed to its wreckage, a house to a ruin. What the house sheltered is in the open from
  then on.
- In calm weather nothing is looked at.

**In Ashford** (`tests/reference/tests/wind.rs`):
- A 40 m/s gale over the Vale presses at 50%. In four hours it brings down the timber shed and
  Alice's timber house, and breaks the packing crate. The granite manor, the iron hammer, and the
  glass bottle stand untouched.
- The kitchen table stands out the gale behind the kitchen's walls, and bears it only once they
  fall.
- A 25 m/s wind presses at about 20%: it scatters the straw of the hay wagon and leaves the shed
  without a mark.

**Not yet:**
- light, loose things blown about;
- wind fanning a fire and carrying it downwind;
- harm to people caught out in a storm;
- weather that brews its own storms.

**Rationale.** `docs/audits/mutable-world.md` §3.3: the user's "destroyed by winds".

---

## A-30 — Open ground (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.5 (movement between places: built for places without walls)
- Vol. IV (the world package: the loader marks places)

**Change.**
- **Place** (Physical; world data). That an entity is a place one can be in, rather than a thing:
  a climate region, a declared place, a room. The loader marks every one.
- **Open ground.** A place without walls (a garden plot, a street, a ruin) is walked into and out
  of anywhere along its edge, not only through its openings:
  - **Into it**, from the place around it: one walks to the nearest point of its footprint, or
    stands where one is if already over it. For a place with no size, one walks to where it is.
  - **Out of it**, into the place around it: one walks to the nearest point of its edge, or, for a
    place with no size, from its middle.
  - Each is chronicled as a crossing (`entered`, `left`), as a doorway is.
- **The way between places** is found breadth first, as before, now over three kinds of step:
  through an opening, into an open place, out of one. Openings come before edges, and openings in
  ascending id, so the answer is deterministic. Edges are taken only along the two lines of
  containers, up from where one is and down toward where one is going, so a search across a
  city's open ground does not wander into every street in it. Routes are remembered for the
  tick.
- A walled place is still entered only by its doors. A ruin (A-27) is open ground: what was a
  house is walked into where its wall stood.
- Before this, travel crossed only openings: two open places side by side, with no opening
  between them, had no way between them.

**In Ashford** (`tests/reference/tests/open_ground.rs`):
- Erin walks from the yard into a 4 m garden plot across its edge, stands within it, and walks out
  again.
- She walks to a spot in the yard with no size, and is in it.
- With the kitchen's front door shut and its walls standing, she has no way in.
- With its walls brought down, she walks into the ruin over the rubble, not through its doorway
  (narrowed for the test), and up to the table inside.

**Rationale.** `docs/audits/mutable-world.md` §3, slice 5.

---

## A-31 — Collapse and mending (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (structures fail: what falls strikes; what is broken can be made whole)
- Vol. III Ch. 2 §2.4 (harm: struck by what falls)
- Appendix A (Ruling 9: damage and repair compose on one integrity)

**Change.**
- **Impact** (Physical; a report). When a walled place breaks into a ruin, every body inside it that
  moves by itself is struck, as by a fall from as high as the walls stood. The report carries the
  tick it happened. Living Systems judges it as it judges a fall (A-10), once per impact.
- **What it was** (Physical; only its own systems write it). Breaking (A-27) records what a thing
  or place was: its height, and whether it was solid, opaque, and walled.
- **Mending** (Physical; Ruling 13). A decider proposes that a body mend a thing (`act.mend`). It is
  carried out if all three hold:
  - the thing is damaged;
  - it is within reach, or it is the place the body stands in, or, for an opening, one of its faces
    is within reach;
  - the body holds a tool no softer than the thing's weakest material.

  Otherwise it is refused. Each go restores the world's `mend_scale` from a hundred kilograms,
  less, the more there is to mend (a walled place's walls, floor, and roof, as fire counts them).
  Mending and damage to one thing in one tick both apply: integrity is additive (A-27).
- **Made whole.** A broken thing whose integrity comes back whole is what it was again: as tall,
  as solid, as opaque, and walled if it was walled. A ruin made whole has the doors and windows
  that broke with it whole again, opaque, and able to be shut. Found among what changed, as
  breaking is.

**In Ashford** (`tests/reference/tests/mending.rs`):
- The kitchen comes down on Bob. He is struck as by a 2.8 m fall, and hurt. Dave, upstairs, is
  not in the kitchen and is untouched.
- Carol smashes the crate. With bare hands she mends nothing. With the iron hammer, a few goes
  make it whole: 40 cm tall and solid again, with nothing left to mend.
- Bob, in the kitchen ruin with the hammer, rebuilds it (with a quicker `mend_scale`). It is
  walled again, its front door is whole, and he can shut it.

**Rationale.** `docs/audits/mutable-world.md` §1 (composition: "fire consuming a wall that
soldiers are repairing").

---

## A-32 — Fire in the air (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.10 (environment: fire warms the air, fills it with smoke, and is fanned by wind)
- Vol. III Ch. 2 §2.4 (harm: smoke)

**Change.**
- **Warmth.** A fire inside a walled place warms its air: the world's `fire_warmth_per_hour`
  centidegrees at full fierceness for a hundred cubic metres, less in a bigger place. A kept
  fire (A-28) warms as any other.
- **Smoke** (Physical; only its own systems write it). How thick the smoke is in a walled place:
  - It rises from every fire burning there that is not kept, by the world's `smoke_per_hour` at
    full fierceness for a hundred cubic metres. A kept fire's smoke goes up its chimney.
  - It clears by the world's `smoke_clear_per_hour` share of itself, and as much again for each of
    the place's openings that stands open.
  - In the open, or once a place's walls fall, there is none.
- **Smoke and sight.** In a smoky place one sees only as far as the smoke lets one: at full smoke,
  not at all.
- **Smoke and breath** (Living). Health is lost at the world's `smoke_harm_per_hour`, in
  proportion to the smoke where one stands, counted with burns.
- **Fanning.** In the open, the wind fans a fire: at the world's `fire_fan_wind_cm_s`, to twice
  what its fuel alone allows (never past full), and it carries the fire's heat twice as far.

**In Ashford** (`tests/reference/tests/fire_air.rs`):
- Six hours of a kept hearth warm the kitchen by more than 3 °C, with no smoke.
- The kitchen table, set alight, fills the kitchen with smoke, thicker with the doors and window
  shut than open.
- At midnight in the shut-up kitchen, Bob sees the lamp by firelight, then loses it in the smoke,
  and is hurt breathing it.
- The burning hay wagon stays short of full in the Vale's breeze. A 10 m/s wind fans it to full.

**Not yet:**
- warmth carried from room to room, and smoke drifting through open doors to the next room.

**Rationale.** A-28's "not yet": smoke, and fire warming the air.

---

## A-33 — Wind that moves things, and gales (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (loose things blown about) and §1.10 (storms the weather makes)
- Appendix A (Ruling 13: a push is anyone's to give)

**Change.**
- **A push** (Physical; Ruling 13). A proposal that a thing move by `[x, y]` centimetres in its
  place's frame (`act.push`). It is open to anyone (the wind, a shove), and pushes in one tick add
  up. Physical Reality carries it out last of all it does in a tick, then clears it. A thing is
  not pushed if, that tick:
  - someone took hold of it;
  - it broke or fell;
  - it is already moving (it finishes that move first).

  In a place with a size, a push stops at the place's edge.
- **Carried off by the wind.** On the environment's cadence, a loose thing (one that is not solid)
  standing in the open is carried downwind if the wind's pressure exceeds what its weight holds
  (the world's `wind_hold_per_kg` for each kilogram). It is carried the world's
  `wind_carry_cm_per_hour` per hour, scaled by how far the wind overwhelms its hold:
  - downwind means toward the region the wind blows to, where both have a place in a common
    frame;
  - otherwise it goes a gust's way, drawn from the thing's own random stream.
- **Gales from deep lows** (Physical; world rules). Where a region's pressure falls more than the
  world's `gale_below` decapascals under normal, its wind rises by the world's
  `gale_per_decapascal` cm/s for each decapascal deeper. It is the same as a declared storm's
  (A-29): the wind is at least the gale's.

**In Ashford** (`tests/reference/tests/wind.rs`):
- In a 40 m/s gale the torch is carried more than 10 m across the yard, and stays in it. The crate,
  solid, does not move.
- A shove given the bottle moves it exactly as far as it was pushed, and the push is spent.
- With weather that swings hard and a low gale threshold, a gale brews within two days with no
  storm declared. With Ashford's own weather, in the same two days, none does.

**Not yet:**
- people pushed or knocked down by the wind;
- fire carried downwind as embers;
- storms and fire at the city tier.

**Rationale.** A-29's "not yet": light, loose things blown about, and weather that brews its own
storms.

---

## A-34 — The calendar: seasons, the sun's year, and the moon (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.10 (*Time and Change*: sunrise, sunset, and seasons built; the moon)
- Vol. IV Ch. 2 §2.2 (world rules: the year, latitude, tilt, seasons, the moon)
- Vol. IV (the world package: `[latitude]`)

**Change.**
- **The year** (world rules). A world declares how many days its year lasts (`year_days`; zero
  means no year) and how many days after the spring equinox it begins (`start_day`). The sun's
  declination follows the year as a sine of the world's axial tilt.
- **Latitude** (Physical; world data). How far north a place lies, in hundredths of a degree. A
  place declares one in `[latitude]` or inherits it down the nesting; else it lies at the world's.
- **The sun.** Its height is `sin h = sin φ sin δ + cos φ cos δ cos(hour angle)`. Open ground is
  lit at the world's peak times that height while the sun is up. So days lengthen toward
  midsummer and shorten toward midwinter, noon stands lower in winter, and the far north has
  midnight sun and polar night. With no year, at latitude zero, this is exactly the day the
  engine had before.
- **The seasons' warmth** (Physical). Every climate open to the sky warms toward midsummer and
  cools toward midwinter by the world's `seasonal_amplitude_centi_c`, warmest
  `seasonal_lag_days` after midsummer. It is reversed south of the equator, and damped by exposure
  and thermal mass as the day's swing is. Like the day's swing, each step proposes the change in
  the seasonal level, so it is exact at any tick length. A region's declared temperature is its
  air on the world's first day.
- **The moon.** A month of `lunar_month_seconds`; zero means no moon. It begins at
  `moon_phase_at_start`. Its light at night is the world's `moonlight_peak` times how much of it
  is lit times its height. It rises later each night, and a full moon stands opposite the sun.

**In Ashford** (52° north, a 365-day year, beginning a month after the spring equinox, at new
moon; `tests/reference/tests/climate.rs`):
- The noon sun stands 49.6° high and lights open ground at 76% of its peak; the rooms by their
  openings, in proportion.
- The first day has fourteen hours of daylight; midsummer, two months on, sixteen and a half.
- A year of seasons warms the Vale 7 °C by three months in and cools it 7 °C below its start by
  nine; granite Highmoor answers less; a year on, both are back where they began. The same at
  hour ticks and ten-minute ticks, exactly.
- Under a full moon at midnight Erin can make out the apple tree across the yard; under the new
  moon she cannot.
- Dawn comes just before five: the hungry courier sets off for the tree an hour earlier than he
  did when every day was an equinox.

**Found:** a body lying down still sees. Before, dawn and the end of the sleeping hours fell
together; now a late-April dawn shows a resting mind what it wants, and it gets up. That belongs
with perception and is left to it. *(Settled by A-40: a body at rest has its eyes shut.)*

**Rationale.** `docs/audits/environment.md` §4, slice 1.

---

## A-35 — The sky: the day's curve, cloud, rain and snow, and fog (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.10 (environmental state: cloud, precipitation, fog; the day's temperature)
- Vol. III Ch. 1 §1.11 ("thick fog limits visibility": built)
- Vol. IV Ch. 2 §2.2 (world rules), Vol. IV (the world package: `[humidity]`)

**Change.**
- **The day's curve.** A world declares when in the day its air is coldest and when warmest
  (`diurnal_coldest_seconds`, `diurnal_warmest_seconds`). The swing rises straight from the one to
  the other and falls straight back. At midnight and noon it is the curve the engine had.
  A climate's declared temperature is the coldest of its day, as before. It begins as far above
  that as the curve stands at the first moment.
- **Humidity normals** (world data). A climate may declare its normal humidity in `[humidity]`;
  else it is the world's baseline. Its weather departs from that normal as before. This is *the
  air's* humidity.
- **Cloud** (Physical; written by the sky). Cloud forms as the air's humidity passes the world's
  `cloud_above`, and the sky is overcast by `rain_above`.
  - It keeps out `cloud_shade` of the light: of the region's own sky, and of a room's, through its
    openings.
  - It holds back `cloud_damp` of the day's swing: cooler afternoons, milder nights. The sky
    proposes the change in that share between its step's start and end, against the cloud it
    committed last, so the share telescopes exactly however cloud comes and goes.
- **Rain and snow** (Physical; written by the sky). Rain falls from air at `rain_above` or more:
  `rain_per_hour` with the air saturated, less in proportion below that. At `snow_below_centi_c`
  or colder, it falls as snow. Both are rates in hundredths of a millimetre an hour, absent when
  nothing falls. Fire in the open is put out by either (A-28 now reads them, not the humidity).
- **Humidity near the ground.** The humidity fact is now the air's humidity, raised by
  `humidity_per_degree` for each degree the air stands below its day's mean, and lowered for each
  degree above it. The day's mean takes cloud's share into account. So dawns are damp and
  afternoons dry.
- **Fog** (Physical; written by the sky). Fog forms where the humidity near the ground passes
  `fog_above` in air stiller than `fog_wind_below_cm_s`: thicker toward saturation, thinner as
  the wind rises. It lies over open ground, not in walled rooms.
- **Thick air and sight.** How clear the air is in a place is what its smoke leaves (A-32) times
  what its fog leaves. One sees only as far as the air about one lets one, and what is in thick
  air is seen only from as near.

**In Ashford** (coldest at five, warmest at three; Highmoor 75% humid, Southfen 80%;
`tests/reference/tests/sky.rs`):
- At 85% the Vale's sky is three-quarters cloud, and noon is 44% as bright as a clear noon.
- Under a full overcast the day swings 2 °C, not 5.
- With cloud coming and going over ten days, the Vale's air is at every step exactly its start,
  plus the day's swing since, less the share of it the cloud then holds back.
- At 95% it rains 5 mm an hour; declared at five below, the same air snows.
- At 86%, still Southfen lies under fog at dawn, lifted by three.
- At six in a damp dawn Erin cannot see the apple tree across the yard for fog, though it is
  light enough; by noon she can.
- With the coldest hour at dawn, Erin now feels the cold toward dawn, not in the late evening,
  and by then it is light enough to see the way in.

**Rationale.** `docs/audits/environment.md` §4, slice 2.

---

## A-36 — Wind and fronts: weather between climates (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.10 ("wind flows": wind from the weather; weather carried between climates)
- Vol. IV Ch. 2 §2.2 (world rules: `wind_per_decapascal` replaces `wind_gradient_divisor`;
  `climate_mixing_seconds`, `front_distance_cm`)

**Change.**
- **Wind from pressure at sea level.** Before, wind blew down the difference in neighbouring
  climates' raw pressure. Pressure falls with height, so the wind always blew uphill, toward the
  moor, however the weather stood. Now each climate's pressure is brought to the datum (its
  elevation times the world's pressure fall per metre, added back) before neighbours are
  compared. Height alone moves no air; the wind follows the weather, toward the lowest
  neighbour. Its speed is the world's `wind_per_decapascal` for each decapascal of difference.
  Declared storms and brewed gales (A-29, A-33) still set a floor.
- **Fronts.** Each climate's weather (its departures from normal temperature, humidity, and
  pressure) is mixed, before each step of its weather, with its neighbouring climates'. Each
  neighbour weighs in:
  - by the step's share of `climate_mixing_seconds`: weather everywhere slowly mixes;
  - and, if the neighbour's wind blows toward this climate, by how far that wind travels in the
    step, against `front_distance_cm`: weather rides the wind downwind.

  The mix is a weighted mean, the climate's own weather at weight one, so it is stable at any
  step length. Only departures cross: each climate keeps its own normal, so a moor stays colder
  than a valley, but a cold spell on the moor is felt downwind.

**In Ashford** (3 cm/s per decapascal; weather mixing over two days; neighbours 20 km apart;
`tests/reference/tests/fronts.rs`, `climate.rs`):
- With steady weather, pressure still falls with height, Southfen to the Vale to Highmoor, and
  the air is still everywhere.
- A low 200 decapascals deep over Highmoor draws the Vale's air toward it at about 6 m/s, and the
  moor is calm. A high blows off the moor into the Vale instead.
- A spell 6 °C cold over the moor under a high rides the wind down into the Vale, taking more than
  2 °C off its weather within half a day, and reaches the fens beyond, less. Under a low the wind
  blows the other way, and the Vale feels less than 1 °C of it, by slow mixing alone. With
  fronts turned off, neither feels any.
- With Ashford's own weather the wind is now a breeze of a few metres a second that comes and
  goes, not a steady 35 cm/s up toward the moor. Tests that need still air declare steady
  weather.

**Rationale.** `docs/audits/environment.md` §4, slice 3; and the wind's old flaw, found in the
building.

---

## A-37 — Air between places: warmth and smoke through openings (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.10 ("smoke diffuses": built between places; air quality outdoors)
- Vol. IV Ch. 2 §2.2 (world rules: `opening_air_speed_cm_s`, `draught_percent`,
  `open_air_height_cm`)

**Change.**
- **Air through openings.** Air passes both ways through every opening that stands open (a
  broken door stands open), as fast as the opening's area times the speed air moves through it:
  the world's natural draught (`opening_air_speed_cm_s`), and, where the opening gives onto open
  air, `draught_percent` of the wind outside. An opening's two faces are one way.
- **What holds air.** A walled place holds its floor area times its height. Open ground with a
  size (a yard, a ruin) holds its area to the world's mixing height (`open_air_height_cm`). Anything
  else is open air: too much to change, and it gives back only its own air.
- **Warmth.** A walled room's air follows the outside through its walls, as before (A-5). It now
  also trades with whatever lies beyond each open opening: the next room's air, or the open air's.
  This is solved as a weighted mean in the room's own air, stable at any step length. An open
  door lets the night in; a hearth's warmth climbs an open stair.
- **Smoke.**
  - It rises from what burns, except a kept fire (A-32), into the walled place around it, or into
    the open ground the fire stands on if that holds air.
  - It leaks away at `smoke_clear_per_hour`, now through walls and roof only. Over open ground the
    wind also carries it off, at the wind's speed across the place.
  - It trades through every open opening: the difference in smoke, times the air that passes,
    shared out by how much air each side holds. So it drifts up a stair, out of a door, and in at
    one from a smoky yard.
  - Open ground's smoke shortens sight and harms breath, as a room's does (A-32, A-35).
- Before this, an open opening only cleared a room's smoke faster, as if onto clean air, and
  carried no warmth at all.

**In Ashford** (5 cm/s draught; a tenth of the wind; smoke over open ground mixing ten metres
up; the yard now declares its size, 40 m × 30 m; `tests/reference/tests/air.rs`):
- Alice's kitchen begins the night at 20 °C. With its front door and window open, two hours on it
  is much nearer the yard's air than when shut up behind its timber walls.
- The house shut up, a kept fire in the hearth warms the bedroom up the stair and the cellar down
  it.
- The burning table's smoke drifts up the stair to the bedroom, thinner than in the kitchen.
- The packing crate burning in the still yard smokes the air over it, and the smoke drifts in at
  the kitchen's open door. Shut up, the house keeps it out. A 5 m/s wind carries most of it off.
- Erin, making for the kitchen she remembers warm, finds its door has let the night in, and
  climbs to the bedroom, where the warmth went.
- With the doors shut, the kitchen's and the hall's swing is smaller than before, and later: each
  also trades air with heavier rooms up and down its stairs.

**Not yet:**
- smoke production by how much is burning, not only how fiercely: a burning house smokes no more
  than a torch at the same fierceness;
- a plume: smoke over open ground is well mixed across the place, not thick downwind of the fire
  and thin upwind.

**Rationale.** `docs/audits/environment.md` §4, slice 4; A-32's "not yet".

---

## A-38 — Wet and snow (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.10 (environmental state: soil moisture; snow cover)
- Vol. III Ch. 1 §1.9 (fire: wet things burn less readily)
- Vol. III Ch. 2 (body heat: wind and wet hurry a body toward the air's temperature)
- Vol. IV Ch. 2 §2.2 (world rules: `soak_per_mm`, `ground_drying_per_hour`,
  `snow_melt_mm_per_degree_hour`, `wetting_per_hour`, `drying_per_hour`, `dry_by_heat_per_hour`;
  Living's `chill_wind_cm_s`, `wet_chill_percent`)

**Change.**
- **Ground water** (Physical). How wet a climate's ground is. Rain soaks in at `soak_per_mm` for
  each millimetre, and so does melting snow. It dries at `ground_drying_per_hour` times how dry
  the air is, twice as fast in full sun, faster in wind. It does not dry under snow.
- **Snow cover** (Physical). Snow builds ten times as deep as the water in it, and melts at
  `snow_melt_mm_per_degree_hour` for each degree above freezing, into the ground.
- **Wetness** (Physical; open to anyone, as a bucket may be thrown). How wet a thing or a body
  is. Whatever stands in the open while rain or snow falls soaks, at `wetting_per_hour` in the
  world's hardest rain, less in lighter. Everything wet dries as the ground does, slowly indoors
  in a room's still, dim air.
- **Wet things burn less readily.** A thing burns as its most flammable material, less as much as
  it is wet. It catches from heat only by that, and a fire on it grows only to that. A flame
  lights only what will burn at least as fiercely as a fire begins. A fire's heat dries what it
  reaches, at `dry_by_heat_per_hour` at full heat, so a soaked thing beside a fire holds out
  until it is dried.
- **Chill** (Living). A body is pulled toward the air's temperature faster:
  - by one again for every `chill_wind_cm_s` of wind on it. Living finds that wind as it finds the
    air: walking up what encloses the body to its climate's wind, none once a wall stands
    between, and only the declared share through a walled place open to the sky. (A per-body
    wind report was tried first and dropped: the breeze changes every step, and a write for
    every body outdoors every step is churn the world does not need.)
  - by `wet_chill_percent` when soaked through, in proportion as it is wet.
- Ground water, snow depth, and wetness are levels that vanish at zero. Any number of systems
  may add to them or take from them in one tick: fire dries, rain wets.

**In Ashford** (`tests/reference/tests/wet.rs`):
- Three hours of 5 mm rain wet the Vale's ground by about 45%. On a dry spring day, half-wet
  ground dries even at night, and faster under the sun.
- Declared five below, saturated air lays 10 cm of snow in two hours, and the frozen ground takes
  none of it. Twenty centimetres on the spring ground melt by noon, into the ground.
- An hour of rain soaks the packing crate in the yard. The kitchen table stays dry.
- Dry, the crate catches from the torch burning beside it. Soaked, it is still drying in the
  torch's heat forty minutes on.
- Three hours in a 20 m/s gale leave Erin's body colder than in still air, and colder still in
  the gale and rain. Bob, in the kitchen with the house shut up, feels no wind. (With the front
  door open he would be colder too, for the draught it lets in: A-37.)
- Ashford's ordinary breezes of a few metres a second chill a body only a little: a gale of
  20 m/s doubles how fast it takes the air's cold.
- That little is enough to move people, through what they believe of the house's rooms (A-37).
  Gwen, cold at dawn in a kitchen whose open door let the night in, goes down to the cellar she
  remembers warmer; the love test keeps her ignorant of the cellar so she stays with Finn.
  Erin, cold in the bedroom on her second morning, goes out into the yard the sun has warmed
  first.

**Not yet:**
- deep snow slowing those who walk through it;
- rivers, ponds, and flooding (A-39).

**Rationale.** `docs/audits/environment.md` §4, slice 5.

---

## A-39 — Water: ponds, rivers, the sea, floods, and ice (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.10 (water level, rivers that flood, tides: built)
- Vol. III Ch. 1 §1.11 ("water flows downhill": built for the world's declared watercourses)
- Vol. IV Ch. 2 §2.2 (world rules: `tide_amplitude_cm`, `tidal_period_seconds`,
  `ice_mm_per_degree_hour`, `wade_depth_cm`, `ice_bears_mm`)
- Vol. IV (the world package: `[water]`, `[drains]`, `[floods]`)

**Change.**
- **Water** (world data). A place may be water:
  `[water] place = pond|river|sea, depth cm, bank cm, land drained m², drain seconds`. These
  give its depth at rest, the depth at which it tops its banks, the land whose rain runs into
  it, and the time constant at which what stands above its rest flows on. `[drains] a = b`: a
  pond or river flows on into `b`. `[floods] a = places`: the low ground it covers over its banks.
- **Water level** (Physical), on the environment's cadence:
  - The sea stands at its depth plus the tide: `tide_amplitude_cm` over `tidal_period_seconds`,
    all of it at new and full moon, half at the quarters. What runs into the sea is lost in it.
  - A pond or river takes in the rain on its own face, all of it. It takes in the rain and
    melt-water on its land in proportion to how wet the land already is (A-38): dry ground
    drinks it.
  - It takes in whatever flows on into it, upstream first, within the same step. What stands
    above its rest flows on downstream at its drain time.
  - Each level is solved at the step's own end, so a river stands as high at any tick length.
- **Floods** (Physical). Water above its banks covers the low ground it floods, as deep as it
  stands above them. The flood rises and drains as fast as the water drains.
- **Ice** (Physical). Ice forms on water at `ice_mm_per_degree_hour` for each degree of frost,
  and melts at the same rate for each degree of thaw.
- **Water stands in the way.** No one walks into water, or onto flooded ground, deeper than
  `wade_depth_cm`, unless ice at least `ice_bears_mm` thick bears them. The way is found around
  it if there is one, and reported blocked if not.
- **What stands in water is soaked** (A-38): in water not frozen over, or on flooded ground.

**In Ashford** (a pond in the manor grounds, a metre deep; the River Brack past the mill, knee
deep, 300 hectares draining into it, running to the sea; the sea at the harbour, five metres at
mean tide; `tests/reference/tests/water.rs`):
- At new moon the sea rises and falls three metres, high again 12 h 25 min after the first high.
  At the first quarter it rises and falls half as much.
- An hour of the hardest rain on land already soaked swells the Brack over its banks and floods
  the far field more than half a metre deep. On dry land the ground drinks it, and the Brack
  stays in its banks. The same at minute and ten-minute ticks.
- Erin, setting out for the far field a kilometre off, finds no way into it while it is flooded.
  Dry, she gets there.
- The manor's pond is too deep to wade. In a hard frost it freezes thick enough by midday that
  Erin walks out onto it.
- The hammer, dropped in the Brack on a dry day, is wet through at once.

**Not yet:**
- people and things carried off by floodwater, or drowning;
- boats that float on the water's level;
- walking slowed by deep snow and shallow water.

**Rationale.** `docs/audits/environment.md` §4, slice 6.

---

## A-40 — Shut eyes: what gets a sleeper up (2026-10)

**Edits:**
- Vol. III Ch. 1 (*What is in view*: a body at rest has its eyes shut; a place seen whole)
- Appendix A (Ruling 15: Physical Reality reads the rest intent too)
- Vol. II Ch. 4 (*The Layer as Built*: a sleeper knows only what it feels and holds; *Absence can
  be seen* only in a place seen whole)
- Vol. V Ch. 9 §9.3 (minds that sleep: what gets a sleeper up)

**Change.**
- **A body at rest has its eyes shut** (Physical). Sight reads Living Systems' rest intent,
  `living.act.rest`, by its id, as it already reads the sight range. A body asked to rest that is
  still sees nothing. *Still* is the test Living uses to judge a rest (Ruling 15): not moving,
  and not setting off. Only what the body holds stays in its view, known by touch (A-13). When it
  gets up, or is moved, its eyes open and it sees again at the next sight step. In this engine,
  resting and sleeping are one state.
- **What it saw becomes memory** (Information). Nothing new is needed here. As a sleeper's view
  empties, each belief about what it saw is stamped with the moment it was last seen, as for
  anything lost from sight. It grows no fonder of those it cannot see, though a longing is still
  eased by lying in the same place as its object. It still feels itself: the cold, hunger,
  fatigue, its needs, and what it holds.
- **Light alone wakes no one.** No felt fact of light is added, and first light gets no one up.
  The world's sleeping hours (A-18) say when its people rise. A sleeper woken by the light would
  be up before four at Ashford's midsummer, two hours before the town's hours end. A winter
  morning is no different: a sleeper gets up at the end of the hours, in the dark. Out of the
  sleeping hours, a sleeper gets up once rested, as before.
- **In the sleeping hours, only what presses gets a sleeper up** (Minds). That is the cold,
  hunger, a longing or a craving, a routine, or work, each scored as always against staying put.
  A want or curiosity does not: they fill the hours when nothing presses (A-19). This holds even
  for a want the sleeper already knows of. Out of the sleeping hours, anything worth more than
  staying put gets a sleeper up, as before. Lying down is unchanged: a want may still keep a mind
  up past its bedtime.
- **A place seen whole** (Physical). With what is in view, Sight now publishes the place a body
  took in whole, if any: `physical.sense.seen_whole`, written only when it changes. A body takes
  in the place it stands in when:
  - the place is lit;
  - every corner of its floor is within the body's sight, as far as the air there lets one see;
  - nothing in it could hide anything: no wall, nothing opaque, no rising ground.

  A place with no size has no corners to reach, and is never seen whole. Eyes shut, a body takes
  in nothing. The place stays in the body's view when lit (A-11), as before.
- **Absence needs a place seen whole** (Information). A mind concludes that a thing it believed
  here is not here (A-11) only when the place Physical says it took in whole is the place it
  stands in. The marker names the place the view was taken in, so the first view after a mind
  walks somewhere new, still taken from where it came from, decides nothing.

**In Ashford** (`tests/reference/tests/needs.rs`, `perception.rs`):
- Erin lies down in the yard in the small hours of a late-April night, sleeps through a sunrise
  just before five, and gets up at six, rested. The test runs on Ashford's own calendar again,
  not at the equinox.
- The green bottle lies five metres from her in the dawn light. It is glass, which she likes.
  Asleep, she has nothing in view, and she sleeps on. Up at six, she goes in from the cold, then
  comes back out for the bottle. (Before, it got her up at twenty to six.)
- Put into her hand as she sleeps, the bottle is known by touch: glass, and no one's. Still she
  sleeps till six, and then claims it.
- At noon Erin sees the bottle, goes into the kitchen, and comes back out to the doorstep, where
  the house hides it. She still believes it lies in the yard. In the kitchen, which she takes in
  whole, Dave still sees that Bob is gone.

**Found:**
- **Absence ignored what stands in a place, and when the view was taken.** A-11 let a mind
  conclude a thing was gone whenever its place was lit and in view. The yard has had the house
  standing in it since A-37. Erin, back on the doorstep for the bottle she saw at dawn, could not
  see it round the house, and let it go. She never went for it again. Worse, the first view after
  any step through a door was the one taken from the far side: from the kitchen she had seen the
  yard through the doorway, so the yard counted as in view. Before this amendment, Erin claimed
  the bottle at dawn from where she lay, and neither fault showed. The wants test caught it.
- **Love takes a day longer.** Finn and Gwen used to watch each other for an hour from where
  they lay, from first light until the sleeping hours ended. That no longer counts as time
  together, and they become lovers on the third day, not the second (`love.rs`).

**Not yet:**
- noise, pain, smoke or fire waking a sleeper; nothing yet sends a mind away from a fire;
- waking with the sun, for a world whose people do;
- lying awake: resting with open eyes;
- absence on open ground or in a big hall: a mind there never concludes a thing is gone, even when
  the spot where it lay is in plain view. Beliefs hold places, not spots.

**Rationale.** A-34 found that a body lying down still saw. When the calendar moved Ashford's
dawn before the end of its sleeping hours, the first light showed a resting mind something it
wanted, and it got up for a bottle.

---

## A-41 — Taking from deposits: tools, effort, grade, and renewal (2026-10)

**Edits:**
- Vol. III Ch. 3 §3.4 (yield as a function of grade, capability, and method; the four renewal
  classes: built)
- Vol. III Ch. 1 §1.9 (a tool no softer than what it works)
- Vol. IV Ch. 2 §2.2 (world rules: `bare_hand_hardness`), Vol. IV (deposits' `renewal`, `floor`,
  `grade`, `difficulty`, `grows`; `[ground_water]`)

**Change.**
- **One way to take from a deposit.** A go at a deposit (`act.pick`, A-15) needs, within reach, a
  hand or a tool fit for what the deposit yields. A bare hand works only what is no harder than
  the world's `bare_hand_hardness`: fruit, berries, wheat. Anything harder needs a tool no softer
  than it: a hammer for ore, an edge for timber. With nothing fit, the go is refused.
- **Effort** (Physical; a report). Each go's effort is reported with it: the hardest blow the body
  lands with what is fit, as a strike is judged (A-27), by strength and the tool's weight, never
  harder than the tool.
- **Work** (Resources). A deposit's `difficulty` is the work each unit takes at full grade. Its
  `grade` divides that, so a seam half as rich takes twice the work. Each go's effort goes toward
  the next unit, whoever's go it is. The go that completes it takes one unit from the stock into
  that hand. One go yields one unit at most. A deposit with no difficulty yields a unit to every
  go, as before.
- **Renewal** (Resources; world data per deposit):
  - *nonrenewable*: never regrows;
  - *renewable* (the default, as before): regrows at its daily rate up to its cap;
  - *threshold*: as renewable, until it is taken below its `floor`; then it has collapsed, and
    never regrows again;
  - *flow*: refills to its cap at each renewal, and cannot be stockpiled at the source.
- **Growing things** (Resources). A renewable or threshold deposit that `grows` regrows only as
  warm as it stands between its two temperatures, and only as much as its climate's ground holds
  the water it needs (A-38).
- **Ground water at the start** (world data): `[ground_water] climate = level`. Ground that
  began bone dry would grow nothing until it rained.

**In Ashford** (`tests/reference/tests/extract.rs`):
- An iron seam (grade 60%) and a poorer copper seam in the mine's deep gallery, nonrenewable;
  a stand of timber in the wood (threshold: floor ten logs; it grows); wheat on the farm (it
  grows); iron ore, copper ore, and wheat as materials. Bare hands work what is no harder than
  soil. The Vale's ground begins at 40% wet, Highmoor's 60%, Southfen's 80%.
- Carol cannot work the iron seam with her hands. With the hammer, a few blows bring a lump of
  ore away, and the seam holds one fewer.
- Carol works it in fewer blows than Erin; at half the grade, it takes her about twice as many.
- Three days on, the seam has not regrown.
- Felled to its floor, the stand regrows a log a day. Felled one below it, it never regrows.
- In three spring days the wheat ripens by half again. In frost, or on dry ground, it does not
  grow at all.
- Brambles declared to flow are back to their full eight at the next renewal.

**Not yet:** digging the ground (A-42).

**Rationale.** `docs/audits/resources.md`, slice R2 (built first: digging is taking from a pit).

---

## A-42 — Ground and quarries (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (what the ground is made of)
- Vol. III Ch. 3 §3.4 (deposits opened by digging)
- Vol. IV Ch. 2 §2.2 (world rules: `pit_half_width_cm`), Vol. IV (`[ground]`, `[quarry]`, the
  `paved` flag)

**Change.**
- **Ground** (Physical; world data). `[ground] place = material`: what a place's ground is made
  of, inherited down the nesting as climate is. The Hill's mine mouth stands on the Hill's
  granite.
- **Paved** (Physical; world data). A place flagged `paved` is not to be dug: cobbles, floors.
- **Digging** (`act.dig`, open to any decider; Physical carries it out). A body digs the ground
  where it stands, if there is ground to dig. There is none:
  - inside a thing, or in a walled place;
  - in water, on flooded ground, on ice;
  - on paved ground;
  - where nothing up the nesting declares a ground.

  It digs at a pit within its reach that is not dug bare, the lowest first. If there is none, it
  breaks a new pit where it stands: a thing in the place, `pit_half_width_cm` to either side,
  made of the ground's material. Either way the dig is a go at that pit, as a pick is (A-41): a
  hand or a tool fit for the ground, and its effort reported.
- **Quarries** (Resources). A pit not yet a deposit becomes one. It is nonrenewable, holding
  what the world declares for a pit in that ground: `[quarry] material = units, unit size, work
  per unit`. The dig that breaks ground yields nothing of itself. When a pit is dug bare it stays
  where it is, and the next dig beside it breaks a new one.

**In Ashford** (the Vale and Southfen on clay, Highmoor and the Hill on granite; granite pits hold
5,000 blocks of ten kilos at hard work; clay pits a hundred thousand spadefuls by hand; the
Lanes cobbled; `tests/reference/tests/quarry.rs`):
- At the mine mouth, Carol's first blow with the hammer breaks ground, and the pit gives a granite
  block every few blows after. The pit holds one fewer.
- Without a tool she cannot break the granite, and no pit is dug. Erin, in the yard, digs clay by
  hand: the first dig breaks ground, the second brings it up.
- Nothing is dug in the kitchen, on the Lanes' cobbles, or in the Brack.
- In pits that hold two spadefuls, the third spadeful comes from a second pit beside the first.

**Rationale.** `docs/audits/resources.md`, slice R1: "stone anywhere the ground is stone."

---

## A-43 — The chains: heat, power, tools, and what a making yields (2026-10)

**Edits:**
- Vol. III Ch. 4 §4.4 (production: what a making needs besides its inputs)
- Vol. IV (recipes' `heat`, `power`, `wind`, `tool`, `count`)

**Change.** A recipe (A-17) may also need, and Economy judges it when the making begins:
- **heat**: its workplace burning (A-28): an oven, a kiln, a forge. Cold, it is refused
  ("no fire").
- **power from water**: the water that turns its mill must be running, at or above its normal
  level and not frozen over (A-39). Otherwise it is refused.
- **power from wind**: at least so much wind at the workplace (A-36).
- **a tool**: something the maker holds, not used up in the making, no softer than the recipe
  asks: an edge for sawing.
- **count**: how many things it makes at once. Absent, one.

The inputs still leave the world as the making begins, and what is made arrives when its time is
up (A-17).

**In Ashford** (`tests/reference/tests/chains.rs`):
- Copper and charcoal as materials.
- Workplaces:
  - a millstone in the mill, turned by the Brack;
  - a bread oven beside it;
  - a sawpit and a charcoal kiln in the wood;
  - a forge in the miners' cabin on the Hill.
- The oven, the kiln, and the forge are kept burning.
- The mill and the farmhouse get doors: before, nothing could have come in or gone out.
- Recipes:
  - flour from four sheaves of wheat, while the Brack turns the mill;
  - bread from two scoops of flour, in the burning oven;
  - four planks sawn from a log, with an edge to hand;
  - two lumps of charcoal from two logs, in the burning kiln;
  - an iron bar from two lumps of ore and one of charcoal at the forge, and a copper bar the
    same way.

What the tests show:
- The miller bakes a loaf from two scoops of flour in half an hour. With the oven cold, he
  cannot.
- He grinds four sheaves into a scoop of flour in ten minutes. In a hard frost, once the Brack
  has iced over, the wheel stands still.
- Carol fells a log and saws it into four planks with the hammer in hand. Without it, the log
  stays a log.
- Two logs in the kiln give two lumps of charcoal in an hour.
- At the forge, two lumps of ore and one of charcoal give an iron bar in an hour.

**Not yet:** who does this work of their own accord, and the flour bin and the miller's loaves
still filling themselves (A-45).

**Rationale.** `docs/audits/resources.md`, slice R3.

---

## A-44 — Mending takes material (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (mending, A-31: what it uses up)
- Vol. I (conservation: nothing is mended out of nothing)

**Change.**
- **Each go at mending uses up the thing's stuff**: its weakest material, the one that gave way,
  in proportion to what the go restores. A go that restores a share of a thing takes that share of
  its weight. The stuff comes from:
  - what is laid by for it ([`MEND_MATERIAL`], grams, on the thing): stuff brought to it on
    earlier goes and not yet worked in;
  - then loose pieces made of that material alone, held by the mender first, then lying within
    reach. Not the thing itself, nor a fixture, nor anything that moves by itself. Lowest ids
    first, whole pieces, until the go has enough. What is over is laid by.
- With less than a go needs, it restores what that much allows. With none, the go is refused,
  as it is without a tool.
- **A ruin counts as the shell it was** (structure, A-28/A-29/A-31): its walls, floor, and roof,
  not a solid block of its size. Before this, a fallen house's mass was counted as a solid block
  of timber its size, 196 tonnes for Alice's kitchen. That made each go at rebuilding it restore
  a sliver, and it would have made rebuilding take four times the timber the house was built
  from.

**In Ashford** (`tests/reference/tests/mending.rs`):
- Carol mends the smashed crate with the hammer from a stack of seven-kilo boards beside it. Six
  or seven go into it, the 45 kilos its wreckage weighs, with the remainder laid by.
- Bob rebuilds the kitchen's ruin from eighty half-tonne beams piled by him. About 78 of them go
  into the 44 tonnes of its walls, floor, and roof. With a hammer and no timber, he is refused.

**Rationale.** `docs/audits/resources.md`, slice R4: "repairing a house should take the
materials it needs."

## A-45 — Agents get what they need: tools, digging, the mill's jobs, and repair (2026-10)

**Edits:**
- Vol. II Ch. 3 (perception: what is seen of hardness, wholeness, fixtures, places, and ground)
- Vol. II Ch. 5 (minds: work that extracts, digging, open ground, and the want to repair)
- Vol. III Ch. 3 (who takes from deposits: the labour is the organism's)
- Appendix B (Ashford's Millside: the farmer, the miller, and the baker at work)

**Change.**
- **What is seen** (Information). Perception adds, as beliefs about pairs:
  - how hard a material is, seen in what is made of it, or known from a deposit's yield;
  - how whole a thing is (absent: whole, as far as one knows);
  - whether a thing is a **fixture**: solid, a body in the way, not a piece to carry off and use.
    Written only for what is one;
  - for a place, whether it is **walled** (`false`: open ground, entered anywhere along its
    edge), and for the place underfoot, what its **ground** is made of.

  Starting knowledge gives the same for what a mind knows at the start.
- **Open ground** (minds). A mind's map joins a place it believes unwalled to the place around
  it, with no opening between them. A blocked mind heads for the first *opening* on its way,
  skipping steps across open ground. The farmer walks from his field to the mill across Millside.
- **A tool for the work** (minds). Work on something harder than a bare hand works (Physical's
  rule, A-41, now one of the mind's rules) first fetches a tool:
  - one it carries believed no softer;
  - else the nearest it knows of that is not someone else's, a fixture, an opening, a place, or
    a deposit.

  With none to be had, the work is let go.
- **What counts as a source** (minds). A deposit believed to bear the material, or a **piece**:
  a thing believed made of that material and nothing else, not a fixture, an opening, or a
  place, and never what the mind is working on. Before this, any thing with the material among
  its parts would do: a door with timber in it, for timber. Where nothing of it is known, a mind
  **digs** it, at the nearest place it believes has ground of it (A-42): it stands there, digs
  go after go, and carries off what comes up.
- **Repair** (minds; a want, beside A-19's). A mind believes a thing damaged when it believes it
  less than whole. If the thing is its own, its household's, or its home, it may mend it. The
  want is worth `rules.minds.repair_value`, less the way there, and it does not press like
  hunger.
  - It fetches a tool fit for the thing's weakest material.
  - It fetches a piece of that material, from a store or a source, digging it if need be.
  - It goes to the thing (into it, if it is a place; else up beside it) and mends, go after go.
    Each go uses up what it takes (A-44).
  - Done once it believes the thing whole. Given up if no tool or no material is to be had.
- **Millside feeds itself** (Ashford).
  - The farmer carries wheat from his field to the mill (job 962).
  - The miller grinds it while the Brack turns his wheel (job 963).
  - His daughter, the baker, bakes the flour into bread at the oven (job 964).
  - The miller's loaves and the flour bin no longer fill themselves.
  - Grinding takes two sheaves to a scoop, and a loaf takes one scoop. The field holds up to
    200 sheaves and ripens 40 a day in season.
  - The manor pantry, the Heron's stores, the fish barrel, and the farmhouse larder are marked as
    stand-ins for trade and kitchens not yet built.

**In Ashford** (`tests/reference/tests/labour.rs`):
- Over two days at ten-minute ticks, the farmer crosses to the mill with wheat. The miller grinds
  and the baker bakes, and neither goes hungry.
- Carol, set to carry iron ore from the seam to the mine mouth, fetches the hammer first: ore is
  too hard for a hand.
- Erin, set to carry clay to the kitchen with none lying anywhere she knows, digs it from the
  yard's clay by hand and carries it in.
- Carol mends her half-smashed crate. She wakes at dawn and takes up the hammer. She mends with
  the timber torch beside the crate, then with logs from a woodpile, one at a time, until the
  crate is whole. She never tries the shed or the wardrobe (fixtures) or the front door (an
  opening).

**Rationale.** `docs/audits/resources.md`, slice R5: "there is currently no way for agents to
get these resources."

## A-46 — Use wears things (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (integrity: what use costs a tool and a workplace)
- Vol. III Ch. 4 §4.4 (making: a workplace worn through makes nothing)
- Vol. II Ch. 5 (minds: when a thing is worth mending)

**Change.**
- **A go of work wears the tool that does it** (Physical, Act). A go at a deposit or a pit that
  needs a tool, and a go of mending, each cost the tool integrity: `rules.physical.tool_wear`
  for stuff as hard as the tool, less in proportion for softer stuff. Iron on ore (two-thirds
  as hard) wears twice as fast as iron on timber (a third). The tool is the one that does the
  go: for extraction, the one that lands the hardest blow (a bare hand, if it lands as hard);
  for mending, the hardest held that is hard enough, since it wears least.
- **A tool worn to nothing is used up.** It is gone, like food eaten, not left as wreckage: what
  was left of it is spent. With it gone, the next go is judged without it.
- **A workplace wears while something is in the making at it** (Physical, a new system, Wear).
  The rate is world data (`[wear] workplace = hundredths of a percent an hour`), because a
  millstone needs dressing far more often than an oven wears. Physical reads Economy's
  `economy.making` and `economy.recipe.at` by their published ids. Two makers at one workplace
  wear it twice as fast. The wear is the same at any tick length (Law 14).
- **A workplace worn through breaks**, as anything does that reaches nothing (A-27). Economy
  refuses to make anything at a broken workplace (`workplace_broken`) until it is mended
  (A-31, A-44).
- **Bare hands mend what bare hands work.** Mending needed a tool even for clay. A thing no
  harder than `bare_hand_hardness` (A-41) is now mended by hand, as it is worked by hand. Minds
  already assumed this (A-45), and were refused.
- **A little wear is not worth stopping for** (minds). The repair want (A-45) starts only once a
  thing is believed below `rules.minds.repair_below`. Once begun, it goes on until the thing is
  whole.

**In Ashford** (`tests/reference/tests/wear.rs`; `tool_wear = 30`, `repair_below = 9500`):
- Ten goes of the hammer at the iron seam cost it 2%, and ten at the stand of timber 1%.
- A hammer all but worn out is spent by one more go at the seam, and the next go is refused.
- A millstone worn 6% an hour in use loses 1% in ten minutes' grinding and nothing standing
  idle, the same at minute and ten-second ticks. One all but worn through breaks in its next
  grinding and grinds nothing after.
- The baker mends the cracked clay oven by hand with three lumps of clay. The third go is
  refused: the clay is used up.
- The miller lets his millstone be at 3% worn. At 8% worn, past Ashford's 5% line, he mends it
  whole with some two dozen ten-kilo granite blocks and the hammer.

**Rationale.** `docs/audits/resources.md` §9, F2: nothing used iron, blocks, or clay once made,
so the trades that make them would work a day and stand idle.

## A-47 — Every store filled by someone (2026-10)

**Edits:**
- Appendix B (Ashford: the trades, its workplaces' owners and wear, fish, and every
  self-filling store retired)
- Vol. II Ch. 5 (minds: a given-up repair taken up again)
- Vol. III Ch. 1 §1.11 (travel: the way to a room whose door opens from beside its house)

**Change.**
- **Nothing made fills itself in Ashford.** The manor pantry, the farmhouse larder, the Heron's
  stores, the fish barrel, and the cellar's apple crate keep what they hold and no longer
  regrow. What renews is what grows: fruit, berries, wheat, timber, and fish.
- **The trades** (jobs, each keeping a store):
  - Jory mines iron ore and brings it to the miners' cabin.
  - Kit fells logs and burns charcoal at the kiln for the same cabin.
  - The villager keeps the smithy: iron bars, the tools anyone takes up when theirs wears out
    (A-46).
  - Nell quarries granite on the Hill for the millstone.
  - The hiker cuts wood and stacks it on a woodpile in Alice's yard, for mending.
  - The steward fetches the manor's bread from the mill.
  - Gwen lays apples by in the cellar.

  Each trade starts with its own tool, owned and in hand. The miller's pick lies in the mill.
- **Workplaces have owners, and wear** (`[wear]`, A-46):
  - the millstone is the miller's (0.5% an hour of grinding);
  - the oven is the baker's (0.1%);
  - the kiln is Kit's (0.1%);
  - the forge is the smith's (0.2%);
  - the sawpit is the woodcutter's.
- **Fish.** A shoal off the quay, which the guard fishes, and the Heron's nets over her side,
  which her crew haul. Both are living stocks.
- **A given-up repair is taken up again once it can be done** (minds). A mind gave up mending
  for want of a tool or the stuff, and a give-up lifted only when it learned the thing had moved.
  A crate never moves, so it was never retried. Now the repair is taken up again once the mind
  believes it has both a tool fit for it and a piece of its stuff, or a place to get one.

**Found and fixed along the way:**
- **The way into a room whose door opens from beside its house.** The manor's hall is in the
  manor house, but its door opens from the grounds. Travel steps into open places only along
  two lines of containers: up from where one is, down toward where one is going (A-30). The
  grounds lie on neither, so the hall could be left but never re-entered from outside. Travel
  now also steps down toward any opening that leads onto that line, found from the index of
  where openings lead.
- **Pits blew away.** A pit (A-42) has a footprint and no height, so it weighs nothing, and the
  wind carried it off (A-33). The quarrywoman followed hers across the Hill. A pit is a hole in
  the ground: neither wind nor a push moves it.
- **The forge stood where one comes in.** One entering a place with no size stands at its middle,
  and the cabin's forge, a solid, stood there. The forge is moved. Travel still sets a body down
  in a sizeless place without looking for solids there; this is open.
- **A gallery colder than the hill flipped a miner every tick.** In the deep gallery at 11 °C,
  Jory felt cold enough that warmth outside outweighed work. Outside, warmth was met at once and
  work won; back inside, he was cold again. Minds have no hysteresis between warmth and work, and
  most of Ashford in spring leaves a body just below the cold line. This is open. Ashford's
  gallery is now as warm as the rock keeps it, 15 °C.

**Not done.** Minds count their patience in ticks, and a go of work is one go a tick (A-41). At
ten-minute ticks, ore that takes a dozen blows takes hours: a week at ten-minute ticks mines a
handful of lumps where minute ticks mine a dozen a day. Law 14 holds for the world and not for
labour. The trades are tested at minute ticks; the week checks that each is worked.

**In Ashford** (`tests/reference/tests/labour.rs`, `week.rs`):
- No deposit of anything made renews.
- In a working day at minute ticks: Jory mines about fourteen lumps and Kit burns seven
  batches of charcoal. The smith makes bars, Nell brings granite to the mill, and the woodcutter
  stacks logs on the woodpile.
- Over two days the steward brings bread to the hall. With the ship's stores and the barrel bare,
  the guard and the Heron's crew eat fish and none goes hungry.
- After a gale tears 30% off Carol's crate, she mends it whole from the woodpile.
- A week, nobody directed: nobody starves; every trade is worked; the iron seam is smaller at the
  week's end and never regrows; the millstone wears.

**Rationale.** `docs/audits/resources.md` §9, F3 and F4.

## A-48 — Work that keeps time (2026-10)

**Edits:**
- Vol. III Ch. 1 §1.9 (acts of work: how long a go is; the carry limit)
- Vol. III Ch. 3 (taking from deposits: every unit the work completes)
- Vol. II Ch. 5 (minds: what a step of work asks for)
- Law 14 (tick-length invariance), for labour

**Change.**
- **A go of work lasts the tick** (Physical, Act). Taking from a deposit, digging, and mending are
  each done for the tick's length: as many goes as fit, each `rules.physical.go_seconds` long,
  dithered so no fraction is lost over many ticks. At one-minute ticks a go is twelve blows; at
  ten-minute ticks, a hundred and twenty; at one-second ticks, a fifth of one. Act reports the
  goes (`physical.body.pick_goes`) with a go's effort. Tools wear by the go (A-46). Mending
  restores what that many goes restore, with stuff for all of it (A-44).
- **A deposit yields every unit the work completes** (Resources), not one at most. A unit takes
  at least one go: fruit is a handful a go, not a tree a tick. Work beyond a unit's worth is not
  banked.
- **No more than the hands have room for.** The carry limit (A-12) counts everything held
  together, not each thing alone. Act reports how many more units of a deposit's yield the hands
  have room for (`physical.body.pick_room`), and the deposit yields no more. With no room, the go
  is refused, and the refusal names the body itself: its hands are full.
- **No more than asked.** A decider may limit what a go brings (`physical.act.pick_up_to`); the
  limit lasts the go it was asked with.
- **A load is set down in one go.** `physical.act.drop` holds a set: everything asked is put down
  in the one tick.
- **Minds ask for a tick's work at a time.**
  - A mind asks for as many units as it wants: one to eat, what the store lacks for a job.
  - It takes its work up again once it has seen the last go's yield, so no more is fetched than
    wanted.
  - With its hands full, it takes the load to the store.
  - It sets down a whole load at once: everything carried made of the same stuff, held on the
    same terms.
- **A fresh intent outlives the clearing of the old one, whatever it holds.** A number or a yes
  composes as an entity intent does (A-9).
- **Ashford:**
  - a go is five seconds;
  - lumps of ore are 3.6 kilos, not 16, so a smith can carry the two a bar needs;
  - charcoal burns from one log, not two (two logs are more than anyone carries).

**What it does not do.** A decision still takes a few ticks: act, perceive, decide. At coarse
ticks each step of a plan costs those ticks, so a cycle of fetch, work, carry, and set down still
takes longer in game time at ten-minute ticks than at one-minute ticks. Each step now commands a
tick's work and a whole load, so the gap is a few steps' delay, not every blow and every thing set
down.

**In Ashford** (`tests/reference/tests/work_time.rs`; restated: `extract.rs`, `things.rs`,
`wear.rs`, `chains.rs`):
- A minute's picking brings twelve apples, at five-second ticks or at one-minute ticks.
- Ten minutes at the iron seam bring the same ore at one-minute and at ten-minute ticks.
- With the hammer, six lumps of ore fill Carol's 25-kilo carry; the next go is refused, her hands
  full.
- Six lumps are set down in one tick.
- A minute of the hammer at the seam wears it twice what a minute at the timber does.

**Found along the way.** "Keep at it every tick" over-fetched. A mind that re-asked before the
last yield arrived got several meals for one breakfast. A city resident carrying the spare could
not cross back to the city tier, since carrying things across the seam is not built. Minds wait
to see each go's yield.

**Rationale.** `docs/audits/two-towns.md`, T1.

## A-49 — Nodes: work as a rate (2026-10)

**Edits:**
- Vol. III Ch. 3 (deposits: nodes and stores; yield as a rate)
- Vol. III Ch. 1 §1.9 (acts: working a node; digging; tool quality)
- Vol. II Ch. 5 (minds: working a node before taking from it)
- Appendix B (Ashford: rates, room, tool qualities)

**Change.** The user's proposal: a deposit is a building where every person with a tool inside
makes P × (x × t) resources, P the people, x the base amount, t the quality of their tool.
- **Nodes and stores.** A deposit that declares a rate (`rate:`, units an hour) is a node: work
  turns its stock into something to take. One that does not is a store: what it holds is taken as
  it is, by hand.
  - Nodes: an ore seam, a quarry pit, a stand of timber, a wheat field, an apple tree.
  - Stores: a larder, a flour bin, a pantry.
  - A node is personal or industrial only by its size and its room for workers (`slots:`): a
    lone tree has room for two pickers, a seam for four.
- **Working a node** (`physical.act.work`). A decider sets a body to work a node, once. The
  intent stands until cleared, or until Physical refuses it:
  - out of reach (or not in it, for a node that is a place);
  - with no hand or tool fit for what the node yields.

  While it stands, Physical reports the node the body works (`physical.body.working_at`) and the
  quality of what it works with (`physical.body.work_quality`), written when they change.
- **Tool quality** (`tool:`, a material's property, in hundredths). A tool works a node at its
  quality, if it is no softer than the stuff (A-41). A bare hand works soft stuff at the world's
  `hand_tool_quality`. A thing of a material that is no tool does not work at all.
  - Ashford: iron 100, copper 70, granite 40, timber 30, glass 20; a hand 50.
- **The rate.** Every tick, each node's workers, up to its slots (the lower ids first), each
  work x × t for the tick's length, dithered. That many hundredths of a unit leave its stock and
  lie worked loose at the node (`resources.loose`), a quantity, as much as the stock holds. With
  equal tools it is P × x.
- **Taking.** Taking from a node takes from its loose pile, by hand, a handful a go (A-48), with
  no work and no tool. Taking from a store takes from its stock.
- **Digging only breaks ground** (A-42). The pit it opens is a node, at the quarry's rate (now
  `units an hour`, in place of the work each unit took), with room for two.
- **Wear by the hour** (A-46). A tool loses `tool_wear` an hour of work on stuff as hard as
  itself, less in proportion for softer stuff. Ashford: 2% an hour, so iron on ore lasts some 75
  hours. (Per go, a tool worked without pause wore out in forty minutes.)
- **Minds.**
  - A mind knows a deposit for a node by believing its loose pile (`info.belief.loose`), seen or
    felt.
  - Getting from a node with too little loose to take, and more in it, it works it — one
    decision — and stays until enough lies loose, then stops and takes it.
  - It fetches a tool first for a node whose stuff is hard. It needs none to take from a store
    or a pile.
  - It believes how good a tool a material makes (`info.belief.tool_quality`), and takes up only
    what is a tool at all.
- **Superseded:** A-41's blow-by-blow effort — strength, a tool's weight, grade, difficulty, and
  the work toward each unit — for taking from deposits. Strength still lands blows (A-27).

**In Ashford** (restated: `extract.rs`, `quarry.rs`, `chains.rs`, `wear.rs`, `work_time.rs`,
`things.rs`, `making.rs`):
- An hour with the hammer works twelve lumps of ore loose; a granite chisel, four; the two
  together, sixteen; with room for only one at the seam, twelve.
- Ore is too hard for a hand: work is refused.
- An hour at the seam works the same at one-minute and ten-minute ticks. An hour at the apple
  tree by hand works sixty apples at one-minute ticks, and within one of that at five-second
  ticks.
- Digging at the mine mouth breaks ground; an hour works six blocks from the pit. Clay comes by
  hand, a spadeful every two minutes.
- An hour of work wears the hammer about 1.33% on ore and 0.67% on timber.

**Rationale.** `docs/audits/nodes.md`.

## A-50 — Store rooms: what is kept, by the unit (2026-10)

**Edits:**
- Vol. III Ch. 3 (stores: quantities of many materials; units; deposits are nodes)
- Vol. III Ch. 1 §1.9 (acts: putting into a store; taking from one by material)
- Vol. II Ch. 4 (perception: what a store holds)
- Vol. II Ch. 5 (minds: stores as sources, food, and tools; the job's store counted)
- Vol. III Ch. 5 (households: a pantry is a store of meals)
- Appendix B (Ashford: units, store rooms, store things)

**Change.** The user's N2 (`docs/audits/nodes.md`): a store holds quantities of any number of
things; putting what one carries in makes it part of the quantity; taking out makes a handful
into items in hand again; anyone in the store room can take; a store's owner is who it belongs to.
- **Stores** (Resources). A place (a store room) or a thing (a bin, a crate, a barrel, a pantry)
  declared a store (`resources.store`). It holds `resources.held` (store, material), in hundredths
  of a unit, of as many materials as are put in it.
- **Units** (`[units]`, `resources.unit` on a material). The size of one of what a store keeps: a
  log, a loaf, a scoop of flour. A thing is a unit of its material when it is:
  - made of that material and nothing else, and that size;
  - whole, not broken, not burning, holding nothing;
  - no one's own.
- **Putting in** (Physical). A unit set down in a store room, or into a store thing within reach
  (`physical.act.drop_into`), leaves the world in that tick. Physical delivers it to the store:
  `resources.act.restock` (store, material), +1, now a fact about the pair (A-26). The store takes
  it in the next tick.
  - Anything that is not a unit is set down as a thing, where the body stands.
  - Asked to put into what is no store, or out of reach, nothing is put down; the act is refused,
    naming it.
- **Taking out** (Physical, Resources). A pick at a store names the material
  (`physical.act.pick_of`), or takes the first the store holds a whole unit of. It is made in the
  store room, or within reach of the store thing.
  - Physical reports it (`physical.body.pick_of`) with the goes and the room, by the material's
    unit.
  - Resources brings as many units into the hand as the goes, the room, and the store allow (A-48),
    each a new thing of that material, a unit in size.
  - A store with no whole unit of what was asked refuses.
- **Anyone may take.** Reach is all a pick needs. A store's owner is who it belongs to (A-19), and
  minds leave another's store alone, as they leave another's things. A store one's job names
  (`from:` or `to:`) is never another's to that mind.
- **Deposits are nodes.** Every deposit declares a rate (A-49). What was a rate-less deposit, taken
  as it is, is a store, declared under `[stores]`.
- **Pantries** (A-26) are stores of meals. A meal is a unit of the meal material, so
  `[rules.residents] meal_size` is gone. The seam marks the pantry a store and sets what it holds;
  the rhythm counts back what it holds of meals, and any meals delivered and not yet taken in.
  Residents crossing in know what their pantry holds.
- **Seeing a store** (Information). A mind knows what a store holds, `info.belief.held` (mind,
  store), a set of `[material, whole units, 0]`, when:
  - it stands in the store room, by sight or by feel, as it knows the ground underfoot;
  - the store thing is in view;
  - it has just picked from the store.

  The belief is written afresh on arriving or on the store coming into sight. What was delivered
  and not yet taken in counts, so a hauler sees its load in the store the tick it leaves the hand.
  The materials held are learned as seen: what they feed, how hard they are, how good a tool.
- **Minds.**
  - The job's store counts what the mind believes it holds of the goods, trusted by age, beside
    things believed lying in it.
  - A store believed to hold a material is a source of it, beside nodes and pieces; taking from it
    is a pick naming the material, by hand.
  - Hungry, a store believed to hold food is a choice, scored by the most filling food in it.
    Craving, a store believed to hold the substance is.
  - A store believed to hold a tool material hard enough is where to fetch a tool.
  - Arrived in a store room come to eat from, a mind eats from it; the arrival is not the goal.
  - A store given up on is tried again once the mind sees what it holds change.
- **Ashford.**
  - Units: a log, an iron bar, a block of granite, an apple, a scoop of flour, a pie, a handful of
    berries, a loaf, a smoked fish, a household's meal, a lump of each ore, a sheaf of wheat, a
    copper bar, a lump of charcoal, a fresh fish.
  - Store rooms, one for each trade's store: Alice's kitchen and cellar, the manor's hall, the mill,
    the miners' cabin, and the woodpile.
  - Store things, once rate-less deposits: the manor pantry, the cellar's crate, the rider's
    provisions, the Heron's stores, the fish barrel, the farmhouse larder, the miller's loaves, and
    the flour bin.
  - A plank is timber but no log: set down in a store, it stays a plank.

**In Ashford** (`tests/reference/tests/stores.rs`; restated: `jobs.rs`, `labour.rs`, `chains.rs`,
`wear.rs`, `crossing.rs`):
- Bob sets the apple at his feet down in the kitchen. It is no thing now; the kitchen holds one
  apple, and Bob knows it does. Taken out again, it is an apple in his hand, an apple's size.
- The kitchen holds an apple and a scoop of flour at once. A scoop from the flour bin goes back
  into the bin, not onto the kitchen floor.
- Into a bin out of reach, nothing is put down; asked for apples, the flour bin refuses.
- In a yard made a store for the test, the bottle (glass, which no store keeps) lies where it is
  set down. So does Bob's own apple in the kitchen.
- Bob takes flour from Alice's bin: reach is all a pick needs.
- Three apples carried in at once are three in the kitchen.
- Carol keeps the kitchen in apples and Bob bakes pies into it. The trades keep the cabin, the
  mill, the hall, and the woodpile; Carol mends her crate with logs taken from the woodpile.
- The Lanes' pantries are stores of meals, eaten from and restocked in the scene, and counted
  back into the larders exactly.
- A week with nobody directed: nobody starves, pies are eaten every day, every trade is worked.

**Not yet:**
- Minds deliver only to store rooms; Physical can put into a store thing, but no job keeps one.
- A store holds as much as is put in it: no capacity.
- Taking from someone else's store is open to anyone, and minds never do it: robbery as a want
  is to come.
- Things other than meals in a pantry when it leaves the scene are not counted back.

**Rationale.** `docs/audits/nodes.md`, N2.

---

## A-51 — Needs summed, and who weighs them how (2026-10)

**Edits:**
- Vol. I Ch. 4 §11 (cognition: pressures summed per action; the trace's parts)
- Vol. II Ch. 5 (minds: motives, style, commitment, warmth that holds)
- Vol. V Ch. 9 §9.3 (the reference mind's utility)
- Appendix B (Ashford: the rule for commitment)

**Change.** D2 of `docs/audits/needs-matrix.md`: the user's goal is people who act from many needs
at once, weighed as each person weighs them.
- **Needs, each stated once.** Each drive's level and its points are worked out in one place:
  warmth, hunger, longing, craving, habit, work, curiosity, possessions, upkeep.
- **Actions sum the needs they meet.** Each candidate action has a lead need, whose plan it
  follows. It also scores every presence need — warmth, habit, longing — met where it goes.
  - A choice to go somewhere is led by whichever presence need weighs most there.
  - Of the candidates for one target, the best is kept.
  - The way there is counted once.
  - Staying put scores the presence needs met here: habit, as before, and longing, if the one
    longed for is here.
- **Going somewhere colder while cold counts against it**: `cold_cost_percent` of the warmth the
  way back would be worth (the same cold times the same difference of air), as far ahead as the
  mind looks — scaled by its foresight, a style dial. What pulls a mind out of the cold holds it
  out until it has warmed enough to go back. Ashford: 75%.
- **The trace keeps the parts.** `mind.goal.parts` holds every contributing need and its points,
  `[reason, points, 0]`. `mind.goal.reason` is the lead; `mind.goal.score` the sum.
- **Motives** (`[motives]`, `mind.motive`): dials from 0 to 100, ordinary 50, per mind. A need's
  weight is the mean of the dials that weigh it, at 2% a point: ordinary weighs 100%.
  - Appetite weighs hunger; comfort, warmth; romance, longing; curiosity, curiosity;
    acquisitiveness, possessions; order, habit and upkeep; industry, work.
  - Status, power, honor, idealism, kindness, compassion, vengeance, independence, sociability,
    and caution are kept for the needs to come.
- **Style** (`[style]`, `mind.style`): dials from 0 to 100, ordinary 50. Persistence sets the
  commitment: a rival must beat the action in hand by the world's switch margin and by
  `commitment_percent` of the action's own score, scaled by persistence. Foresight, candour,
  and boldness are kept for the phases that use them.
- **Upkeep scales with damage.** Mending is worth half `repair_value` at the least damage worth
  mending, rising to all of it at twice that. Once begun, it is worth at least half until whole.
- **Work stays flat** until purpose (D3) and security (D5) rebuild what it is worth.

**Found along the way:**
- **Warming up until warm kept people warming all day.** The first rule held a mind in the warm
  place it came to until its body was a degree past the cold line. Ashford's spring leaves bodies
  just below the line all day, so Carol stayed in the kitchen and Jory on the Hill from dawn to
  dusk. Dropped.
- **Commitment alone does not stop the miner's flip.** Arriving somewhere warmer ends the goal, so
  the next choice has nothing to hold. What stops it is the cost of going back into the cold.
- **At the full warmth, the cold cost a day's work.** Kit, chilled in the wood, warmed in the
  cabin from eight till two: Ashford's bodies warm a quarter of a degree an hour, so he went back
  only near the comfort line, and his charcoal reached the forge after the smith's hours. Cold
  to be felt later now counts for less than cold felt now. Below about 55% the miner turns again.
- **The cost of the cold delays the start of work.** Chilled from the night, Carol stays in the
  warm kitchen until she has warmed enough to go out to the orchard, mid-morning, not at dawn;
  Jory, in an 11 °C gallery, waits in the cabin until midday. Both still work every day.

**In Ashford** (`tests/reference/tests/motives.rs`):
- Finn, chilled and hungry on the doorstep, with apples on the tree beside him and apples in the
  warm kitchen: he goes to the kitchen. Hunger leads; warmth is part of it.
- With his comfort at nothing, he eats at the tree.
- Carol fills the kitchen's apples on an ordinary morning; with no industry, she never works.
- Jory at the seam in an 11 °C gallery makes at most twenty choices in a ten-hour day, not
  fifteen an hour, and works the seam.
- Mending Carol's crate is worth 168 at 6% off, and 280 half smashed.

**Rationale.** `docs/audits/needs-matrix.md`, D2.

---

## A-52 — Needs that build: warmth and hunger by doubling (2026-10)

**Edits:**
- Vol. II Ch. 5 (minds: urgency curves; what eating is worth; what keeps a sleeper down)
- Appendix B (Ashford: the curves, and the line where hunger is first felt)

**Change.** The user, looking at a day of needs: warmth "should increase exponentially as they get
further from their preferred temp instead of linearly … to provide some grace period while making
them urgently want warmth after a while"; and "agents are starving themselves and only eating at
8:00 at night". Both came from straight lines drawn from a hard threshold.
- **Urgency doubles** (`docs/audits/needs-matrix.md` §2: each need has an urgency curve). A need's
  urgency is `points × (2^(distance ÷ doubling) − 1)`: nothing at the line, `points` one doubling
  past it, twice that again at two.
  - **Warmth**: the distance below the cold line, doubling every `warmth_doubling_centi_c`, at
    `warmth_urgency` points one doubling below. A place remembered warmer is worth this urgency
    times how much warmer, as before; so is the cold one would walk into (A-51).
  - **Hunger and fatigue**: the level, doubling every `urgency_doubling`, at `urgency_points` one
    doubling up.
- **Hunger is felt from a lower line.** `hungry_above` is where a mind first thinks of food.
- **A body keeps what it eats past its hunger** (Living): a meal lowers hunger past not hungry,
  as far as `satiety_reserve`, and that much more hunger must come before the body is hungry
  again. Read as hunger, it is nothing. Only what is eaten past the reserve is lost.
- **A meal is worth what it relieves**: from a source, as many things as the hunger takes (one at
  least, as many as there are), worth the urgency of the hunger now less that of the hunger left,
  less what any part lost past the reserve would relieve later. A handful of berries when
  peckish, a patch of them when ravenous; a whole pie only when it would not go to waste. Of
  foods in a store that would do equal good, the more filling (A-18).
- **A tree seen bare is looked at again.** A tree or patch last seen bare is worth going to see,
  as far as that sighting has faded (A-9's trust by age): it may have grown since. Seeing what it
  bears is news, so one given up on is tried again.
- **Tiredness holds a sleeper down in the sleeping hours.** Lying down at night, a mind gets up
  only for what presses (A-40) and is worth more than the urgency of its fatigue, counted as at
  least the tired line: a little hunger at three in the morning waits for breakfast; a bitter
  cold does not. By day it is held down so only while still tired: an exhausted guard sleeps
  through a mild hunger, and gets up once he is merely weary.
- **A maker waits at the workplace for its inputs.** With no source known of something its recipe
  needs, a maker in its hours goes to its workplace and waits there, where what it needs is
  brought. (Found when the smith, off for his lunch, never saw the charcoal come in.)
- **Staying with what one is doing holds as a goal in hand does** (A-51): a rival must beat it by
  the switch margin and a share of its worth. A resident at work in the scene keeps the shift as
  the city tier does, rather than walking home at the first hunger.
- Longing and craving keep their straight lines for now.
- **Ashford:** warmth doubles every half degree below the line, worth 30 at the first half degree;
  hunger and tiredness double every 15%, worth 60 at 15%; hunger is first felt at 15%; a meal
  fills a body up to 40% past not hungry, some twenty hours. A pie feeds what its two apples
  fed, 60%, not 90%: baking made food out of flour, which feeds nothing, and a 90% pie was worth
  eating only when ravenous, so nobody ate Bob's pies and he stopped baking.

**Found along the way:**
- **Why they ate at eight at night.** Everyone began the day at 0% hungry, and hunger pulled only
  past 40%: at 2% an hour, that is eight in the evening. And an apple eases 30%, a pie 90%, so one
  meal covered the day.
- **A sleeper got up at three in the morning to eat.** Brought into the scene asleep, a Lanes
  resident felt a little hunger and went to the pantry; at the city tier they sleep till morning,
  and a round trip through the scene changed the larder. Hence tiredness holds a sleeper down at
  night.
- **Residents left their shift to walk home for food.** At the city tier a resident works the shift
  out. Hence staying with what one is doing holds as a choice in hand does.
- **Waste starved a week.** With a point a percent for what goes to waste, people felt hungry at
  20% ate half a loaf too much; the stores nothing refills ran out midweek, and six went hungry
  past 90%. Food eaten before it is needed now counts as what it would relieve later.
- **One thing at a time was no meal.** A berry eases 15%: valued one handful at a time, no meal
  ever beat a miner's work, and Carol, carrying apples to the kitchen all day, ate none. A meal
  is now valued as all one would eat from the source.
- **Pricing waste starved the tree.** Valued so, waste kept pies and loaves uneaten until people
  were ravenous, and everyone ate apples instead: the one tree, regrowing twenty a day, could not
  feed them, and Gwen waited hours at it. Food comes in lumps — a pie is most of a day's eating —
  and a body could keep none of a lump past its hunger. Now it keeps up to its reserve.
- **Carol starved beside a full tree.** She saw the apple tree bare at ten, and never looked
  again; it bore all afternoon, and she sat hungry in the cellar. A bare tree is now looked at
  again as that sighting fades.
- **The smith went to lunch and never came back.** He had seen the cabin's store with no charcoal;
  from the Hill he could not see it come in, and knew of nothing to make his bars with. Hence a
  maker waits at the workplace.

**In Ashford** (`tests/reference/tests/motives.rs`; restated: `needs.rs`):
- Alice, Bob, Erin, and Finn each eat at least twice in a day, first before noon, and none gets up
  between one and five in the morning to eat. In a day, ten people's hunger peaks at 35%, not 43%.
- Erin, worn out and asleep in an 8 °C yard, is still got up by the cold and goes in.
- An exhausted guard sleeps through a mild morning hunger, and the gate calls him once he is weary
  rather than tired.
- The Lanes, looked at for half an hour at three in the morning, are left exactly as they were.

**Not yet:** longing and craving keep straight lines. The city tier still eats only at home past
40%; the scene now eats earlier, so the two agree on what a day costs but not on when a meal falls.

**Rationale.** `docs/audits/needs-matrix.md`, §2 and D2.

---

## A-53 — Many hands: one system on many cores (2026-12)

**Edits:**
- Vol. V Ch. 5 §5.1 (parallel evaluation, as built)

**Change.**
- **`PerEntity`** (kernel). A system whose proposals for one subject do not depend on its proposals
  for another says so. It names its subjects, and evaluates any run of them. The kernel splits the
  subjects into runs, evaluates the runs on several workers against the same committed view, and
  joins what they proposed in the order of the subjects.
- **The same to the bit.** Each run has its own scoped view and context, reads tick N−1, and writes
  nothing. How many workers there were cannot be told from the result: not from the state, and not
  from the chronicle.
- **A run numbers nothing.** Two runs would give their new entities the same ids, so asking for one
  fails the tick. Only systems that create nothing are sharded.
- **The machine's business.** The number of workers is `CARDINAL_WORKERS`, or the machine's cores, at
  most 16. No system can read it. A system says how many subjects are worth a worker, so that a
  small world is not slowed by starting threads.
- Sight, perception, and thought are sharded: together nine tenths of a crowded tick.

**Measured** (16 threads): a village of 2,027 agents, 176 → 61 ms a tick; Ashford's 28, 5.5 → 3.4 ms.
What is left is mostly committing, which is one thread's work.

**In Ashford** (`tests/reference/tests/memory.rs`): half a day on 1, 2, and 7 workers ends in the
same state by the same events.

**Rationale.** `docs/audits/living-stories.md`, step 2.

---

## A-54 — Letting go: what is used up, and what is forgotten (2026-12)

**Edits:**
- Vol. III Ch. 1 (*Handling things*: a thing used up leaves nothing behind)
- Vol. II Ch. 4 (*The Layer as Built*: forgetting)
- Vol. IV Ch. 2 §2.2 (rules declared as tables)

**Change.**
- **Gone** (`physical.body.gone`). A thing eaten, spent in making or mending, worn out, or put into a
  store is marked gone. On the next tick every owner that keeps facts about things retires it
  (A-25). What a body last consumed is gone once it consumes something else, so that Living can
  still judge it; or when that body leaves the scene.
- **Forgetting** (information). Each mind, every so often, lets go of things:
  - not seen for as long as the world says;
  - last seen going by in someone's hand;
  - or of whose whereabouts it has no idea.

  It keeps its map — places, ways, and what stands fixed, grows, or is stored there — what it knew
  from the start, what is its own, and whom it is fond of. It judges by its own beliefs: it cannot
  know that a loaf it once saw has since been eaten.
- **A fresh look wins.** Seen again in the very tick it would have been forgotten, a thing is
  remembered.
- **Rules as tables** (`kernel::world_rules!`). A domain declares a group of world rules once, as a
  struct; the package service reads its section, and names a rule that is missing or unknown. A
  world that leaves out the whole section does without what it governs: with no `[rules.memory]`, no
  one ever forgets.

**Found along the way:**
- **Ashford grew by fifteen hundred facts a day**, and slowed as it grew. Two thirds of it was
  memories of eaten apples. Each apple also left its size and its stuff behind for ever.
- **Looking for what is gone.** A mind that comes to a place and does not see a thing it expected
  concludes it is not there, if it was a thing one could carry off (A-11). It judged that by what
  the thing was made of, which a thing used up no longer says: what is nowhere is not there either.

**In Ashford** (`tests/reference/tests/memory.rs`): Bob eats two apples, and of the first nothing is
left. Finn, a day in the cellar, forgets a lamp he saw, not the way out; had it been his, he would not
have. After two days Ashford no longer grows: about 5,200 facts on day 2 and on day 12.

**Rationale.** `docs/audits/living-stories.md`, step 2.

---

## A-55 — Every event knows what it came of (2026-12)

**Edits:**
- Vol. V Ch. 3 §3.1 (*Proposals*: because)
- Vol. V Ch. 6 §6.1 (*The Chronicle Store*: causally linked, as built)

**Change.**
- **Because.** A proposal may name up to two committed facts it rests on. The kernel turns each into
  the event that wrote it: the fact, and the tick its provenance gives.
- **Chronicle entries** say what the fact came to, which system asked, what for, and the events it
  followed from. For a value several systems add to, what the fact came to is the sum.
- **What follows from what:**
  - an act, and all that comes of it, from the intent; an intent from the goal;
  - a goal from what is felt or believed, and from where the thing is believed to be;
  - a belief from the fact it is about; a feeling from the state of the body;
  - harm and death from the worst of what did it: the fire, the fall, the cold, the hunger;
  - a meal from what was eaten, a bond from what each came to feel, a longing from the bond;
  - what catches fire from the fire that gave it most heat, and what breaks from the last blow;
  - what is picked, made, or claimed from the asking.
- **History** (Observe). It remembers the last event of each fact, since anything new follows from one
  of those; it keeps for good what its reader finds worth keeping, with up to 24 links of what led to
  it; and it lets the rest go as events gather.

**Found along the way**, by reading the first log:
- **The baker who dug the floor.** A mind took the ground under a walled place for ground it could
  dig, and dug at the mill's floor for clay to mend the oven with until everyone who lived on
  the bread had starved. Under a floor or a pavement there is no ground to know of; and ground that
  refuses to be dug is given up on, as anything else that refuses is.
- **One lump at a time.** A mender fetched one piece of what it was mending with on each journey. It
  now fetches as much as the damage calls for and the hands hold.

**In Ashford** (`tests/reference/tests/history.rs`): Bob's hunger eases because he ate the apple he
meant to eat, and Hal's death on a winter moor is walked back to the cold in his body.

**Rationale.** `docs/audits/living-stories.md`, step 3.

---

## A-56 — Telling: names, sentences, and the command line (2026-12)

**Edits:**
- Vol. IV Ch. 3 (*Names*)
- Vol. V Ch. 8 §8.2 (*The Causal Debugger*, as built)
- Vol. V Ch. 9 §9.1 (*Degradation Is a Contract*: the plain renderer, as built)

**Change.**
- **Names** (`[names]`, `[pieces]`, `[name_lists]`). What the world calls its people, places, materials,
  and things. They are kept beside the world, not in it: no fact holds one and no system reads one.
- **Sentences** (Narrator). A table: for each fact and cause, what to say, and how much it weighs — a
  reason, an everyday thing, one worth telling, one a town remembers. What goes on, such as an illness,
  is told once, until a day has passed without it. What two hold between them is told of one.
- **The command line.** `cardinal tell` runs a world with no one playing and tells what happens;
  `cardinal why` explains one event. The CLI is built on the narrator, one frontend on another.

**In Ashford**: everyone has a name. Left alone for a month, the city tells of Ned's craving and how
he comes free of it, of Finn and Gwen, and of people starving a street away from fish no one had told
them about: the first list of what the coming steps have to put right.

**Rationale.** `docs/audits/living-stories.md`, step 3.

---

## A-57 — Safety: getting away from what hurts (2026-12)

**Edits:**
- Vol. III Ch. 1 (*Travel*: standing clear)
- Vol. V Ch. 9 §9.3 (*What it fears*)

**Change.**
- **Standing clear** (`physical.travel.clear`). With it, a journey to a thing in one's own place ends
  where one stands so far from it. Any decider may ask it, a player too.
- **Which fire** (`physical.body.heat_from`). Physical Reality says which fire a body takes most heat
  from, as well as how much.
- **What a mind knows of danger** (information): the heat it feels and from what; and, of each place,
  how thick the smoke was that it breathed there and how fiercely what it saw there burned with no
  one keeping it. A hearth alarms no one. Of the place it stands in, it also knows when the danger
  has passed.
- **What it does about it** (minds, `[rules.safety]`). It backs away from the fire that burns it. It
  leaves a place that has become dangerous for the nearest one less so. It counts danger against
  whatever would take it there, trusting an old sighting less. What it bears first grows with its
  Boldness; how much it minds, with its Caution. Heat and smoke wake it, however tired it is.

**In Ashford** (`tests/reference/tests/safety.rs`): the hay wagon burns against Alice's house at
midnight, and the household gets out. Without `[rules.safety]`, the same night kills. The baker, lying
down against her oven, wakes and moves.

**Rationale.** The first month's log (A-56): people at the forge and the oven burned a little every
day, and the baker lay down beside hers and died, and with her the town's bread. `needs-matrix.md`,
D4.

---

## A-58 — Purpose: restless without one's craft (2026-12)

**Edits:**
- Vol. III Ch. 2 (restlessness)
- Vol. V Ch. 9 §9.3 (*What it is for*)

**Change.**
- **Restlessness** (Living, `[rules.purpose]`). Whoever holds a post, or ever has, grows restless
  away from its work and settles at it: a level, as hunger is. Being at work is read from what one
  does (making, working a node) and what one is about, whoever decides it.
- **Work draws the more** the more restless one is: the worth the world gives it, and as much again
  as that much hunger would be worth.

**Found along the way:**
- **The meal put back.** One whose work is to stock a store, hungry, took out the last apple; found
  the store empty, and so its errand there done; and, seeing itself carrying apples, went to work and
  put it back. Then it was hungry. Each round took ten minutes, and an afternoon could go so. What one
  took to eat, one now eats, unless something hurts.

**In Ashford** (`tests/reference/tests/purpose.rs`): three days kept from the oven, the baker goes
back to it the sooner.

**Rationale.** `needs-matrix.md`, D3: people work "because they need the money to live, or it gives
them a sense of purpose".

---

## A-59 — Deeds and tales: what people see one another do (2026-12)

**Edits:**
- Vol. III Ch. 1 (*Handling things*: between bodies)
- Vol. II Ch. 4 (*The Layer as Built*: tales)

**Change.**
- **Deeds** (`physical.body.did`, `did_to`). Physical Reality reports what a body did to another, or to
  what is someone's: took it up, put something into their hands, struck, mended, set alight. It is one
  of a closed set of acts, and says nothing of what they meant.
- **Giving.** `physical.act.drop_into` names a body as well as a store: what is put down goes into
  their hands, if they are in reach and have room for it.
- **Blows** (`physical.body.blow`). A blow lands on a body too, as hard as the arm and what is in it
  allow. Living Systems judges what it costs (`[rules.blows]`), and one can die of it.
- **Tales** (information, `[rules.tales]`). Everyone who sees a deed, and whoever did it, has a tale of
  it: took what was another's, gave, struck, mended, burned, broke, killed. Whose the thing was is what
  *they* believe. The same again within the day is the same deed. Whoever comes on the dead has a tale
  of that; and of who killed them, only if they believe they saw it.
- **Told in the log** (A-56): "Alice took Bob's lamp", and who saw it.

**In Ashford** (`tests/reference/tests/deeds.rs`).

**Rationale.** A story is what people make of what people do. The engine knew only that a thing had
changed places. `docs/audits/living-stories.md`, step 4.

---

## A-60 — Feelings: anger, gratitude, guilt, pride, grief (2026-12)

**Edits:**
- Vol. III Ch. 2 (feelings)

**Change.**
- **What a deed is worth** is the world's to say (`[norms]`): how good or bad each kind is to the one it
  is done to. The engine has no opinion.
- **Feelings** (Living, `[rules.feelings]`) rise when a mind comes to believe a tale, by the deed's worth,
  how sure it is, and how near it comes: done to oneself, wholly; to a friend, as fond as one is; to a
  stranger, a little.
  - **Anger** at whoever did wrong, about them; more with Vengeance, less at a friend.
  - **Gratitude** to whoever did good, about them.
  - **Guilt** over whom one has wronged, by one's Honor and Compassion; less, the angrier one was with
    them. **Pride** in the good one has done.
  - **Grief** for the dead one was fond of.
- They are levels (A-20), and fade by the day. A mind knows its own (`info.self.anger` and the rest).

**Rationale.** `needs-matrix.md`: the social needs are about particular people, and have reasons. What
they move people to do is step 5.

---

## A-61 — Talk, rumour and company (2026-12)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*: what is told)
- Vol. III Ch. 2 (loneliness)
- Vol. III Ch. 5 (kin; one love at a time)
- Vol. V Ch. 9 §9.3 (*Speaking*, *Company*, *Looking for food*, *A way that proves shut*)

**Change.**
- **Earshot** (`info.in_earshot`, `[rules.talk]`). Everyone awake, in the same place and near enough.
- **Saying** (`info.act.say`, and to whom, about what, and whom it is laid on). An intent like any other,
  from a mind or a player: a greeting, a tale, where a thing is, that one is hungry. One can tell only what
  one believes.
- **Hearing.** A tale told is believed by how sure the teller is and how far they are trusted: what the
  world gives a stranger, more for one the listener is fond of, less for one they are angry with. Heard from
  another too, it is believed the more. A listener now and then hears what they were ready to: that it was
  whoever they already have a grievance against. That is another tale, and remembers which it came of.
- **Where things are.** Told where a thing is, one learns all the teller believes of it and of the way
  there, unless one knows better. How many there were is not passed on at second hand.
- **Speech** (minds, `[rules.speech]`). In company, a mind says whatever is most worth saying: asks for food
  when hungry and knowing of none; answers one who asked; tells whatever tale moves it, once to each, and not
  its own wrongs; or passes the time.
- **Company** (`living.vital.loneliness`, `[rules.company]`). A need that grows by the day without a word
  and eases with talk. Lonely, one goes where one last knew a friend to be.
- **Looking for food.** Hungry, and knowing of nothing to eat, one asks whoever is there and waits a little
  for an answer; else one goes to look, first where one has not looked lately, or where someone one knows may
  be.
- **Kin** (`[kin]`): bound, and fond of each other, from the start, and never courted. Courtship is of one at
  a time.

**Found along the way:**
- **It never rained in the Vale.** Rain asked for air four times further from its usual damp than the weather
  ever strays. The farm's ground dried out by the tenth day, the wheat stopped, and by the twenty-fifth the
  bread was gone. No test ran long enough to see it. The Vale is now temperate: wet spells and dry ones.
- **Opening the same window for ever.** A mind whose way was shut went to the first opening on it, opened it,
  and, still finding no way, went to the first opening again. Ned starved so, at a window too narrow for him.
  Now it tries the next, then another way round, then leaves the place be for a while
  (`retry_seconds`).
- **A cart with no way out.** The rider could not leave their own cart. It is open ground now, as a wagon is.

**In Ashford** (`tests/reference/tests/talk.rs`): sixty days with nobody directed, and nobody starves to
death. Before, someone had by the third week.

**Rationale.** People starved beside food because nobody told anyone anything. And a deed that only its
witnesses know of is not yet news. `docs/audits/living-stories.md`, step 5.

---

## A-62 — What is owed (2026-12)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*: words that are deeds; whom a death is laid on; fondness)
- Vol. III Ch. 2 (feelings settle against each other)
- Vol. V Ch. 9 §9.3 (*Amends and grievances*, *Scruples*, *Bare, and full*)

**Change.**
- **Words that are deeds.** Three more things to say, each about a tale: a reproach, that one is sorry, and
  thanks. Everyone who hears one has a tale of it, as of any deed. It matters only to the two of them.
- **Feelings settle against each other.** What is done between two people first settles what is owed between
  them, and only the rest is felt anew.
  - Good done to one by someone one is angry with eases the anger; the rest is gratitude. The vengeful
    ease slowly.
  - Good one does to someone one has wronged eases one's guilt; the rest is pride.
  - Wrong one does to someone one is angry with is so far quits. A reproach is a small one.
  - Wrong done to one by someone one feels guilty about eases the guilt; the rest is anger.
- **Fondness** sours with anger, seen or not, and warms the faster with gratitude. Lovers can part over it.
- **What minds do about it** (`[rules.regard]`):
  - **Amends.** Guilty enough, one goes to whom one wronged. If one knows where what one took is, one brings
    it back into their hands; else one says one is sorry.
  - **Grievance.** Angry enough, one goes to have it out with them, by how plain-spoken one is.
  - **Revenge.** The angrier, the more vengeful and the less honourable, the sooner one goes to strike them.
    For most it takes a killing.
- **Scruples.** What is another's was never taken by anyone. Now it costs a mind points, by its Honor and
  Compassion: the desperate steal food, and those with few scruples what they like.
- **Lying.** One with little honour may tell of its own wrong as the deed of someone it bears a grudge.
- **Characters** (`[motives]`, `[style]`). Everyone in Ashford has their own. Before, all were alike.

**Found along the way:**
- **A town that beat a man to death over a lamp.** The first run ended so on the twenty-fifth day: every blow
  angered someone fond of whoever was struck. Honour now holds people back from blows.
- **Killing the dead.** Whoever struck a body last was blamed for the death. Now only a blow before it counts,
  and one who knows of a death makes no new tale of it at each sight of the body.
- **Waiting at a bare bush.** A bush that may have grown again was food one knew of, however faint the hope.
  Kit stood by one for six days, and starved. A source found bare is now left for a few hours, and a faint hope
  does not keep one from looking elsewhere.
- **Full hands.** A mind whose hands were too full to pick anything tried for ever. It now puts down what it can
  best spare.

**In Ashford** (`tests/reference/tests/amends.rs`): Dave takes Bob's lamp on the first morning. Bob reproaches
him, and he says he is sorry. Within two hours he has taken Erin's glass as well. By evening the woodcutter,
who saw neither, has heard of both.

**Rationale.** A feeling nobody acts on makes no story. `docs/audits/living-stories.md`, step 5.

---

## A-63 — Asking, orders and kindness (2026-12)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*: what is asked; the dead)
- Vol. V Ch. 9 §9.3 (*Doing what one is asked*, *Asking*, *Kindness*, *Scruples*)

**Change.**
- **More to say.** Ask someone to bring one something (a thing, or some of a material); to come along; to
  strike someone; or to stop. They answer that they will, or will not. A refusal is a deed, and a small wrong.
  Asked for a thing, one is told where it is.
- **Whether they will** (`[rules.bidding]`) goes by what they think of whoever asked: how kind they are to
  anyone, how fond and how grateful, less twice their anger. An errand asks little; going along asks more, and
  more still of the independent; coming to blows for another asks devotion, and little conscience.
- **A duty** (`mind.duty`). What one agreed to holds for some hours, and weighs with one by what one thinks of
  whoever asked and by one's Honor. It is a need like any other: hunger or fire can come first. This is loyalty,
  and it is not a number of its own: it is fondness and gratitude, and goes when they go.
- **Asking** (minds). One whose work waits for something asks whoever is by to bring it. One set on revenge asks
  a close friend's help. Nothing is asked for twice in four hours.
- **Kindness.** Told that someone is hungry, one brings them food, if one knows of any and is not hungry oneself.
- **A player** asks with the same intent, and is answered in the same way. No one need obey them.
- **Once known for a thief.** Each time one remembers taking what is someone's, taking from them again costs as
  much more.

**Found along the way:**
- **Love for the dead.** Bodies lie where they fall, and people grew fonder of one they passed each day, until
  one "fell in love". The dead are no company now, and their own feelings fade.
- **A death found twice.** After twenty days a death was forgotten, and the body found anew. A death is now
  remembered as long as what is done to oneself.

**In Ashford** (`tests/reference/tests/bidding.rs`): Bob, at the oven and out of apples, asks Alice, and she
fetches them. Amos and Tilly, at the mill, ask each other on the first morning.

**Rationale.** A story needs people who act for each other, and a player put into one needs to be able to ask.
`docs/audits/living-stories.md`, step 5.

---

## A-64 — Money (2026-12)

**Edits:**
- Vol. III Ch. 4 §4.4 (*Money*, as built)
- Vol. III Ch. 5 §5.4 (*Household*, *Settlement*, as built)
- Vol. III Appendix A (Ruling 20)
- Vol. V Ch. 9 §9.3 (*Buying, and going without*; *Enough*; *Thinking better of it*)

**Change.**
- **Coin** (`economy.coin`) is in the purses of people, households and towns. The world declares it
  (`[purses]`), and it is never made or lost: one system, the till, moves it, and only from purse to purse.
- **Stores with owners** pay for what is brought to them and are paid for what is taken. The world declares what
  a material is worth (`[worth]`). A store asks that much when it has as many as it usually keeps, up to twice
  that when it has none, and less the fuller it is. It pays four fifths of what it asks.
- **To pay is an intent** (`economy.act.pay`), a player's as much as anyone's: for what one takes from a store,
  or so much into someone's hand. What is taken and not paid for is a theft, to whoever sees it.
- **Households** (`[households]`) share what the household owns, and its purse.
- **Towns** (`[towns]`) have members, a head, and a purse. Each week a town takes a share of what is over a line
  in each purse, pays its head and whoever keeps its stores, and gives to those with least. A grasping head takes
  more, and a kind one gives more.
- **What the dead leave** goes to the nearest: kin or a lover, then the household, then the town.
- **Minds** know what they have, and what things cost where they last looked. They buy what they can pay for.
  The dearer it is for the purse they have, the less it draws them. With nothing, they forage, ask, go without,
  or take it, at the cost of their scruples.

**Found along the way:**
- **A walk nobody meant.** One who set off, thought better of it a moment later, and lay down, was still under
  way in the engine's eyes: they never rested, so they never rose, and starved in bed. Letting go of a goal now
  always stops the walk.
- **Whoever carried food ate all of it.** The bosun ate twenty fish on his way to the harbour. One stops now when
  another would do no good.
- **Picking at nothing.** A bush with nothing loose but something left on it was picked at for days. It is
  worked now.
- **A job may keep a barrel,** not only a room; and one steps off the Heron onto the quay, as off the cart.

**In Ashford** (`tests/reference/tests/money.rs`): 4,620 coin among thirty purses. In sixty days there were
about a thousand payments. The mill lives by its bread, the farmer by his wheat, the smith and the miners by
what the town pays them. The manor spends more than it earns. Finn, Pip and Dave, who have no post, live partly
on the town.

**Rationale.** Want is the oldest reason to do anything. Without money everyone had the same.
`docs/audits/living-stories.md`, step 6.

---

## A-65 — Posts and Offices (2026-12)

**Edits:**
- Vol. III Ch. 5 §5.4 (*Role*, as built)
- Vol. III Ch. 9 (*Succession*, as built)
- Vol. V Ch. 9 §9.3 (*A post*, *Company*)

**Change.**
- **A post falls open** (`society.job.open`) when whoever held it dies or takes up another.
- **To take one up is an intent** (`society.act.take_post`), a player's as much as anyone's. Whoever of a town
  asks first, while nobody living holds it, has it, and leaves their own.
- **Whoever takes up a post is shown it:** where its goods come from and go to, the way there, and how the thing
  is made (`information.apprenticeship`). Anyone can become the miller.
- **One hears of an open post** by being where it is worked for, or by knowing its holder to be dead.
- **Minds want one** (`[rules.posts]`) if they have none, twice as much if they are poor, and if their own has
  left them restless. Industry, acquisitiveness and status all make them keener.
- **A town whose head dies** has whoever of its people the others together are fondest of, ambition counting for
  a little.
- Ashford opens with two posts nobody holds: fishing off the quay, and picking berries.

**Found along the way:**
- **Pacing after friends.** A lonely, hungry steward walked between the apple tree and the street where a friend
  had last been seen, all night, until he starved. One who comes looking and finds nobody stops looking for them
  there, and loneliness now presses half as hard as a body's need.

**In Ashford** (`tests/reference/tests/posts.rs`): Dave, who had nothing, takes up the fishing on the first
morning.

**Rationale.** A year-long run has deaths in it. Without this, each one ended a trade for good, and Ashford's dues
and relief with its head. `docs/audits/living-stories.md`, step 6.

---

## A-66 — Clothes (2026-12)

**Edits:**
- Vol. III Ch. 2 §2.4 (*Warmth*, as built)

**Change.** The colder the air, the more people wrap up, and the thicker an animal's coat (`[rules.clothes]`):
dressed for the freezing point, a body takes the air's cold two and a half times as slowly as bare. Wind and wet
get through as before.

**Found by running a year.** In the first undirected year Ashford did well for five months and then starved. Two
hundred sheaves stood in the field all winter: in any air below 16 degrees a bare body is cold, so the farmer
stayed by the fire, the mill had nothing to grind, and by February eight were dead.

**In Ashford** (`tests/reference/tests/living.rs`): with clothes, fifty days from late November pass with bread on
the mill's shelf, and no one dies.

**Not yet:** clothes are not things. Nobody makes, buys, or lends them, and a beggar is as well wrapped as the
steward.

**Rationale.** Everything else in winter follows from people being able to go out in it.
`docs/audits/living-stories.md`, step 6.

---

## A-67 — Judgement (2026-12)

**Edits:**
- Vol. III Ch. 9 (*Law*, *Jurisdiction*, as built)
- Vol. V Ch. 9 §9.3 (*Judging*)

**Change.**
- **The head of a town sits** once a week (`[rules.judging]`), over every wrong they have come to believe one of
  the town has done, and have not judged before.
- **They judge by what they believe**, which may be a rumour; by what they are like, the vengeful and orderly
  harder than the kind; and by how fond they are of whoever did it, unless they are honourable. Each time before
  counts for more. Nobody judges themself.
- **To judge is an intent** (`society.act.judge`), a player's too, and good only for the head of the town the
  judged belongs to.
- **A fine** goes half to whoever was wronged and half to the town. A killing, or thieving on and on, is not to be
  paid for: one is **cast out** of town, household and post, with no relief, and let back after a season
  (`[rules.judgement]`).
- **The town hears of it.** Whoever was angry with the one judged is so far content, and glad of the head. The
  judged, and those fond of them, are not.

**In Ashford** (`tests/reference/tests/judgement.rs`): Osric's first sitting fines Pip.

**Not yet:** no one is called to answer or speaks for themself. One who is cast out loses their part in the town,
but may still walk its streets and buy its bread.

**Rationale.** Without it a wrong was answered only by whoever was wronged. This is also the first power one person
has over others, and so the first that can be abused. `docs/audits/living-stories.md`, step 6.

---

## A-68 — Fenwick, the second town (2026-12)

**Edits:**
- `worlds/ashford.world`: Fenwick (20), on Southfen, two kilometres west of Ashford's mill
- Vol. III Ch. 9 (*Institutions*, as built)
- Vol. V Ch. 9 §9.3 (*Working*)

**Change.**
- **Fenwick is all world content.** Seven people in three houses, and Ida, who comes in off the fen. It has a
  head, a purse and posts, by the same rules as Ashford's. It lives on eels and on bannocks of its own barley, and
  cuts peat, which it burns to boil salt.
- **Trade is a post like any other.** Two people carry between the towns: bread from Ashford's mill to the reed
  hall, and salt to Alice's kitchen, where it keeps fish. A carrier buys at one end and sells at the other (A-64).
  No rule knows that there are two towns.
- **The ground slopes between one country and the next.** Whoever crossed from the Vale into Southfen, forty-five
  metres lower, used to step off its edge and die.
- **Standing by for what one's work needs** is worth half of doing it, and does nothing for restlessness, so
  one goes to eat meanwhile.
- **A new post is given a week** before one looks at another (`settle_days`), and nobody is given two in a day.
- **Beasts have no part in people's dealings.** A raccoon may be angry at a blow. It feels no guilt or thanks,
  and has nothing out with anyone.
- **Only a wrong is misheard as someone else's doing**, and the log now says that such a tale is wrong. Before, it
  told every misheard rumour as if it had happened.
- **Everyone in Ashford knows where its bread is sold.** Jory, who had only ever been told of one berry bush,
  nearly starved in every run with coin in hand.
- **A stranger may come to belong.** A person of no town who takes up a post in one is of that town from then on,
  unless it cast them out. Perrin, a rider passing through, belonged nowhere, could hold no post, and starved.
- **One is with someone only if one can see or hear them**, and whoever goes to look for a loved one and finds nobody
  lets it rest for a while. The miller, whose daughter had walked out of sight, waited where he last saw her for days on
  end while she waited for him elsewhere; and with neither at work, Ashford had no bread from late November.
- **Giving up fades.** What one gave up on, one tries again once the memory of it is trusted no more than half, as
  with any other memory. The farmer who gave up a field in a drought never went back to it, though it stood full
  from August to November.
- **Work looks again at what was bare.** A source last seen with nothing on it is worth another look once that
  memory is trusted less than half. Before, Wilf saw the field bare in a dry July, and the mill then went seventy
  days without wheat while two hundred sheaves stood.
- **So does whoever fetches from a shelf.** Wren found the mill sold out on the first day, and Jess the salt house
  with no salt boiled yet; neither ever looked again, and the two towns traded nothing after that. The shelf one's
  work takes from, seen without the goods, is now worth another look once that memory is as old.
- **Having paid, one looks what is left before reaching for more.** A purse is felt a moment after it is spent from.
  Wren used to reach for one loaf more on the strength of coin just spent, came up three coin short, and was taken
  for a thief: 26 times in half a year, with blows and fines to follow.
- **What is bought or stolen follows from why.** A pick names the intent it came of, and the log keeps the taking,
  so that a theft can be walked back to the hunger it was for.
- **One can mend what one holds**, and not with itself. Nell, whose pick wore with the quarrying, used to set out
  to mend it with itself, day and night, and the mill's stone wore away for want of granite.

**In both towns** (`tests/reference/tests/fenwick.rs`): Wren comes down into the fens unhurt, bread bought at the
mill is sold to the reed hall, and salt reaches Ashford. Sixty days pass with nobody directed and nobody dead.

**Not yet:** nobody sows. Barley, like wheat, grows back by itself (`two-towns.md`, T3). Fenwick has no iron and
nobody brings it any. The two heads have nothing to do with each other, and neither town can wrong the other.

**Rationale.** Two places that each have what the other lacks give people a reason to travel, and news a way to
go. `docs/audits/living-stories.md`, step 6.

---

## A-69 — A journey takes the time it takes (2026-12)

**Edits:**
- Vol. III Ch. 1 (*Travel*)
- Vol. V Ch. 9 §9.3 (*Amends and grievances*)

**Change.**
- **A walk no longer slows down as ticks grow longer.** Travel took one step a tick: one leg, one opening, or one
  edge of a place. On rough ground a leg is a few metres, so that a walker stays on the ground. At five minutes to a
  tick a person crossed the Hill at a few metres every five minutes, and a walk of a quarter of an hour took two hours.
  A tick is now carried out in moments of at most a second, and a body takes as many steps in it as there is time for.
  Ticks of a second or less are as they were.
- **One body per opening at a time** is now counted by the moment, not by the tick. A family leaves the house in
  one tick, one after another.
- **A leg that is over within a tick may be longer on rough ground**, since nobody could have seen the walker in between.
- **A reproach or an apology that cannot be heard is left for a while.** Speech is only between people who are awake and
  near. Whoever went to have it out with a sleeper, or with a raccoon, got there, had said nothing, and set off again:
  every forty minutes, for days on end and without sleep.

**Tests:** `tests/reference/tests/movement.rs`: the same walk of three people from the forge cabin to Millside, at
ticks of a second, a minute and five minutes. `tests/reference/tests/amends.rs`: Bob, whose lamp was taken, and Alice
asleep; he used to come sixty times in four hours.

**Rationale.** The same city at any resolution (A-1). It was also why Ashford went hungry in winter: see
`docs/audits/living-stories.md`, section 6. In the same world, from day 231 to 260, the miller ground 207 times with
the walk mended, against 19 before; from the first day to the 260th, 1,948 times against 1,535.

---

## A-70 — How far a way is (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*How far a way is*, *Working*)
- `worlds/ashford.world`, `[rules.minds]`: `walk_cost_per_hour`

**Change.**
- **A journey costs a choice the time it takes**, besides so much for every opening on the way (`hop_cost`). A step
  over open country used to weigh the same as a step into the next room, however far it was, so that people walked
  five kilometres to a warmer place, or for a handful of berries. Each world says what an hour on foot costs.
- **People know where things lie.** Whoever knows an opening or a place knows, besides where it leads, whereabouts in
  its place it is (`info.belief.lies_at`). It is learned, told, shown and kept with the rest of one's map. The way is
  measured by that and by how fast one walks. What one does not know of it, one does not count.
- **The walk one's own work asks is part of the work**, and no reason not to do it. It counts when one looks for a
  post. The carriers between the towns would not have set out otherwise.
- **What is no use to one is set down.** Whoever lost a post with an armful of barley used to carry it for good.
- **What is cut and lies loose is gathered** by whoever's work takes from that place, before more is cut.
- **A field is no sheaf.** A deposit is believed made of what it yields, and was counted a loose piece of it: a
  farmer reaped at a bare field all day.

**Tests:** `tests/reference/tests/movement.rs` (the charcoal burner, hungry, and the bread at the mill; Bob, and the
kitchen next door), `labour.rs` (a sheaf let fall in a bare field; a sheaf in the arms of one it is no use to).

**Rationale.** People weighed the world by its doors, which is right in a house and wrong in a country.

---

## A-71 — The way back (2026-12)

**Edits:**
- Vol. III Ch. 1, *Travel*
- Vol. V Ch. 9 §9.3 (*The way back*)

**Change.**
- **Whoever goes somewhere knows the way they came.** Physical Reality reports both faces of every opening a body
  passed, and every open place whose edge it crossed, in the last tick in which it did (`physical.travel.came_by`).
  A mind learns those while the report is fresh, light or dark: where each is, where it leads, what it lies in. It
  used to learn only what it saw at the end of a tick. In the dark it did not know the door it had just come in by,
  and where ticks are long (Amendment A-69) it never knew the places it had walked through.
- **A way is found through as many rooms as there are.** The search for a way into a building looked one door deep
  past the places that hold the destination. A cellar under a hall whose door opens from the grounds beside the house
  could be reached from the hall and from nowhere else. It now follows doors back through walled rooms to open ground.

**Tests:** `tests/reference/tests/movement.rs`: the miller, sent at midnight from the mill to the manor's undercroft,
at ticks of a minute and of five, and the way back on his own map.

**Rationale.** The miller starved in the manor's undercroft with 638 coin in his purse, knowing of thirteen meals at
his own mill and of no way out of the room.

---

## A-72 — The heat a body bears (2026-12)

**Edits:**
- `worlds/ashford.world`, `[rules.living]`: `burns_above`

**Change.** A body bears some of a fire's heat unharmed, as much as its world says. It is burned by what is past
that, up to `burn_harm_per_hour` in a fire's full heat. Any heat at all used to harm it in proportion (Amendment
A-28).

**Tests:** `tests/reference/tests/safety.rs` (the baker, six hours at the mouth of her oven).

**Rationale.** Of the burns in Ashford's year, most were the baker's at her own oven and the salt carrier's at the salt pan:
they stood where the work is done, in under a fifth of a fire's heat, and lost a tenth of their health an hour.

---

## A-73 — Cold on the one scale (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Cold and hunger*)
- `worlds/ashford.world`, `[rules.minds]`: `cold_harms_centi_c`, in place of `warmth_doubling_centi_c` and
  `warmth_urgency` (Amendment A-52)

**Change.**
- **Cold is as urgent as hunger, and no more.** Cold first felt weighs what hunger first felt does. Body heat at which
  the cold does harm weighs what hunger at its worst does, and it goes no higher. It used to double every half degree
  without end and be multiplied by every degree to be gained.
- **A warmer place is worth the share of the cold it spares one.** That share compares how bitter the cold would
  become to one who stayed in each air. A room a few degrees above a freezing yard is worth most of what there is to
  gain, though it is cold too. So is the cost of going somewhere colder while cold (Amendment A-51).
- **What one has by being here, one has while doing something here.** Company and the nearness of a loved one count
  for staying (Amendment A-51). They now count as much for what is done on the spot, which need not beat them, nor
  the margin that keeps one from leaving them. A post is not such a thing: whoever keeps a gate gives it up by going
  to eat across the yard.

**Tests:** `tests/reference/tests/motives.rs` (the hungry in a hard frost; a lonely man, a friend, and an apple tree);
`needs.rs`, `minds.rs` (Erin and the cold, as before).

**Rationale.** In winter people set out for food, turned back for warmth on the way, and set out again once warm, until
they starved. Three degrees above any harm, the cold was worth hundreds of thousands of points; starving was worth six
thousand.

---

## A-74 — No way there (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*No way there*)

**Change.** A mind that finds no way to a place remembers the place (`mind.no_way_to`). For as long as a shut way is
left be (`retry_seconds`, Amendment A-61), it leaves be whatever it believes is there, unless it stands there itself.
It used to give up on the place alone, and set out at once for a thing in it.

**Tests:** `tests/reference/tests/motives.rs` (Lena, on a ridge she cannot leave, and the bread at the mill).

**Rationale.** Lena spent the days she starved setting out for the mill's loaves every forty minutes, from a ridge with
no way down, beside a bush with berries on it.

---

## A-75 — Clambering (2026-12)

**Edits:**
- Vol. III Ch. 1, *Travel*
- `worlds/ashford.world`, `[rules.physical]`: `clamber_slope_percent`, `clamber_speed_percent`

**Change.** Where a body can walk no way over the ground, it goes by one it can clamber: over ground as steep as
`clamber_slope_percent`, at `clamber_speed_percent` of its walk for as much of the way as is too steep to walk. Where a
way can be walked, however long, it is walked. Steeper ground still stops everybody.

**Tests:** `tests/reference/tests/movement.rs` (Lena comes down from the ridge, at ticks of one second and of ten; the
hiker still goes round by the pass).

**Rationale.** Ground can be shaped by the world's author, by digging, and by water. A slope a little too steep to walk
was a wall, and whoever stood above it stood there for life.

---

## A-76 — What one came for (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Cold and hunger*)

**Change.** At a store, a mind chooses among what would meet its need: of that, what it can pay for if there is any, and
else whatever there is (Amendment A-64). It used to look first for anything it could pay for, and then for food in that.

**Tests:** `tests/reference/tests/money.rs` (Dave, nearly penniless, among loaves he cannot buy and wheat he can).

**Rationale.** Tam set out hungry to take a bannock he could not pay for. In the hall there was barley he could, and
nobody eats barley in the sheaf: so he saw no meal there, went out, and set out for the bannock again, for a day.

---

## A-77 — One's word (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Grounds for quarrel*)
- `worlds/ashford.world`: `[rules.promises]`; `[norms]`: `forsook`

**Change.** Whoever is told that another will bring them something, or strike someone for them, has their word for it
(`info.promised`). It is kept when it is done, and let off when they are told to stop. If it is not done within
`kept_within_seconds`, both of them have a tale of a word broken: one is angry and the other guilty, as with any other
wrong. A blow promised and struck unseen counts as broken until one hears of it.

**Tests:** `tests/reference/tests/quarrels.rs` (Erin and the lamp: not brought, brought, let off).

**Rationale.** People agreed to do things for each other, and nobody noticed when they did not.

---

## A-78 — Wrongs that add up (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Grounds for quarrel*)
- `worlds/ashford.world`, `[rules.feelings]`: `again_percent`, `again_most`

**Change.** For each other wrong one remembers being done to one by the same person, up to `again_most`, a wrong
weighs `again_percent` more, and one's anger with them lasts as much longer. What is only said — a refusal, a
reproach — does not count, nor does a sentence passed.

**Tests:** `quarrels.rs` (a blow from whoever took one's lamp).

**Rationale.** Each wrong was weighed as if it were the first, so no quarrel could outlast its cause.

---

## A-79 — Rivals (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Grounds for quarrel*)
- `worlds/ashford.world`: `[rules.rivalry]`: `fond_above`; `[norms]`: `won`

**Change.** Whoever has no lover, and is fonder than `fond_above` of the person they are fondest of, is in love with
them. Coming on them together with a lover, they hold it against the lover. It is a tale only they have, as nobody else
would call it a wrong, and the lover feels no guilt for it.

**Tests:** `quarrels.rs` (Finn, Gwen, and Dave, who is a little too unlike her); `love.rs`, as before.

**Rationale.** People fell in love, one at a time, and whoever was left over did not mind.

---

## A-80 — Envy (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Grounds for quarrel*)
- `worlds/ashford.world`: `[rules.rivalry]`: `ambition_above`; `[norms]`: `outdone`

**Change.** Whoever cares for standing and power, together, by more than `ambition_above` each on average, begrudges the
head of their town the place, and begrudges whoever has a post they came to take. The more they care, the more they
mind. It gives them nothing to have out with anyone, so it is not reproached.

**Tests:** `quarrels.rs` (Bob, ambitious, and Osric, who heads the town; Finn, who is content).

**Rationale.** Ambition moved people to take what was open, and to nothing at all where it was not.

---

## A-81 — A word binds (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)

**Change.**
- What one agreed to is worth doing by how honourable one is, up to twice as much for someone one thinks the world of
  as for someone one thinks nothing of. It used to be worth next to nothing if one did not care for them.
- Asked to bring something one knows of nowhere, or can neither have nor pay for, one says so, and gives no word. It is
  no refusal, and nobody minds it.

**Tests:** `tests/reference/tests/bidding.rs` (Erin leaves the cellar for a stranger's sake, or does not; a thing nobody
has heard of).

**Rationale.** Once words were kept count of (Amendment A-77), nearly all were broken. In thirty days of one Ashford, 36
of them were given and none kept: most were for flour, by people who knew of none.

---

## A-82 — Insults (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`: `[rules.quarrels]`: `insult_above`; `[norms]`: `insulted`

**Change.** Angry enough, a mind insults whom it is angry with when they are in earshot, once a day at most: the vengeful
sooner, the honourable later. It lets off steam, and angers whoever is insulted. Like other words, it is between the two
of them: it does not count among wrongs that add up, and nobody else takes it up.

**Tests:** `quarrels.rs` (Bob, struck, and blunt or proper; what an insult does to each).

**Rationale.** Between a reproach and a blow there was nothing. Insults that counted as wrongs fed on themselves, and
killed four people in Ashford in a month.

---

## A-83 — A good word (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`: `[rules.quarrels]`: `plead_above`; `[norms]`: `pleaded`

**Change.** Whoever is fond of two people, and knows that within the day one wronged, reproached or insulted the other,
speaks up to one for the other. It takes away some of their anger: the more, the fonder they are of whoever says it, and
the less, the more vengeful they are.

**Tests:** `quarrels.rs` (Erin, a friend of both, and a stranger to both).

---

## A-84 — Feuds, and where they end (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`, `[rules.feelings]`: `kin_percent`, `kin_above`

**Change.**
- A wrong that angers one by `kin_above` or more is held against the kin of whoever did it too, by `kin_percent`, unless
  they are one's own; less against those one is fond of.
- What is done to someone one is angry with settles some of that anger, and whoever did it is blamed the less.
- Whoever has struck back leaves it at that for `retry_seconds`.

**Tests:** `quarrels.rs` (Alice's sister; whoever strikes the one Erin is angry with; one blow in three hours).

**Rationale.** Families had no part in each other's quarrels. An avenger struck until someone was dead, and was then
killed by the dead person's friends.

---

## A-85 — Heads cast down (2026-12)

**Edits:**
- Vol. III Ch. 9, *Succession*
- `worlds/ashford.world`: `[rules.heads]`

**Change.** When `against_percent` of a town's other people are angry with its head by `anger_above` or more, the town
has them no longer, and chooses another as it does when a head dies (Amendment A-65). They stay one of its people.

**Tests:** `quarrels.rs` (Osric strikes the three others of his town, or none).

**Rationale.** A head was head for life, whatever they did.

---

## A-86 — Letting go (2026-12)

**Edits:**
- Vol. II Ch. 4, *Memory*

**Change.** A head forgets having judged what they no longer remember being done. Asleep, a mind lets go of what it gave
up on, and of the places it found no way to, once twice `retry_seconds` have passed. With nothing to say, one lets go
of what one asked for, and what one answered, more than a day ago. When a misheard tale is forgotten, so is what it was
misheard from.

**Tests:** `tests/reference/tests/memory.rs` (what is given up on, judged, asked and answered does not pile up).

**Rationale.** None of it had been let go of at all, and all of it grew for as long as the world ran.

---

## A-87 — Fear (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`: `[rules.fear]`

**Change.** Whoever is struck comes to be afraid of whoever struck them, and everyone of whoever they learn has killed:
the more, the less bold they are, and the less, the fonder they are of them. It fades, and an apology takes some of it.
Wherever a mind believes someone it fears to be is a dangerous place to it (Amendment A-57), as far as its fear is more
than its anger. Fear also holds one back from revenge and from insults.

**Tests:** `quarrels.rs` (the timid and the bold; a timid Bob keeps away from Alice, and without the rule does not).

**Rationale.** A blow could anger, and nothing else. Nobody kept out of a violent person's way.

---

## A-88 — Whose side one is on (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)

**Change.** A good deed done to someone one is angry with, more than one is fond of them, earns no gratitude: one is
angry with whoever did it, by as much as one is angry with the other. Words do not count.

**Tests:** `quarrels.rs` (Bob gives Alice a lamp before Erin, whom Alice has struck, or has not).

---

## A-89 — What the dead leave (2026-12)

**Edits:**
- Vol. III Ch. 4 §4.4
- `worlds/ashford.world`, `[norms]`: `inherited`

**Change.** Who came into what someone dead had is a fact, `economy.estate`. Anyone else bound to the dead as the heir
was, who does not live with the heir, begrudges them it, by how much they care for having things.

**Tests:** `quarrels.rs` (Finn and Dave, both Erin's kin, grasping or content).

**Rationale.** All of it goes to one person (Amendment A-64), and nobody minded.

---

## A-90 — Having so much more (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`: `[rules.rivalry]`: `richer_times`; `[norms]`: `richer`

**Change.** Whoever cares for having things by `ambition_above` or more begrudges the richest of their neighbours, neither
kin nor of their house, who has `richer_times` as much coin as they have, on seeing them.

**Tests:** `quarrels.rs` (Bob, with ten coins, grasping or not, and Finn, with five thousand or twenty).

**Not yet:** what someone has is taken to be known to all their town. Nobody hides their wealth, or shows it off.

---

## A-91 — Threats (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`: `[rules.quarrels]`: `threaten_above`; `[rules.fear]`: `threatened`; `[norms]`: `threatened`

**Change.**
- Whoever is angry enough to insult someone, cares for power and feels little for others, threatens them instead, once a
  day. It angers them a little and frightens them more (Amendment A-87).
- Whoever is asked for something counts how afraid they are of whoever asks as if they were as fond of them.

**Tests:** `quarrels.rs` (Bob, with and without compassion; Erin, asked for a lamp by Alice, threatened by her or not).

**Rationale.** Fear came only of blows. Now it can be used, and so there can be bullies, and people who give in to them.

**Not yet:** nobody threatens someone in order to be given something: they threaten whom they are angry with. No head
judges a threat.

---

## A-92 — Lies, and being caught in them (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`: `[rules.talk]`: `liar_percent`; `[norms]`: `lied`

**Change.**
- Whoever has little honour lays a wrong they tell of on whom they are angriest with, if they are angrier with them than
  with whoever did it: not only their own wrongs (Amendment A-62), but anyone's.
- Whoever it is laid on, and whoever saw who did it, knows it for a lie when they hear it. That is a wrong of its own,
  told of like any other. They learn nothing else from it. It counts as words, not as a deed: nobody takes it up for
  another, and it does not add up with others.
- Whoever was caught lying about someone does not lie about them again while they remember it.
- Whoever believes that someone has lied believes them by `liar_percent` less, as long as they remember it.

**Tests:** `talk.rs` (Erin's lie, told to Bob, who saw, to Dave, whom it is laid on, and to Finn, who slept);
`quarrels.rs` (Erin, with and without honour, and Dave, who struck her).

**Rationale.** A lie could not be found out: one who had seen the deed took it in all the same, and whoever was blamed to
their face learned who had really done it.

**Not yet:** nobody makes up a wrong that was never done, and nobody who believed a lie learns later that it was one but
by being told so.

---

## A-93 — A cleared name (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What comes of a quarrel*)
- `worlds/ashford.world`, `[norms]`: `cleared`

**Change.** Whoever comes to believe one account of a deed more surely than another they had of it, misheard or a lie,
lets go of the other. Whoever that one blamed is cleared: anger with them is let go of, by `cleared`. That they were
cleared is told of in its turn.

**Tests:** `talk.rs` (Finn, told by Erin that it was Dave, and by Bob that it was Alice).

**Rationale.** One believed both, and stayed angry with someone who had done nothing.

---

## A-94 — Words are soon forgotten (2026-12)

**Edits:**
- Vol. II Ch. 4 (tales)
- `worlds/ashford.world`, `[rules.tales]`: `words_days`

**Change.** A reproach, an apology, thanks, a refusal, an insult, a plea or a threat between others is forgotten after
`words_days`. Those it was between remember it as they do a deed, all but a plea. And whoever steps in between two people (Amendment
A-83) goes by when the deed was done, not by when they last heard of it.

**Tests:** `quarrels.rs` (Erin, who heard Bob insult Alice and saw him strike her; a plea a day late).

**Rationale.** Told again of an old quarrel, people stepped in again, and that was one more tale to tell. In one world of
three it never stopped growing, until a day took ten times as long to work out.

---

## A-95 — Exile (2026-12)

**Edits:**
- Vol. III Ch. 9 (*Institutions*, as built)
- Vol. V Ch. 9 §9.3 (*Exile*)
- `worlds/ashford.world`: `[rules.exile]`, `[rules.strangers]`

**Change.**
- **Whoever is cast out knows it** (`info.self.cast_out`), and is told of every other town that anyone alive knows a
  way to (`info.belief.refuge`): the way, what is there, and what of that is food. They are told what someone
  believes, which may be out of date, and what they know themself they know better.
- **They go to the nearest of them**, and have no more business in the old town. Work, habit, company and longing no
  longer take them there; hunger, danger and revenge still may. With nowhere else to go, they stay about the old one.
- **A stranger who stays comes to belong.** A person of no town who has lived in one for `stay_days` is of it, unless
  it has cast them out, or its head is angrier with them than `anger_below`. Before, only a post did that (A-68).

**Tests:** `exile.rs`.

**Rationale.** Someone cast out lost their household, post and town, and went on walking its streets. Now they are a
stranger somewhere else, with a past.

---

## A-96 — Money, or else (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Schemes*)
- `worlds/ashford.world`: `[rules.schemes]`; `extorted` in `[norms]`, `[rules.fear]` and `[rules.judging]`

**Change.**
- **Someone may demand money with threats** (a new thing to say, `DEMAND`): whoever cares more for having things and for
  power than for others and for honour, by `demand_above`, of someone they are alone with, and neither love nor fear;
  once in `demand_days`.
- **Whoever is afraid enough pays**, by nature or by experience (`yield_above`): `share_percent` of what is in their own
  purse, which a mind now knows (`info.self.purse`) apart from what its household has. Anyone else refuses.
- **It is a wrong** (tale kind 25, `EXTORTED`): it angers, frightens, is told of, and a head judges it.
- **Most threats are idle.** Only the bold for whom the same four dials come to `make_good_above` go after whoever refused
  them, and once.
- What was asked and answered a day ago is let go of whatever else one has to say. Before, only a mind with nothing to say
  let go of it (A-86).

**Tests:** `schemes.rs`; `memory.rs` (what was asked and answered).

**Rationale.** A threat was only a way to be angry. Now it is also a way to get something. At first everyone who was
refused made the threat good, and in sixty days one world of five had 135 blows in it, and another a killing.

---

## A-97 — What nobody did (2026-12)

**Edits:**
- Vol. II Ch. 4 (tales)
- Vol. V Ch. 9 §9.3 (*Schemes*)
- `worlds/ashford.world`: `slander_above`, `slander_days` in `[rules.schemes]`

**Change.**
- **One may make a wrong up** (`SLANDER`). Whoever cares less for honour than most, and is angry enough with someone,
  says behind their back that they struck somebody: whoever the teller is fondest of who is not there to say otherwise.
  The less honour, the less anger it takes. Once in `slander_days` about the same person, and not again once caught
  lying about them.
- **It is a tale like any other** to all who believe it: they pass it on, are angry for it, and a head may judge it. Only
  the world knows who made it up (`info.tale.made_up_by`), and no mind may read that.
- **Those it is about know better.** Told such a tale, or one that was misheard or laid on the wrong person (A-92), whoever
  is blamed in it for nothing says so, and so does whoever nothing was done to. All who are there and believed it are
  the less sure of it, by how far they trust whoever says so. When they no longer believe it, they know the accused did
  nothing (A-93); and whoever had it straight from the one who made it up knows them for a liar.
- What did happen, nobody denies.

**Tests:** `schemes.rs`.

**Rationale.** A lie could only move a real deed from one person to another. Now there can be a quarrel over nothing at
all, and it can come out.

---

## A-98 — Plots (2026-12)

**Edits:**
- Vol. III Ch. 9 (*Institutions*, as built)
- Vol. V Ch. 9 §9.3 (*Schemes*)
- `worlds/ashford.world`: `plot_above`, `join_above`, `confide_above`, `plot_days` in `[rules.schemes]`; `sworn_weight` in
  `[rules.heads]`; `plotted` in `[norms]` and `[rules.judging]`

**Change.**
- **One may plot against the head of one's town** (`PLOT`), by how angry with them one is and how much one wants to be
  somebody, less one's liking, thanks and fear of them and one's honour (`plot_above`). One asks a friend
  (`confide_above`), alone, and each friend once.
- **The friend joins or does not** (`join_above`), by the same, and by what they think of whoever asks. Whoever is in it
  holds that in `mind.sworn`. One is in one plot at a time, and a plot that comes to nothing is over in `plot_days`.
- **The town counts them** (A-85). In a plot of two or more, each counts for `sworn_weight` of those who will have the
  head no longer. If it is enough, whoever's plot has the most in it is head (`overthrown`).
- **It may be given away.** That someone plots is a wrong to the head (tale kind 26, `PLOTTED`). Nobody in it tells, nor
  whoever is fonder of the plotter than of the head; anyone else may. The head may judge it, and cast the plotter out
  (A-95). However many are asked in a month, it is one plot.

**Tests:** `schemes.rs`.

**Rationale.** A head fell only when half the town happened to be angry at once. Now somebody can set out to bring it
about, and somebody else can stop them.

---

## A-99 — A reproach is only a complaint (2026-12)

**Edits:**
- none to the chapters: it narrows A-83

**Change.** Whoever is fond of two people steps in between them over a wrong, an insult or a threat, and no longer over a
reproach.

**Tests:** `quarrels.rs` (a complaint of what is long past, and an insult).

**Rationale.** A reproach is for something, and that is what one steps in over. Doing it over the reproach as well
answered the same quarrel twice: in sixty days of one town there were 696 good words, and now there are 66. A month of it
took twice as long to work out as the month before; now it does not.

---

## A-100 — Whom one goes after (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Going to someone*)

**Change.**
- **One goes by what one believes.** Whoever sets out to strike someone, to have something out with them, or to say sorry
  goes to where they believe that person is. Before, the first steps led to wherever the person really was.
- **Whoever is not there is let be.** Come to where one believed them to be, and neither seeing nor hearing them, one
  gives up on them for a while, as on a thing that is not where one thought (`GAVE_UP_ON`). This holds for blows,
  errands, kindness, things given back, and an order to strike someone.
- **Revenge has a limit.** However vengeful somebody is, it is worth no more to them than food is to the starving.

**Tests:** `quarrels.rs` (someone who left the town while one slept), `bidding.rs` (an order to strike them).

**Rationale.** In one year of five a man starved to death on the road, with money in his purse. He was after someone who
had left his town. In a lit room one sees at once who is not there (A-11), but nobody sees the whole of a town, so he
went on believing she was in it, set out, came back, and set out again. It was worth five times to him what food is to
the starving, and had no limit, so he never stopped to eat.

---

## A-101 — Moods (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Moods*)
- Vol. II Ch. 4 (*How others seem*)
- Vol. V Ch. 9 §9.3 (*Bearing up*)
- `worlds/ashford.world`: `[rules.mood]`, `[rules.seeming]`, `[rules.spirits]`

**Change.**
- **A mood** (`living.vital.mood`, −10,000 to 10,000) is about nothing in particular. Pride, gratitude and being loved
  raise it; grief, loneliness, hunger, hurt, fear, guilt and anger lower it. It moves a share of the way, a few times a
  day, toward where those would have it.
- **It shows.** Whoever is within earshot sees how someone seems, and remembers it for a while (`info.belief.seems`).
- **It tells on what one does.** The low have less heart for work and for whatever else can wait, are the sooner short
  with people, and do less for anyone who asks. The cheerful are the other way about.

**Tests:** `tests/reference/tests/spirits.rs` (the bereaved, for days and then not; an insult, or none).

**Rationale.** Each feeling was about one person, and moved one to one thing. A terrible month left nobody any different.

---

## A-102 — Mourning (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Bearing up*)
- `worlds/ashford.world`: `[rules.mourning]`

**Change.** Whoever grieves enough for someone goes to where they believe the dead lie, once a day, and stays a while
(reason 23, `mind.mourned`). Meanwhile work, and whatever else can wait, weighs the less with them.

**Tests:** `spirits.rs` (Finn, whose kin is killed; and not without the rule).

**Rationale.** Grief was only ever talked about.

---

## A-103 — Comfort (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Moods*)
- Vol. V Ch. 9 §9.3 (*Bearing up*)
- `worlds/ashford.world`: `[rules.comfort]`; `comforted` in `[norms]`; `comfort_percent` in `[rules.mood]`

**Change.** To a friend who seems low, one says a kind word (say 21, tale 27), once a day at most; and one goes to them,
if they are not by (reason 24). How far, goes by how fond one is of them and how kind. It takes away some of their grief,
the more, the fonder they are of whoever said it, and earns their thanks.

**Tests:** `spirits.rs` (a friend, someone who is not, and a friend who had left).

**Rationale.** People could hurt one another in a dozen ways, and nobody could be of any help.

---

## A-104 — Pride (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Moods*)
- Vol. V Ch. 9 §9.3 (*Bearing up*)
- `worlds/ashford.world`: `[rules.pride]`, `[rules.slights]`

**Change.** The prouder one is, the gladder one tells of the good one did, the slower one is to say one is sorry, and the
hungrier one must be to ask for food. An insult, a reproach or a refusal angers the proud the more, and takes some of
their pride away.

**Tests:** `spirits.rs` (Bob insulted; Alice, who struck him).

**Rationale.** Pride was felt, and nothing came of it.

---

## A-105 — Respect (2026-12)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*)
- Vol. III Ch. 9 (*Succession*)
- Vol. V Ch. 9 §9.3 (*Opinions*)
- `worlds/ashford.world`: `[rules.opinions]`, `[rules.esteem]`

**Change.** One comes to respect someone (`info.respect`, −10,000 to 10,000), or not, by what one believes they did, to
anyone: theft, falsehood and a word kept by how much honour is to one, blows and killing by one's compassion, gifts and
help by one's kindness. What was done to someone one is angry with counts for less. It counts in what one will do for
them, in whom a town has for its head, and against joining a plot to be rid of them.

**Tests:** `tests/reference/tests/regard.rs` (two who see one blow; whom a town chooses).

**Rationale.** What people did to others was nothing to anyone who was not fond of those others. Now people disagree
about right and wrong, and about each other.

---

## A-106 — Trust (2026-12)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*)
- Vol. III Ch. 2 (*Let down*)
- `worlds/ashford.world`: `[rules.opinions]`, `[rules.betrayal]`; `kept` in `[norms]`

**Change.** A word kept is a tale (28), as a word broken is. Either moves how far one trusts whoever gave it
(`info.trust`), as does a lie found out, and a confidence broken. Whom one trusts, one believes the more. A lie, a broken
word, a plot and a confidence told hurt the more, from someone one is fond of or trusts, and not the less.

**Tests:** `regard.rs` (a word kept, and broken; one trusted, and not).

**Rationale.** Nothing came of keeping one's word, and a friend's betrayal was the easiest of all to forgive.

---

## A-107 — Shame (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Shame*)
- Vol. V Ch. 9 §9.3 (*Opinions*)
- `worlds/ashford.world`: `[rules.shame]`, `[rules.disgrace]`; `ashamed` in `[rules.mood]`

**Change.** To be reproached for what one did, sentenced for it, or caught in a lie, makes one ashamed
(`living.feeling.shame`), the more, the more people are by. It lowers one's mood, and one keeps from company; one is the
more anxious to make amends, and to say one is sorry takes most of it away. Or one is nearer to blaming someone else.

**Tests:** `regard.rs` (alone, and before others; whoever did nothing; keeping to oneself).

**Rationale.** Being found out was no worse than having done it.

---

## A-108 — Secrets (2026-12)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*)
- Vol. V Ch. 9 §9.3 (*Secrets*)
- `worlds/ashford.world`: `[rules.secrets]`; `betrayed` in `[norms]`

**Change.**
- **Kept.** One keeps quiet about a wrong by someone one is fond of, and fonder of than of whoever it was done to.
- **Confided.** What one feels guilty of, one may tell a friend in confidence (say 22, tale 30), which eases it.
- **Told.** Whoever hears their own confidence from someone who was not there knows who told (tale 29).
- **Held over one.** A demand for money (Amendment A-96) may be to keep quiet about something. One pays by how much one's
  honour and name are to one. Whoever is refused is the readier to tell; whoever is paid says nothing for a time.

**Tests:** `regard.rs` (a friend's wrong; a confidence kept, and told; blackmail, paid and not).

**Rationale.** Everybody told everything they knew to everybody.

---

## A-109 — Courting (2026-12)

**Edits:**
- Vol. III Ch. 5 (*Bonds by one's word*)
- Vol. V Ch. 9 §9.3 (*Courting*)
- `worlds/ashford.world`: `[rules.courting]`; `spurned` and `courted` in `[norms]`

**Change.** Where a world has rules for courting, two people do not become lovers of themselves. One tells the other they
love them (say 23), and the other agrees or refuses. What each last told the other of the bond between them is a fact of
the information layer (`info.pledged`), and Society makes the bond when both have said the same (`society.pledges`). So a
player's word does it as well as a mind's. To be turned down (tale 31) hurts, and one does not ask again for a while.
One tells only whom one is fondest of, of those one could have; and does not say yes to whom one would leave at once for
another. The bond is because of what both said, and each said it for being fond of the other.
Lovers say something sweet to each other now and then (say 25, tale 32), and whoever is by hears it.

**Tests:** `tests/reference/tests/courting.rs` (told, turned down, the timid, and with nobody's mind in it).

**Rationale.** Love happened to people without either having any say in it, and nobody could ever be refused.

---

## A-110 — Marriage (2026-12)

**Edits:**
- Vol. III Ch. 5 (*Bonds by one's word*)
- Vol. V Ch. 9 §9.3 (*Courting*)
- `worlds/ashford.world`: `[rules.courting]`; `married` in `[norms]`

**Change.** Lovers of some weeks, fond enough, may ask each other to marry (say 24). The married (bond 3) live in one
household: whoever was asked moves in, and goes back to where they came from (`society.came_from`) if it ends. They do not
drift apart as lovers do: only someone's word, or a death, ends it. A marriage is everyone's news (tale 33).

**Tests:** `courting.rs` (too soon, and then; and one leaves).

**Rationale.** There was nothing between two people that was meant to last, or cost anything to break.

---

## A-111 — Betrayal, and leaving (2026-12)

**Edits:**
- Vol. II Ch. 4 (*The Layer as Built*)
- Vol. III Ch. 2 (*Heartbreak*), Ch. 5 (*Bonds by one's word*)
- Vol. V Ch. 9 §9.3 (*Courting*)
- `worlds/ashford.world`: `[rules.courting]`, `[rules.heartbreak]`; `left` and `unfaithful` in `[norms]`

**Change.**
- **Another.** Fonder of someone else than of whom one is with, by enough, one tells them it is over (say 26, tale 34), if
  honour matters to one; or else courts the other too, and says nothing of it. What is over is not begun again for as
  long as one who was turned down does not ask again.
- **Finding out.** Whoever learns that the one they are bound to courted another, by seeing it or being told, has been
  deceived (tale 35), as has whoever did it known all along: it is a wrong like others, to be guilty of, confided,
  confessed, reproached and avenged. The other person is a rival (Amendment A-79).
- **Heartbreak.** Turned down, left, or deceived, one grieves for whoever it was, by how fond of them one is.

**Tests:** `courting.rs` (with honour and without it; Erin tells Alice; both at once).

**Rationale.** Nobody could be untrue to anyone. Most of the stories people tell begin with someone who was.

---

## A-112 — Lasting change (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Marked by it*)
- `worlds/ashford.world`: `[rules.character]`

**Change.** What people live through moves their dials for good (`minds.character`), once for each thing that happens, when
they first learn of it: being struck or threatened, left, deceived, betrayed or cast out; the death of someone near; having
killed; and a kindness when they were low. What each dial was before is kept (`mind.nature`), and none moves further from
that than the world says.

**Tests:** `tests/reference/tests/lives.rs` (struck, left, and helped).

**Rationale.** A person who had lost everything was, a month later, exactly who they had been.

---

## A-113 — What people want of their lives (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Longing for a life*)
- Vol. V Ch. 9 §9.3 (*What one wants of one's life*)
- `worlds/ashford.world`: `[rules.ambitions]`; `fulfilled` and `yearning` in `[rules.mood]`

**Change.** Whoever is driven enough by something wants one thing of their life (`mind.ambition`): to lead their town, a
trade, riches, a family, or to live elsewhere. How much they want it rises from day to day (`mind.yearning`): the work, the
post, the plot or the word of love that would bring it nearer weighs the more for it. They have it in the end, and are
content for months (`mind.fulfilment`), or give it up. After a while they want something else.

**Tests:** `lives.rs` (a family, had; riches, given up).

**Rationale.** Minds wanted what they lacked that hour. Nobody was going anywhere.

---

## A-114 — Leaving for good (2026-12)

**Edits:**
- Vol. III Ch. 9 (*Succession*)
- Vol. V Ch. 9 §9.3 (*What one wants of one's life*)
- `worlds/ashford.world`: `[rules.ambitions]`

**Change.** Whoever wants to live elsewhere asks the way, as whoever is cast out is told it (Amendment A-95). Wanting it
enough, and with nobody they love to stay for, they leave their town, their household and their post
(`society.act.leave_town`, which a player may use too), go to the other town, and come to belong there.

**Tests:** `lives.rs` (Bob, in Fenwick).

**Rationale.** People only ever left a town when it threw them out.

---

## A-115 — Illness, and the care of it (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Illness*)
- Vol. V Ch. 9 §9.3 (*Nursing*)
- `worlds/ashford.world`: `[rules.sickness]`, `[rules.nursing]`; `tended` in `[norms]`

**Change.** People fall ill, of themselves or from each other (`living.illness`). An illness runs a course
(`living.vital.sickness`): worse, then better, doing harm at its worst, and then one is safe from it for a while. Resting
and being looked after (`living.act.tend`, which a player may use too) shorten it. One sees that someone is ill
(`info.belief.seems_ill`), and whoever is fond of them goes to look after them; which is remembered (tale 36: once for each illness, however
long it takes), and thanked.

**Tests:** `tests/reference/tests/ill.rs` (its course, catching it, being cared for, and dying of it).

**Rationale.** Nothing ever happened to a body that nobody had done to it, and nobody ever needed anyone's care.

---

## A-116 — Old wounds, and vigour (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Old wounds*)
- `worlds/ashford.world`: `[rules.injury]`

**Change.** A blow, a fall or a burn that leaves someone with little health takes some of their vigour for good
(`living.vital.injury`). Vigour (`living.capability.vigour`) is what is left after old wounds and present illness. One is as
strong, and walks as fast, as one's vigour allows (`living.vigour`, `minds.gait`).

**Tests:** `ill.rs` (a grave wound).

**Rationale.** Whoever had been beaten half to death was as good as new within a week.

---

## A-117 — Ages (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Ages*), Ch. 5 (*Children*)
- Vol. V Ch. 9 §9.3 (*Children's minds*)
- `worlds/ashford.world`: `[rules.ages]`; a world may say how old its people are in `[ages]`

**Change.** Everyone is of an age (`living.vital.born`), said by the world or drawn from who they are. A child is so far
from grown (`living.vital.youth`), and too young to walk at first; its vigour (Amendment A-116) and its size come with the
years. The old lose vigour, and one day fail (`living.vital.failing`). Children have no posts and no vote, and want
nothing of their lives yet. Courting and marrying are for the grown: the information layer lets no word of it by a child or
to one stand, and Society makes no such bond, whoever asks, a player among them.

**Tests:** `tests/reference/tests/families.rs` (growing up, dying of age, and a child is nobody's to court).

**Rationale.** Nobody was ever young, and nobody ever got old. Without either, there is no one to raise and nothing to leave.

---

## A-118 — Children (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Birth*), Ch. 5 (*Children*)
- Vol. V Ch. 9 §9.3 (*Children's minds*)
- `worlds/ashford.world`: `[rules.family]`, `[rules.kinship]`; `bore` in `[norms]`

**Change.** A married couple may come to expect a child, and in time it is born (`living.births`). Living Systems says so
(`living.birth`), and the tick after, every domain gives the child what is theirs to give: Physical Reality a small body
beside whoever bore it (`physical.growth`), Society a household, a town and kin (`society.kindred`), and Minds a nature
after its parents' (`minds.nature`). Its parents are fond of it from the first, and it of them. It is news (tale 37). One
left with nobody is taken in.

**Tests:** `families.rs` (a child, and whose it is; none to the unmarried; taken in).

**Rationale.** A world whose people die and are never born runs down.

---

## A-119 — Rearing (2026-12)

**Edits:**
- Vol. III Ch. 2 (*Feeding the little*)
- Vol. V Ch. 9 §9.3 (*Children's minds*)
- `worlds/ashford.world`: `[rules.rearing]`

**Change.** Whoever has a child too young to walk, or is as fond of it as a parent would be, sees to it every few hours
(reason 26), by the same act as one looks after the ill (Amendment A-115). It is fed by that, at the cost of some hunger to
whoever does it. A child nobody sees to starves.

**Tests:** `families.rs` (fed, or hungry).

**Rationale.** Raising someone has to be something that people do, and might not.

---

## A-120 — Whom a town will have (2026-12)

**Edits:**
- Vol. III Ch. 9 (*Heads*)
- `worlds/ashford.world`: `settle_days` in `[rules.heads]`

**Change.** When a town chooses its head, how angry its people are with someone counts against them, as their fondness counts
for them. And whoever has come to be head since the world began is given `settle_days` before the town can turn against
them, plot or no plot.

**Tests:** `tests/reference/tests/quarrels.rs` (not whom it is angry with; and time to settle).

**Rationale.** In a year of a town at odds, every head it chose was one that half of it could not bear, and each was cast
down at the next look, nearly every week.

---

## A-121 — Up from a sick-bed (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Nursing*)
- `worlds/ashford.world`: `bed_most` in `[rules.nursing]`

**Change.** However ill one is, it holds one to one's bed no more than being `bed_most` tired would. Whoever is hungrier than
that gets up and eats.

**Tests:** `tests/reference/tests/ill.rs` (ill and alone).

**Rationale.** The gravely ill lay down as tired as anyone can be, which nothing outweighs. Those with someone to feed them
got well; Ida, alone on her fen, starved in her bed with food beside her.

---

## A-122 — Traits (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Traits*)
- `worlds/ashford.world`: `[traits]`, `[character]`
- `cardinal people`

**Change.** There are eight more dials of style: temper, forgiveness, memory, firmness, lawfulness, discretion,
trustfulness and cheer. A world names traits in `[traits]`, each a name for moving some dials so far, what it is chiefly
about first; and says in `[character]` who is what, `very` or `mildly`. Those come on top of what `[motives]` and `[style]`
say. A world in which someone is two things nobody can be both of does not load. Nothing more is kept of a trait than
the dials: whether someone is hot-tempered is read from their temper, so what changes a dial (Amendment A-112) can make
them so, or no longer so. `cardinal people WORLD --days N` says what everyone is like, what they were, and what they are
taken for (Amendment A-125).

**Tests:** `tests/reference/tests/personality.rs` (what a trait moves, and what cannot be loaded); `minds::traits`.

**Rationale.** Nobody thinks of people in dials, whoever writes them. And a trait kept beside the dials could come to say
something else than what the person does.

---

## A-123 — What people are like in what they do (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What traits do*)
- `worlds/ashford.world`: `[rules.nature]`; `cheerful` in `[rules.mood]`

**Change.** Someone all of whose dials are ordinary does just as before. Otherwise:
- **Temper**: anger rises the higher, by half as much again at the most, and is over the sooner. (By twice as much, one
  smith with a very hot temper was behind most of the blows struck in town.)
- **Forgiveness**: anger fades the faster, and amends make up for more.
- **Memory**: what others did is remembered for longer; what one is told is taken in rightly. The forgetful, once something
  has come between, may not think again of what they said they would do.
- **Firmness**: those who have little do what they are asked, by people they would refuse if they could; say yes to what they
  do not know how to do; give in to threats; and swallow what they have against others. The stubborn do the opposite, and are
  slow to say they are sorry.
- **Lawfulness**: to take what is another's weighs the more, and so does having broken a rule. Wrongs done to strangers matter;
  a stickler has a word for whoever does them, tells of them, and shields no friend. As a head, one judges the harder, and by
  liking the less.
- **Discretion**: what one is told in confidence stays so, and one tells fewer people less of what others did.
- **Honesty** is honour and candour together: who lies is not only whoever has no honour, but whoever does not mind saying
  what is not so.
- **Trustfulness**: how far one believes what one is told.
- **Cheer**: where one's mood comes to rest.
- **Ideals** (which did nothing before): wrongs done to strangers matter.

Nothing of this has a say in whom one loves: nobody comes to love someone for not being able to say no.

**Tests:** `tests/reference/tests/personality.rs` (one for each). Two worlds of ordinary people ran for twenty days to the same
bit before and after.

**Rationale.** Two people with different dials went for different things, and dealt with each other much alike.

---

## A-124 — Getting on (2026-12)

**Edits:**
- Vol. III Ch. 5 (*Getting on*)
- `worlds/ashford.world`: `[rules.affinity]`

**Change.** How fond two people can come to be of each other goes by their temperaments, as before; less, by how far they
differ in what matters to them (honour, kindness, compassion, ideals, work, their own way, the rules); more for one who is
easy to like (kind, cheerful, forgiving, not hot-tempered); and less for two who would both have their own way.

**Tests:** `tests/reference/tests/personality.rs` (those who mind about the same things).

**Rationale.** Who got on with whom went by three numbers that stood for nothing anyone does.

---

## A-125 — What people take each other for (2026-12)

**Edits:**
- Vol. II Ch. 4 (*Impressions*); Vol. III Ch. 9 (*Heads*)
- `worlds/ashford.world`: `[rules.impressions]`; `no_good` in `[rules.esteem]`; `fit_points` in `[rules.heads]`

**Change.** Nobody can tell what anyone is like but by what they do. Each tale a mind comes to believe moves its idea of whoever
did it: that they are kind, for a gift; hot-tempered, for a blow; no keeper of secrets, for a betrayal; and the more, the
surer it is. So a false tale makes for a false idea. An idea nothing bears out fades. One confides in nobody one takes for a
gossip, demands nothing with threats of anyone one takes to be firm, asks no help of the unkind and forgetful, believes a
liar less, must be the fonder of whoever one takes to be no good to have them for one's own; and a town has for its head
whom it takes to be honest, kind, firm and law-abiding, before others it likes as well.

**Tests:** `tests/reference/tests/personality.rs` (known by a deed, wrongly by a tale, and a town's choice).

**Rationale.** A reputation is a story of its own, above all a wrong one.

---

## A-126 — Becoming what one does (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Marked by it*)
- `worlds/ashford.world`: `habit`, `habit_times`, `mellow_days` in `[rules.character]`

**Change.** Every `habit_times` of a deed of one kind that one remembers having done moves one's dials toward whoever does such
things: the thief comes to mind less about what is whose, whoever gives grows kinder, whoever says no finds it easier. And a
dial that has been moved, by this or by what one lived through (Amendment A-112), comes back a point every `mellow_days`,
unless something has just moved one again.

**Tests:** `tests/reference/tests/personality.rs` (a habit, and out of it).

**Rationale.** People were changed only by what was done to them, and for good.

---

## A-127 — An end to a quarrel (2026-12)

**Edits:**
- Vol. II Ch. 4 (*What is said is believed as far as the speaker is*)
- Vol. V Ch. 9 §9.3 (*Grounds for quarrel*, *Amends and grievances*)
- `worlds/ashford.world`: `answered_percent` in `[rules.feelings]`, `avenge_above` in `[rules.regard]`

**Change.**
- **One mishears only what is news**, and a tale that has been got wrong once is passed on as it is.
- **Wrongs that were paid back do not add up.** What makes a wrong weigh the more (Amendment A-78) is how many the same person
  has done one *over* those one has done them. And whoever does wrong to someone who did them as much is blamed for it
  `answered_percent` as much as if they had begun it, by whoever it was done to and whoever hears of it.
- **One comes to blows over what was done to oneself**, or to someone one is as fond of as `avenge_above`; not over what
  was done to anyone else. Each blow pays back a wrong, and there is no more to strike for once all are paid; but for a
  killing, which never is. Words may earn a first blow, and what is said to one for having struck it earns no other. Whoever has
  done nobody any harm one knows of, and one is angry with for their family's sake (Amendment A-84), one may strike once.

**Tests:** `talk.rs` (a tale misheard once), `quarrels.rs` (whoever only hits back; what was done to just anyone; a blow
paid back).

**Rationale.** Over a year, a town of marked people (Amendments A-122 to A-126) came to brawl without end, which fifteen
days had not shown. Every misheard tale was a new tale, to be told and misheard again: with some who tell everything and some
who remember badly, each bred more than one other, and in a fortnight with eight blows struck there were fifty-four tales
of blows that never were, each of them believed and resented. And whoever struck someone was insulted for it, and had a
new reason to strike.

---

## A-128 — How people stand to their head (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Those in power*)
- `worlds/ashford.world`: `[rules.power]`

**Change.** Each day, everyone in a town comes to stand somehow to its head (`mind.standing`): how much they like and respect
them, what they owe them, and how used to them they are, less how angry they are, and less a **grudge**. A grudge is a part of
each day's anger that one does not get over, the more of it for the vengeful. It eases slowly, sooner for the forgiving; and
not at all while one is afraid of them. Custom grows with every day a head has been one, matters most to whoever minds the
rules, and counts against whoever took the place by force.

**Tests:** `tests/reference/tests/rule.rs` (a grudge, and what fear does to it; what people are used to).

**Rationale.** Half a town a little angry for an hour was enough to turn out its head, however long it had been fond of them,
and however afraid it was: in five worlds of a year, forty heads fell. Most fell within an hour of sitting in judgement.

---

## A-129 — Governments (2026-12)

**Edits:**
- Vol. III Ch. 9 (*Succession*)
- `worlds/ashford.world`: `[governments]`, `[government]`; `worlds/README.md`

**Change.** A town has a government (`society.government`): the way it comes by a head, for how many days, and how many sit in
council with them. The ways are by **acclaim** (whom people think best of), by **vote** (each votes, on the last day of a
term), by **blood** (the last one's eldest child, else whom they had married, else their kin), by **force** (whom people fear
most), by **wealth**, by **age**, and by **turns**. A council is filled in the same way, chooses the head where there is one,
and may be rid of a head if most of it would have the same other person. The head's place falls to the next when they die, when
their time is up, or when they give it up. A world names its governments, and says which town has which.

Nobody votes against a head but for a reason as good as they would need to rise against them.

**Tests:** `tests/reference/tests/rule.rs` (each way; a vote; turns; a council; how a world says it).

**Rationale.** There was one kind of town. Who rules, by what right, and until when, are what most stories of power are
about.

---

## A-130 — Risings (2026-12)

**Edits:**
- Vol. III Ch. 9 (*Succession*), in place of A-85 and the taking of a place in A-98
- Vol. II Ch. 4 (tales of having risen, and of having stood by someone)
- `worlds/ashford.world`: `[rules.heads]`; `rose`, `stood_by` in `[norms]`; `rose` in `[rules.judging]`

**Change.** No head falls because people are angry. Someone has to rise against them (`society.act.rise`): whoever has enough
others sworn to a plot, for how bold they are, or is past caring; and the more others one knows to have something against the
head, for having been struck or threatened by them or having stood up to them, the sooner one is. The town has a day to take sides (`society.act.side`). Each
stands with whom they would sooner have; a word given counts, so does every one who is out already, and fear keeps people at
home until there are many. It takes more than habit, or that everyone else is doing it, to come out for a head. If more are then against the head than with them, and they are a part of the town worth the name,
the head falls, and whoever rose takes their place by force. Otherwise it is put down. Who stood with whom is remembered,
resented and thanked for; and nobody rises again for `again_days`.

**Tests:** `tests/reference/tests/rule.rs` (who wins; whose side one is on; fear), `schemes.rs` (a plot that rises).

**Rationale.** Those in power are not dismissed by a mood. To be rid of them takes someone to begin, others to follow, and a
risk to both.

---

## A-131 — How heads hold on (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Those in power*)
- Vol. II Ch. 4 (tales of a hearing, and of blame)
- `worlds/ashford.world`: `cow_days` to `hold_points` in `[rules.power]`; `heard_out`, `blamed` in `[norms]`

**Change.** A head has a way of staying one (`mind.means`), by what they are like:
- **Fear**, for the cruel: threatens whoever has something against them, and is half as hard again in judging whoever they do
  not care for.
- **Favour**, for the crooked: gives people money, out of their own purse, and is easy on friends.
- **Justice**, for the good: hears out whoever has something against them, which eases it.
- **Drift**, for the rest: puts off casting anyone out, and says it was all somebody else's doing, which is half believed, and
  somebody else is resented for it.

One goes on as one has begun, unless some other way comes to be much more like one. Whoever is for the head, as a friend or
for whatever they are used to, stands with them when it comes to it, and warns them of plots, though the plot be a friend's. Against a rising that is winning, a
head of little nerve gives way, one of some gives the town a say in who rules it, if it has none, and the proud see it through.
Such a bargain is kept: nobody is judged for having risen before it, but by a head without honour.
Whoever never cared to be head, and is low, may give it up.

**Tests:** `tests/reference/tests/rule.rs` (which means; what each does; a favour paid for; giving way and giving ground; a
bargain), `judgement.rs` (how each judges), `schemes.rs` (a friend's plot given away).

**Rationale.** In history, those in power try to stay there, good and bad alike, and mostly do. The good do it by being worth
keeping, and the bad at a price: what people dare not show, they do not get over.

---

## A-132 — What a ruler makes of a town (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*Those in power*)

**Change.** Three days after taking a town by force, whoever grasps more than they are honourable makes it one that is ruled by
force, for life; whoever is high-minded gives it a say; and most leave it as it was. And a head who will soon have to be
voted for again may, if grasping and bold enough, say that there will be no vote. Each takes the first government the world
names that is of the kind.

**Tests:** `tests/reference/tests/rule.rs` (what each makes of it; a vote put off).

**Rationale.** So a republic can become a tyranny, and a tyranny a republic, by what people do.

---

## A-133 — Gatherings (2026-12)

**Edits:**
- Vol. III Ch. 9 (a town comes together); Vol. V Ch. 9 §9.3 (*Gatherings*); Vol. II Ch. 4 (being called together)
- `worlds/ashford.world`: `[gatherings]`, `[rules.gatherings]`, `[rules.guests]`

**Change.** A town comes together of an evening: every so many days (`society.gathers_at`), and over whoever has married, died,
been born, or come to head it (`society.called`, then `society.gathering`). Its people know of it, and are told the way by one
another. Each decides whether to go (`REASON_GATHER`), for the company and for whom it is about. Nothing is laid down of what
happens there: people within hearing of each other talk, tell, court and quarrel as they do anywhere, with everyone by.

**Tests:** `tests/reference/tests/gatherings.rs`.

**Rationale.** People who only met by chance were a town in name. What a town knows of itself, and holds against its own, it
learns when it is all in one place.

---

## A-134 — Customs (2026-12)

**Edits:**
- Vol. III Ch. 6 (*Custom*); Vol. III Ch. 9 (mourning); Vol. II Ch. 4 (what a deed was done amid); Vol. V Ch. 9 §9.3 (*What is not
  done*)
- `worlds/ashford.world`: `[customs]`, `[rules.shock]`, `mourn_days` in `[rules.gatherings]`

**Change.** Culture has facts of its own. What each person holds of a deed on an occasion (`culture.keeps`), a world gives to begin
with. Tales carry what a deed was done amid (`info.tale.amid`). Whoever holds that it is not done is angry with whoever does it
(`shock_percent`), as far as being
indignant and no further (`indignant`), and less if whoever it was done to began it, or one is angry with them oneself; and ashamed if it was themself; whoever holds that it does one credit is grateful for it, or proud
(`honour_percent`). It weighs on striking, taking, insulting, threatening, demanding, reproaching, courting, feeding others, and
going to a feast. A town mourns its dead for `mourn_days`.

**Tests:** `tests/reference/tests/customs.rs`.

**Rationale.** A town is more than its laws. What is done and not done there is what makes one town unlike the next, and gives
people something to be shocked at that no head would judge. But whoever sees a wrong done to someone else does not take up
the quarrel: when they did, one blow at a gathering had half a town at each other's throats within days.

---

## A-135 — Customs that change (2026-12)

**Edits:**
- Vol. III Ch. 6 (*Transmission*)
- `worlds/ashford.world`: `[rules.passing]`

**Change.** What one learns was done changes what one holds of it (`learn_percent`), by how bad or good it was, and how fond one is
of whoever did it. Daily, the grown come nearer to what their town holds (`settle_per_thousand`), children to what their parents
do (`upbringing_per_thousand`), and all of it fades (`fade_per_day`). What `common_percent` of the grown hold to is a custom of the
town (`culture.custom`): it takes hold, and dies out.

**Tests:** `tests/reference/tests/passing.rs`.

**Rationale.** Customs nobody could change would be the world's and not its people's. What happened in a town should be what makes
it what it is.

---

## A-136 — A name in the town (2026-12)

**Edits:**
- Vol. III Ch. 6 (*Custom*); Vol. II Ch. 4 (a name); Vol. V Ch. 9 §9.3 (*What is not done*)
- `worlds/ashford.world`: `[rules.names]`, `[rules.renown]`, `[rules.watched]`

**Change.** Once a day a town makes up its mind about people (`culture.name`), by the deeds that at least `known_percent` of its grown
people have tales of, leaving out what anyone says of themself. More of the same counts at once. Otherwise it fades
(`fade_per_day`), and sooner with something to be said the other way, till it is lived down. People come round to thinking of
someone as their name says (`respect_percent`), believe them by it (`trust_percent`), and watch the ill-famed (`theft_percent`).

**Tests:** `tests/reference/tests/names.rs`.

**Rationale.** Everybody had an opinion, and a town had none. A name is what one meets in people one has never met.

---

## A-137 — What exile makes of people (2026-12)

**Edits:**
- Vol. V Ch. 9 §9.3 (*What exile makes of one*)
- `worlds/ashford.world`: `[rules.nursed]`

**Change.** Being cast out no longer embitters everyone. Each takes it by whether they know that they wronged someone, and by their
honour and compassion (`mind.exiled`): humbled, bitter, or hardened; and is changed by it accordingly. The humbled nurse their
guilt, and the bitter their anger with whoever cast them out (`[rules.nursed]`). Nobody mellows while they are cast out.

**Tests:** `tests/reference/tests/road.rs` (how each takes it; what is nursed; nobody is themself again).

**Rationale.** Exile is the making of some people and the ruin of others. Which it is should depend on who they are, and on whether
they had it coming.

---

## A-138 — A new start (2026-12)

**Edits:**
- Vol. III Ch. 9; Vol. II Ch. 4 (what one owns up to); Vol. V Ch. 9 §9.3 (*What exile makes of one*)
- `worlds/ashford.world`: `name_above` in `[rules.strangers]`

**Change.** To have been cast out of a town is an ill name in the next, if enough people there hear of it from someone else.
A town does not take in a stranger whose name there is worse than `name_above`, till they have lived it down. The honest and the
humbled say so themselves, and are thought the better of for it; the rest say nothing.

**Tests:** `tests/reference/tests/road.rs` (owning up; beginning again; one's name following one).

**Rationale.** Beginning again should be possible, and should be something that can be found out.

---

## A-139 — Coming back (2026-12)

**Edits:**
- Vol. III Ch. 9; Vol. II Ch. 4 (being let back); Vol. V Ch. 9 §9.3 (*What exile makes of one*)
- `worlds/ashford.world`: `[rules.returning]`

**Change.** Whoever is let back is told so (`info.self.let_back`), and is of the town again only when they have come, and been taken
in as any stranger is. Before, whoever had no other town was of it again at once, wherever they were. The humbled go back to say
that they are sorry, the bitter for revenge if they are at least `vengeful_above`, and the rest if they belong nowhere else. When
that is done, it is behind them.

**Tests:** `tests/reference/tests/road.rs` (who goes back, and for what; being taken in).

**Rationale.** A sentence that merely ran out left nothing of it. Who comes back, and what for, is where the story is.
