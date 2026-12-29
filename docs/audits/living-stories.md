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

- **Steps 1 and 2**: done. A year of the two towns at five-minute ticks, with every cause kept, takes 10 to 20
  minutes on the user's machine.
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
- **The proof** (section 6): the year was run on 2026-12-26, and the stories are there. So are the faults it
  showed, some of them still open.

## 6. A year with nobody controlling it

Run on 2026-12-26, three hundred and sixty-five days, both towns, nobody directed:

    cardinal tell worlds/ashford.world --days 365 --tick 300 --why

The log holds 5,381 things worth telling. Fifteen times two people fell in love, and five times they parted.
Thirty-seven times something was taken from a store unpaid for, every one of them after day 198. The two heads
gave 23 fines. Two people starved, and so did the fox.

Numbers in brackets are events. `cardinal why worlds/ashford.world 18022763 --tick 300` traces one, in the
world file and engine of that day.

### Perrin, who had no work

Perrin is a rider passing through, with no house in Ashford and no post.

- **Day 8.** Osric, the steward, who heads Ashford, and Perrin fall in love [559874]. By day 174 they have not
  been together for some time, and part [11112458]. Twenty days later Osric loves Rowan [12538961].
- **Day 238.** In the dead of winter Perrin takes an apple from Alice's cellar [15936063], is ashamed [15936471],
  and sets out to tell her so.
- **Days 249 and 250.** Perrin asks Carol where there is food. She brings some at twenty to four in the morning
  [16759647], and again the next evening [16900003].
- **Day 251.** Bob, hungry too, asks Perrin; and Perrin sets out to bring *him* something [16991211].
- **Day 254.** Perrin asks again, and six people set out with food. The one who gets there is Osric [17255221].
- **Day 256.** At half past eleven at night Perrin takes bread from Osric's hall [17426103], and on the next night
  goes to say sorry [17502100].
- **Day 258.** Ned was there to hear it, and by breakfast the town knows. Gwen, Ned, Erin and at last Carol, who
  had fed Perrin twice, come to reproach them [17526359, 17527564]; and Perrin is angry with each of them in turn.
  That afternoon Perrin goes looking for food alone [17564955], and never asks anyone again.
- **Day 264.** Perrin starves [18022763], having last eaten on day 258, the morning the town turned.

No rule says that a thief is left to starve. The rules say that news travels by talk; that the angry are less
kind; and that one asks for food only of a friend close by whom one is not angry with.

### Fenwick's hungry winter

- **Days 197 to 211.** Fenwick gives Corin and Edda coin to live on.
- **Day 214.** Tam, Edda's youngest, has eaten nothing since an eel the morning before, and takes a bannock from
  Maud's hall [14029605]. The six who see it are angry, Tam's mother among them. Tam says sorry within two hours
  [14035042], and Maud forgives them [14035215].
- **Day 218.** Maud heads the town as well as the hall. She fines Tam all the same [14345250], and now all of Fenwick
  is angry with her.
- **From day 224.** Edda takes a bannock, then Corin. On day 239 the town gives Edda coin to live on at
  midnight, and fines her at ten in the morning [15939657, 15968199]. Whoever is fined has less to buy bread
  with, and takes it again: 27 times among the three of them, the last on day 330. One morning she forgives all
  three to their faces [15803945, 15806659, 15809122]; and she fines one or more of them every week from day 239
  to 274.

Nobody designed a poverty trap. It is what relief, prices, scruples and judgement come to in a hard winter.

### Dave, Erin and the piece of glass

- **Day 1.** Erin finds a piece of glass and claims it. Dave has taken Bob's lamp that evening [55634]; when that is
  found out he says sorry, and at ten at night takes Erin's glass [60288].
- **Day 4.** He tells her himself [245067]. She is angry, and also grateful to be told [245140, 245155].
- **Day 14.** They fall in love [955493]. On day 92 he takes the glass again [5853691].
- **Days 126 to 357.** Dave gives Erin something eleven times, three of them within five days in the worst of the
  winter [17309102, 17576620, 17623797].
- **Day 342.** He takes the glass a third time [23849309], and says sorry the next morning [23889255].

### What the long runs found, and what was done

Each of these showed only after weeks or months of the world's time.

| What happened | Why | Now |
|---|---|---|
| The world stopped, on day 35 and on day 170 | two changes to one fact in one tick that nobody had said how to settle | settled by whoever owns the fact; a stop now names the fact |
| Ashford had no bread from day 110 to 193 | the farmer saw the field bare in a dry week and never went back | what one gave up on, one tries again |
| No bread from day 215 to 240, where that run ended | the miller stood for days where he last saw his daughter, and she waited elsewhere | one is with someone only if one can see or hear them |
| Trade between the towns all but stopped on day 1 | both carriers found a shelf bare and never looked again | a bare shelf is worth another look, as a bare field is |
| One carrier was called a thief 26 times | they reached for one loaf more on coin just spent | one looks what is left first |
| Fines and thefts told twice in the log | forgetting a deed read as doing it | told when done |
| The log could not say why anyone stole | a pick did not name what it was for | 36 of the 37 thefts walk back to hunger or want |

### What is still wrong

- **Winter is too hungry, and the grain is there.** Between days 223 and 292 people in Ashford are often close to
  starving. A second run of the same months, in the test city, lost Perrin too by day 300, and nobody else. In
  that one the field was full and the mill held some thirty sheaves from day 240 to 300, with next to no flour or
  bread. **Found and mended since (Amendment A-69).** At five minutes to a tick, walking over rough ground was many
  times too slow, so that whoever left the mill spent hours on the way back to it, cold and hungry, and turned round
  again. (An earlier version of this page said that the miller spent those hours mending a nearly whole millstone.
  That was wrong: nothing was mended.) With the walk mended, the miller of the shipped world grinds 207 times from
  day 231 to 260, where it was 19.
- **Few years have been tried.** The same world and seed give the same year, line for line: the year above was run
  twice to be sure. How often other years come out as full is not known.
- **The test city is not quite the shipped world.** `reference::City` adds a system of its own, to give orders
  through, and new things are numbered partly by a system's place in the list. Ties fall differently, and over months
  its history drifts from what `cardinal tell` gives. Each repeats itself exactly, but one cannot explain the other.
- People are burned by the forge, the oven and the hearth 250 times in the year.
- Nobody sows; the dead are not buried; people who are cast out still walk the town; clothes are not things one can
  hold or lose.
