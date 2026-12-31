# Volume II
# Constructing Reality
## Chapter 4
# Information

> *Reality is universal. Information is local.*

---

## Why Information Deserves Its Own Architecture

Reality and information are not the same thing.

Reality describes what is true.

Information describes what an observer believes to be true.

Confusing these concepts is one of the most common mistakes in simulation design. Many games implicitly grant every AI perfect knowledge because they read directly from the world state.

Cardinal deliberately forbids this.

Every intelligent decision is made from information, never from reality itself.

---

## The Information Pipeline

Information always flows in one direction.

```text
Reality
    │
    ▼
Observation
    │
    ▼
Knowledge
    │
    ▼
Memory
    │
    ▼
Belief
    │
    ▼
Decision
    │
    ▼
Action
    │
    ▼
Reality
```

Every intelligent entity participates in this loop.

Systems that bypass it produce omniscient actors.

---

## Observation

Observation is the process of acquiring information from reality.

Observations may be constrained by:

- vision
- hearing
- distance
- weather
- lighting
- obstructions
- technology
- magical rules defined by a world package

Observation is never guaranteed.

Failure to observe does not change reality.

---

## Knowledge

Knowledge is verified information available to an entity.

Examples:

```text
Known Location
Known Identity
Known Ownership
Known Danger
```

Knowledge is local.

Two entities occupying the same world may possess entirely different knowledge.

Knowledge may also expire as the world changes.

---

## Memory

Knowledge becomes memory when it persists beyond immediate observation.

Memory contains historical information.

```text
Saw wolf yesterday.

Merchant charged 5 gold.

Bridge collapsed.
```

Memory does not update automatically.

If the bridge has since been rebuilt, an entity still remembers the collapse until new observations replace or refine that memory.

---

## Belief

Beliefs are interpretations of knowledge and memory.

They are not required to be correct.

Examples:

```text
The king is trustworthy.

The forest is haunted.

The merchant cheats customers.
```

Beliefs influence future decisions.

Reality does not.

---

## Uncertainty

Information should carry confidence where appropriate.

Example:

```text
Bandits Nearby

Confidence: 0.82
```

This allows agents to make decisions under uncertainty rather than binary certainty.

World packages may define additional uncertainty models.

---

## Information Sources

Every piece of information has an origin.

Possible sources include:

- direct observation
- conversation
- documents
- institutions
- inference
- rumors
- dreams
- sensors
- magical effects

Recording provenance enables trust systems to reason about credibility.

---

## Information Decay

Information becomes stale.

Examples:

- enemy locations
- market prices
- weather forecasts
- troop movements

Entities should periodically reduce confidence in aging information unless refreshed.

Decay models are domain-specific but deterministic.

---

## Sharing Information

Information spreads through explicit mechanisms.

Examples:

```text
Conversation

Letter

Town Crier

Trade Network

Religious Institution
```

Information never teleports.

Propagation has cost, delay, and fidelity.

This makes communication infrastructure part of the simulation rather than a scripting convenience.

---

## Misinformation

False information is first-class simulation data.

Reality may state:

```text
King Alive = True
```

A rumor may state:

```text
King Dead
Confidence: 0.61
Source: Traveler
```

Both coexist.

The contradiction exists in information, not in reality.

---

## Decisions

Decision systems consume beliefs, knowledge, and goals.

They do not consume reality directly.

Two entities presented with identical reality but different beliefs should be capable of making different choices.

This enables diplomacy, fear, religion, propaganda, and scientific discovery to emerge from the same architecture.

---

## Information and Reality

Reality never changes because someone believes something.

Information may eventually change reality through action.

This distinction preserves causality.

```text
Reality

↓

Information

↓

Decision

↓

Action

↓

Reality
```

No arrow skips a stage.

---

## The Layer as Built *(Amendment A-8)*

The pipeline above is realised as its own owner of facts, beside the domains and importing none of them:

- **Observation starts from what Physical Reality says is in view.** Physical Reality publishes, for every body with sight, what it could see: what stands within its sight range, along a clear line, in light enough to see by. Perception turns that into observation. Seeing is never computed twice, and the information layer never reimplements walls.
- **A belief is a fact about a pair** (Amendment A-7). Its holder is the believer and its subject is what it is about: `(Erin, belief.place_of, about Bob) = the kitchen`. Its provenance is its pedigree: the tick it was formed, the system that formed it, and how (*seen*, *felt*, *known from the start*, later *told*).
- **Memory is a belief that has stopped being refreshed.** While something is in sight its beliefs are current. When it leaves sight, its beliefs are stamped with the moment it was last seen and then left alone. They are not updated when the world changes behind the observer's back. Confidence is a deterministic function of a belief's age, so it is exact under replay and costs nothing to store.
- **A tale is what a mind believes someone did** *(Amendment A-59)*: who, what, to whom, with what, and when. Each mind that sees a deed judges what it was by what it already believes — whose the thing is — so the same act can be a theft to one and nothing to another. Those who saw it alike share one tale, which is a thing of its own; how sure each is of it, and whom they have it from, is theirs. What does not concern one is forgotten sooner. A tale no one believes is gone. What others only said to each other is forgotten within days *(Amendment A-94)*. A tale may be of what nobody did *(Amendment A-97)*: made up, it is believed as any other until it is told to one of those it is about, who knows better.
- **What is said is believed as far as the speaker is** *(Amendment A-61)*. Whoever is awake and near enough hears what is said. A tale is believed by how sure the teller is and how far the listener trusts them, and the more for being heard twice. Now and then a listener hears whom they were ready to blame, and that is another tale, which remembers the one it came of; but only of what is news to them, and what was got wrong once is passed on as it is *(Amendment A-127)*. Told where a thing is, a mind learns what the teller believes of it and of the way there, unless it knows better itself.
- **Some words are deeds** *(Amendment A-62)*. A reproach, an apology and thanks are each about a tale, and whoever hears one has a tale of it. A death is laid on whoever one knows to have struck the dead last before it.
- **How others seem** *(Amendment A-101)*. Whoever has someone near enough to talk to sees how they are bearing up, and remembers it for a while. It is how they seemed then, and not how they are.
- **Respect** *(Amendment A-105)*. What a mind makes of the kind of person someone is goes by what it believes they have done, to anyone, and by what it minds itself: to one, a theft is worse than a blow. So two who know the same of someone may think quite differently of them. It is not fondness: one may respect whom one dislikes. It fades, with nothing new to go by.
- **Trust** *(Amendment A-106)*. What a mind makes of someone's word goes by how they have kept it. A word kept is remembered as well as one broken. Whom one trusts, one believes the more.
- **Impressions** *(Amendment A-125)*. What someone is like nobody can see. A mind goes by what it believes they did, and takes them for kind, or hot-tempered, or a liar, by that; wrongly, if the tale was false, or the day a bad one. It fades, if nothing bears it out.
- **In confidence** *(Amendment A-108)*. Whoever is told something in confidence knows that they were, and whoever told it knows whom they told. Hearing it again from someone who was not there, they know who must have talked.
- **Being called together** *(Amendment A-133)*. That their town is gathered, what for and where, all its people know at once.
  Whoever does not know the way there is told it, as far as those of the town know it between them.
- **What it was done amid** *(Amendment A-134)*. A tale carries what a deed was done amid: a gathering, mourning, to a guest,
  among kin. That stays as it was, whoever is said to have done it.
- **A name** *(Amendment A-136)*. Everyone of a town knows what is said of its people there, themselves too. With nothing better
  to go by, one comes round to thinking of someone as everybody does, and believes them the more or the less for it.
- **What one owns up to** *(Amendment A-138)*. Whoever tells of themself that they were cast out of a town is thought the better
  of by whoever they tell. From anyone else, it is an ill name.
- **Being let back** *(Amendment A-139)*. Whoever was cast out is told when they may go home.
- **Taking sides** *(Amendments A-130, A-131)*. That someone has risen against the head of a town, all of its people know at once; who stood with whom is known to those it concerns, and told from there. A head may hear someone out, or tell them that it was all somebody else's doing: whoever believes it is less angry with the one, and more with the other.
- **Finding out** *(Amendment A-111)*. Whoever learns that the one they are bound to has courted another knows what that is to them, whether they saw it or were told. Nobody need tell them more than what was seen.
- **What is asked is heard, not obeyed** *(Amendment A-63)*. To ask is an intent anyone may use, a player too. Whoever is asked answers, and does it or not, as they decide.
- **The dead are no company** *(Amendment A-63)*: no one grows fonder of a body.
- **Fondness sours with anger and warms with gratitude** *(Amendment A-62)*: angry with someone, one cools toward them, seen or not.
- **Oneself is perceived too.** Where one stands, how warm it is there, how cold one's body is, whether one's way was blocked: these reach a mind as beliefs written by perception, never as reads of reality.
- **Starting knowledge is package data.** What each mind knows at the first tick is declared, not inferred.
- **Absence can be seen** *(Amendment A-11)*. Standing in a place lit well enough to see by, a mind that believes some person or movable thing is there, and cannot see it, concludes it is not, and lets the belief go. *(Amendment A-40)* Only in a place it takes in whole, as Physical Reality says: lit, all of it in sight, nothing in it to hide behind, and the view taken there, not on the way in. Round the corner of a house, not seeing a thing says nothing.
- **Fondness is an opinion** *(Amendment A-11; Appendix A, Ruling 2)*. How fond one mind is of another is information, its own and one-way. It grows while the other is in sight, faster the more compatible their temperaments are, and never past how compatible they are. It fades while they are apart.
- **A sleeper sees nothing** *(Amendment A-40)*. Its eyes are shut, so Physical Reality reports nothing in its view but what it holds. Everything it saw becomes memory, stamped with the moment it lay down. It does not see its own place, so it concludes nothing about what has gone from it. It still feels its body and the air, and knows what is in its hand.

- **Forgetting** *(Amendment A-54)*. A mind lets go of a thing it has not seen for as long as the world
  says, of one it last saw going by in someone's hand, and of one whose whereabouts it no longer has
  any idea of. It keeps its map of the world, what it knew from the start, what is its own, and whom it
  is fond of. It judges by its own beliefs, not by whether the thing still exists. So does it let go of
  what it gave up on, once it has slept on it, and a head of what they judged and no longer remember
  *(Amendment A-86)*.

## Engineering Invariants

Every implementation SHALL preserve these rules.

1. Reality and information are separate architectural layers.
2. Observation reads reality but never modifies it.
3. Knowledge belongs to individual observers.
4. Memory is historical and may become outdated.
5. Beliefs may be incorrect.
6. Decisions operate on information, not reality.
7. Every information source records provenance.
8. Information propagates through explicit mechanisms.
9. Uncertainty is represented explicitly where appropriate.
10. Information cannot alter reality except through actions.

---

## Common Implementation Mistakes

### Omniscient AI

Allowing decision systems to query world state directly eliminates exploration, deception, and uncertainty.

### Shared Knowledge

Global knowledge stores remove individuality and invalidate local reasoning.

### Perfect Communication

Instant information transfer destroys logistics, reconnaissance, and institutional importance.

### Mixing Beliefs with Facts

Never overwrite reality because enough entities believe something.

Beliefs influence behavior.

Facts define reality.

---

## Future Considerations

Future versions of Cardinal may support:

- probabilistic reasoning
- trust networks
- institutional knowledge
- language translation layers
- collective memory
- scientific models
- misinformation campaigns

Each extends the information architecture without changing its fundamental contract:

Reality is singular.

Information is personal.
