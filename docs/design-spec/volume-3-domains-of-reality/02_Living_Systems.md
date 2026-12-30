# Cardinal Architecture Specification
# Volume III
# Domains of Reality
## Chapter 2
# Living Systems

> *Life is not a property an entity has. It is a process an entity sustains.*

---

# Chapter Overview

Physical Reality established the stage: space, materials, environment, and constraint.

Living Systems introduces the first inhabitants.

This domain is responsible for organisms — entities that maintain themselves against decay, consume resources, grow, reproduce, adapt, and die.

Everything that distinguishes a forest from a rock formation originates here.

Yet the domain is deliberately narrower than "everything alive does."

Living Systems governs the *biology* of individual organisms.

It does not govern their thoughts, their societies, or the population-level patterns that emerge when many organisms share a world. Those belong to Knowledge, Society, and Ecology respectively.

The boundary is simple to state:

Living Systems owns what happens **inside** an organism.

Other domains own what happens **between** them.

---

# 2.1 Purpose

The purpose of Living Systems is to define what it means for an entity to be alive.

Within Cardinal, life is not a boolean.

Life is the continuous satisfaction of maintenance requirements.

An organism persists only while it acquires energy, avoids lethal conditions, and repairs accumulated damage. When maintenance fails, the organism dies — not because a rule says so, but because the state that constituted "being alive" can no longer be sustained.

This framing produces a crucial architectural property:

Death is never a special event handcrafted by gameplay.

Death is the terminal state of a failed process.

Starvation, exposure, disease, injury, and age are all the same phenomenon viewed through different facts.

---

# 2.2 Responsibilities

Living Systems owns:

- Organism identity and lifecycle stage
- Vital state (health, energy, hydration, respiration)
- Needs and their decay rates
- Metabolism — the conversion of consumed matter into maintained state
- Growth and development
- Reproduction and inheritance
- Senescence and natural death
- Disease, injury, and recovery
- Sensory capability (what an organism *can* perceive, not what it knows). The first is **sight range** *(Amendment A-8)*: how far an organism's eyes reach, declared per organism by the world.
- Physical capability (strength, speed, stamina as biological facts)

Every one of these is a fact attached to an entity, owned by this domain, and consumed by others.

---

# 2.3 Non-Responsibilities

Living Systems deliberately does not own:

- **Decisions.** Choosing to eat is a decision system consuming hunger. Hunger itself is biology.
- **Knowledge and memory.** An organism's beliefs belong to the information architecture (Volume II, Chapter 4).
- **Populations.** Herd dynamics, predation pressure, and carrying capacity belong to Ecology.
- **Value.** A cow is biomass here. It is wealth in the Economy domain.
- **Social bonds.** A pack, family, or tribe is a relationship structure owned by Society.
- **Environmental conditions.** The organism experiences cold; Physical Reality owns the temperature.

An organism in Cardinal is therefore a *meeting point* of domains, not the property of any single one.

---

# 2.4 Canonical Concepts

## Organism

An entity possessing metabolic state.

Nothing more is required.

A bacterium, an oak, a wolf, and a dragon are all organisms — differing only in the facts attached to them and the rates at which those facts change.

## Needs

A need is a fact that decays over time and must be restored through interaction with the world.

```text
Hunger = 0.62      (rises until eating)
Hydration = 0.81   (falls until drinking)
Fatigue = 0.34     (rises until resting)
Warmth = 0.90      (tracks environment)
```

Needs are measurements, never behaviors.

A system elsewhere may translate a critical need into a goal. Living Systems only guarantees that the need exists, decays deterministically, and responds to satisfaction.

*Amendment A-10.* The first needs beyond warmth:

- **Fatigue** rises while an organism is awake and falls while it rests, each at a rate the world declares. **Resting** is an intent any decider may propose. Living Systems carries it out only for a body that is still; a body in motion is not resting, whatever it was asked.
- **Health** is the continuous measure of being alive. It falls under harm and recovers slowly when nothing harms it. The first harms:
  - cold: body heat below a line the world declares, per degree and hour;
  - falls: each fall Physical Reality reports, per metre beyond a safe drop.

  Each harm is applied here, by the owner, from facts others report (Appendix A, Ruling 9).
- **Hunger** *(Amendment A-16)*.
  - Hunger rises at a rate the world declares.
  - Eating lowers it by the food's nutrition, a material property.
  - Past a line the world declares it is starvation, and harms health.
  - Like every need, it is a measurement. Finding food is a mind's business, and picking or
    taking it is Physical Reality's.
  - Hunger and fatigue are *levels* (Amendment A-20). Each is stored as where it stood, how fast
    it moves, and since when, and written only when that changes: a meal, lying down, getting up,
    death.
- **Needs that arise** *(Amendment A-11)*. Some needs are not there from the start. They come into being from what happens, and each is *about* something: Gwen's longing for Finn, Bob's craving for poppy. A world declares the **kinds** of such need, built from mechanisms the engine knows. Each kind sets:
  - **what makes it arise:** a bond to someone (Society's), or a dependence on something (A-13);
  - **what meets it:** that someone's presence (in the same place, or in view), or a dose of that something;
  - **its rates:** how fast it grows while unmet, how fast it eases while met, and how much health it costs at its height.

  A need of an arisen kind ends when what made it arise is gone.
- **Dependence** *(Amendment A-13)*. Taking in a substance builds dependence on it, by as much as the substance is habit-forming (a property of the material, never its name). Dependence fades a little each day without it.
- **Restlessness** *(Amendment A-58)*. Whoever holds a post, or ever has, grows restless away from its work and settles at it. It is a level, as hunger is (A-20).
- **Feelings** *(Amendment A-60)*. What people do moves those who come to believe it: anger at whoever did wrong, gratitude to whoever did good, guilt over whom one wronged, pride in the good one did, grief for the dead one was fond of. Each is a level that fades. They follow belief, not truth: one can be angry at the innocent.
- **Loneliness** *(Amendment A-61)* grows by the day without a word from anyone, and eases for a while after each time one is spoken with.
- **Warmth** is kept by clothes, or a coat *(Amendment A-66)*. The colder the air, the more one wears, and the more slowly one takes its temperature. Wind and wet get through.
- **Feelings settle against each other** *(Amendment A-62)*. Good done to one by someone one is angry with eases the anger before it earns thanks. Good one does to someone one wronged eases the guilt before it is anything to be proud of. Wrong done back is so far quits.
- **Moods** *(Amendments A-101, A-103, A-104)*. What one feels, and what one goes without, leaves a mood behind it, which is about nobody. It moves slowly, so that one bad day hardly shows in it and a bad month does. A kind word from someone one is fond of takes some of one's grief away. The proud are the angrier at a slight, and it brings them down.
- **Longing for a life** *(Amendment A-113)*. To go without what one wants of one's life lowers one's mood a little more each month, and to have it at last raises it for as long.
- **Shame** *(Amendment A-107)*. Guilt is for what one did, and shame for its being known. It comes of being reproached, sentenced, or caught in a lie; it is the greater the more people are by, and the more one's honour and one's name are to one; and whoever feels no guilt feels none. To say one is sorry takes most of it away.
- **Let down** *(Amendment A-106)*. One is slow to blame a friend for a blow. A lie, a broken word, a plot, or a confidence told, one blames them for the more, for having relied on them.
- **Heartbreak** *(Amendment A-111)*. To be turned down, left, or deceived by someone is to grieve for them, by how fond of them one was, though nobody has died.
- **Illness** *(Amendment A-115)*. It comes of itself now and then, and from whoever has it to whoever is where they are. It gets worse for some days, as bad as it will, and then better: sooner for whoever rests, and sooner again, and never as bad, for whoever is looked after. The worst of it kills. One does not catch it again for a while.
- **Old wounds** *(Amendment A-116)*. What brings someone near to death leaves them something less than whole. How much of the strength and pace they were made with a person has is their *vigour*: old wounds take some of it for good, and illness for as long as it lasts.
- **Ages** *(Amendment A-117)*. People are of an age. The little cannot walk, and children grow stronger and quicker until they are grown. The old grow weaker, and the older they are, the likelier they are to die of it on any day.
- **Birth** *(Amendment A-118)*. Of a married couple, one of whom can bear children and one of whom cannot, the one who can may come to expect a child, slower for it as its time comes. It is born at home, if there is any choice in it, and begins with something of both.
- **Feeding the little** *(Amendment A-119)*. A child too young to walk eats what whoever looks after it gives it, out of what they have eaten themselves.
  - **Craving.** A kind of need that arises from dependence comes into being once dependence passes the kind's line. It grows faster the deeper the dependence. Each dose eases it by the kind's measure. It ends when dependence falls back below the line.
  - **Withdrawal.** Unmet, the craving harms as its kind declares. Nothing in the engine knows "poppy" or "drink"; it knows potency, habit, and dose.
- **Death** is health reaching zero: an event in the chronicle, with its cause. It is not a flag. From then on the organism's metabolism, fatigue, and healing stop. Its senses go, and the travel it had asked for is cancelled. Its identity and history remain.

## Metabolism

Metabolism is the transformation contract at the center of the domain:

```text
Consumed matter + Current state
        │
        ▼
Energy gained, waste produced, needs restored
```

Every world package defines its own metabolic rules — what counts as food, how efficiently it converts, what happens to the remainder.

The engine only requires that the transformation is deterministic and conservative: matter consumed is matter removed from the world.

## Lifecycle

Organisms move through stages:

```text
Conception → Growth → Maturity → Senescence → Death
```

Stages are thresholds over accumulated state, not scripted transitions.

A world package may define radically different lifecycles — metamorphosis, sporing, division, undeath — while preserving the same architectural shape: stage is derived from facts, and stage changes are events.

## Inheritance

Reproduction produces new organisms whose defining characteristics derive deterministically from their parents plus a seeded variation stream.

This single mechanism, applied over enough generations, is what permits adaptation to emerge without an "evolution system" ever being written.

---

# 2.5 Domain Interactions

## Consumes from Physical Reality

- environmental state (temperature, water, illumination, air)
- material properties of potential food
- containment and shelter
- terrain traversability

## Provides to other domains

- **Ecology:** individual births, deaths, and consumption events that aggregate into population dynamics
- **Economy:** biomass, labor capacity, livestock, and harvestable growth
- **Society:** persons — organisms that other domains layer roles onto
- **Conflict:** health, stamina, and injury as the substrate of combat
- **Physical Reality:** ecological modification (grazing, burrowing, forestation)

The recurring pattern from Chapter 1 repeats:

Living Systems owns the organism.

It does not own what the organism means to anyone else.

---

# Designer Note
## The Deer Does Not Know It Is Prey

A deer in Cardinal has hydration, fatigue, hearing range, and sprint speed.

It does not have a "prey" flag.

Prey is an interpretation made by the wolf's decision system, consuming the wolf's hunger (Living Systems), the wolf's knowledge of the deer's location (Information), and the terrain between them (Physical Reality).

The moment "prey" becomes a stored fact, the simulation stops discovering relationships and starts reciting them.

---

# 2.6 Common Queries

Living Systems must answer questions such as:

- Is this organism alive?
- What does this organism require to remain alive?
- How long can it survive current conditions?
- Can this organism perceive events at this distance?
- What can this organism physically do right now?
- What happens if it consumes this material?
- Is this organism capable of reproduction?
- What did this organism inherit?

Note that every query concerns capability and state.

None concerns intention.

---

# 2.7 Architectural Contracts

1. Vital state is continuous, not categorical. "Wounded" and "starving" are interpretations of numbers, never stored truths.
2. All need decay and restoration is deterministic and rate-based, with rates defined by the world package.
3. Consumption is conservative: whatever an organism eats, drinks, or breathes is debited from Physical Reality.
4. Sensory capability defines the *upper bound* of observation. The information pipeline decides what is actually observed.
5. Death is a state transition recorded as an event. The entity's identity and history persist; its metabolic processing stops.
6. Reproduction is a deterministic function of parent state and a seeded stream.
7. No organism receives special engine treatment. A player character is an organism with the same contracts as a sparrow.

---

# 2.8 Engineering Invariants

Every implementation SHALL preserve these rules.

1. Life is maintained state, never a flag.
2. Needs decay deterministically and are restored only through world interaction.
3. Metabolism conserves matter between organism and world.
4. Lifecycle stages derive from state thresholds.
5. Inheritance is deterministic given parents and seed.
6. Sensory limits bound observation but never grant knowledge.
7. Death terminates processing, never identity.
8. Biological facts are owned here and consumed elsewhere.
9. No organism is architecturally privileged.
10. Population-level phenomena are never computed inside this domain.

---

# 2.9 Anti-Patterns

### The Health Bar World

Reducing vitality to a single number that only combat can lower. Organisms should be able to die of thirst, cold, age, and infection through the same architecture that lets them die of wounds.

### Scripted Death

Killing entities by fiat ("the quest requires it") rather than by driving their vital state. If narrative needs a death, narrative should introduce causes.

### The Omniscient Stomach

Letting hunger directly trigger pathfinding to the nearest food. Hunger is biology; finding food requires knowledge; walking there requires Physical Reality. Collapsing the pipeline produces organisms that navigate to food they have never seen.

### Species as Class Hierarchies

Encoding "Wolf extends Predator extends Animal." Species are bundles of facts and rates in the world package. Behavior differences must emerge from different values, not different code.

---

# 2.10 Future Evolution

Future versions of Cardinal may introduce:

- genetics with expressed and recessive traits
- epidemiology and immune memory
- detailed anatomy and locational injury
- microbial simulation and decomposition
- plant physiology (root systems, canopy competition)
- symbiosis and parasitism contracts

Each extension deepens the fidelity of organisms without changing the domain's responsibility:

Living Systems answers what it costs to stay alive.

---

## Preparing for the Next Domain

Organisms consume the world to survive.

The next chapter examines what they consume: **Resources** — the domain that gives raw matter identity, quantity, quality, and renewal, forming the bridge between physical substance and economic value.

---

# END OF CHAPTER 2
