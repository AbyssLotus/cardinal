# Cardinal Architecture Specification
# Volume V
# Reference Architecture
## Chapter 9
# AI Integration

> *The model may speak for the world. It may never speak to it.*

---

# Chapter Overview

Cardinal was conceived alongside large language models, and Volume I drew the line on day one: simulation before narration; the narrator describes committed state and never creates it.

This chapter is that line as engineering. Three integration points admit AI into the architecture, each with its own wall:

**The narrator** — rendering committed reality as prose.
**The interpreter** — parsing free-form player input into candidate actions.
**Agent minds** — optionally, letting models participate in NPC decisions.

The common law across all three, before the specifics: a model is a *frontend-layer component* (Ch. 1). It consumes the observation plane and submits through the input door like every other consumer (Ch. 6), and it is architecturally incapable — not merely forbidden, *incapable* — of writing a fact. The walls of this chapter are the reason "the AI hallucinated" can never be a sentence about world state.

---

# 9.1 The Narrator

## Position

The narrator subscribes to a *perspective-filtered* observation stream (Ch. 6's entitlement): committed deltas and events, scoped to what the bound perspective could perceive (Vol. II Ch. 4). It renders prose from exactly this feed.

```text
observation plane ──► perception filter ──► narration context ──► model ──► prose
     (committed)        (entitlement,          (curated,            │
                         Vol. II Ch. 4)         bounded)            ▼
                                                              player's screen
                                                          (and NOWHERE else)
```

The output arrow terminates at presentation. Prose is never parsed back into state, never cached as fact, never consulted by any system. The narrator could claim the moon is cheese; the moon's facts would not notice.

## Grounding Discipline

Hallucination cannot corrupt the world, but it can corrupt the *account* of it — so the reference design grounds hard:

- **Context is committed state only.** The narration context contains the perception-filtered deltas, relevant standing facts, and vocabulary (Vol. IV Ch. 1) — assembled deterministically. No prior prose is authoritative context (style memory is fine; *fact* memory comes from the world each time).
- **The rules ride in the system prompt.** The narrator's charter — describe, never invent; perception limits; the world's vocabulary and tone — is the cached system prompt (the current engine's pattern, validated in production).
- **Contradiction is a rendering bug.** Tooling may lint prose against the context (names, numbers, deaths). A narrator that says the dead man spoke has a defect *in the frontend* — filed, fixed, and never load-bearing, because nothing downstream consumed it.

## Degradation Is a Contract

The current engine's hardest-won pattern, canonized: **the narrator must fail closed to a deterministic renderer.** Missing package, missing credentials, timeout, refusal, malformed output — any failure drops the session to the plain template narrator, permanently for that session, without a simulation hiccup. The simulation loop *never* awaits a model on its critical path; narration is asynchronous to the tick, and a world must run headless forever (every soak of Chapter 8 does exactly that). LLM output is never a dependency of state computation — Volume I's rule, now with a failure-mode specification.

*As built (Amendment A-56).* The plain renderer is a table of sentences, one for each kind of event: a fact, and the cause it changed for. The names in them are the world's own (`[names]`, `[pieces]`, `[name_lists]`), which no system reads and no fact holds.

---

# 9.2 The Interpreter

Free-form input ("I shove the table over and dive behind it") must become the pipeline's INTERPRET output: typed candidate actions.

```text
player text ──► model ──► candidate Action(s) ──► VALIDATE (Vol. II pipeline)
                              (typed, schema-      │
                               checked, from the   ├─ valid   → COST → …
                               engine's action     └─ invalid → refused, narrated
                               vocabulary)
```

The wall here has a precise location: **the model proposes candidates; VALIDATE decides.** The interpreter's model may misread wildly — propose shoving a table that does not exist — and validation refuses it against committed state exactly as it would refuse a typo'd CLI command. The model holds no authority; it is a parser with better manners. Consequences:

- The action schema is the contract: interpreter output is schema-checked *before* validation even sees it; free text never reaches the simulation.
- Ambiguity resolves by asking, not guessing: multiple plausible candidates go back to the player as a clarification, because the interpreter deciding "what you really meant" is authority leaking toward the model.
- The deterministic command grammar (the CLI's verbs) remains first-class forever — the interpreter is sugar over the same door, and headless operation uses the grammar alone.

---

# 9.3 Agent Minds

May a model decide what an NPC does? The architecture's answer: yes, in exactly one seat, under exactly one condition.

**The seat.** Decision systems consume beliefs and produce intended actions (Vol. III passim; Vol. II Ch. 4's pipeline). A model may serve as a decision *policy*: belief-state in, intended action out — subject to the same walls as the player's interpreter (typed candidates, VALIDATE decides, perception-bounded context only — an LLM-backed mind sees its *beliefs*, never reality; omniscient AI is one context-assembly bug away, and the entitlement filter is the guard).

**The condition.** Determinism (Ch. 4) does not bend. A sampled model is a nondeterminism door, so an LLM-in-the-loop mind must either (a) be *recorded*: its outputs captured as inputs in the chronicle, making replay exact (the model is then formally an input source, like a player — which is the honest description); or (b) run in study/companion contexts explicitly outside the deterministic guarantee, never in reference worlds or tested saves. There is no third mode; "mostly deterministic" is Chapter 4's tolerated flake wearing a mind.

**The reference mind, as built** *(Amendment A-9)*.
- **What it sees.** A mind reads its beliefs and its own commitments, never reality (Appendix A,
  Ruling 14).
- **When it thinks.** On a cadence the world declares, staggered by mind.
- **How it chooses.** It weighs each place it knows: the warmth it remembers there against the
  cold it feels, trusted less the older the memory; the routine the world gives it for the hour;
  and the cost of the way it believes leads there. It keeps its choice unless something clearly
  better appears.
- **How it acts.** By the intents a player would use. When the way it believed open proves shut,
  it walks to the opening and opens it.
- **What it leaves behind.** A trace of what it chose, why, and how strongly.

**Direction** *(Amendment A-14)*. Every organism may have a mind, and every mind acts on its own unless it is *directed*: bound to an outside controller — a player, a recorded model, a test — whose commands arrive as intents through the input door. While directed, the entity's own mind stands aside. It still perceives, its body still needs and tires, and the world still judges every act. A direction is taken up the tick after it is given, so a controller and a mind never ask for two things at once. Released, the mind decides for itself again.

**What it lives by** *(Amendments A-16, A-18)*. A mind weighs every pressure on one scale: the cold it feels, the routine of the hour, a longing or craving, hunger, and its work. Hunger sends it to food it believes in; it takes or picks it, and eats. Its work, in the hours its job keeps, sends it to gather what the job needs and bring it to the job's store, or to make what the store lacks at the workplace. Each plan is recomputed from beliefs at every step, so an emptied shelf or a shut door is met by the next thought. *(Amendment A-19.)* When nothing presses, its wants fill the hours: a curious mind goes to see places it knows a way to but has never stood in, and a mind that likes a material picks up what no one owns that is made of it, claims it, and keeps it at home. It never reaches for what it believes is someone else's.

**What it fears** *(Amendment A-57)*. A mind feels a fire's heat on its body, and knows how dangerous it found each place: its smoke, and what burned there with no one keeping it. Heat from one fire it backs away from. A dangerous place it leaves for the nearest that is less so, and it counts the danger of a place against whatever would take it there. How much it bears first is its boldness; how much it minds, its caution. Being hurt wakes a sleeper.

**What it is for** *(Amendment A-58)*. Work is worth more the more restless one is for want of it, by the same doubling as hunger.

**Speaking** *(Amendment A-61)*. In company, a mind says whatever is most worth saying: it asks where there is food, if it is hungry and knows of none; it answers one who asked; it tells the tale that moves it most, once to each, and keeps quiet about its own wrongs; or it passes the time. Speaking is an intent, and does not interrupt what it is doing.

**Company** *(Amendment A-61)*. Lonely, a mind goes to where it last knew someone it is fond of to be, and stays while it has company.

**Looking for food** *(Amendment A-61)*. Hungry, and knowing of nothing to eat, a mind asks whoever is there and waits a little for an answer. Failing that, it goes to look: where it has not looked lately, or where someone it knows may be.

**A way that proves shut** *(Amendment A-61)*. A mind opens each opening on its way in turn. If there is still no way through, it tries another it knows, and if there is none it leaves the place be for some hours.

**How far a way is** *(Amendment A-70)*. Going somewhere costs a choice so much for each opening on the way, and so much for each hour of walking, by where the mind believes the openings and places on the way to lie and by how fast it walks. The walk its own work asks of it is part of the work and counts for nothing, except when it is looking for a post. What it carries that is of no use to it, it sets down; and what lies loose where its work takes from, it gathers before cutting more.

**The way back** *(Amendment A-71)*. Whoever goes through an opening knows, light or dark, that it is there, where it leads, and that it leads back; whoever crosses open ground knows what it lies in, though it never stopped there.

**Cold and hunger** *(Amendment A-73)*. The cold is weighed on the scale of hunger and tiredness: first felt, as hunger first felt is; at the body heat where it does harm, as hunger at its worst. A warmer place is worth the share of that cold it spares a mind. So one who sets out to eat eats, and then gets warm. What a mind has by being where it is, its company or a loved one, it has while it does something there; only leaving gives that up. At a store it looks among what would feed it for what it can pay for, and never at what it cannot eat *(Amendment A-76)*.

**No way there** *(Amendment A-74)*. A mind that finds no way to a place leaves be, for some hours, whatever it believes is there, and turns to what it can reach.

**Grounds for quarrel** *(Amendments A-77 to A-80)*. Not every grievance is a blow or a theft. Whoever is promised something waits for it, and holds it against whoever does not keep their word. Whoever is in love minds the one their beloved loves. The ambitious mind whoever has the place they want. Each is a tale like any other, had by the one who minds, and the last two by nobody else. Every wrong weighs the more, and is resented the longer, for each one remembered from the same person and not paid back; and whoever only pays back is blamed the less *(Amendment A-127)*.

**Amends and grievances** *(Amendment A-62)*. Guilty enough, a mind goes to whom it wronged: with what it took, if it knows where that is, else to say it is sorry. Angry enough, it goes to have it out with whoever wronged it. The angrier and more vengeful it is, and the less honour holds it back, the sooner it goes to strike them instead: for what was done to it or to someone dear to it, and not for what it has paid back already *(Amendment A-127)*. If whoever it came to speak to cannot hear it — asleep, or a beast, or gone from there — it lets the matter rest for a while *(Amendment A-69)*.

**What comes of a quarrel** *(Amendments A-81 to A-93)*. A mind gives its word only for what it knows how to do, and keeps it by how honourable it is. Angry enough, it insults whom it is angry with, which eases it and angers them. Whoever is fond of both speaks up for one to the other. A grave wrong is held against the family of whoever did it. Having struck back, a mind leaves it at that for a while; and it does not blame whoever strikes someone it is angry with itself. Whoever is struck is afraid of whoever struck them, and everyone of a killer, and keeps out of their way unless they are the angrier *(Amendment A-87)*. And good done to one's enemy is held against whoever did it *(Amendment A-88)*. The grasping begrudge a neighbour who has many times what they have *(Amendment A-90)*. Whoever cares for power and little for others threatens instead of insulting, and whom one fears one does as one is told by *(Amendment A-91)*. Those with little honour lay what others did on whom they hate, and are believed less once caught at it *(Amendment A-92)*. Whoever turns out not to have done it is forgiven *(Amendment A-93)*.

**Gatherings** *(Amendment A-133)*. When one's town comes together, one goes for the company, as far as one likes any, and for
whom it is about, as far as one is fond of them, or grieves. One's own is not to be missed. Whoever is ashamed would sooner not be
seen, and nobody goes to see someone they are angry with made much of. What it is not worth enough to bother for, one stays in
from. One stays as long as it lasts, unless something matters more.

**What is not done** *(Amendment A-134)*. What a mind holds of a deed, there and then, weighs on it before it strikes, takes,
insults, threatens, courts or makes merry: held strongly enough, it is not done at all. And whoever holds that it does one
credit to feed a guest goes further to feed one. Whoever knows that the town thinks them a thief finds it the harder to steal,
since people watch them *(Amendment A-136)*.

**Exile** *(Amendment A-95)*. Whoever is cast out of a town knows it, is told of another, and goes there. The old town has no more hold on it but by hunger, danger or revenge.

**What exile makes of one** *(Amendments A-137 to A-139)*. Whoever is cast out makes something of it (`mind.exiled`). Whoever
knows that they wronged someone, and has a conscience, is humbled: more honourable and kinder for it, and sorry for a long
time. Whoever knows it, and has little conscience, is bitter if they are vengeful, and otherwise hardened: colder, bolder, and
less honest. And whoever did nothing that they know of is bitter, however good they are. The bitter hold it against whoever cast
them out for a long time. None of them is themself again while they are still cast out.
In a new town, the honest and the humbled say that they were cast out of the last, and the rest keep it to themselves. When they
may go home, the humbled go, though they live elsewhere by then, till they have said that they are sorry; the bitter go for
revenge, if they are the sort, and never otherwise; and the rest go only if they have come to belong nowhere else. Then it is
behind them.

**Schemes** *(Amendments A-96 to A-98)*. Some things are said to get something by them. Whoever wants things and power, and cares little for others or for honour, demands money of someone it is alone with; and whoever is afraid enough pays. Whoever has little honour makes up a wrong by someone it hates, which holds until it is told to those it is about. And whoever is against the head of its town, out of anger or ambition, asks its friends to help be rid of them; those it asks join, or do not, or give it away.

**Those in power** *(Amendments A-128 to A-132)*. A mind stands to the head of its town by more than how angry it is today: by whom it likes, respects and is thankful to, by how used to them it is, and by a grudge for what it never got over, which keeps for as long as it is afraid to show it. When someone rises against the head, it stands with whom it would sooner have, is bolder for each who is there already, and stays at home if it is afraid or does not care enough. Heads would stay heads, each in their own way: the cruel by threats, the crooked by favours, the good by putting right what people have against them, and most by putting things off and blaming someone else. Against a rising that is winning, those with little nerve give way, those with some give the rest a say, and the proud see it through. And whoever takes a town by force makes of it what someone like them would.

**Going to someone** *(Amendment A-100)*. Whoever goes to strike someone, to have something out with them, to say sorry or to bring them something goes to where it believes they are. If it neither sees nor hears them there, it lets them be for a while. And however much it wants to be avenged, it wants it no more than the starving want food.

**Bearing up** *(Amendments A-101 to A-104)*. Low in its mood, a mind has less heart for whatever can wait, is sooner short with people, and does less for them. Grieving, it goes to sit with the dead once a day. It has a kind word for a friend who seems low, and goes to them if they are not by. Proud, it is glad to tell of the good it did, slow to say it is sorry, and hungrier before it will ask for food.

**Opinions** *(Amendments A-105 to A-107)*. A mind does more for whom it respects, and is slower to be drawn into a plot against them. Ashamed, it keeps from company and has less to say, is the more anxious to make amends, and is nearer to laying what it did on someone else.

**Secrets** *(Amendment A-108)*. A mind keeps quiet about a wrong done by someone it is fonder of than of whoever it was done to. What it did itself, it may own up to in confidence, to a friend, with nobody else by, and it weighs the less on it. Whoever is told keeps it, unless honour means little to them or they are angry with whoever told them. The ruthless, asking for money, hold over people what they know of them; whoever cares for their name pays to have it kept quiet, and what is not paid for is told.

**Courting** *(Amendments A-109 to A-111)*. A mind tells whom it is fondest of, if that is fond enough, when they are alone, the bold sooner than the timid. Whoever is told will have them or will not, and will not if there is someone they would leave them for. What is over is not soon begun again. Lovers are sweet to each other now and then, and marry in time. Whoever comes to be much fonder of another says that it is over, if honour matters to them; and otherwise may keep both, and be careful of who is by. One leaves whom one is angrier with than fond of, and is slower to leave whom one has married.

**Nursing** *(Amendment A-115)*. Whoever is ill feels tired with it, and takes to their bed. Whoever sees that someone they are fond of is ill goes to them every few hours to look after them, the kind and the compassionate sooner than others. Illness keeps one in bed, until one is hungry enough: then one gets up to eat (Amendment A-121).

**Children's minds** *(Amendments A-117 to A-119)*. A child takes after its parents, with something of its own, and decides for itself once it can walk. Nobody goes after a child, threatens one, or draws one into a plot; and nobody comes to love, in that way, whom they knew as a child. Whoever a little one belongs to, or is as fond of it, sees to it every few hours, and lets less and less else come first, the longer it has been.

**Traits** *(Amendment A-122)*. A world calls people brave, forgetful, sticklers, pushovers. Each is a name for a way some dials lie, and nothing is kept of it but the dials; so one is called that for as long as one is like that.

**What traits do** *(Amendment A-123)*. A temper flares and is soon over; the unforgiving do not let go; the forgetful lose track of what others did, and of what they said they would do; a pushover cannot say no, to a favour or to a threat; a stickler minds a rule being broken, whoever broke it and whoever it hurt; a gossip cannot keep a thing to themself; and some lie, and some believe anyone. Whoever is ordinary in all of it is as they would be without it.

**Marked by it** *(Amendments A-112, A-126)*. What a mind lives through moves its dials, and so does what it does often. What moves nothing again wears off, a little at a time. To be struck makes one less bold; to be left or deceived, slower to love; to be cast out, bitter; to have killed, harder; and a kindness when one was low makes one kinder. What it was before is remembered with it, and it comes to be only so far from that.

**What one wants of one's life** *(Amendments A-113, A-114)*. A mind that is driven enough wants one thing for years: to lead its town, a trade, riches, a family, or to live somewhere else. It wants it the more, the longer it goes without, and what brings it nearer weighs the more. Having it, it is content for a good while. Without it for long enough, it gives up. Whoever longs to be away, and has nobody to stay for, asks the way to another town, and goes.

**Scruples** *(Amendment A-62)*. What a mind believes is another's costs it points to take, by its Honor and Compassion. The desperate may steal food, and those with few scruples what they like. Each time it remembers having taken from someone, taking from them again costs as much more (Amendment A-63).

**Bare, and full** *(Amendment A-62)*. A source found bare is left for a while. Hands too full to take what is wanted put down what they can best spare.

**Doing what one is asked** *(Amendment A-63)*. Whether a mind does what it is asked goes by what it thinks of whoever asked: how kind it is to anyone, how fond of them and grateful to them, less its anger. What it agrees to is a duty for some hours, weighed against its other needs.

**Asking** *(Amendment A-63)*. A mind whose work waits for something asks someone to bring it. Set on revenge, it may ask a close friend's help.

**Kindness** *(Amendment A-63)*. Told that someone is hungry, a mind that is not may bring them something to eat.

**Buying, and going without** *(Amendment A-64)*. A mind knows what it has to spend, and what things cost where it last looked. It buys what it can pay for; what a thing costs weighs the more, the less it has. With nothing, it looks for what is free, asks, or steals, as its scruples allow.

**Enough** *(Amendment A-64)*. A mind goes on eating while another mouthful does it some good, however much it carries.

**Thinking better of it** *(Amendment A-64)*. A mind with no goal that finds itself on its way somewhere stops.

**A post** *(Amendment A-65)*. One with nothing to do, or whose own work leaves them restless, wants a post nobody holds: the more, the poorer they are. They go where it is worked for and ask.

**Company** *(Amendment A-65)*. One who goes looking for somebody and does not find them stops looking there, until they hear of them again.

**Judging** *(Amendment A-67)*. A mind that heads a town goes over the wrongs it has come to believe in, and decides about each person what is to be done. It goes by its beliefs, its temper, and its liking.

**Waiting** *(Amendment A-68)*. Work that lacks something it needs is worth half of work that can be done, and does nothing for restlessness.

**Looking again** *(Amendment A-68)*. What a mind last saw bare, a field or the shelf its work takes from, is worth another look once that memory is trusted less than half. What it gave up on, it tries again on the same terms. Otherwise one bad day would settle a matter for good.

**Being with someone** *(Amendment A-68)*. A mind is with someone only while it can see or hear them. One that goes to look for a loved one and finds nobody there lets it rest until it learns more, or that memory too has faded.

**Sleep** *(Amendments A-18, A-40)*. In the world's sleeping hours, a mind with nothing better to do lies down once it is at all tired. Lying down, its eyes are shut, and it learns nothing new by sight. Until the hours end, only what presses gets it up: the cold, hunger, a longing or craving, a routine, or its work. A want or curiosity does not, even one it already knows of, and first light does not. Once the hours are over, it gets up when rested, or for anything worth more than staying put.

**The default.** Utility-based deterministic decision systems (the current engine's agents) remain the reference for the population at large — cheap, testable, tunable by rules. Model-backed minds are a *garnish for depth* (a named character's dialogue-driven choices, recorded as inputs), not the crowd's machinery. A thousand LLM wolves is a cost model and a replay problem; one LLM chancellor, recorded, is a feature.

---

# Designer Note
## The Stochastic Guest in the Deterministic House

The tension this chapter manages is real and permanent: Cardinal's value *is* its lawfulness — replay, audit, conservation, proof — and language models are magnificent, unlawful guests. The resolution is neither exclusion nor surrender. It is *doors*.

Every admitted integration sits at a door the architecture already had: the narrator at the observation plane's exit (speaking *about* the world), the interpreter and the recorded mind at the input door (speaking *as a participant*, validated like one). Notice what is absent: any door into the middle. No model in a system's evaluation. No model in resolution. No prose consulted by a rule. The tick pipeline contains zero stochastic components, and every chapter of this volume conspired to keep it that way.

Hold the doors, and the guest is transformative: worlds narrated with genuine literary texture, players speaking naturally, a chancellor who converses. Lose one door — one system that "just asks the model when uncertain" — and five volumes of law dissolve into vibes. The house rule is short: *models at the doors, never in the walls.*

---

# 9.4 Common Queries

- What context, exactly, produced this narration? (grounding audit)
- What candidates did the interpreter propose for this input, and what did VALIDATE rule?
- Which agent decisions this session were model-backed, and where are they recorded?
- What is the narrator's current mode (model / degraded), and what tripped degradation?
- What did model integration cost this session (calls, latency, tokens), per seat?
- Does this save replay identically with all recorded model outputs? (Ch. 4 gate)

---

# 9.5 Engineering Invariants

Every implementation SHALL preserve these rules.

1. Models are frontend-layer components; no model call exists in kernel, domains, or services.
2. The tick's critical path never awaits any model; headless operation is complete and permanent.
3. Narration consumes perspective-filtered committed state and terminates at presentation.
4. Prose is never parsed into, cached as, or consulted as world state.
5. Narrator failure degrades closed to the deterministic renderer, per session, without simulation impact.
6. Interpreter output is schema-typed candidates; VALIDATE holds sole authority.
7. Ambiguous interpretation returns clarification; models never resolve intent by fiat.
8. Model-backed agent minds see belief state only, bounded by entitlement.
9. In deterministic contexts, model outputs are recorded inputs in the chronicle; otherwise the context is explicitly non-reference.
10. The deterministic grammar and utility agents remain complete without any model present.

---

# 9.6 Anti-Patterns

### The Oracle System

A domain system that consults a model mid-evaluation ("ask the LLM if the treaty seems fair"). This is the one absolute taboo: a stochastic call inside the tick voids determinism, hermeticity, and audit in a single line.

### Narration Feedback

Parsing the narrator's flourishes into facts ("it said the tavern was crowded — spawn patrons"). The arrow terminates at the screen. A world listening to its own storyteller is Volume I's first directive, inverted.

### The Omniscient Familiar

Assembling agent-mind context from reality instead of beliefs "because the filter is expensive." Vol. III Ch. 4's omniscient-AI mistake returns wearing a transformer; the entitlement filter is not optional garnish.

### Await-the-Muse

Blocking the tick on narration for output quality. The world does not wait for its chronicler; buffer, degrade, or drop — the simulation's cadence belongs to the simulation.

### Unrecorded Genius

Model-backed decisions in worlds that claim replay. Every unrecorded sample is a fork in history that no bisection can find; record at the door or stay outside reference worlds.

---

# 9.7 Future Evolution

Future versions may explore:

- local models for interpretation and degraded-mode narration
- style memory systems (voice consistency without fact authority)
- model-assisted authoring at build time (content suggestion into the validated pipeline — a *tool* seat, offline, outside this chapter's runtime walls)
- recorded-mind libraries: shareable, replayable character performances

New seats will be proposed. Each gets the same two questions: *which door*, and *what wall* — and any seat that cannot answer both stays outside.

---

## Preparing for the Final Chapter

The house is built, instrumented, and guarded. What remains is how it grows old well:

**Extension and Evolution** — plugins, the performance philosophy, and the roadmap discipline that lets Cardinal outlive every choice this volume made.

---

# END OF CHAPTER 9
