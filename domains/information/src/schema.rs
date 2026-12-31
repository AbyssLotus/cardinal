//! The information layer's fact types, and the facts of other owners it perceives (Vol. II
//! Ch. 4; Amendments A-7, A-8).
//!
//! Beliefs about other things are **facts about a pair** (Amendment A-7): the holder is the
//! believer, the second entity what the belief is about —
//! `FactKey::pair(erin, PLACE_OF, bob)` is where Erin believes Bob is. A belief's provenance is
//! its pedigree: the tick it was last formed or confirmed, and how (its cause: `seen`, `felt`,
//! `lost_sight`, `known`).

use kernel::fact::FactType;

// ---- Owned by the information layer.

/// What a mind is watching now: a cardinality-many set of entity references, the information
/// layer's record of what was in view at its last perception. While something is in sight,
/// what the mind believes about it is current.
pub const IN_SIGHT: FactType = FactType::new("info.in_sight");

/// Where the holder believes something is: the place it was last seen in (an entity
/// reference). A fact about a pair; about the holder itself, where it knows it stands.
pub const PLACE_OF: FactType = FactType::new("info.belief.place_of");

/// Where the holder believes an opening leads (an entity reference). A fact about a pair.
pub const LEADS_TO: FactType = FactType::new("info.belief.leads_to");

/// What the holder believes a thing is made of (Amendment A-12): a fact about a pair, holding
/// the set of materials seen in it.
pub const MADE_OF: FactType = FactType::new("info.belief.made_of");

/// How hungry the holder feels, in hundredths of a percent (Amendment A-16).
pub const FELT_HUNGER: FactType = FactType::new("info.self.hunger");

/// How much the holder believes a material feeds a body (Amendment A-16): a fact about a pair —
/// the holder, and the material. Learned by seeing things made of it.
pub const NUTRITION: FactType = FactType::new("info.belief.nutrition");

/// What the holder believes a deposit yields (an entity reference to a material; a fact about a
/// pair).
pub const YIELDS: FactType = FactType::new("info.belief.yields");

/// How many units the holder believes a deposit holds — fruit on a tree (Amendment A-15). A fact
/// about a pair.
pub const STOCK: FactType = FactType::new("info.belief.stock");

/// Whether the holder believes an opening is open. A fact about a pair.
pub const OPEN: FactType = FactType::new("info.belief.open");

/// How warm the holder found a place when it stood there, in centidegrees Celsius. A fact
/// about a pair: the holder's memory of that place's air.
pub const WARMTH_OF: FactType = FactType::new("info.belief.warmth_of");

/// How warm the holder's own body feels, in centidegrees Celsius.
pub const FELT_BODY_HEAT: FactType = FactType::new("info.self.body_heat");

/// How tired the holder feels, in hundredths of a percent (Amendment A-10).
pub const FELT_FATIGUE: FactType = FactType::new("info.self.fatigue");

/// How well the holder feels, in hundredths of a percent (Amendment A-10); zero is dead.
pub const FELT_HEALTH: FactType = FactType::new("info.self.health");

/// How strongly the holder feels a need that arose, about its object (a fact about a pair),
/// in hundredths of a percent (Amendment A-11).
pub const FELT_NEED: FactType = FactType::new("info.self.need");

/// How the holder knows that need is met: 1, by its object's presence; 2, by a dose of it (a fact
/// about a pair).
pub const FELT_NEED_MET_BY: FactType = FactType::new("info.self.need_met_by");

/// How fond the holder is of another, in hundredths of a percent (a fact about a pair; Amendment
/// A-11). An opinion: the holder's own, one-way (Appendix A, Ruling 2).
pub const AFFECTION: FactType = FactType::new("info.affection");

/// Where the holder knows it is trying to go (an entity reference): its own travel intent.
pub const GOING_TO: FactType = FactType::new("info.self.going_to");
/// How restless the mind feels for want of its craft (Amendment A-58): a level, as felt hunger is.
pub const FELT_RESTLESSNESS: FactType = FactType::new("info.self.restlessness");
/// How restless a body is — **Living Systems'**.
pub const LIVING_RESTLESSNESS: FactType = FactType::new("living.vital.restlessness");
/// How hot a fire feels on the mind's body (Amendment A-57). Absent, none does.
pub const FELT_HEAT: FactType = FactType::new("info.self.heat");
/// The fire the mind feels burning it most.
pub const FELT_HEAT_FROM: FactType = FactType::new("info.self.heat_from");
/// How dangerous the mind believes a place is, in hundredths of a percent (a fact about a pair;
/// Amendment A-57): how thick the smoke it breathed there, and how fiercely what it saw there
/// burned with no one keeping it. Absent, safe as far as it knows.
pub const PERIL_OF: FactType = FactType::new("info.belief.peril_of");

/// Whether the holder knows its way is blocked.
pub const BLOCKED: FactType = FactType::new("info.self.blocked");

/// What the holder last tried and could not do (an entity reference).
pub const REFUSED: FactType = FactType::new("info.self.refused");

/// The job the holder holds (Amendment A-18): known as one knows oneself.
pub const WORK_ROLE: FactType = FactType::new("info.self.work.role");
/// The material the holder's work carries.
pub const WORK_CARRIES: FactType = FactType::new("info.self.work.carries");
/// The recipe the holder's work makes.
pub const WORK_MAKES: FactType = FactType::new("info.self.work.makes");
/// Where the holder's work gets its goods.
pub const WORK_FROM: FactType = FactType::new("info.self.work.from");
/// The store the holder's work keeps.
pub const WORK_TO: FactType = FactType::new("info.self.work.to");
/// How many goods the holder's work keeps in its store.
pub const WORK_KEEP: FactType = FactType::new("info.self.work.keep");
/// The holder's working hours, as seconds into the day `[from, to, 0]`.
pub const WORK_HOURS: FactType = FactType::new("info.self.work.hours");

/// What the holder believes a recipe needs (Amendment A-18): a fact about a pair — the holder and
/// the recipe — holding a set of `[material id, how many, 0]`.
pub const RECIPE_NEEDS: FactType = FactType::new("info.belief.recipe.needs");
/// What the holder believes a recipe makes: a material (a fact about a pair).
pub const RECIPE_MAKES: FactType = FactType::new("info.belief.recipe.makes");
/// Where the holder believes a recipe is made: its workplace (a fact about a pair).
pub const RECIPE_AT: FactType = FactType::new("info.belief.recipe.at");

/// Whom the holder believes owns a thing (Amendment A-19): a fact about a pair. Absent: no owner
/// that it knows of.
pub const OWNER: FactType = FactType::new("info.belief.owner");

/// How hard the holder believes a material is (Amendment A-45): a fact about a pair — the holder
/// and the material. Learned by seeing things made of it.
pub const HARDNESS: FactType = FactType::new("info.belief.hardness");

/// Whether the holder believes a place is walled (Amendment A-45): a fact about a pair. `false`:
/// open ground, walked into and out of anywhere along its edge.
pub const WALLED: FactType = FactType::new("info.belief.walled");
/// Where the holder believes an opening, or a place, lies within the place that holds it (Amendment
/// A-70): a fact about a pair, a point in that place's own frame. By it one judges how far a way is.
pub const LIES_AT: FactType = FactType::new("info.belief.lies_at");

/// What the holder believes a place's ground is made of (Amendment A-45): a fact about a pair,
/// learned by standing on it.
pub const GROUND: FactType = FactType::new("info.belief.ground");

/// How whole the holder believes a thing is, in hundredths of a percent (Amendment A-45): a fact
/// about a pair. Absent: whole, as far as it knows.
pub const INTEGRITY: FactType = FactType::new("info.belief.integrity");

/// How many units the holder believes lie worked loose at a node (Amendment A-49): a fact about
/// a pair. Present, the holder knows the deposit for a node, to be worked before taken from.
pub const LOOSE: FactType = FactType::new("info.belief.loose");

/// What the holder believes a store holds (Amendment A-50): a fact about the pair (holder, store)
/// holding a set of `[material id, whole units, 0]`. No values: it believes it holds nothing
/// worth taking, or does not know it for a store.
pub const HELD: FactType = FactType::new("info.belief.held");

/// That a place or a thing is a store — **Resources'** (Amendment A-50).
pub const RES_STORE: FactType = FactType::new("resources.store");

/// Units of a material delivered to a store and not yet taken in — **Resources'** intent about
/// the pair (store, material) (Amendment A-50): seen in the store, as what was just put there.
pub const RES_RESTOCK: FactType = FactType::new("resources.act.restock");

/// How much of a material a store holds, in hundredths — **Resources'** (Amendment A-50).
pub const RES_HELD: FactType = FactType::new("resources.held");

/// How good a tool the holder believes a material makes, in hundredths (Amendment A-49): a fact
/// about a pair, learned by seeing things made of it.
pub const TOOL_QUALITY: FactType = FactType::new("info.belief.tool_quality");

/// The node a body is working — **Physical Reality's** (Amendment A-49).
pub const PHYS_WORKING_AT: FactType = FactType::new("physical.body.working_at");

/// What lies worked loose at a node — **Resources'** (Amendment A-49).
pub const RES_LOOSE: FactType = FactType::new("resources.loose");

/// How good a tool a material makes — **Physical Reality's** (Amendment A-49).
pub const PHYS_TOOL_QUALITY: FactType = FactType::new("physical.material.tool_quality");

/// Whether the holder believes a thing is a fixture (Amendment A-45): solid, a body in the way,
/// not a piece to carry off and use. A fact about a pair, written only for what is one.
pub const FIXTURE: FactType = FactType::new("info.belief.fixture");

/// Who could hear a mind, were it to speak (Amendment A-61): a set, of those awake, in the same place,
/// and near enough.
pub const IN_EARSHOT: FactType = FactType::new("info.in_earshot");
/// The last thing someone said to a mind: a fact about the pair (listener, speaker), `[what kind of
/// saying, of what, 0]`; its tick is when.
pub const HEARD: FactType = FactType::new("info.heard");
/// Whom a mind last had a word with; its tick is when.
pub const TALKED: FactType = FactType::new("info.self.talked");
/// The tale a tale was misheard, or made, from.
pub const TALE_FROM: FactType = FactType::new("info.tale.from");
/// Who made a tale up, of a deed that was never done (Amendment A-97). Nobody who believes it knows.
pub const TALE_MADE_UP: FactType = FactType::new("info.tale.made_up_by");
/// How much coin one has on one (Amendment A-96): one's own alone.
pub const FELT_PURSE: FactType = FactType::new("info.self.purse");
/// Who heads the town one belongs to (Amendment A-98), if someone else does.
pub const TOWN_HEAD: FactType = FactType::new("info.self.town_head");
/// How the town one belongs to is governed (Amendment A-129), as `society.government` is.
pub const TOWN_GOVERNMENT: FactType = FactType::new("info.self.town_government");
/// By what right its head has it, since what tick, and since what tick they have headed it: `[by custom
/// or by force, since when, since when first]` (Amendment A-129).
pub const TOWN_TERM: FactType = FactType::new("info.self.town_term");
/// How many grown people it has (Amendment A-130).
pub const TOWN_PEOPLE: FactType = FactType::new("info.self.town_people");
/// Who has risen against its head, and how many stand with them, and with the head: `[who, for,
/// against]` (Amendment A-130). Everyone in a town knows of it.
pub const TOWN_RISING: FactType = FactType::new("info.self.town_rising");
/// That one's town is gathered, what for, and about whom (Amendment A-133), as `society.gathering` is.
pub const TOWN_GATHERING: FactType = FactType::new("info.self.town_gathering");
/// Where one's town comes together: a thing, or a place (Amendment A-133).
pub const TOWN_GATHERS_AT: FactType = FactType::new("info.self.town_gathers_at");
/// Whom one's town mourns (Amendment A-134).
pub const TOWN_MOURNS: FactType = FactType::new("info.self.town_mourns");
/// What one holds to (Amendment A-134), as `culture.keeps` is.
pub const KEEPS: FactType = FactType::new("info.self.keeps");
/// That someone near one is not of the town they are in (Amendment A-134).
pub const SEEMS_GUEST: FactType = FactType::new("info.belief.seems_guest");
/// What a deed was done amid (Amendment A-134), if anything there are customs about: occasions, added
/// together.
pub const TALE_AMID: FactType = FactType::new("info.tale.amid");
/// What one's town knows someone for (Amendment A-136; a fact about a pair), for them or against, as
/// `culture.name` has it: known to everyone there, of oneself too.
pub const NAME: FactType = FactType::new("info.belief.name");
/// What a town knows someone for — **Culture's** (Amendment A-136).
pub const CULTURE_NAME: FactType = FactType::new("culture.name");
/// Whom a town mourns — **Society's** (Amendment A-134).
pub const SOC_MOURNS: FactType = FactType::new("society.mourns");
/// What someone holds to — **Culture's** (Amendment A-134).
pub const CULTURE_KEEPS: FactType = FactType::new("culture.keeps");
/// That a town is gathered — **Society's** (Amendment A-133).
pub const SOC_GATHERING: FactType = FactType::new("society.gathering");
/// Where a town comes together — **Society's**.
pub const SOC_GATHERS_AT: FactType = FactType::new("society.gathers_at");
/// The town on whose council one sits (Amendment A-129).
pub const FELT_SEAT: FactType = FactType::new("info.self.seat");
/// How a town is governed — **Society's** (Amendment A-129).
pub const SOC_GOVERNMENT: FactType = FactType::new("society.government");
/// By what right its head has it — **Society's**.
pub const SOC_TERM: FactType = FactType::new("society.term");
/// How many grown people it has — **Society's**.
pub const SOC_PEOPLE: FactType = FactType::new("society.people");
/// Who has risen against its head — **Society's** (Amendment A-130).
pub const SOC_RISING: FactType = FactType::new("society.rising");
/// How many stand with whom — **Society's**.
pub const SOC_SIDES: FactType = FactType::new("society.rising.sides");
/// With whom one stands in a rising — **Society's**.
pub const SOC_ACT_SIDE: FactType = FactType::new("society.act.side");
/// On which council one sits — **Society's** (Amendment A-129).
pub const SOC_SEAT: FactType = FactType::new("society.seat");
/// A request to say something (Amendment A-61): one of the kinds in [`crate::talk`]. The decider's
/// intent; whoever is in earshot hears.
pub const ACT_SAY: FactType = FactType::new("info.act.say");
/// To whom it is said; to everyone in earshot, if no one.
pub const ACT_SAY_TO: FactType = FactType::new("info.act.say_to");
/// Of what: a tale, a thing, someone.
pub const ACT_SAY_OF: FactType = FactType::new("info.act.say_of");
/// On whom a tale is laid, if not on whom the teller has it from: a lie.
pub const ACT_SAY_AS: FactType = FactType::new("info.act.say_as");
/// How lonely a mind feels (Amendment A-61): a level.
pub const FELT_LONELINESS: FactType = FactType::new("info.self.loneliness");
/// A post one believes nobody holds (Amendment A-65): a fact about the pair (mind, job), the store
/// it is worked for.
pub const OPEN_POST: FactType = FactType::new("info.belief.open_post");
/// How much coin one has to spend (Amendment A-64): one's own and one's household's.
pub const FELT_COIN: FactType = FactType::new("info.self.coin");
/// The household one belongs to.
pub const FELT_HOUSEHOLD: FactType = FactType::new("info.self.household");
/// The town one belongs to.
pub const FELT_TOWN: FactType = FactType::new("info.self.town");
/// How lonely a mind is — **Living Systems'**.
pub const LIVING_LONELINESS: FactType = FactType::new("living.vital.loneliness");
/// That a body lies down to rest — **Living Systems'**.
pub const LIVING_REST: FactType = FactType::new("living.act.rest");
/// Where a body is within its place — **Physical Reality's**.
pub const PHYS_POSITION: FactType = FactType::new("physical.space.position");

/// How angry a mind feels with someone (Amendment A-60): a fact about a pair, a level (A-20).
pub const FELT_ANGER: FactType = FactType::new("info.self.anger");
/// How grateful it feels to someone.
pub const FELT_GRATITUDE: FactType = FactType::new("info.self.gratitude");
/// How guilty it feels over someone.
pub const FELT_GUILT: FactType = FactType::new("info.self.guilt");
/// How it grieves for someone.
pub const FELT_GRIEF: FactType = FactType::new("info.self.grief");
/// How afraid it is of someone (Amendment A-87).
pub const FELT_FEAR: FactType = FactType::new("info.self.fear");
/// How proud it feels.
pub const FELT_PRIDE: FactType = FactType::new("info.self.pride");
/// Each feeling about someone, as Living Systems has it, and as the mind knows it.
pub const FEELINGS: &[(FactType, FactType)] = &[
    (FactType::new("living.feeling.anger"), FELT_ANGER),
    (FactType::new("living.feeling.gratitude"), FELT_GRATITUDE),
    (FactType::new("living.feeling.guilt"), FELT_GUILT),
    (FactType::new("living.feeling.grief"), FELT_GRIEF),
    (FactType::new("living.feeling.fear"), FELT_FEAR),
];
/// How a mind's days have been, all in all (Amendment A-101), as it knows it.
pub const FELT_MOOD: FactType = FactType::new("info.self.mood");
/// The same — **Living Systems'**.
pub const LIVING_MOOD: FactType = FactType::new("living.vital.mood");
/// How ill one is — **Living Systems'** (Amendment A-115).
pub const LIVING_SICKNESS: FactType = FactType::new("living.vital.sickness");
/// The course of one's illness: `[as bad as it gets, whether it eases, when it began]` — **Living
/// Systems'**.
pub const LIVING_COURSE: FactType = FactType::new("living.vital.sickness.course");
/// That someone was looked after, and by whom — **Living Systems'**.
pub const LIVING_TENDED: FactType = FactType::new("living.vital.tended");
/// How much of one's strength and pace one has — **Living Systems'** (Amendment A-116).
pub const LIVING_VIGOUR: FactType = FactType::new("living.capability.vigour");
/// How far one is from grown — **Living Systems'** (Amendment A-117).
pub const LIVING_YOUTH: FactType = FactType::new("living.vital.youth");
/// Whether one is too young to walk — **Living Systems'**.
pub const LIVING_INFANT: FactType = FactType::new("living.vital.infant");
/// Whoever has just been born, naming who bore them — **Living Systems'** (Amendment A-118).
pub const LIVING_BIRTH: FactType = FactType::new("living.birth");
/// Whose child one is (a fact about a pair) — **Living Systems'**.
pub const LIVING_PARENT: FactType = FactType::new("living.parent");
/// How far one is from grown, as [`SEEMS_YOUNG`]; nothing, for the grown.
pub const FELT_YOUTH: FactType = FactType::new("info.self.youth");
/// Whose child one is (a fact about a pair).
pub const BORN_OF: FactType = FactType::new("info.self.born_of");
/// How far from grown someone is, in hundredths of a percent, whom one has met (a fact about a pair);
/// 10,000 more, for one too young to walk; and nought, for whom one, being grown, knew as a child.
pub const SEEMS_YOUNG: FactType = FactType::new("info.belief.seems_young");
/// How ill one feels.
pub const FELT_SICKNESS: FactType = FactType::new("info.self.sickness");
/// How much vigour one feels one has.
pub const FELT_VIGOUR: FactType = FactType::new("info.self.vigour");
/// How ill someone seemed when one last had them by (a fact about a pair).
pub const SEEMS_ILL: FactType = FactType::new("info.belief.seems_ill");
/// How someone seemed when one last had them by (Amendment A-101): of the pair (mind, them), as
/// [`LIVING_MOOD`].
pub const SEEMS: FactType = FactType::new("info.belief.seems");
/// What a mind makes of the kind of person someone is (Amendment A-105), from −10,000 to 10,000: of
/// the pair (mind, them). None, if it makes nothing of them either way.
pub const RESPECT: FactType = FactType::new("info.respect");
/// What a mind takes someone to be like (Amendment A-125): of the pair (mind, them), a set of
/// `[dial, where it thinks it stands, 0]`; as anyone's, where there is none.
pub const IMPRESSION: FactType = FactType::new("info.belief.character");
/// What a mind makes of someone's word (Amendment A-106), as [`RESPECT`].
pub const TRUST: FactType = FactType::new("info.trust");
/// What someone last told another of the bond between them (Amendment A-109): of the pair (who said
/// it, to whom), `[the kind of bond, the tick, 0]`, the kind being nought if it is over.
pub const PLEDGED: FactType = FactType::new("info.pledged");
/// How a mind is bound to another, as it knows it (Amendment A-109): of the pair (mind, them).
pub const BONDED: FactType = FactType::new("info.self.bond");
/// Who told a mind a tale in confidence (Amendment A-108): of the pair (mind, tale).
pub const CONFIDED: FactType = FactType::new("info.belief.confided");
/// Whom a mind told of a tale in confidence: of the pair (mind, tale).
pub const CONFIDED_TO: FactType = FactType::new("info.self.confided_to");
/// How ashamed a mind is (Amendment A-107), as it knows it.
pub const FELT_SHAME: FactType = FactType::new("info.self.shame");
/// The same — **Living Systems'**.
pub const LIVING_SHAME: FactType = FactType::new("living.feeling.shame");
/// How proud a mind is — **Living Systems'**.
pub const LIVING_PRIDE: FactType = FactType::new("living.feeling.pride");

/// A tale a mind believes (Amendment A-59): a fact about the pair (mind, tale), `[how sure, whom it
/// has it from, 0]` — sure in hundredths of a percent, and from itself, if it saw or did it.
pub const TALE: FactType = FactType::new("info.belief.tale");
/// What a tale says was done: one of the kinds in [`crate::tales`]. A tale is a thing of its own, the
/// same for all who believe it. A mind knows what it says only if it believes it.
pub const TALE_KIND: FactType = FactType::new("info.tale.kind");
/// Who did it, in the tale.
pub const TALE_BY: FactType = FactType::new("info.tale.by");
/// To whom it was done, in the tale: whom it struck, whose thing it was.
pub const TALE_TO: FactType = FactType::new("info.tale.to");
/// The thing it was done to, in the tale.
pub const TALE_OF: FactType = FactType::new("info.tale.of");
/// When, in the tale: milliseconds of world time.
pub const TALE_WHEN: FactType = FactType::new("info.tale.when");
/// What a body last did to someone or to what is someone's — **Physical Reality's** (A-59).
pub const PHYS_DID: FactType = FactType::new("physical.body.did");
/// A purse — **Economy's** (Amendment A-64).
pub const ECON_COIN: FactType = FactType::new("economy.coin");
/// What a material costs at a store — **Economy's** (Amendment A-64).
pub const ECON_PRICE: FactType = FactType::new("economy.price");
/// What one last took from a store without paying, of the pair — **Economy's** (Amendment A-64).
pub const ECON_UNPAID: FactType = FactType::new("economy.unpaid");
/// A person's household — **Society's** (Amendment A-64).
pub const SOC_HOUSEHOLD: FactType = FactType::new("society.household");
/// The town one is the head of (Amendment A-67).
pub const FELT_HEADS: FactType = FactType::new("info.self.heads");
/// What a town did about someone — **Society's** (Amendment A-67).
pub const SOC_SENTENCE: FactType = FactType::new("society.sentence");
/// Whether nobody holds a job — **Society's** (Amendment A-65).
pub const SOC_JOB_OPEN: FactType = FactType::new("society.job.open");
/// Who held a job last — **Society's** (Amendment A-65).
pub const SOC_JOB_LAST: FactType = FactType::new("society.job.last");
/// What a recipe needs — **Economy's** (Amendment A-17).
pub const ECON_RECIPE_NEEDS: FactType = FactType::new("economy.recipe.needs");
/// What a recipe makes — **Economy's** (Amendment A-17).
pub const ECON_RECIPE_MAKES: FactType = FactType::new("economy.recipe.makes");
/// Where a recipe is made — **Economy's** (Amendment A-17).
pub const ECON_RECIPE_AT: FactType = FactType::new("economy.recipe.at");
/// That one has been cast out of a town (Amendment A-95): a fact about the pair (mind, town).
pub const CAST_OUT: FactType = FactType::new("info.self.cast_out");
/// That it would have one back (Amendment A-139), till one is of it again.
pub const LET_BACK: FactType = FactType::new("info.self.let_back");
/// Another town one could go to, being cast out: a fact about the pair (mind, town), whoever told one
/// the way.
pub const REFUGE: FactType = FactType::new("info.belief.refuge");
/// Who heads a town — **Society's** (Amendment A-64).
pub const SOC_HEAD: FactType = FactType::new("society.head");
/// A person's town — **Society's** (Amendment A-64).
pub const SOC_MEMBER: FactType = FactType::new("society.member_of");
/// To whom, or to what — **Physical Reality's**.
pub const PHYS_DID_TO: FactType = FactType::new("physical.body.did_to");

/// What another gave one their word to do (Amendment A-77): a fact about the pair (whom it was given,
/// who gave it), `[what was asked, of what, 0]`. By its tick, since when one waits.
pub const PROMISED: FactType = FactType::new("info.promised");
/// What two people are to each other — **Society's** (Amendment A-11).
pub const SOC_BOND: FactType = FactType::new("society.bond");
/// What someone came into from someone dead, of the pair — **Economy's** (Amendment A-89).
pub const ECON_ESTATE: FactType = FactType::new("economy.estate");
/// The intent to take up a post — **Society's** (Amendment A-65).
pub const SOC_ACT_TAKE_POST: FactType = FactType::new("society.act.take_post");
/// How a mind goes about things, `[style, dial, 0]` — **decision systems'** (Amendment A-51).
pub const MIND_STYLE: FactType = FactType::new("mind.style");
/// What a mind is driven by, `[motive, dial, 0]` — **decision systems'** (Amendment A-51).
pub const MIND_MOTIVE: FactType = FactType::new("mind.motive");
/// What a mind wants of its life — **Minds'** (Amendment A-113).
pub const MIND_AMBITION: FactType = FactType::new("mind.ambition");

/// Every fact type this layer owns.
pub const OWNED: &[FactType] = &[
    CAST_OUT,
    LET_BACK,
    REFUGE,
    TALE_MADE_UP,
    TOWN_HEAD,
    TOWN_GOVERNMENT,
    TOWN_TERM,
    TOWN_PEOPLE,
    TOWN_RISING,
    TOWN_GATHERING,
    TOWN_GATHERS_AT,
    TOWN_MOURNS,
    NAME,
    KEEPS,
    SEEMS_GUEST,
    TALE_AMID,
    FELT_SEAT,
    FELT_PURSE,
    PROMISED,
    IN_EARSHOT,
    HEARD,
    TALKED,
    TALE_FROM,
    ACT_SAY,
    ACT_SAY_TO,
    ACT_SAY_OF,
    ACT_SAY_AS,
    FELT_LONELINESS,
    OPEN_POST,
    FELT_HEADS,
    FELT_COIN,
    FELT_HOUSEHOLD,
    FELT_TOWN,
    FELT_ANGER,
    FELT_GRATITUDE,
    FELT_GUILT,
    FELT_GRIEF,
    FELT_FEAR,
    FELT_PRIDE,
    FELT_MOOD,
    FELT_SICKNESS,
    FELT_VIGOUR,
    SEEMS_ILL,
    SEEMS_YOUNG,
    FELT_YOUTH,
    BORN_OF,
    FELT_SHAME,
    SEEMS,
    RESPECT,
    IMPRESSION,
    TRUST,
    PLEDGED,
    BONDED,
    CONFIDED,
    CONFIDED_TO,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    TALE_WHEN,
    FELT_RESTLESSNESS,
    FELT_HEAT,
    FELT_HEAT_FROM,
    PERIL_OF,
    HARDNESS,
    LOOSE,
    TOOL_QUALITY,
    HELD,
    FIXTURE,
    WALLED,
    LIES_AT,
    GROUND,
    INTEGRITY,
    OWNER,
    WORK_ROLE,
    WORK_CARRIES,
    WORK_MAKES,
    WORK_FROM,
    WORK_TO,
    WORK_KEEP,
    WORK_HOURS,
    RECIPE_NEEDS,
    RECIPE_MAKES,
    RECIPE_AT,
    FELT_HUNGER,
    NUTRITION,
    YIELDS,
    STOCK,
    MADE_OF,
    IN_SIGHT,
    PLACE_OF,
    LEADS_TO,
    OPEN,
    WARMTH_OF,
    FELT_BODY_HEAT,
    FELT_FATIGUE,
    FELT_HEALTH,
    FELT_NEED,
    FELT_NEED_MET_BY,
    AFFECTION,
    GOING_TO,
    BLOCKED,
    REFUSED,
];

// ---- Perceived: other owners' facts, read by their published ids (Vol. III Ch. 12 §12.1).

/// What a body could see — **Physical Reality's**.
pub const PHYS_IN_VIEW: FactType = FactType::new("physical.sense.in_view");
/// The place a body took in whole when its view was taken — **Physical Reality's** (Amendment
/// A-40).
pub const PHYS_SEEN_WHOLE: FactType = FactType::new("physical.sense.seen_whole");
/// An entity's immediate container — **Physical Reality's**.
pub const PHYS_CONTAINED_IN: FactType = FactType::new("physical.space.contained_in");
/// Where an opening leads — **Physical Reality's**.
pub const PHYS_LEADS_TO: FactType = FactType::new("physical.space.leads_to");
/// How hungry an organism is — **Living Systems'**.
pub const LIVING_HUNGER: FactType = FactType::new("living.vital.hunger");
/// How much a material feeds — **Physical Reality's** material property.
pub const PHYS_NUTRITION: FactType = FactType::new("physical.material.nutrition");
/// What a deposit yields — **Resources'**.
pub const RES_YIELD: FactType = FactType::new("resources.yield.made_of");
/// A deposit's stock in hundredths of a unit — **Resources'**.
pub const RES_STOCK: FactType = FactType::new("resources.stock");
/// What a thing is made of — **Physical Reality's** (a set of materials).
pub const PHYS_MADE_OF: FactType = FactType::new("physical.material.made_of");
/// Whether an opening is open (absent means open) — **Physical Reality's**.
pub const PHYS_PORTAL_OPEN: FactType = FactType::new("physical.space.portal_open");
/// A place's air temperature, centidegrees — **Physical Reality's**.
pub const PHYS_TEMPERATURE: FactType = FactType::new("physical.environment.temperature");
/// Where a body is asked to travel — **Physical Reality's** intent.
pub const PHYS_TRAVEL_TO: FactType = FactType::new("physical.travel.to");
/// Whether a body's travel is blocked — **Physical Reality's** report.
pub const PHYS_TRAVEL_BLOCKED: FactType = FactType::new("physical.travel.blocked");
/// The openings a body last passed and the open places it last crossed the edge of — **Physical
/// Reality's** (a set; Amendment A-71).
pub const PHYS_CAME_BY: FactType = FactType::new("physical.travel.came_by");
/// What a body last could not do — **Physical Reality's** report.
pub const PHYS_ACT_REFUSED: FactType = FactType::new("physical.act.refused");
/// An organism's body heat, centidegrees — **Living Systems'**.
pub const LIVING_BODY_HEAT: FactType = FactType::new("living.vital.body_heat");
/// A need that arose, about its object — **Living Systems'** (a fact about a pair).
pub const LIVING_NEED: FactType = FactType::new("living.need");
/// That need's kind, an entity — **Living Systems'** (a fact about a pair).
pub const LIVING_NEED_KIND: FactType = FactType::new("living.need.kind");
/// How a kind of need is met — **Living Systems'** (on the kind).
pub const LIVING_KIND_MET_BY: FactType = FactType::new("living.need_kind.met_by");
/// A mind's temperament, `[a, b, c]` — **decision systems'**.
pub const MIND_TEMPERAMENT: FactType = FactType::new("mind.temperament");
/// Whether a body can move — **Physical Reality's**.
pub const PHYS_MOBILE: FactType = FactType::new("physical.body.mobile");
/// Whether a body is solid: a fixture, not a thing one carries off — **Physical Reality's**.
pub const PHYS_SOLID: FactType = FactType::new("physical.body.solid");
/// The deposit a body last picked from — **Physical Reality's** report.
pub const PHYS_PICKED: FactType = FactType::new("physical.body.picked");
/// How tired an organism is — **Living Systems'**.
pub const LIVING_FATIGUE: FactType = FactType::new("living.vital.fatigue");
/// How alive an organism is — **Living Systems'**; zero is dead.
pub const LIVING_HEALTH: FactType = FactType::new("living.vital.health");
/// Who owns a thing — **Economy's**.
pub const ECON_OWNER: FactType = FactType::new("economy.owner");
/// The job a person holds — **Society's**.
pub const SOC_ROLE: FactType = FactType::new("society.role");
/// A carry job's goods — **Society's**.
pub const SOC_JOB_CARRIES: FactType = FactType::new("society.job.carries");
/// A make job's recipe — **Society's**.
pub const SOC_JOB_MAKES: FactType = FactType::new("society.job.makes");
/// Where a carry job gets its goods — **Society's**.
pub const SOC_JOB_FROM: FactType = FactType::new("society.job.from");
/// A job's store — **Society's**.
pub const SOC_JOB_TO: FactType = FactType::new("society.job.to");
/// How many goods a job keeps — **Society's**.
pub const SOC_JOB_KEEP: FactType = FactType::new("society.job.keep");
/// A job's hours — **Society's**.
pub const SOC_JOB_HOURS: FactType = FactType::new("society.job.hours");
/// How hard a material is — **Physical Reality's** (Amendment A-45).
pub const PHYS_HARDNESS: FactType = FactType::new("physical.material.hardness");
/// Whether a place is walled — **Physical Reality's**.
pub const PHYS_ENCLOSED: FactType = FactType::new("physical.space.enclosed");
/// Whether an entity is a place one can be in — **Physical Reality's**.
pub const PHYS_PLACE: FactType = FactType::new("physical.space.place");
/// What a place's ground is made of — **Physical Reality's** (A-42).
pub const PHYS_GROUND: FactType = FactType::new("physical.space.ground");
/// Whether a place is paved over, so its ground cannot be dug — **Physical Reality's**.
pub const PHYS_PAVED: FactType = FactType::new("physical.space.paved");
/// How whole a thing is — **Physical Reality's** (A-27).
pub const PHYS_INTEGRITY: FactType = FactType::new("physical.body.integrity");

/// How far an organism can see, centimetres — **Living Systems'**. Whoever has it perceives.
pub const LIVING_SIGHT_RANGE: FactType = FactType::new("living.sense.sight_range");
/// How much heat a body takes from fire (Amendment A-28).
pub const PHYS_HEAT_EXPOSURE: FactType = FactType::new("physical.body.heat_exposure");
/// The fire it takes most of it from (Amendment A-57).
pub const PHYS_HEAT_FROM: FactType = FactType::new("physical.body.heat_from");
/// How thick the smoke is in a place (Amendment A-32).
pub const PHYS_SMOKE: FactType = FactType::new("physical.environment.smoke");
/// How fiercely a thing burns (Amendment A-28).
pub const PHYS_BURNING: FactType = FactType::new("physical.fire.burning");
/// That a fire is kept.
pub const PHYS_KEPT_FIRE: FactType = FactType::new("physical.fire.kept");

/// How `mind`'s dial `which` of `fact`, [`MIND_MOTIVE`] or [`MIND_STYLE`], stands; ordinary, if it has
/// none.
pub(crate) fn dial(
    view: &dyn kernel::system::CommittedView,
    mind: kernel::identity::EntityId,
    fact: FactType,
    which: i64,
) -> i64 {
    let held = view.read_all(kernel::fact::FactKey::new(mind, fact));
    let mut held = held.into_iter().filter_map(|f| f.value.as_vec3());
    held.find(|[w, _, _]| *w == which)
        .map_or(ORDINARY, |[_, dial, _]| dial)
}

/// A dial's middle (Amendment A-51).
pub(crate) const ORDINARY: i64 = 50;
/// The dials of style that say how well one remembers, and how readily one believes (Amendment A-123).
pub(crate) const MEMORY: i64 = 7;
/// How readily one believes what one is told.
pub(crate) const TRUSTFULNESS: i64 = 11;
