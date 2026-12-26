# Living Stories: a World Worth Telling

*Plan, 2026-12-26.* The user's goal: "The main goal of this engine is to empower emergent story's
and/or self insert stories. But this means the world needs to work before a player can play it so
while we must keep it in mind while developing it's not the main concern yet." And, on the six steps
below: "These all sounds good! You have till morning to complete them."

This gathers what the earlier plans left for later (`needs-matrix.md` D3 to D5 and *Others*;
`two-towns.md` T2 to T5) into one road, in the order stories need them.

## 1. What a story needs

A story is something that happened because of something else that happened, to people who cared.
Before this plan Ashford had people who eat, sleep, work, mend, and love. It lacked:
- **time**: a run got slower every day, because nothing was ever let go of;
- **because**: the chronicle said what changed, never what it followed from, and no one had a name;
- **stakes**: no one was afraid, proud, ashamed, or angry;
- **each other**: no one could tell, ask, blame, forgive, or obey;
- **want**: nothing cost anything, so no one could be poor;
- **elsewhere**: one town, and no one with the right to judge it.

## 2. How we will know the world works

Ashford runs for a year with nobody controlling it. In its log we find several stories no one
scripted, and trace each one back, link by link, to what caused it.

No new physics until then. And every act goes through the same intents a player would use (A-5,
A-14): whatever a mind can do, a person sitting in for them can do.

## 3. The steps

### Step 1. One branch, one line ending — done
`feat/agents` merged into `master`; text kept with Unix line endings on every machine.

### Step 2. Long runs (A-53, A-54) — done
- Systems that treat each subject apart are evaluated on every core, to the same bit.
- What is used up leaves nothing behind. Minds forget what no longer matters to them.
- Each need a mind weighs is a module of its own.

### Step 3. History with causes (A-55, A-56)
- **Because.** A proposal may name the committed facts it rests on. A fact's provenance says which
  tick wrote it, so naming the fact names the event. The chronicle keeps the value, the system, and
  those parents.
- **History** (`services/observe`). Keeps the notable events of a run and everything that led to
  them, and lets the rest go. "Why?" walks backwards.
- **Names.** `[names]` in the world package: content for whoever tells the story, never read by a
  system.
- **The narrator and the command line.** `cardinal run` prints a town's days in sentences;
  `cardinal why` traces one of them.

### Step 4. Inner life (A-57 to A-60)
- **Purpose** (D3). A need that grows with days away from one's craft. `[roles]` become positions
  one holds, not orders.
- **Safety** (D4). Fire, smoke, flood, falling things, and people one fears. Flee; wake for it.
- **Deeds and tales** (A-59). Brought forward from step 5, since a feeling is about something someone
  did. What people do that others care about — a closed set of mechanisms: took what is
  another's, gave, struck, mended another's thing, broke it, and so on. How a deed is regarded is the
  world's (`[norms]`), not the engine's.
  A tale is what a mind believes happened: who, what, to whom, when, how it knows, and how sure it
  is. One who saw it has it first-hand.
- **Guilt, pride, anger** (A-60). Feelings about a deed: one's own, or done to one. They rise when one
  comes to believe it, true or not, and fade as the world says.

### Step 5. Each other (A-61 to A-63)
- **Tales retold.** A tale can be told, retold, doubted, garbled, or made up.
- **Talk.** Company is a need. Two people in earshot talk, and pass on what matters to them. How
  far a listener believes it depends on who says so.
- **Standing.** What a mind holds against someone, or in their favour, comes from the tales it
  believes. A settlement's opinion is its members' (Society; Vol. III Ch. 5: reputation is local and
  travels only as news does).
- **Grudges, amends, loyalty, orders.** Confronting, avoiding, taking revenge, making amends;
  following someone, and doing what they ask.

### Step 6. Want, elsewhere, and judgement (A-64 on)
- **Money.** A fixed sum of coin, declared by the world and never made or lost. Stores have
  keepers, who pay for what is brought and are paid for what is taken. Prices follow how full the
  store is. Someone with no coin goes without, asks, or steals.
- **Fenwick.** Settlements as communities with members and holdings; fields people sow; a fen town
  short of iron, with salt and peat to spare; carriers between.
- **Institutions and conflict.** A head of a settlement, with the right to judge; accusation,
  fine, banishment; the office passing on. Violence that hurts and kills.

## 4. Choices made without the user

`needs-matrix.md` left these to the user. They are each one line of a world file or one rule, and
easy to change:
- money is a fixed sum, so wealth moves but is never made;
- prices emerge from stock, around a declared worth;
- food costs money, even in one's own town, but not in one's own home;
- a theft is a theft only if someone owns the thing and did not give leave.

## 5. Status

Kept at the end of each step.

- **Steps 1 and 2**: done. A year of Ashford at five-minute ticks takes about six minutes.
- **Step 3**: done. `cardinal tell worlds/ashford.world --days 20 --tick 300 --why` tells what happens and
  why. What the first month's log showed:
  - *People starve amid plenty.* Fish lie uneaten on the quay and apples on the tree while people
    who know one berry bush die beside it. Nobody tells anyone anything (step 5), and nobody trades
    (step 6).
  - *One death takes others with it.* The baker, worn out from mending the oven, lay down beside it and
    burned; then there was no bread, and the miller and the farmer starved. Nobody keeps away from
    what hurts them (step 4), and nobody takes up a dead neighbour's work (step 6).
- **Step 4**: done (A-57 to A-60). People keep back from fire, miss their craft, and are moved by what they
  see others do.
- **Step 5**: talk, rumour and company done (A-61). Sixty days pass with nobody directed and nobody starved.
  The long run also found that it never rained on the farm.
  Amends, grievances, revenge and scruples done (A-62): people steal, are reproached, and make it up.
  Asking, orders and kindness done (A-63): people fetch things for each other, and feed the hungry.
- **Step 6**: money done (A-64). A fixed sum of coin goes round: bread pays the mill, the mill pays the farmer,
  and the town pays its smith and its poor.
  Posts and offices done (A-65): the work of the dead is taken up, and a town whose head dies has another.
  Clothes done (A-66), which a year-long run showed to be missing: without them the town starved in its first
  winter, too cold to harvest.
  Judgement done (A-67): the head of a town fines or casts out, by what they believe and what they are like.
  The second town done (A-68): Fenwick, in the fens, with two carriers between. Fields are not yet sown.
