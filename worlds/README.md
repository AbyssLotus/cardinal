# worlds/

World packages: content, never code (Vol. IV Ch. 1 — packages are data: they declare,
and cannot execute). Nothing in kernel/, domains/, services/, or frontends/ imports
from here; packages arrive through services/packages/ as validated, sealed data or not
at all (Vol. V Ch. 1 §1.1 rule 3 — the POC's oldest hard rule, now build law).

Each package follows Vol. IV Ch. 1 §1.2:

```text
worlds/<name>/
├── manifest      — id, version, engine range, vocabulary, domain selection
├── rules         — every tunable number and law (Vol. IV Ch. 2)
├── content/      — data packs (Vol. IV Ch. 3)
├── generation/   — the layer recipe (Vol. IV Ch. 4)
├── scenarios/    — named starting situations (Vol. IV Ch. 5)
└── validation/   — package invariants, reference seeds + signatures, probes
                    (Vol. IV Ch. 7 §7.3)
```

## ashford.world — the working reference city

Ashford is the fictional city every integration test runs in (`tests/reference/`). New
features are tested by what they do *here* — Alice's house, the manor, the cottage on the
Hill, the Heron in the Harbour, Millside's farm and mill — rather than in a small world built
for one test. When a feature needs something Ashford lacks, Ashford grows it.

```text
the Reach                          (no climate; the root)
├── the Vale        14 °C, 50 m    ─┐
│   └── Ashford                     │ adjacent climates: wind runs
│       ├── Old Town                │ down the pressure gradient
│       │   ├── Alice's yard, house (cellar, kitchen, bedroom), shed, hay wagon, cart
│       │   └── the manor grounds, manor house (hall, undercroft, gallery, sealed vault)
│       ├── the Hill    terrain: a ridge with a cliff and a pass; the cottage (kitchen, loft)
│       │               and the mine (mouth, cabin, deep gallery — by declared exposure)
│       ├── the Harbour the Heron (a ship whose deck turns with her), gate, well, stables
│       └── Millside    farm, farmhouse, wood, mill — and overlapping regions over them
├── Highmoor        6 °C, 400 m, granite
└── Southfen       18 °C, 5 m
```

Its people perceive and decide. Everyone has a sight range (`[senses]`); some know things from
the start (`[knows]` — Erin knows the kitchen, still warm from last night's stove; the courier
knows only the yard); and three have minds (`[minds]`, `[routines]`): Erin, the courier, and the
harbour guard, who keeps the gate by day and the well in the evening. Finn and Gwen, well matched
(`[temperament]`), fall in love on the doorstep, and longing (`[need_kinds]`) follows. Ned, the
manor's lodger, starts a little dependent on poppy (`[dependence]`), and four vials of tincture
wait on a shelf in the undercroft. There is an apple on the kitchen floor, and a lamp light
enough to carry.

How towns are governed is the world's to say too: `[governments]` names the ways there are
(`republic = vote, 90 days` or `council = acclaim, 5 seats`; a head comes by `acclaim`, `vote`, `blood`, `force`,
`wealth`, `age` or `turns`, for life unless so many days are given), and `[government]` gives each town one of
them. Whoever rules may change it: heads grant their towns a say, or take it away, by the first of these that fits.

What people are like is written in words the world itself defines: `[traits]` says that someone
hot-tempered has so much more temper than most, `[character]` that Bram is `very hot_tempered,
unforgiving`; and `cardinal people worlds/ashford.world --days 14 --tick 300` says what has become of
them, and what they are taken for.

Ashford is written in the engine's current single-file format: one `.world` file of
`[sections]` (manifest, clock, rules, places, containment, positions, portals, bodies,
facing, flags, motion, terrain, materials, organisms, regions, senses, knows, minds,
routines, traits, character). The directory layout above
is where packages are headed as content packs, generation, and scenarios arrive.

## Destined residents

Destined residents (Vol. IV Ch. 8, the standing falsification targets): thornwall/
(medieval baseline), meridian/ (modern city), pelagia/ (ocean — five domains disabled),
kepler-station/ (closed loops), sundered-march/ (fantasy exotica). The POC's aincrad
package is archived with its engine at archive/poc-v0.1/worlds/.
