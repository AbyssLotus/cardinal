//! Grounds for quarrel that are no blow and no theft (Vol. III Ch. 5; Amendments A-77, A-79, A-80):
//! a word not kept, a love won by another, a place another has.
//!
//! Each is a tale like any other, had by whoever has the grievance. Nobody else would call the last two
//! wrongs, and whoever did them mostly does not know of it.

use crate::schema::*;
use crate::tales::{
    entity, int, knows_dead, remember, Account, Accounts, FORSOOK, INHERITED, KEPT, KILLED,
    OUTDONE, RICHER, STRUCK, TALE_WRITES, WON,
};
use crate::talk::{BRING, STRIKE};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

kernel::world_rules! {
    /// What is made of someone's word (Amendment A-77). Without these, nobody holds anyone to it.
    pub struct PromiseRules in "rules.promises" {
        /// How long one waits for what one was promised, in seconds.
        kept_within_seconds,
    }
}

kernel::world_rules! {
    /// What people begrudge one another (Amendments A-79, A-80, A-90). Without these, nothing.
    pub struct RivalryRules in "rules.rivalry" {
        /// How fond one is of whom one is fondest of, in hundredths of a percent, to mind that they love
        /// another.
        fond_above,
        /// How much standing and power must matter to one, of a hundred, to mind who has them.
        ambition_above,
        /// How many times as much coin as oneself a neighbour has, for one who cares that much for having
        /// things to mind.
        richer_times,
    }
}

/// `physical.body.did`: gave to someone — Physical Reality's.
const DID_GIVE: i64 = 2;
/// `society.bond`: lovers — Society's.
const LOVERS: i64 = 1;
const SPOUSES: i64 = 3;
/// The motives that make one want to stand above others — Minds'.
const STATUS: i64 = 10;
const POWER: i64 = 11;
const ACQUISITIVENESS: i64 = 6;
const ORDINARY: i64 = 50;

const PROMISE_READS: &[FactType] = &[
    PROMISED,
    PHYS_DID,
    PHYS_DID_TO,
    LIVING_HEALTH,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    crate::schema::TALE_AMID,
    TALE_WHEN,
];
const PROMISE_WRITES: &[FactType] = &[
    PROMISED,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    crate::schema::TALE_AMID,
    TALE_WHEN,
];

/// Whoever was given someone's word waits for it to be kept, and thinks it broken if it is not in time
/// (Amendment A-77).
pub struct Promises {
    clock: SimClock,
    step: Step,
    rules: PromiseRules,
}

impl Promises {
    /// By `rules`; what is overdue is looked for as often as `step` says.
    pub const fn new(clock: SimClock, step: Step, rules: PromiseRules) -> Self {
        Self { clock, step, rules }
    }
}

/// Whether `mind` has a tale of `by` having struck `whom`.
fn has_struck(view: &dyn CommittedView, mind: EntityId, by: EntityId, whom: EntityId) -> bool {
    view.holding(TALE_TO, Value::Entity(whom))
        .into_iter()
        .filter(|t| view.read(FactKey::pair(mind, TALE, *t)).is_some())
        .filter(|t| entity(view, FactKey::new(*t, TALE_BY)) == Some(by))
        .any(|t| matches!(int(view, FactKey::new(t, TALE_KIND)), Some(STRUCK | KILLED)))
}

impl System for Promises {
    fn id(&self) -> SystemId {
        SystemId::new("information.promises")
    }
    fn reads(&self) -> &'static [FactType] {
        PROMISE_READS
    }
    fn writes(&self) -> &'static [FactType] {
        PROMISE_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let look = ctx.tick() % self.step.period_ticks.max(1) == 0;
        let now = self.clock.ms_at(view.tick());
        let wait = self.rules.kept_within_seconds.max(0) as u64 * 1000;
        let mut out = Vec::new();
        let mut broken = Accounts::new();
        for one in view.entities_with(PROMISED) {
            for (by, f) in view.read_about(one, PROMISED) {
                let key = FactKey::pair(one, PROMISED, by);
                let [kind, of, _] = f.value.as_vec3().unwrap_or([0, 0, 0]);
                let deed = FactKey::new(by, PHYS_DID);
                let gave = kind == BRING
                    && view.read(deed).is_some_and(|d| {
                        d.provenance.tick == basis && d.value == Value::Int(DID_GIVE)
                    })
                    && entity(view, FactKey::new(by, PHYS_DID_TO)) == Some(one);
                let due = now.saturating_sub(self.clock.ms_at(f.provenance.tick)) >= wait;
                let whom = EntityId::from_raw(of.max(0) as u64);
                let mut kept = |from| {
                    let account = Account {
                        kind: KEPT,
                        by: Some(by),
                        to: one,
                        of: Some(whom),
                    };
                    broken.insert(account, (vec![one, by], from, 1));
                };
                let (why, from) = if gave {
                    kept(deed);
                    ("kept", deed)
                } else if !look || !due {
                    continue;
                } else if int(view, FactKey::new(one, LIVING_HEALTH)) == Some(0)
                    || knows_dead(view, one, by)
                {
                    ("died", key)
                } else if kind == STRIKE
                    && (knows_dead(view, one, whom) || has_struck(view, one, by, whom))
                {
                    if has_struck(view, one, by, whom) {
                        kept(key);
                    }
                    ("kept", key)
                } else {
                    let account = Account {
                        kind: FORSOOK,
                        by: Some(by),
                        to: one,
                        of: Some(whom),
                    };
                    // Each word broken is a deed of its own.
                    broken.insert(account, (vec![one, by], key, 1));
                    ("broken", key)
                };
                let change = Change::Tombstone;
                out.push(
                    Proposal::new(self.id(), key, basis, change, Cause::new(why)).because(from),
                );
            }
        }
        out.extend(remember(self.id(), self.clock, view, ctx, broken));
        out
    }
}

const RIVALRY_READS: &[FactType] = &[
    IN_SIGHT,
    PLACE_OF,
    AFFECTION,
    MIND_MOTIVE,
    MIND_TEMPERAMENT,
    LIVING_HEALTH,
    ECON_COIN,
    ECON_ESTATE,
    SOC_ACT_TAKE_POST,
    SOC_BOND,
    SOC_HOUSEHOLD,
    SOC_HEAD,
    SOC_MEMBER,
    SOC_ROLE,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    crate::schema::TALE_AMID,
    TALE_WHEN,
];

/// What people come to begrudge one another: the love of someone they are in love with
/// (Amendment A-79), the place they wanted for themselves (Amendment A-80), what someone near to
/// both left when they died (Amendment A-89), and that they have so much more (Amendment A-90).
pub struct Rivalry {
    clock: SimClock,
    step: Step,
    rules: RivalryRules,
}

impl Rivalry {
    /// By `rules`, looking about as often as `step` says.
    pub const fn new(clock: SimClock, step: Step, rules: RivalryRules) -> Self {
        Self { clock, step, rules }
    }

    /// Whether these two of the motives matter to `who` as much as the rules say.
    fn craves(&self, view: &dyn CommittedView, who: EntityId, motives: [i64; 2]) -> bool {
        let held = view.read_all(FactKey::new(who, MIND_MOTIVE));
        let dial = |which: i64| {
            let mut dials = held.iter().filter_map(|f| f.value.as_vec3());
            let one = dials.find(|[m, _, _]| *m == which);
            one.map_or(ORDINARY, |[_, dial, _]| dial)
        };
        motives.into_iter().map(dial).sum::<i64>() >= 2 * self.rules.ambition_above
    }

    /// Whether standing and power matter to `who` as much as the rules say.
    fn ambitious(&self, view: &dyn CommittedView, who: EntityId) -> bool {
        self.craves(view, who, [STATUS, POWER])
    }
}

/// Whom `who` loves, and is loved by.
fn lover(view: &dyn CommittedView, who: EntityId) -> Option<EntityId> {
    let bonds = view.read_about(who, SOC_BOND).into_iter();
    let mut lovers = bonds.filter(|(_, f)| matches!(f.value.as_int(), Some(LOVERS | SPOUSES)));
    lovers.next().map(|(other, _)| other)
}

impl System for Rivalry {
    fn id(&self) -> SystemId {
        SystemId::new("information.rivalry")
    }
    fn reads(&self) -> &'static [FactType] {
        RIVALRY_READS
    }
    fn writes(&self) -> &'static [FactType] {
        TALE_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let lives = |e: EntityId| int(view, FactKey::new(e, LIVING_HEALTH)).is_some_and(|h| h > 0);
        let mut grudges = Accounts::new();
        let mut begrudge = |kind, by, mind, of, from| {
            let account = Account {
                kind,
                by: Some(by),
                to: mind,
                of: Some(of),
            };
            // For as long as it is remembered, it is the same grievance.
            grudges.insert(account, (vec![mind], from, u64::MAX));
        };
        // Whoever came for a post and found it taken.
        for mind in view.entities_with(SOC_ACT_TAKE_POST) {
            let Some(job) = entity(view, FactKey::new(mind, SOC_ACT_TAKE_POST)) else {
                continue;
            };
            let holders = view.holding(SOC_ROLE, Value::Entity(job));
            if let Some(has) = holders.into_iter().find(|h| *h != mind && lives(*h)) {
                if self.ambitious(view, mind) {
                    begrudge(OUTDONE, has, mind, job, FactKey::new(has, SOC_ROLE));
                }
            }
        }
        // Whoever was as near to someone dead, and lives under another roof, and has nothing of theirs.
        let basis = ctx.basis_tick();
        let heirs = match basis {
            0 => None,
            b => view.changed_since(ECON_ESTATE, b - 1),
        };
        for heir in heirs.unwrap_or_default() {
            for (dead, f) in view.read_about(heir, ECON_ESTATE) {
                if f.provenance.tick != basis {
                    continue;
                }
                let house = |who| entity(view, FactKey::new(who, SOC_HOUSEHOLD));
                for (mind, _) in view.read_about(dead, SOC_BOND) {
                    let same = house(mind).is_some() && house(mind) == house(heir);
                    let theirs = same || house(mind) == Some(heir);
                    if mind != heir && !theirs && lives(mind) {
                        let left = FactKey::pair(heir, ECON_ESTATE, dead);
                        begrudge(INHERITED, heir, mind, dead, left);
                    }
                }
            }
        }
        if ctx.tick() % self.step.period_ticks.max(1) == 0 {
            for mind in view.entities_with(MIND_TEMPERAMENT) {
                if !lives(mind) {
                    continue;
                }
                let sees = |who: EntityId| {
                    let held = view.read_all(FactKey::new(mind, IN_SIGHT));
                    lives(who) && held.iter().any(|f| f.value == Value::Entity(who))
                };
                // The two of them together, and oneself with nobody.
                if lover(view, mind).is_none() {
                    // One is fond of many, and in love with one of them at most: whom one is fondest
                    // of, if that is fond enough.
                    let fond = view.read_about(mind, AFFECTION).into_iter();
                    let fond = fond
                        .filter(|(who, _)| {
                            view.read(FactKey::pair(mind, SOC_BOND, *who)).is_none() && lives(*who)
                        })
                        .filter_map(|(who, f)| Some((f.value.as_int()?, std::cmp::Reverse(who))));
                    let dearest = fond.max().filter(|(f, _)| *f >= self.rules.fond_above);
                    if let Some((_, std::cmp::Reverse(loved))) = dearest {
                        if let Some(rival) = lover(view, loved).filter(|r| sees(*r) && sees(loved))
                        {
                            let bond = FactKey::pair(loved, SOC_BOND, rival);
                            begrudge(WON, rival, mind, loved, bond);
                        }
                    }
                }
                // Whoever heads one's town, when one would.
                let town = entity(view, FactKey::new(mind, SOC_MEMBER));
                let head = town.and_then(|t| entity(view, FactKey::new(t, SOC_HEAD)));
                if let (Some(town), Some(head)) = (town, head) {
                    if head != mind && sees(head) && self.ambitious(view, mind) {
                        begrudge(OUTDONE, head, mind, town, FactKey::new(town, SOC_HEAD));
                    }
                }
                // The richest of one's neighbours, when they have so much more than one has.
                if let Some(town) = town {
                    if self.craves(view, mind, [ACQUISITIVENESS; 2]) {
                        let coin = |who| int(view, FactKey::new(who, ECON_COIN)).unwrap_or(0);
                        let neighbours = view.holding(SOC_MEMBER, Value::Entity(town)).into_iter();
                        let richest = neighbours
                            .filter(|who| {
                                let near = view.read(FactKey::pair(mind, SOC_BOND, *who)).is_some();
                                let house = entity(view, FactKey::new(*who, SOC_HOUSEHOLD));
                                let ours = house.is_some()
                                    && house == entity(view, FactKey::new(mind, SOC_HOUSEHOLD));
                                *who != mind && !near && !ours && lives(*who)
                            })
                            .max_by_key(|who| (coin(*who), std::cmp::Reverse(*who)));
                        let much = self.rules.richer_times * coin(mind).max(1);
                        if let Some(rich) = richest.filter(|r| coin(*r) >= much && sees(*r)) {
                            begrudge(RICHER, rich, mind, town, FactKey::new(rich, ECON_COIN));
                        }
                    }
                }
            }
        }
        remember(self.id(), self.clock, view, ctx, grudges)
    }
}
