# Project Cardinal

A persistent world simulation engine. Reality is authoritative, simulation precedes
narration, and narrative emerges from system interaction — the narrator only describes
state the simulation has already computed and committed.

**The specification comes first.** Cardinal is built against the five-volume
[Cardinal Architecture Specification](docs/design-spec/README.md):

| Volume | Question it answers |
|---|---|
| [I — First Principles](docs/design-spec/volume-1-first-principles/README.md) | Why does Cardinal exist, and what may never be violated? |
| [II — Constructing Reality](docs/design-spec/volume-2-constructing-reality/README.md) | How is truth represented, advanced, and preserved? |
| [III — Domains of Reality](docs/design-spec/volume-3-domains-of-reality/README.md) | What exists, and who owns each fact? |
| [IV — World Packages](docs/design-spec/volume-4-world-packages/README.md) | How are radically different worlds assembled from one engine? |
| [V — Reference Architecture](docs/design-spec/volume-5-reference-architecture/README.md) | How should the engine be built? |

When code and specification disagree, the specification wins — or is explicitly amended
first (Vol. V Ch. 10 §10.3). Boundary questions argue from
[Appendix A: The Ownership Matrix](docs/design-spec/volume-3-domains-of-reality/APPENDIX_A_Ownership_Matrix.md)
as precedent.

## Repository layout

The source tree is Vol. V Ch. 1's four-layer model, made visible (§1.3: *structure should
read as the architecture*):

```text
kernel/       — the law, executable: reality store, tick, scheduler, RNG, events, identity
domains/      — one module per Volume III domain; never import each other
services/     — persistence, packages, observability, replay: operate around the world
frontends/    — CLI, narrator, tools: consume entitled streams, submit validated input
worlds/       — world packages: content, never code (Vol. IV)
tests/        — the six-layer pyramid (Vol. V Ch. 8 §8.3): kernel, domains, probes, reference
docs/         — the specification and its archives
archive/      — the frozen v0.1 proof of concept (evidence, not precedent)
```

### The dependency law (Vol. V Ch. 1 §1.1 — non-negotiable)

1. Dependencies point downward only: `frontends → services → domains → kernel`.
2. Domains never import domains. Cross-domain effect is committed reality, full stop.
3. Nothing imports world content. Packages arrive through the loader as data, or not at all.
4. Every layer's public surface is explicit; bypass is a build failure, not a code review note.

## Design note — implementation language: Rust

The reference engine is built in **Rust**. Declared here as an implementation profile per
Vol. V Ch. 10 §10.3 (implementations carry profiles; the spec carries law). The reasons
are the spec's own demands:

- **Efficiency without a runtime tax.** The hot tier is cache-friendly columnar iteration
  (Vol. V Ch. 2); per-tick arenas want deterministic, GC-free allocation (§2.3). Rust
  delivers both at C-class speed, which is what makes planet-scale aggregate worlds and
  century soaks practical (Vol. V Ch. 8 §8.3 budgets).
- **Determinism as a compile-time ally.** No data races by construction (Vol. V Ch. 4,
  Door 5), explicit integer/fixed-point arithmetic for the ledgers (§4.1 Level 2), and
  wrapper types that can refuse unordered iteration at compile time (§4.1 Door 2).
- **Fearless parallelism.** Stage-2 evaluation parallelizes across immutable snapshots
  (Vol. V Ch. 3, Ch. 5 §5.1); Rust's ownership model makes the no-shared-mutable-state
  rule a compiler guarantee instead of a code-review hope.
- **The dependency law, enforced.** Crate boundaries make Vol. V Ch. 1 §1.1 mechanical:
  kernel, each domain, each service as its own crate — a domain importing a domain is a
  build failure, exactly as specified.

The v0.1 proof of concept was Python; it is archived as evidence, not precedent
(Vol. V Ch. 10 §10.6, the Sacred Implementation).

## Code documentation standard

All code in this repository is **well-commented for easy comprehension** — the
specification demands an engine a future engineer (or future Claude session) can pick up
cold (Vol. V Ch. 10, Designer Note), and the code must meet the same bar as the volumes.
Requirements:

- **Every public item carries a doc comment** (`///`): what it is, what it guarantees,
  and which spec section governs it (e.g. `/// The only mutation path in the engine —
  Vol. V Ch. 2 §2.1 clause 1`). Rustdoc must build clean with no missing-docs warnings
  on public surfaces.
- **Every module opens with a charter comment** (`//!`): its duty, its boundaries, and
  its governing chapters — the directory READMEs' discipline, carried down to the file.
- **Inline comments explain *why*, and spec law above all**: the constraint the code
  serves, the invariant it upholds, the anti-pattern it is avoiding, the tradeoff taken.
  A reader should never have to reverse-engineer *why* a line defends an invariant.
- **Invariants are cited where enforced.** Code that implements a numbered engineering
  invariant names it in a comment at the enforcement site, so the spec and the code
  stay auditable against each other (Vol. V Ch. 10 §10.3 — spec drift is either
  corrected or ratified, never ambient).
- **Non-obvious algorithms get a paragraph**, not a name-drop: the approach, the reason
  it was chosen, and what would break if it changed (determinism and ordering hazards
  especially — Vol. V Ch. 4).

Uncommented code does not merge. Clarity is a review criterion equal to correctness.

## Status

**Rebuild phase — foundations.** The v0.1 proof of concept (six milestones, playable,
365-day-stable) is archived at [archive/poc-v0.1](archive/poc-v0.1/README.md). The
reference engine is being built here, from the specification, in roadmap order
(Vol. V Ch. 10 §10.4), re-sequenced by the
[3D-readiness audit](docs/audits/3d-world-readiness.md):

- [x] Kernel: reality store contract + tick pipeline (Vol. V Ch. 2–3)
- [x] Determinism harness: per-tick state hashing, twin-run CI (Vol. V Ch. 4)
- [x] Domain registration + first domains: Physical Reality, Living Systems (thermoregulation)
- [x] Package loader (no engine defaults; every rule from the package)
- [x] Time with units: tick length is a world rule; every rate is per simulated second
      (Amendment A-1)
- [x] Spatial index in the store contract; proximity and contents queries (Amendment A-2)
- [x] Bodies: one-fact positions, size, facing that turns containers' frames, motion as
      segments (Amendment A-3)
- [x] Constraints and travel: solids, opacity, enclosure, open/shut and linked openings,
      fit, terrain, gravity, line of sight, intent-driven travel (Amendment A-4, Ruling 13)
- [x] Authority, shelter, and ground-relative height (Amendment A-5); thermal mass as heat
      stored per volume (Amendment A-6)
- [x] Package validation, layers 1–4: schema, reference, coherence, world (Vol. IV Ch. 7)
- [x] Ashford, the working reference city: the whole integration suite runs in one fictional
      world ([worlds/ashford.world](worlds/ashford.world), [tests/reference](tests/reference/README.md))
- [ ] Validation layer 5 (scenarios), invariant soaks, liveness envelopes (Vol. IV Ch. 7)
- [x] Agents, first slice ([plan](docs/audits/agents.md)): facts about a pair (A-7); sight by
      daylight, beliefs, and memory (A-8); minds that choose from what they believe — warmth
      and routines — and act through intents (A-9)
- [x] Agents, needs: fatigue and rest, health harmed by cold and falls, death that stops the
      body and mind (A-10)
- [x] Needs that arise ([plan](docs/audits/needs-that-arise.md)): love that grows from time
      together and the longing it brings (A-11); taking, carrying, and consuming things (A-12);
      substances, dependence, craving, and withdrawal (A-13)
- [x] Autonomous agents ([plan](docs/audits/autonomous-agents.md)): everyone acts unless
      directed (A-14); things come into being, with deterministic runtime ids (A-15); hunger
      (A-16); making things from recipes (A-17); jobs — the orchard round and the baking — and
      sleep (A-18); wants — curiosity, and claiming and keeping things (A-19); a week in Ashford
      with nobody directed, and nobody starving
- [x] Measured scale ([audit review](docs/audits/hostile-audit-review.md),
      [plan](docs/audits/world-scale.md)): scaling benches and per-system meters; tick
      continuity; levels (A-20); change memory (A-21); the agenda (A-22)
- [x] The city tier (A-23): residents as compact records woken only when due; a million in
      3 GB at 27 ms per simulated minute
- [x] Crossing into the scene (A-24): attention on a place turns its residents into organisms
      in one tick, levels exact; a district of 3,000 in about 50 ms at any city size
- [x] Crossing back (A-25): kernel retirement; residents leaving the scene become records again
      in one tick; Law 14's round trip identical to the bit; a generated town where people cross
      the seam all day as they commute
- [x] A mutable world ([plan](docs/audits/mutable-world.md)): integrity, breaking, and striking
      by strength and tool (A-27); fire that burns, spreads by heat, lights the night, burns the
      living, and is put out by rain (A-28); storms that tear down what they can (A-29);
      open ground and ruins walked into anywhere along their edge (A-30); walls that fall on
      whoever is inside, and mending with a tool until whole (A-31); fire that warms the air,
      smoke that blinds and chokes, and wind that fans a fire (A-32); wind that carries off loose
      things, pushes from anyone, and gales brewed by deep lows (A-33)
- [x] The environment ([plan](docs/audits/environment.md)): a year, seasons, the sun's height,
      and a moon (A-34); the day's curve, cloud, rain and snow, and fog (A-35); wind from
      sea-level pressure, and weather carried between climates (A-36); warmth and smoke through
      open openings, between rooms and to and from the yard (A-37); wet ground, lying snow, wet
      things, and wind and wet that chill (A-38); ponds, rivers, the sea's tide, floods, and ice
      (A-39)
- [x] Shut eyes (A-40): a body at rest sees nothing but what it holds; in the sleeping hours only
      what presses gets a sleeper up; absence judged only in a place taken in whole
- [x] Resources ([plan](docs/audits/resources.md)): taking from deposits with a tool fit for
      them, effort, grade, and four kinds of renewal (A-41); ground, digging, and quarries
      wherever the ground is stone (A-42); chains of making that need heat, a mill's water, or a
      tool to hand (A-43); mending that uses up material (A-44); minds that fetch a tool, dig,
      cross open ground, and mend what is theirs, and Millside's farmer, miller, and baker
      feeding the mill with nothing filling itself (A-45); tools and workplaces worn by use
      (A-46); every store filled by someone: the Hill's trades, fish, and the manor's bread (A-47)
- [ ] A world worth telling ([plan](docs/audits/living-stories.md)): systems evaluated on every core,
      to the same bit (A-53); nothing left of what is used up, and minds that forget (A-54); every
      event linked to what it came of (A-55); names, and a readable log: `cardinal tell` and
      `cardinal why` (A-56); fear of fire (A-57); craft as a need (A-58); deeds, tales and
      feelings (A-59, A-60); talk, rumour and company (A-61); amends, grievances and scruples (A-62); asking, orders and kindness (A-63); money (A-64), posts and offices (A-65), clothes against the cold (A-66), judgement (A-67), a second town (A-68); next, fields that people sow, and dealings between the towns
- [ ] Two towns ([plan](docs/audits/two-towns.md)): work that keeps time — a go lasts the tick,
      a whole load carried and set down at once, the carry limit counting all one holds (A-48);
      nodes ([plan](docs/audits/nodes.md)): deposits worked at P × (x × t) by those there with a
      tool, into a pile hauled away, tools worn by the hour (A-49); next, store rooms, workshops
      as rates, the city tier on nodes, and farms; the second town, Fenwick, is built (A-68)
- [ ] Minds that flee fire and break a way through; fire and storm at the city tier
- [ ] Carrying things across the seam; city generation at scale; the hot store
- [ ] Hardening, from the hostile audit: a sealed mutation path, multi-cause provenance,
      benchmark gates in CI
- [ ] Agents, next: talking and rumour, model-backed minds as recorded inputs
- [ ] Persistence: chronicle tail + snapshots, two-road recovery (Vol. V Ch. 7)
- [ ] Hybrid store hot tier; residency ladder (Vol. V Ch. 2, Ch. 5)
- [ ] Presentation stream for clients (text narrator, 3D viewer) (Vol. V Ch. 5–6, Ch. 9)
- [ ] First probe worlds, then the five reference worlds (Vol. IV Ch. 8)

Spec amendments made along the way are recorded in
[docs/design-spec/AMENDMENTS.md](docs/design-spec/AMENDMENTS.md).

## Hard rules (inherited, still binding)

- The engine contains zero world-specific content (Vol. I; Vol. IV Ch. 1 §1.5.1).
- A full simulation tick runs with the narrator disabled; LLM output is never a
  dependency of state computation (Vol. I; Vol. V Ch. 9 §9.5.2).
- Every tunable number lives in a world package, never in engine code (Vol. IV Ch. 2 §2.2).
