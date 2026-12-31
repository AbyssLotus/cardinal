//! Tales: what a mind believes someone did (Vol. II Ch. 4; Amendment A-59).
//!
//! Physical Reality says what a body did — took a thing up, struck, mended — and no more. What that
//! *was*, only someone can say: taking a lamp is a theft to one who believes it is Alice's, and
//! nothing at all to one who does not. So each mind that sees it judges by what it already believes,
//! rightly or wrongly, and has a tale of it: who did what, to whom, and with what.
//!
//! Those who saw the same thing the same way share one tale. A tale is remembered longer by those it
//! concerns, and when no one is left who believes it, it is gone.

use crate::schema::{dial, LIVING_BIRTH, LIVING_PARENT, MEMORY, ORDINARY};
use crate::schema::{
    ECON_OWNER, ECON_UNPAID, FELT_HEALTH, IN_SIGHT, LIVING_COURSE, LIVING_HEALTH, LIVING_SICKNESS,
    LIVING_TENDED, OWNER, PHYS_CONTAINED_IN, PHYS_DID, PHYS_DID_TO, PHYS_KEPT_FIRE, PHYS_MOBILE,
    SOC_ACT_SIDE, SOC_BOND, SOC_GATHERING, SOC_GATHERS_AT, SOC_HEAD, SOC_HOUSEHOLD, SOC_MEMBER,
    SOC_MOURNS, SOC_SENTENCE, TALE, TALE_AMID, TALE_BY, TALE_FROM, TALE_KIND, TALE_MADE_UP,
    TALE_OF, TALE_TO, TALE_WHEN,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

kernel::world_rules! {
    /// What is remembered of what people do (Amendment A-59). Without these, no one takes note.
    pub struct TaleRules in "rules.tales" {
        /// For how many hours more of the same, by the same, to the same, is the same deed.
        same_hours,
        /// How many days a tale is remembered by one it does not concern.
        remember_days,
        /// How many days, by one who did it or had it done to them.
        concern_days,
        /// How long one remembers what others said to each other, in days (Amendment A-94).
        words_days,
    }
}

/// [`TALE_KIND`]: took what is another's.
pub const TOOK: i64 = 1;
/// [`TALE_KIND`]: gave another something.
pub const GAVE: i64 = 2;
/// [`TALE_KIND`]: struck another.
pub const STRUCK: i64 = 3;
/// [`TALE_KIND`]: mended what is another's.
pub const MENDED: i64 = 4;
/// [`TALE_KIND`]: set fire to what is another's.
pub const BURNED: i64 = 5;
/// [`TALE_KIND`]: struck at what is another's.
pub const BROKE: i64 = 6;
/// [`TALE_KIND`]: killed another.
pub const KILLED: i64 = 7;
/// [`TALE_KIND`]: someone died; no one is known to have done it.
pub const DIED: i64 = 8;

/// [`TALE_KIND`]: reproached another (Amendment A-62).
pub const REPROACHED: i64 = 9;
/// [`TALE_KIND`]: told another they were sorry.
pub const APOLOGISED: i64 = 10;
/// [`TALE_KIND`]: thanked another.
pub const THANKED: i64 = 11;
/// [`TALE_KIND`]: refused what another asked (Amendment A-63).
pub const REFUSED: i64 = 12;

/// [`TALE_KIND`]: fined another, as the head of their town (Amendment A-67).
pub const FINED: i64 = 13;
/// [`TALE_KIND`]: cast another out of their town.
pub const BANISHED: i64 = 14;

/// [`TALE_KIND`]: gave another their word, and did not keep it (Amendment A-77).
pub const FORSOOK: i64 = 15;
/// [`TALE_KIND`]: has the love of someone another is in love with (Amendment A-79).
pub const WON: i64 = 16;
/// [`TALE_KIND`]: has the place another wanted (Amendment A-80).
pub const OUTDONE: i64 = 17;
/// [`TALE_KIND`]: insulted another (Amendment A-82).
pub const INSULTED: i64 = 18;
/// [`TALE_KIND`]: spoke up to another for someone, [`TALE_OF`], they are angry with (Amendment A-83).
pub const PLEADED: i64 = 19;
/// [`TALE_KIND`]: came into what another hoped for from someone dead, [`TALE_OF`] (Amendment A-89).
pub const INHERITED: i64 = 20;
/// [`TALE_KIND`]: has many times as much as another, who would have it (Amendment A-90).
pub const RICHER: i64 = 21;
/// [`TALE_KIND`]: threatened another (Amendment A-91).
pub const THREATENED: i64 = 22;
/// [`TALE_KIND`]: laid what someone did on another, to one who knew better (Amendment A-92).
pub const LIED: i64 = 23;
/// [`TALE_KIND`]: turned out not to have done what one had thought, to whomever it was done
/// (Amendment A-93).
pub const CLEARED: i64 = 24;
/// [`TALE_KIND`]: demanded money of another, with threats (Amendment A-96).
pub const EXTORTED: i64 = 25;
/// [`TALE_KIND`]: plotted against the head of their town (Amendment A-98).
pub const PLOTTED: i64 = 26;
/// [`TALE_KIND`]: said a word of comfort to them (Amendment A-103).
pub const COMFORTED: i64 = 27;
/// [`TALE_KIND`]: kept their word to them (Amendment A-106).
pub const KEPT: i64 = 28;
/// [`TALE_KIND`]: told what they had said in confidence (Amendment A-108).
pub const BETRAYED: i64 = 29;
/// [`TALE_KIND`]: told them something in confidence (Amendment A-108).
pub const CONFIDED: i64 = 30;
/// [`TALE_KIND`]: turned them down (Amendment A-109).
pub const SPURNED: i64 = 31;
/// [`TALE_KIND`]: told them they loved them, or was sweet to them (Amendment A-109).
pub const COURTED: i64 = 32;
/// [`TALE_KIND`]: married them (Amendment A-110).
pub const MARRIED: i64 = 33;
/// [`TALE_KIND`]: told them it was over (Amendment A-111).
pub const LEFT: i64 = 34;
/// [`TALE_KIND`]: was unfaithful to them, with [`TALE_OF`] (Amendment A-111).
pub const UNFAITHFUL: i64 = 35;
/// [`TALE_KIND`]: looked after them when they were ill (Amendment A-115).
pub const TENDED: i64 = 36;
/// [`TALE_KIND`]: bore them (Amendment A-118).
pub const BORE: i64 = 37;
/// [`TALE_KIND`]: stood up against them, who headed the town (Amendment A-130).
pub const ROSE: i64 = 38;
/// [`TALE_KIND`]: stood by them, in a rising.
pub const STOOD_BY: i64 = 39;
/// [`TALE_KIND`]: heard them out, who had something against them (Amendment A-131).
pub const HEARD_OUT: i64 = 40;
/// [`TALE_KIND`]: told them that it was all the doing of [`TALE_OF`] (Amendment A-131).
pub const BLAMED: i64 = 41;

/// As sure as one is of what one saw.
pub const SURE: i64 = 10_000;

// `DID` codes — Physical Reality's.
const DID_TAKE: i64 = 1;
const DID_GIVE: i64 = 2;
const DID_STRIKE: i64 = 3;
const DID_MEND: i64 = 4;
const DID_LIGHT: i64 = 5;

const HOUR_MS: u64 = 3_600_000;

pub(crate) fn entity(view: &dyn CommittedView, key: FactKey) -> Option<EntityId> {
    match view.read(key)?.value {
        Value::Entity(e) => Some(e),
        _ => None,
    }
}

pub(crate) fn int(view: &dyn CommittedView, key: FactKey) -> Option<i64> {
    view.read(key).and_then(|f| f.value.as_int())
}

/// What a tale says: what was done, by whom, to whom, and with or to what thing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Account {
    /// One of the kinds above.
    pub kind: i64,
    /// Who did it, if anyone is known to have.
    pub by: Option<EntityId>,
    /// To whom.
    pub to: EntityId,
    /// The thing it was done with or to, if there was one.
    pub of: Option<EntityId>,
}

/// The tale already told of `what`, done `amid` the same (Amendment A-134), within `ms` of now, if there is one.
pub fn known(
    view: &dyn CommittedView,
    clock: SimClock,
    what: &Account,
    amid: i64,
    ms: u64,
) -> Option<EntityId> {
    let now = clock.ms_at(view.tick());
    view.holding(TALE_TO, Value::Entity(what.to))
        .into_iter()
        .filter(|t| int(view, FactKey::new(*t, TALE_KIND)) == Some(what.kind))
        .filter(|t| entity(view, FactKey::new(*t, TALE_BY)) == what.by)
        .filter(|t| int(view, FactKey::new(*t, TALE_AMID)).unwrap_or(0) == amid)
        .rfind(|t| {
            let when = int(view, FactKey::new(*t, TALE_WHEN)).unwrap_or(0).max(0) as u64;
            now.saturating_sub(when) < ms
        })
}

/// The facts of a new tale of `what`, done `amid` what it was, at `ms`.
pub fn facts_of(what: &Account, amid: i64, ms: u64) -> Vec<(FactType, Value)> {
    let mut facts = vec![
        (TALE_KIND, Value::Int(what.kind)),
        (TALE_TO, Value::Entity(what.to)),
        (TALE_WHEN, Value::Int(ms as i64)),
    ];
    facts.extend(what.by.map(|by| (TALE_BY, Value::Entity(by))));
    facts.extend(what.of.map(|of| (TALE_OF, Value::Entity(of))));
    facts.extend((amid != 0).then_some((TALE_AMID, Value::Int(amid))));
    facts
}

const WITNESS_READS: &[FactType] = &[
    SOC_BOND,
    SOC_GATHERING,
    SOC_GATHERS_AT,
    SOC_MOURNS,
    PHYS_CONTAINED_IN,
    SOC_MEMBER,
    SOC_SENTENCE,
    SOC_ACT_SIDE,
    ECON_UNPAID,
    LIVING_SICKNESS,
    LIVING_COURSE,
    LIVING_TENDED,
    LIVING_BIRTH,
    LIVING_PARENT,
    SOC_HEAD,
    SOC_HOUSEHOLD,
    PHYS_DID,
    PHYS_DID_TO,
    PHYS_MOBILE,
    PHYS_KEPT_FIRE,
    IN_SIGHT,
    OWNER,
    ECON_OWNER,
    LIVING_HEALTH,
    FELT_HEALTH,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    TALE_AMID,
    TALE_WHEN,
];
pub(crate) const TALE_WRITES: &[FactType] = &[
    TALE, TALE_KIND, TALE_BY, TALE_TO, TALE_OF, TALE_AMID, TALE_WHEN,
];

/// Everyone who sees a deed, and whoever did it, has a tale of it (Amendment A-59).
pub struct Witness {
    clock: SimClock,
    step: Step,
    rules: TaleRules,
}

impl Witness {
    /// Take note of deeds by `rules`, and of the dead as often as `step` says.
    pub const fn new(clock: SimClock, step: Step, rules: TaleRules) -> Self {
        Self { clock, step, rules }
    }

    /// What `mind` makes of `doer` having done `did` to `to`: whose it believes the thing is.
    fn makes_of(
        view: &dyn CommittedView,
        mind: EntityId,
        doer: EntityId,
        did: i64,
        to: EntityId,
    ) -> Option<Account> {
        let person =
            view.read(FactKey::new(to, PHYS_MOBILE)).map(|f| f.value) == Some(Value::Bool(true));
        let (whom, of) = if person {
            (to, None)
        } else {
            // One's own things one knows, seen or not.
            let owner = entity(view, FactKey::pair(mind, OWNER, to)).or_else(|| {
                entity(view, FactKey::new(to, ECON_OWNER)).filter(|o| *o == mind || mind == doer)
            })?;
            // What is a household's, or a town's, is someone's there: whoever it falls to first, or
            // whoever heads it (Amendment A-64).
            let head = entity(view, FactKey::new(owner, SOC_HEAD));
            let living = |e: &EntityId| int(view, FactKey::new(*e, LIVING_HEALTH)) != Some(0);
            let first = || {
                let household = view.holding(SOC_HOUSEHOLD, Value::Entity(owner));
                household.into_iter().find(living)
            };
            (head.or_else(first).unwrap_or(owner), Some(to))
        };
        if whom == doer {
            return None;
        }
        let kind = match (did, person) {
            (DID_TAKE, false) => TOOK,
            (DID_GIVE, true) => GAVE,
            (DID_STRIKE, true) => STRUCK,
            (DID_STRIKE, false) => BROKE,
            (DID_MEND, false) => MENDED,
            // Lighting a hearth is a kindness, if anything.
            (DID_LIGHT, false)
                if view.read(FactKey::new(to, PHYS_KEPT_FIRE)).map(|f| f.value)
                    != Some(Value::Bool(true)) =>
            {
                BURNED
            }
            _ => return None,
        };
        Some(Account {
            kind,
            by: Some(doer),
            to: whom,
            of,
        })
    }

    /// Whom `mind` believes to have struck `dead` last, not long before they died.
    fn blames(&self, view: &dyn CommittedView, mind: EntityId, dead: EntityId) -> Option<EntityId> {
        let died = view
            .read(FactKey::new(dead, LIVING_HEALTH))?
            .provenance
            .tick;
        let died = self.clock.ms_at(died);
        view.holding(TALE_TO, Value::Entity(dead))
            .into_iter()
            .filter(|t| int(view, FactKey::new(*t, TALE_KIND)) == Some(STRUCK))
            .filter(|t| view.read(FactKey::pair(mind, TALE, *t)).is_some())
            .filter_map(|t| {
                let when = int(view, FactKey::new(t, TALE_WHEN))?.max(0) as u64;
                Some((when, entity(view, FactKey::new(t, TALE_BY))?))
            })
            .filter(|(when, _)| {
                *when <= died && died - *when < self.rules.same_hours.max(0) as u64 * HOUR_MS
            })
            .max()
            .map(|(_, by)| by)
    }
}

/// Whether `mind` has a tale already of how `dead` died.
pub(crate) fn knows_dead(view: &dyn CommittedView, mind: EntityId, dead: EntityId) -> bool {
    view.holding(TALE_TO, Value::Entity(dead))
        .into_iter()
        .filter(|t| view.read(FactKey::pair(mind, TALE, *t)).is_some())
        .any(|t| matches!(int(view, FactKey::new(t, TALE_KIND)), Some(KILLED | DIED)))
}

impl System for Witness {
    fn id(&self) -> SystemId {
        SystemId::new("information.witness")
    }
    fn reads(&self) -> &'static [FactType] {
        WITNESS_READS
    }
    fn writes(&self) -> &'static [FactType] {
        TALE_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let same = self.rules.same_hours.max(0) as u64 * HOUR_MS;
        // Each account, who has it, and what it follows from.
        let mut accounts = Accounts::new();
        let doers = match basis {
            0 => None,
            b => view.changed_since(PHYS_DID, b - 1),
        }
        .unwrap_or_else(|| view.entities_with(PHYS_DID));
        for doer in doers {
            let deed = FactKey::new(doer, PHYS_DID);
            let Some(did) = view.read(deed).filter(|f| f.provenance.tick == basis) else {
                continue;
            };
            let (Some(did), Some(to)) = (
                did.value.as_int(),
                entity(view, FactKey::new(doer, PHYS_DID_TO)),
            ) else {
                continue;
            };
            let mut minds: BTreeSet<EntityId> = view
                .holding(IN_SIGHT, Value::Entity(doer))
                .into_iter()
                .collect();
            minds.insert(doer);
            for mind in minds {
                if let Some(account) = Self::makes_of(view, mind, doer, did, to) {
                    accounts
                        .entry(account)
                        .or_insert_with(|| (Vec::new(), deed, same))
                        .0
                        .push(mind);
                }
            }
        }
        // What was taken from a store and not paid for, as whoever saw it believes whose it was
        // (Amendment A-64).
        let takers = match basis {
            0 => Vec::new(),
            b => view
                .changed_since(ECON_UNPAID, b - 1)
                .unwrap_or_else(|| view.entities_with(ECON_UNPAID)),
        };
        for doer in takers {
            for (store, f) in view.read_about(doer, ECON_UNPAID) {
                let (Value::Entity(what), true) = (f.value, f.provenance.tick == basis) else {
                    continue;
                };
                let deed = FactKey::pair(doer, ECON_UNPAID, store);
                let mut minds = view.holding(IN_SIGHT, Value::Entity(doer));
                minds.push(doer);
                for mind in minds {
                    let account = Self::makes_of(view, mind, doer, DID_TAKE, store);
                    if let Some(account) = account {
                        let of = Some(what);
                        let new = || (Vec::new(), deed, same);
                        let account = Account { of, ..account };
                        accounts.entry(account).or_insert_with(new).0.push(mind);
                    }
                }
            }
        }
        // Whoever looks after someone who is ill (Amendment A-115).
        let tended = match basis {
            0 => Vec::new(),
            b => view
                .changed_since(LIVING_TENDED, b - 1)
                .unwrap_or_else(|| view.entities_with(LIVING_TENDED)),
        };
        for who in tended {
            if view.read(FactKey::new(who, LIVING_SICKNESS)).is_none() {
                continue;
            }
            // To see someone through an illness is one deed, however long it takes.
            let course = view.read(FactKey::new(who, LIVING_COURSE));
            let began = course.and_then(|f| f.value.as_vec3()).map_or(0, |c| c[2]);
            let since = self
                .clock
                .ms_at(view.tick())
                .saturating_sub(began.max(0) as u64);
            for (by, f) in view.read_about(who, LIVING_TENDED) {
                if f.provenance.tick != basis {
                    continue;
                }
                let account = Account {
                    kind: TENDED,
                    by: Some(by),
                    to: who,
                    of: None,
                };
                let mut minds = view.holding(IN_SIGHT, Value::Entity(by));
                minds.extend([by, who]);
                minds.sort_unstable();
                minds.dedup();
                let deed = FactKey::pair(who, LIVING_TENDED, by);
                accounts.insert(account, (minds, deed, same.max(since)));
            }
        }
        // A child is born, and its parents and whoever they live with know of it (Amendment A-118).
        for child in view.entities_with(LIVING_BIRTH) {
            let born = FactKey::new(child, LIVING_BIRTH);
            let Some(bore) = entity(view, born) else {
                continue;
            };
            let mut minds: BTreeSet<EntityId> = [bore].into();
            minds.extend(view.read_about(child, LIVING_PARENT).iter().map(|p| p.0));
            minds.extend(view.holding(IN_SIGHT, Value::Entity(bore)));
            if let Some(house) = entity(view, FactKey::new(bore, SOC_HOUSEHOLD)) {
                minds.extend(view.holding(SOC_HOUSEHOLD, Value::Entity(house)));
            }
            let alive = |m: &EntityId| int(view, FactKey::new(*m, LIVING_HEALTH)) != Some(0);
            minds.retain(|m| *m != child && alive(m));
            let account = Account {
                kind: BORE,
                by: Some(bore),
                to: child,
                of: None,
            };
            accounts.insert(account, (minds.into_iter().collect(), born, HOUR_MS));
        }
        // What the head of a town has decided is cried through it (Amendment A-67).
        let towns = match basis {
            0 => Vec::new(),
            b => view
                .changed_since(SOC_SENTENCE, b - 1)
                .unwrap_or_else(|| view.entities_with(SOC_SENTENCE)),
        };
        for town in towns {
            let Some(head) = entity(view, FactKey::new(town, SOC_HEAD)) else {
                continue;
            };
            for (judged, f) in view.read_about(town, SOC_SENTENCE) {
                let kind = match f.value.as_vec3().filter(|_| f.provenance.tick == basis) {
                    Some([1, _, _]) => FINED,
                    Some([2, _, _]) => BANISHED,
                    _ => continue,
                };
                let account = Account {
                    kind,
                    by: Some(head),
                    to: judged,
                    of: None,
                };
                let mut minds = view.holding(SOC_MEMBER, Value::Entity(town));
                minds.retain(|m| int(view, FactKey::new(*m, LIVING_HEALTH)).is_some_and(|h| h > 0));
                minds.push(judged);
                minds.sort_unstable();
                minds.dedup();
                let deed = FactKey::pair(town, SOC_SENTENCE, judged);
                accounts.insert(account, (minds, deed, HOUR_MS));
            }
        }
        // Who stands with whom, when someone has risen against the head of a town (Amendment A-130): who
        // they stand with, and against, know it; and whoever has risen, everyone does.
        let sided = match basis {
            0 => Vec::new(),
            b => view
                .changed_since(SOC_ACT_SIDE, b - 1)
                .unwrap_or_else(|| view.entities_with(SOC_ACT_SIDE)),
        };
        for who in sided {
            let side = FactKey::new(who, SOC_ACT_SIDE);
            let fresh = view.read(side).filter(|f| f.provenance.tick == basis);
            let (Some(Value::Entity(with)), Some(town)) = (
                fresh.map(|f| f.value),
                entity(view, FactKey::new(who, SOC_MEMBER)),
            ) else {
                continue;
            };
            let Some(head) = entity(view, FactKey::new(town, SOC_HEAD)) else {
                continue;
            };
            let mut say = |kind, to, minds: Vec<EntityId>| {
                let account = Account {
                    kind,
                    by: Some(who),
                    to,
                    of: None,
                };
                // One rising is one deed.
                accounts.insert(account, (minds, side, 7 * 24 * HOUR_MS));
            };
            if with == who {
                let mut all = view.holding(SOC_MEMBER, Value::Entity(town));
                all.retain(|m| int(view, FactKey::new(*m, LIVING_HEALTH)).is_some_and(|h| h > 0));
                say(ROSE, head, all);
                continue;
            }
            say(STOOD_BY, with, vec![who, with]);
            if with != head {
                say(ROSE, head, vec![who, with, head]);
            }
        }
        // The dead, as they are found.
        if ctx.tick() % self.step.period_ticks.max(1) == 0 {
            let now = self.clock.ms_at(view.tick());
            for dead in view.holding(LIVING_HEALTH, Value::Int(0)) {
                // A body long dead is no news to anyone who comes by it (Amendment A-63).
                let died = view.read(FactKey::new(dead, LIVING_HEALTH));
                let died = died.map_or(0, |f| self.clock.ms_at(f.provenance.tick));
                if now - died > self.rules.remember_days.max(0) as u64 * 24 * HOUR_MS {
                    continue;
                }
                for mind in view.holding(IN_SIGHT, Value::Entity(dead)) {
                    if knows_dead(view, mind, dead) {
                        continue;
                    }
                    let by = self.blames(view, mind, dead);
                    let account = Account {
                        kind: if by.is_some() { KILLED } else { DIED },
                        by,
                        to: dead,
                        of: None,
                    };
                    accounts
                        .entry(account)
                        .or_insert_with(|| {
                            (Vec::new(), FactKey::new(dead, LIVING_HEALTH), u64::MAX)
                        })
                        .0
                        .push(mind);
                }
            }
        }
        remember(self.id(), self.clock, view, ctx, accounts)
    }
}

/// Whether a tale of `kind` is of nothing more than words (Amendment A-94).
const fn only_said(kind: i64) -> bool {
    matches!(
        kind,
        REPROACHED
            | APOLOGISED
            | THANKED
            | REFUSED
            | INSULTED
            | PLEADED
            | THREATENED
            | COMFORTED
            | CONFIDED
            | SPURNED
            | COURTED
            | HEARD_OUT
            | BLAMED
    )
}

/// Accounts of deeds: who has each, what it follows from, and for how many milliseconds more of the
/// same is the same deed.
pub(crate) type Accounts = BTreeMap<Account, (Vec<EntityId>, FactKey, u64)>;

/// Proposals, by `system`, that each of `accounts` is believed by those who have it: as a new tale, or
/// as the one already told of the same deed.
pub(crate) fn remember(
    system: SystemId,
    clock: SimClock,
    view: &dyn CommittedView,
    ctx: &TickContext,
    accounts: Accounts,
) -> Vec<Proposal> {
    let basis = ctx.basis_tick();
    let now = clock.ms_at(view.tick());
    let mut out = Vec::new();
    for (account, (minds, follows, within)) in accounts {
        let amid = crate::amid::amid(view, &account);
        let known = known(view, clock, &account, amid, within);
        let minds: Vec<EntityId> = minds
            .into_iter()
            .filter(|m| known.map_or(true, |t| !sure_of(view, *m, t)))
            .collect();
        if minds.is_empty() {
            continue;
        }
        let mut push = |key: FactKey, change: Change, why: &'static str, from: FactKey| {
            out.push(Proposal::new(system, key, basis, change, Cause::new(why)).because(from));
        };
        let tale = known.unwrap_or_else(|| {
            let tale = ctx.new_entity();
            for (fact, value) in facts_of(&account, amid, now) {
                push(
                    FactKey::new(tale, fact),
                    Change::Set(value),
                    "seen",
                    follows,
                );
            }
            tale
        });
        for mind in minds {
            let why = if account.by == Some(mind) {
                "did_it"
            } else {
                "saw_it"
            };
            let believed = Value::Vec3([SURE, mind.raw() as i64, 0]);
            push(
                FactKey::pair(mind, TALE, tale),
                Change::Set(believed),
                why,
                follows,
            );
        }
    }
    out
}

/// Whether `mind` is already as sure of `tale` as one can be.
fn sure_of(view: &dyn CommittedView, mind: EntityId, tale: EntityId) -> bool {
    view.read(FactKey::pair(mind, TALE, tale))
        .and_then(|f| f.value.as_vec3())
        .is_some_and(|[sure, _, _]| sure >= SURE)
}

const FADE_READS: &[FactType] = &[
    crate::schema::MIND_STYLE,
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    TALE_AMID,
    TALE_WHEN,
    TALE_FROM,
    TALE_MADE_UP,
    crate::schema::CONFIDED,
    crate::schema::CONFIDED_TO,
];
const FADE_WRITES: &[FactType] = &[
    TALE,
    TALE_KIND,
    TALE_BY,
    TALE_TO,
    TALE_OF,
    TALE_AMID,
    TALE_WHEN,
    TALE_FROM,
    TALE_MADE_UP,
    crate::schema::CONFIDED,
    crate::schema::CONFIDED_TO,
];

/// Tales are let go of (Amendment A-59): sooner by those they do not concern; and one that no one
/// believes any more is gone.
pub struct Oblivion {
    clock: SimClock,
    step: Step,
    rules: TaleRules,
}

impl Oblivion {
    /// Let go of tales by `rules`, looking as often as `step` says.
    pub const fn new(clock: SimClock, step: Step, rules: TaleRules) -> Self {
        Self { clock, step, rules }
    }
}

impl System for Oblivion {
    fn id(&self) -> SystemId {
        SystemId::new("information.oblivion")
    }
    fn reads(&self) -> &'static [FactType] {
        FADE_READS
    }
    fn writes(&self) -> &'static [FactType] {
        FADE_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let now = self.clock.ms_at(view.tick());
        let mut out = Vec::new();
        let mut push = |key: FactKey, change: Change| {
            out.push(Proposal::new(
                self.id(),
                key,
                ctx.basis_tick(),
                change,
                Cause::new("forgotten"),
            ));
        };
        let mut believed: BTreeSet<EntityId> = BTreeSet::new();
        for mind in view.entities_with(TALE) {
            // Some remember what people do for longer than others (Amendment A-123).
            let memory =
                dial(view, mind, crate::schema::MIND_STYLE, MEMORY).max(ORDINARY / 5) as u64;
            for (tale, f) in view.read_about(mind, TALE) {
                let concerns = [TALE_BY, TALE_TO]
                    .iter()
                    .any(|fact| entity(view, FactKey::new(tale, *fact)) == Some(mind));
                // A death is remembered as what was done to oneself is (Amendment A-63).
                let kind = int(view, FactKey::new(tale, TALE_KIND));
                // Nothing more comes of a good word: it has done what it does.
                let days = if kind == Some(PLEADED) {
                    self.rules.words_days
                } else if concerns || matches!(kind, Some(KILLED | DIED)) {
                    self.rules.concern_days
                } else if kind.is_some_and(only_said) {
                    self.rules.words_days.min(self.rules.remember_days)
                } else {
                    self.rules.remember_days
                };
                let held = now.saturating_sub(self.clock.ms_at(f.provenance.tick));
                // Nobody forgets who has died.
                let memory = match kind {
                    Some(KILLED | DIED) => ORDINARY as u64,
                    _ => memory,
                };
                if held >= days.max(0) as u64 * 24 * HOUR_MS * memory / ORDINARY as u64 {
                    push(FactKey::pair(mind, TALE, tale), Change::Tombstone);
                    for fact in [crate::schema::CONFIDED, crate::schema::CONFIDED_TO] {
                        let key = FactKey::pair(mind, fact, tale);
                        if view.read(key).is_some() {
                            push(key, Change::Tombstone);
                        }
                    }
                } else {
                    believed.insert(tale);
                }
            }
        }
        for tale in view.entities_with(TALE_KIND) {
            if believed.contains(&tale) {
                continue;
            }
            for fact in [
                TALE_KIND,
                TALE_BY,
                TALE_TO,
                TALE_OF,
                TALE_AMID,
                TALE_WHEN,
                TALE_FROM,
                TALE_MADE_UP,
            ] {
                if view.read(FactKey::new(tale, fact)).is_some() {
                    push(FactKey::new(tale, fact), Change::Retire);
                }
            }
        }
        out
    }
}
