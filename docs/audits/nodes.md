# Nodes: Work as a Rate

*Plan, 2026-10-12.* The user's proposal: "what if instead of all this work around deposits, a
deposit was just a building where for every person with a tool inside it will make P×x
resources, where P is the number of people and x is the base amount. Would this simplify and make
it more efficient?" Agreed, with the additions in §2; the user said "go forth".

## 1. What it replaces

Taking from a deposit is a chain of decisions today:
- A mind fetches a tool, walks to the seam, and asks for a go.
- Physical judges the blow by strength and tool and reports its effort.
- Resources puts the effort toward a unit, and a new item arrives in the hand.
- The mind waits to see it, asks again, carries the load, and sets it down.

Every blow is judged, and every step of the plan costs the few ticks a decision takes. A-48 made
each go a tick's work, but the decisions still cost ticks: labour at ten-minute ticks lags labour
at one-minute ticks.

## 2. The model

The user's answers (2026-10-12):
1. Output is a quantity.
2. Workers count by their tools: P × (x × t), t the tool's quality.
3. Output is hauled from the node to a store room, so that stores can be robbed in time.
4. A single tree is a node too, a personal one, beside an orchard's industrial one.

- **Nodes and stores.** A deposit that declares a rate is a **node**: work makes its stock into
  something to take. One that does not is a **store**: what it holds is taken as it is, by hand.
  - Nodes: an ore seam, a quarry pit, a stand of timber, a wheat field, an apple tree.
  - Stores: a larder, a flour bin, a pantry, a store room.
  - A node is personal or industrial only by its size: a lone tree has room for one picker, an
    orchard for many.
- **Workers.** A body that has set itself to work a node, is within reach of it (or in it), and
  has a tool fit for what it yields works it, from one decision until it stops or leaves. A fit
  tool is one no softer than the stuff (A-41); a bare hand serves where the stuff is soft
  enough.
- **The rate.** Each worker adds x × t an hour:
  - x, the node's rate (`rate:`, units an hour), declared per node;
  - t, the quality of the tool it works with (`tool:`, declared per material; a bare hand's is a
    world rule).

  With equal tools it is P × x. It replaces A-41's blow-by-blow effort, grade, and difficulty
  for taking from a node.
- **Capacity.** A node has room for so many workers (`slots`); past that, more do not add.
- **The pile.** What is worked loose leaves the node's stock and lies at the node, loose
  (`resources.loose`), a quantity. Anyone takes from the pile by hand, a handful a go (A-48),
  into items in hand.
- **Hauling to a store room.** The pile is carried to a store room, where it is held as a
  quantity, and from which anyone there can take: its owners, or not. (Store rooms holding
  quantities of many things is N2.)
- **Wear.** A tool wears by the hour it works (A-46).
- **It keeps time (Law 14).** What is worked is the rate times the tick's length, dithered.

## 3. Slices

### N1. Worked nodes (A-49)

- **Physical:**
  - a work intent (`physical.act.work`, a node) that stands until cleared or refused;
  - each worker's node (`physical.body.working_at`) and tool quality
    (`physical.body.work_quality`), written when they change;
  - refusal when out of reach or without a fit tool;
  - tool wear by the hour;
  - digging only breaks ground: the pit it opens is a node like any.
- **Resources:** each tick, each node's workers, up to its slots, work x × t each for the tick's
  length; that many units move from its stock to its loose pile. Taking from a node takes from
  its pile, with no work; taking from a store takes from its stock.
- **The world:**
  - nodes declare `rate:` and `slots:`;
  - materials declare `tool:`, their quality as a tool;
  - a quarry declares its pits' rate;
  - grade and difficulty go.
- **Information:** a node's loose pile is seen, and felt after taking.
- **Minds:**
  - getting from a worked node with nothing loose to take means working it: one decision, then
    stay until enough lies loose;
  - then taking a load and carrying it, as now.

### N2. Store rooms (A-50)

A store holds quantities of any number of things (pair facts: store, material). Putting what one
carries into a store makes it part of the store's quantity. Taking from a store makes a handful
into items in hand again. Anyone in the store room can take; a store's owner is who it belongs
to, not who can reach it. Hauled goods, larders, and bins are stores.

### N3. Workshops (A-51)

Recipes become rates too. A workshop (the mill, the oven, the forge) with workers present makes
its recipe at a rate, from its own store of inputs, into its pile. The maker no longer carries
the inputs in hand and waits out the making.

### N4. The city tier on nodes (A-52)

A resident whose day plan has them working at a node counts as one of its workers, at a standard
rate. What they work loose piles the same way. A million-person city works its nodes for the
cost of one lookup a node.

### Then: the two towns

Settlements that own their nodes, farms agents make (a field is a worked node they sow), and
Fenwick (`docs/audits/two-towns.md`, T2 to T5), built on nodes.

## 4. What stays

- Stock, grade, difficulty, renewal, growth, and collapse (A-41).
- Pits, opened by digging, as nodes (A-42).
- Tool hardness as the requirement (A-41), and wear (A-46).
- The carry limit, handfuls a go, and loads set down at once (A-48).
- Mending.

## 5. Status

- **N1, built:** A-49. Restated: `extract.rs`, `quarry.rs`, `chains.rs`, `wear.rs`,
  `work_time.rs`, `things.rs`, `making.rs`. Found along the way:
  - tool wear per go wore a hammer out in forty minutes of steady work: now per hour;
  - a mind working in the dark could not see the pile grow, nor the pit it had dug. What one
    picks from, digs, or works, one now knows by feel;
  - a tree worked bare, its apples lying loose, no longer counted as food: a node bears while
    anything lies loose.
- N2 to N4: not begun.
