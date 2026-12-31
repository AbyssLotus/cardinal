//! # Society domain -- Vol. III Ch. 5
//!
//! Owns (Appendix A): kinship, households, settlements, roles, reputation, membership — and,
//! first, bonds between persons (Amendment A-11): two people become lovers when each has grown
//! fond enough of the other, and part when both have cooled; and jobs (Amendment A-18): the kinds
//! of work the world declares, and who holds which; and what becomes of a job, or a town's
//! headship, when whoever held it dies (Amendment A-65).
//!
//! Must be cleanly absent when disabled (Vol. IV Ch. 2 selection): worlds that switch
//! this domain off carry no trace of it -- Pelagia is watching (Vol. IV Ch. 8 §8.3).
//!
//! **Domains never import domains** (Vol. V Ch. 1 §1.1, rule 2). This crate depends on
//! `kernel` and nothing else in the workspace; cross-domain effect happens through
//! committed proposals and events, never direct calls (Vol. III Ch. 12 §12.1). How fond one
//! person is of another is the information layer's (Appendix A, Ruling 2), read here by its
//! published id.

use kernel::domain::{Domain, ResolveError, Resolved, ValidationError};
use kernel::fact::FactType;
use kernel::proposal::Change;
use kernel::system::System;
use kernel::time::SimClock;
use kernel::value::Value;

/// Fact-type declarations owned by the Society domain (Appendix A), and the facts of other
/// owners it reads by id.
pub mod schema {
    use kernel::fact::FactType;

    /// A bond between two persons (Amendment A-11): a fact about a pair, held both ways, whose
    /// value is the kind of bond — [`LOVERS`]. Its history is the chronicle's.
    pub const BOND: FactType = FactType::new("society.bond");

    /// The bond of lovers.
    pub const LOVERS: i64 = 1;
    /// [`BOND`]: kin, by birth or by house: given with the world, and never courted (A-61).
    pub const KIN: i64 = 2;
    /// [`BOND`]: married (Amendment A-110).
    pub const SPOUSES: i64 = 3;
    /// Whoever has just been born, naming who bore them — **Living Systems'** (Amendment A-118).
    pub const BIRTH: FactType = FactType::new("living.birth");
    /// Whose child someone is (a fact about a pair) — **Living Systems'**.
    pub const PARENT: FactType = FactType::new("living.parent");
    /// How far someone is from being grown; nothing, of the grown — **Living Systems'**.
    pub const YOUTH: FactType = FactType::new("living.vital.youth");
    /// To leave one's town for good (Amendment A-114): a request.
    pub const ACT_LEAVE_TOWN: FactType = FactType::new("society.act.leave_town");
    /// The household someone left to live with whoever they married (Amendment A-110).
    pub const CAME_FROM: FactType = FactType::new("society.came_from");
    /// What one last told another of the bond between them (Amendment A-109) — **the information
    /// layer's**: of the pair (who said it, to whom), `[the kind of bond, the tick]`, no kind for none.
    pub const PLEDGED: FactType = FactType::new("info.pledged");

    /// The job a person holds (Amendment A-18): a role, naming a job kind.
    pub const ROLE: FactType = FactType::new("society.role");
    /// A *carry* job's goods: the material it brings to its store.
    pub const JOB_CARRIES: FactType = FactType::new("society.job.carries");
    /// A *make* job's recipe: what it keeps its store supplied with.
    pub const JOB_MAKES: FactType = FactType::new("society.job.makes");
    /// Where a *carry* job gets its goods: a deposit, or a place.
    pub const JOB_FROM: FactType = FactType::new("society.job.from");
    /// A job's store: the place its goods go to.
    pub const JOB_TO: FactType = FactType::new("society.job.to");
    /// How many of its goods a job keeps in its store.
    pub const JOB_KEEP: FactType = FactType::new("society.job.keep");
    /// A job's hours, as seconds into the day `[from, to, 0]`; wrapping past midnight when
    /// `from > to`.
    pub const JOB_HOURS: FactType = FactType::new("society.job.hours");

    /// Whether nobody living holds a job (Amendment A-65).
    pub const JOB_OPEN: FactType = FactType::new("society.job.open");
    /// Who held a job last, before it fell open.
    pub const JOB_LAST: FactType = FactType::new("society.job.last");
    /// A request to take up a job (Amendment A-65), by whoever would do it.
    pub const ACT_TAKE_POST: FactType = FactType::new("society.act.take_post");
    /// The head of a town's judgement on someone (Amendment A-67): a request about the pair (head,
    /// judged), `[kind, coin, whom they wronged]`, of the kinds in [`crate::judgement`].
    pub const ACT_JUDGE: FactType = FactType::new("society.act.judge");
    /// What a town last did about someone: a fact about the pair (town, judged), as in
    /// [`ACT_JUDGE`].
    pub const SENTENCE: FactType = FactType::new("society.sentence");
    /// A body's health — **Living's** (A-10).
    pub const HEALTH: FactType = FactType::new("living.vital.health");
    /// A mind's motives — **Minds'** (A-51).
    pub const MOTIVE: FactType = FactType::new("mind.motive");
    /// How angry one is with another — **Living Systems'** (Amendment A-60).
    pub const ANGER: FactType = FactType::new("living.feeling.anger");
    /// What someone takes another to be like, `[dial, where they think it stands, 0]` — **the information
    /// layer's** (Amendment A-125).
    pub const IMPRESSION: FactType = FactType::new("info.belief.character");
    /// What a person makes of another (Amendment A-105) — **the information layer's**.
    pub const RESPECT: FactType = FactType::new("info.respect");
    /// A person's temperament — **Minds'** (A-61): what a person has and a beast has not.
    pub const TEMPERAMENT: FactType = FactType::new("mind.temperament");
    /// Whose a thing is — **Economy's** (A-19).
    pub const OWNER: FactType = FactType::new("economy.owner");

    /// A resident's home, a place (Amendment A-23): a person at the city tier exists only as a
    /// resident record (Appendix A, Ruling 19).
    pub const RESIDENT_HOME: FactType = FactType::new("society.resident.home");
    /// Where a resident works, a place; absent for one who does not.
    pub const RESIDENT_WORK: FactType = FactType::new("society.resident.work");
    /// What a resident is doing: [`SLEEPING`], [`AT_HOME`], [`WALKING`], [`WORKING`], [`EATING`].
    pub const RESIDENT_DOING: FactType = FactType::new("society.resident.doing");
    /// Where a resident is doing it — while walking, where they are walking to.
    pub const RESIDENT_AT: FactType = FactType::new("society.resident.at");
    /// The tick what a resident is doing ends: an agenda fact (Amendment A-22).
    pub const RESIDENT_UNTIL: FactType = FactType::new("society.resident.until");
    /// How hungry a resident is: a level (Amendment A-20), in hundredths of a percent.
    pub const RESIDENT_HUNGER: FactType = FactType::new("society.resident.hunger");
    /// How tired a resident is: a level, in hundredths of a percent.
    pub const RESIDENT_FATIGUE: FactType = FactType::new("society.resident.fatigue");
    /// How many meals a household's larder holds, on its home.
    pub const LARDER: FactType = FactType::new("society.household.larder");

    /// A household's pantry (Amendment A-26), on its home: the entity its larder becomes in the
    /// scene. A larder with none cannot come into the scene.
    pub const PANTRY: FactType = FactType::new("society.household.pantry");
    /// A household's larder coming into the scene as its pantry: on the pantry, naming the home.
    /// Every domain gives the pantry its own facts the tick after it is set.
    pub const PANTRY_CROSSING: FactType = FactType::new("society.pantry.crossing");
    /// A pantry in the scene, naming its home: the larder's meals are the pantry's stock.
    pub const PANTRY_IN_SCENE: FactType = FactType::new("society.pantry.in_scene");
    /// A pantry leaving the scene, naming its home: every other domain lets it go the tick after,
    /// and what it holds is counted back into the larder.
    pub const PANTRY_LEAVING: FactType = FactType::new("society.pantry.leaving");

    /// A place's rung on the residency ladder (Amendment A-24): [`CITY`] or [`SCENE`]. A place
    /// without one takes the rung of the nearest place holding it that has one; with none, it is
    /// in the scene. Policy, set by whoever directs attention; it changes what is computed, never
    /// what is true.
    pub const RESIDENCY: FactType = FactType::new("society.place.residency");
    /// A resident crossing into the scene (Amendment A-24): the place they cross into. Every
    /// domain gives them its own facts the tick after it is set, and Society retires the record.
    pub const RESIDENT_CROSSING: FactType = FactType::new("society.resident.crossing");
    /// A resident in the scene (Amendment A-24): crossed in, and not yet out. The record holds
    /// only who they are; their state is every other domain's.
    pub const RESIDENT_IN_SCENE: FactType = FactType::new("society.resident.in_scene");
    /// A resident leaving the scene (Amendment A-25): the place at the city tier they stand in.
    /// Every other domain lets go of them the tick after it is set, and Society takes up their
    /// record again.
    pub const RESIDENT_LEAVING: FactType = FactType::new("society.resident.leaving");

    /// Asleep, at home.
    pub const SLEEPING: i64 = 1;
    /// At home, awake.
    pub const AT_HOME: i64 = 2;
    /// Walking, to [`RESIDENT_AT`].
    pub const WALKING: i64 = 3;
    /// At work.
    pub const WORKING: i64 = 4;
    /// Eating a meal at home.
    pub const EATING: i64 = 5;

    /// The city tier: people here are resident records.
    pub const CITY: i64 = 1;
    /// The scene: people here are organisms, with bodies and minds.
    pub const SCENE: i64 = 2;

    /// The household a person belongs to (Amendment A-64): what it owns is theirs to use.
    pub const HOUSEHOLD: FactType = FactType::new("society.household");
    /// The town a person or household belongs to (Amendment A-64).
    pub const MEMBER: FactType = FactType::new("society.member_of");
    /// The town a person who belongs nowhere is staying in (Amendment A-95); by its tick, since when.
    pub const STAYING: FactType = FactType::new("society.staying");
    /// Who heads a town (Amendment A-64).
    pub const HEAD: FactType = FactType::new("society.head");

    /// How a town is governed (Amendment A-129): `[the way it comes by its head, for how many days, how
    /// many sit with them]`, of the ways in [`crate::rule`]; nought days for life. A town without one has
    /// whoever its people think best of, for life.
    pub const GOVERNMENT: FactType = FactType::new("society.government");
    /// By what right a town's head has it, by custom or by force (Amendment A-129); by its tick, since
    /// when, or since when again.
    pub const TERM: FactType = FactType::new("society.term");
    /// On which town's council someone sits (Amendment A-129).
    pub const SEAT: FactType = FactType::new("society.seat");
    /// How many grown people a town has (Amendment A-130).
    pub const PEOPLE: FactType = FactType::new("society.people");
    /// That someone has called on a town to be rid of its head (Amendment A-130): `[who, the tick, 0]`.
    pub const RISING: FactType = FactType::new("society.rising");
    /// How many stand with whoever has risen, and with the head: `[for, against, 0]`.
    pub const SIDES: FactType = FactType::new("society.rising.sides");
    /// Where a town comes together, and every how many days (Amendment A-133): `[a thing or a place,
    /// days, 0]`. Given with the world.
    pub const GATHERS_AT: FactType = FactType::new("society.gathers_at");
    /// That a town is gathered (Amendment A-133): `[what for, whom it is about, whom else]`, of the kinds in
    /// [`crate::gatherings`].
    pub const GATHERING: FactType = FactType::new("society.gathering");
    /// What a town knows someone for — **Culture's** (Amendment A-136).
    pub const NAME: FactType = FactType::new("culture.name");
    /// Whom a town mourns (Amendment A-134): whoever of it died last, not long ago.
    pub const MOURNS: FactType = FactType::new("society.mourns");
    /// That a town is to come together over someone, of the pair (town, them): as [`GATHERING`] is.
    pub const CALLED: FactType = FactType::new("society.called");
    /// To call on one's town to be rid of its head, who is named: a request (Amendment A-130).
    pub const ACT_RISE: FactType = FactType::new("society.act.rise");
    /// With whom one stands in a rising: whoever has risen, or the head. It holds until the rising is over.
    pub const ACT_SIDE: FactType = FactType::new("society.act.side");
    /// To be head of one's town no longer: a request.
    pub const ACT_YIELD: FactType = FactType::new("society.act.yield");
    /// Whom one would have at the head of one's town (Amendment A-129). It holds until there is a new one,
    /// or the same again.
    pub const ACT_VOTE: FactType = FactType::new("society.act.vote");
    /// How one would have the town one heads governed, as [`GOVERNMENT`] is (Amendment A-132): a request.
    pub const ACT_GOVERN: FactType = FactType::new("society.act.govern");
    /// How afraid one is of another — **Living Systems'** (Amendment A-87).
    pub const FEAR: FactType = FactType::new("living.feeling.fear");
    /// When someone was born — **Living Systems'** (Amendment A-117).
    pub const BORN: FactType = FactType::new("living.vital.born");
    /// How much coin a purse holds — **Economy's** (Amendment A-64).
    pub const COIN: FactType = FactType::new("economy.coin");

    /// Every fact type this domain owns.
    pub const OWNED: &[FactType] = &[
        GOVERNMENT,
        TERM,
        SEAT,
        PEOPLE,
        RISING,
        SIDES,
        ACT_RISE,
        ACT_SIDE,
        ACT_YIELD,
        ACT_VOTE,
        ACT_GOVERN,
        GATHERS_AT,
        GATHERING,
        CALLED,
        MOURNS,
        RESIDENT_HOME,
        RESIDENT_WORK,
        RESIDENT_DOING,
        RESIDENT_AT,
        RESIDENT_UNTIL,
        RESIDENT_HUNGER,
        RESIDENT_FATIGUE,
        RESIDENT_CROSSING,
        RESIDENT_IN_SCENE,
        RESIDENT_LEAVING,
        RESIDENCY,
        LARDER,
        PANTRY,
        PANTRY_CROSSING,
        PANTRY_IN_SCENE,
        PANTRY_LEAVING,
        BOND,
        CAME_FROM,
        ACT_LEAVE_TOWN,
        HOUSEHOLD,
        MEMBER,
        STAYING,
        HEAD,
        JOB_OPEN,
        JOB_LAST,
        ACT_TAKE_POST,
        ACT_JUDGE,
        SENTENCE,
        ROLE,
        JOB_CARRIES,
        JOB_MAKES,
        JOB_FROM,
        JOB_TO,
        JOB_KEEP,
        JOB_HOURS,
    ];

    /// How fond one person is of another — **the information layer's** (a fact about a pair).
    pub const AFFECTION: FactType = FactType::new("info.affection");
    /// Where a thing is placed in its container — **Physical Reality's**.
    pub const POSITION: FactType = FactType::new("physical.space.position");
    /// The container a thing is in — **Physical Reality's**.
    pub const CONTAINED_IN: FactType = FactType::new("physical.space.contained_in");
    /// The facts **Physical Reality's** spatial index mirrors, all read to search it: a thing's
    /// size, facing, and motion, besides its place and position.
    pub const BODY_SIZE: FactType = FactType::new("physical.body.size");
    /// Which way a body faces — **Physical Reality's**.
    pub const HEADING: FactType = FactType::new("physical.body.heading");
    /// Where a moving body is headed — **Physical Reality's**.
    pub const MOTION_TARGET: FactType = FactType::new("physical.motion.target");
    /// When it set off — **Physical Reality's**.
    pub const MOTION_START: FactType = FactType::new("physical.motion.start");
    /// When it arrives — **Physical Reality's**.
    pub const MOTION_END: FactType = FactType::new("physical.motion.end");
    /// How hungry an organism is, a level — **Living Systems'**.
    pub const LIVING_HUNGER: FactType = FactType::new("living.vital.hunger");
    /// How tired an organism is, a level — **Living Systems'**.
    pub const LIVING_FATIGUE: FactType = FactType::new("living.vital.fatigue");
    /// How alive an organism is; zero is dead — **Living Systems'**.
    pub const LIVING_HEALTH: FactType = FactType::new("living.vital.health");
    /// Whether an organism has lain down to rest — **Living Systems'** intent.
    pub const LIVING_REST: FactType = FactType::new("living.act.rest");
    /// How much of a material a store holds, in hundredths of a unit — **Resources'** fact about
    /// the pair (store, material) (Amendment A-50).
    pub const HELD: FactType = FactType::new("resources.held");
    /// Whole units of a material delivered to a store, not yet taken in — **Resources'** intent
    /// about the pair (store, material).
    pub const RESTOCK: FactType = FactType::new("resources.act.restock");
    /// One whole unit of what a store holds, in its hundredths — **Resources'**.
    pub const UNIT: i64 = 100;
}

pub mod gatherings;
pub mod judgement;
pub mod kindred;
pub mod leaving;
pub mod pledges;
pub mod posts;
pub mod residents;
pub mod rule;
pub mod seam;
pub mod strangers;

/// Hermetic transformations owned by the Society domain (Vol. V Ch. 3 §3.1).
pub mod systems {
    use crate::schema::{AFFECTION, BOND, HEALTH, LOVERS, SPOUSES, YOUTH};
    use kernel::fact::{Cause, FactKey, FactType, SystemId};
    use kernel::identity::EntityId;
    use kernel::proposal::{Change, Proposal};
    use kernel::system::{Cadence, CommittedView, System, TickContext};
    use kernel::time::Step;
    use kernel::value::Value;
    use std::collections::BTreeSet;

    const COURTSHIP_READS: &[FactType] = &[AFFECTION, BOND, YOUTH, HEALTH];
    const COURTSHIP_WRITES: &[FactType] = &[BOND];

    /// Courtship (Vol. III Ch. 5; Amendment A-11): two persons become lovers when each is fond of
    /// the other past the world's line, and part when both have cooled below a lower one — so love
    /// does not flicker at the edge. Fondness is each one's own opinion; the bond is the
    /// relationship between them, held both ways.
    pub struct Courtship {
        step: Step,
        bond_above: i64,
        part_below: i64,
        spoken: bool,
    }

    impl Courtship {
        /// Bond past `bond_above`, part below `part_below` (hundredths of a percent of
        /// fondness, on both sides), stepping as `step` says; or only drift apart, where love has to
        /// be `spoken` of (Amendment A-109).
        pub const fn new(step: Step, bond_above: i64, part_below: i64, spoken: bool) -> Self {
            Self {
                step,
                bond_above,
                part_below,
                spoken,
            }
        }
    }

    fn fondness(view: &dyn CommittedView, of: EntityId, for_: EntityId) -> i64 {
        view.read(FactKey::pair(of, AFFECTION, for_))
            .and_then(|f| f.value.as_int())
            .unwrap_or(0)
    }

    impl System for Courtship {
        fn id(&self) -> SystemId {
            SystemId::new("society.courtship")
        }
        fn reads(&self) -> &'static [FactType] {
            COURTSHIP_READS
        }
        fn writes(&self) -> &'static [FactType] {
            COURTSHIP_WRITES
        }
        fn cadence(&self) -> Cadence {
            self.step.cadence()
        }
        fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
            // Every pair someone is fond of, or bonded to — each pair once, lower id first.
            let mut pairs: BTreeSet<(EntityId, EntityId)> = BTreeSet::new();
            for fact in [AFFECTION, BOND] {
                for a in view.entities_with(fact) {
                    for (b, _) in view.read_about(a, fact) {
                        if a != b {
                            pairs.insert((a.min(b), a.max(b)));
                        }
                    }
                }
            }
            let mut out = Vec::new();
            let mut both_ways = |a: EntityId, b: EntityId, change: Change, why: &'static str| {
                for (x, y) in [(a, b), (b, a)] {
                    // Because of what each has come to feel (Amendment A-55).
                    out.push(
                        Proposal::new(
                            self.id(),
                            FactKey::pair(x, BOND, y),
                            ctx.basis_tick(),
                            change,
                            Cause::new(why),
                        )
                        .because(FactKey::pair(x, AFFECTION, y))
                        .because(FactKey::pair(y, AFFECTION, x)),
                    );
                }
            };
            // One love at a time (Amendment A-61): who is spoken for, now or as of this step.
            let bond = |a, b| {
                view.read(FactKey::pair(a, BOND, b))
                    .and_then(|f| f.value.as_int())
            };
            let mut taken: BTreeSet<EntityId> = view
                .entities_with(BOND)
                .into_iter()
                .filter(|a| {
                    view.read_about(*a, BOND)
                        .iter()
                        .any(|(_, f)| [LOVERS, SPOUSES].map(Value::Int).contains(&f.value))
                })
                .collect();
            // Love is for the grown (Amendment A-117).
            let young = |who| view.read(FactKey::new(who, YOUTH)).is_some();
            for (a, b) in pairs {
                let (ab, ba) = (fondness(view, a, b), fondness(view, b, a));
                let wed = bond(a, b) == Some(SPOUSES);
                if bond(a, b).is_some_and(|b| b != LOVERS) && !wed {
                    continue; // kin
                }
                let bonded = bond(a, b).is_some();
                let grown = !young(a) && !young(b);
                let free = grown && !self.spoken && !taken.contains(&a) && !taken.contains(&b);
                if free && ab >= self.bond_above && ba >= self.bond_above {
                    taken.extend([a, b]);
                    both_ways(a, b, Change::Set(Value::Int(LOVERS)), "fell_in_love");
                } else if bonded && ab < self.part_below && ba < self.part_below {
                    let died = |who| {
                        let health = view.read(FactKey::new(who, HEALTH));
                        health.is_some_and(|f| f.value == Value::Int(0))
                    };
                    // The married do not just drift apart (Amendment A-110).
                    if wed && !died(a) && !died(b) {
                        continue;
                    }
                    let why = if died(a) || died(b) {
                        "outlived"
                    } else {
                        "parted"
                    };
                    both_ways(a, b, Change::Tombstone, why);
                }
            }
            out
        }
    }
}

/// The rules Society's bonds follow, all from the world package (Vol. IV Ch. 2 §2.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SocietyConfig {
    /// The world's clock.
    pub clock: SimClock,
    /// How often bonds are made and broken, in seconds of simulated time.
    pub courtship_step_seconds: u64,
    /// Fondness, both ways, past which two persons become lovers (hundredths of a percent).
    pub bond_above: i64,
    /// Fondness, both ways, below which lovers part.
    pub part_below: i64,
    /// Whether people become lovers by saying so, and not of themselves (Amendment A-109).
    pub courting: bool,
    /// The rhythm residents at the city tier live by (Amendment A-23), if the world has any.
    pub rhythm: Option<residents::RhythmRules>,
    /// What becomes of the judged (Amendment A-67), if anyone is.
    pub judgement: Option<judgement::JudgementRules>,
    /// How a town comes by its head, and is rid of one (Amendment A-130), if ever.
    pub heads: Option<rule::HeadRules>,
    /// When a stranger comes to belong to a town (Amendment A-95), if by staying.
    pub strangers: Option<strangers::StrangerRules>,
    /// When towns come together (Amendment A-133), if ever.
    pub gatherings: Option<gatherings::GatheringRules>,
    /// Whether whoever is let back has yet to come home (Amendment A-139).
    pub returning: bool,
}

/// The Society domain, plugged into the kernel as the owner of bonds between persons.
pub struct SocietyDomain {
    config: SocietyConfig,
}

impl SocietyDomain {
    /// Configure the domain.
    pub fn new(config: SocietyConfig) -> Self {
        Self { config }
    }
}

impl Domain for SocietyDomain {
    fn name(&self) -> &'static str {
        "society"
    }

    fn owns(&self, fact_type: FactType) -> bool {
        schema::OWNED.contains(&fact_type)
    }

    fn systems(&self) -> Vec<Box<dyn System>> {
        let c = self.config;
        let mut systems: Vec<Box<dyn System>> = vec![Box::new(systems::Courtship::new(
            c.clock.step(c.courtship_step_seconds.saturating_mul(1000)),
            c.bond_above,
            c.part_below,
            c.courting,
        ))];
        systems.push(Box::new(leaving::Leaving));
        systems.push(Box::new(kindred::Kindred::new(c.clock)));
        if c.courting {
            systems.push(Box::new(pledges::Pledges));
        }
        let hourly = c.clock.step(3_600_000);
        systems.push(Box::new(posts::Posts::new(hourly)));
        systems.push(Box::new(rule::Rule::new(c.clock, hourly, c.heads)));
        if let Some(rules) = c.strangers {
            systems.push(Box::new(strangers::Strangers::new(c.clock, hourly, rules)));
        }
        if let Some(rules) = c.gatherings {
            systems.push(Box::new(gatherings::Gatherings::new(c.clock, rules)));
        }
        if let Some(rules) = c.judgement {
            systems.push(Box::new(judgement::Judgement::new(
                c.clock,
                rules,
                c.returning,
            )));
        }
        if let Some(rules) = c.rhythm {
            systems.push(Box::new(residents::Rhythm::new(c.clock, rules)));
            systems.push(Box::new(seam::Crossing::new(c.clock, rules)));
        }
        systems
    }

    fn agenda(&self) -> Vec<FactType> {
        // A resident is attended to when what they are doing ends (Amendment A-23), and found
        // where they are when attention arrives there (Amendment A-24).
        vec![schema::RESIDENT_UNTIL, schema::RESIDENT_AT]
    }

    fn compose(
        &self,
        fact_type: FactType,
        _current: Option<Value>,
        changes: &[Change],
    ) -> Result<Resolved, ResolveError> {
        // A fresh request outlives the clearing of the one just judged (Ruling 13).
        let wishes: Vec<Change> = changes
            .iter()
            .copied()
            .filter(|c| !matches!(c, Change::Tombstone))
            .collect();
        let changes = match [
            schema::ACT_TAKE_POST,
            schema::ACT_JUDGE,
            schema::ACT_RISE,
            schema::ACT_SIDE,
            schema::ACT_YIELD,
            schema::ACT_VOTE,
            schema::ACT_GOVERN,
        ]
        .contains(&fact_type)
            && !wishes.is_empty()
        {
            true => &wishes[..],
            // Cast out in the very tick one took up a post, one has none (Amendment A-67).
            false if fact_type == schema::ROLE && wishes.len() < changes.len() => {
                &[Change::Tombstone][..]
            }
            // Let back by one town as one comes to belong to another, one is of the first asked for
            // (Amendment A-68).
            false if fact_type == schema::MEMBER && wishes.len() > 1 => &wishes[..1],
            // Gone from a town in the very tick one would have been of another, one is of that one.
            false if fact_type == schema::MEMBER && wishes.len() == 1 => &wishes[..],
            // Over, or cast out, in the very tick one came together or moved in, it is over; and what
            // ends twice at once has ended (Amendment A-111).
            false
                if [schema::BOND, schema::HOUSEHOLD, schema::CAME_FROM].contains(&fact_type)
                    && wishes.len() < changes.len() =>
            {
                &[Change::Tombstone][..]
            }
            false => changes,
        };
        match changes {
            [Change::Set(v) | Change::Create(v)] => Ok(Resolved::Write(*v)),
            [Change::Tombstone] => Ok(Resolved::Tombstone),
            [_] => Err(ResolveError::new(
                "a bond or a role is made or broken, never adjusted",
            )),
            _ => Err(ResolveError::new(
                "two competing changes to one bond or role",
            )),
        }
    }

    fn validate(&self, fact_type: FactType, value: &Resolved) -> Result<(), ValidationError> {
        if fact_type == schema::BOND && matches!(value, Resolved::Write(v) if v.as_int().is_none())
        {
            return Err(ValidationError::new("a bond is of a kind, given by number"));
        }
        if fact_type == schema::ROLE
            && matches!(value, Resolved::Write(v) if !matches!(v, Value::Entity(_)))
        {
            return Err(ValidationError::new("a role names a job"));
        }
        if fact_type == schema::RESIDENCY
            && matches!(value, Resolved::Write(v)
                if !matches!(v, Value::Int(schema::CITY) | Value::Int(schema::SCENE)))
        {
            return Err(ValidationError::new(
                "a place is at the city tier or in the scene",
            ));
        }
        Ok(())
    }
}
