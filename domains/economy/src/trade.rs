//! Money (Vol. III Ch. 4 §4.4; Amendment A-64): a fixed sum of coin, declared by the world, that
//! passes from purse to purse and is never made or lost. A store someone owns pays for what is
//! brought to it and is paid for what is taken; its prices follow how full it is. What the dead leave
//! goes to whoever is nearest to them, and a town gathers dues and helps its poorest.

use crate::schema::{
    ACT_PAY, ACT_PAY_MUCH, BOND, COIN, DEAL, DUES, ESTATE, HEAD, HEALTH, HELD, HOUSEHOLD, JOB_TO,
    MEMBER, MOTIVE, OWNER, PRICE, RELIEF, ROLE, SENTENCE, STORED, TAKEN, UNPAID, USUAL, WORTH,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

kernel::world_rules! {
    /// How money moves (Amendment A-64). Without these there is none: what is in a store is there for
    /// whoever may take it.
    pub struct TradeRules in "rules.trade" {
        /// How often a store's prices are set anew, in seconds.
        reprice_seconds,
        /// What a store pays for what is brought to it, in percent of its price.
        buy_percent,
        /// How often a town gathers its dues, in days.
        dues_days,
        /// What it takes of what a purse holds above `dues_above`, in percent, when its head is
        /// neither grasping nor open-handed.
        dues_percent,
        /// What a purse may hold untouched.
        dues_above,
        /// What it pays its head, and whoever works for a store of its own, each time it gathers.
        wage,
        /// Who the town helps: whoever has less than this, after the dues.
        relief_below,
        /// What it gives each of them, poorest first, when its head is no more or less kind than most.
        relief,
    }
}

/// One hundredth of a unit is what a store counts in — **Resources'** (A-50).
const UNIT: i64 = 100;
/// A dial's middle (Amendment A-51), and the dials that make a head grasping or kind.
const ORDINARY: i64 = 50;
const ACQUISITIVENESS: i64 = 6;
const POWER: i64 = 11;
const KINDNESS: i64 = 14;
const COMPASSION: i64 = 15;
/// How many ticks a request to pay waits for what it pays for.
const WAITS: u64 = 4;

fn entity(view: &dyn CommittedView, key: FactKey) -> Option<EntityId> {
    match view.read(key)?.value {
        Value::Entity(e) => Some(e),
        _ => None,
    }
}
fn int(view: &dyn CommittedView, key: FactKey) -> i64 {
    view.read(key).and_then(|f| f.value.as_int()).unwrap_or(0)
}

/// What a unit of a material worth `worth` costs at a store that has `units` of it and usually keeps
/// `usual`: its worth when it has as many as usual, up to twice that when it has none, and less the
/// fuller it is.
pub fn price(worth: i64, usual: i64, units: i64) -> i64 {
    let usual = usual.max(1);
    (worth * 2 * usual / (usual + units.max(0))).max(1)
}

const PRICING_READS: &[FactType] = &[OWNER, WORTH, USUAL, HELD, PRICE];
const PRICING_WRITES: &[FactType] = &[PRICE];

/// Prices, set anew every so often, at every store someone owns.
pub struct Pricing {
    step: Step,
}

impl Pricing {
    /// Price as often as `step` says.
    pub const fn new(step: Step) -> Self {
        Self { step }
    }
}

impl System for Pricing {
    fn id(&self) -> SystemId {
        SystemId::new("economy.pricing")
    }
    fn reads(&self) -> &'static [FactType] {
        PRICING_READS
    }
    fn writes(&self) -> &'static [FactType] {
        PRICING_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let mut out = Vec::new();
        let mut stores: BTreeSet<EntityId> = view.entities_with(USUAL).into_iter().collect();
        stores.extend(view.entities_with(HELD));
        for store in stores {
            if entity(view, FactKey::new(store, OWNER)).is_none() {
                continue;
            }
            let mut goods: BTreeSet<EntityId> = BTreeSet::new();
            for fact in [USUAL, HELD, PRICE] {
                goods.extend(view.read_about(store, fact).into_iter().map(|(m, _)| m));
            }
            for good in goods {
                let worth = int(view, FactKey::new(good, WORTH));
                if worth <= 0 {
                    continue;
                }
                let usual = match int(view, FactKey::pair(store, USUAL, good)) {
                    0 => 4,
                    n => n,
                };
                let units = int(view, FactKey::pair(store, HELD, good)) / UNIT;
                let now = price(worth, usual, units);
                let key = FactKey::pair(store, PRICE, good);
                if int(view, key) != now {
                    let change = Change::Set(Value::Int(now));
                    let why = Cause::new("priced");
                    out.push(
                        Proposal::new(self.id(), key, ctx.basis_tick(), change, why)
                            .because(FactKey::pair(store, HELD, good)),
                    );
                }
            }
        }
        out
    }
}

const TILL_READS: &[FactType] = &[
    SENTENCE,
    OWNER,
    PRICE,
    COIN,
    STORED,
    TAKEN,
    ACT_PAY,
    ACT_PAY_MUCH,
    HOUSEHOLD,
    MEMBER,
    HEAD,
    HEALTH,
    BOND,
    MOTIVE,
    DUES,
    ROLE,
    JOB_TO,
];
const TILL_WRITES: &[FactType] = &[
    COIN,
    DEAL,
    UNPAID,
    ESTATE,
    ACT_PAY,
    ACT_PAY_MUCH,
    OWNER,
    DUES,
    RELIEF,
];

/// Every movement of coin: the only hand in anyone's purse, so that what leaves one is in another.
pub struct Till {
    clock: SimClock,
    rules: TradeRules,
}

/// The purses, as this tick's payments change them.
struct Purses<'a> {
    view: &'a dyn CommittedView,
    now: BTreeMap<EntityId, i64>,
    why: BTreeMap<EntityId, (&'static str, Option<FactKey>)>,
}

impl Purses<'_> {
    fn of(&self, who: EntityId) -> i64 {
        let held = || int(self.view, FactKey::new(who, COIN));
        self.now.get(&who).copied().unwrap_or_else(held)
    }
    /// Move up to `much` from `from` to `to`: how much moved.
    fn pay(
        &mut self,
        from: EntityId,
        to: EntityId,
        much: i64,
        why: &'static str,
        because: Option<FactKey>,
    ) -> i64 {
        let moved = much.min(self.of(from)).max(0);
        if moved == 0 || from == to {
            return 0;
        }
        let (a, b) = (self.of(from) - moved, self.of(to) + moved);
        self.now.insert(from, a);
        self.now.insert(to, b);
        self.why.insert(from, (why, because));
        self.why.insert(to, (why, because));
        moved
    }
}

impl Till {
    /// Keep the purses by `rules`, on `clock`.
    pub const fn new(clock: SimClock, rules: TradeRules) -> Self {
        Self { clock, rules }
    }

    /// Whether what `owner` owns is `who`'s to use: their own, or their household's.
    fn shares(view: &dyn CommittedView, who: EntityId, owner: EntityId) -> bool {
        let house = |e| entity(view, FactKey::new(e, HOUSEHOLD));
        let mine = house(who);
        owner == who || mine == Some(owner) || (mine.is_some() && mine == house(owner))
    }

    /// Who comes after `dead`: of their living kin and whoever they love, the lowest id; else their
    /// household; else their town.
    fn heir(view: &dyn CommittedView, dead: EntityId) -> Option<EntityId> {
        let lives = |e: &EntityId| {
            let health = view.read(FactKey::new(*e, HEALTH));
            health.is_some_and(|f| f.value != Value::Int(0))
        };
        let near = view.read_about(dead, BOND).into_iter().map(|(who, _)| who);
        near.into_iter()
            .find(lives)
            .or_else(|| entity(view, FactKey::new(dead, HOUSEHOLD)))
            .or_else(|| entity(view, FactKey::new(dead, MEMBER)))
    }

    /// How far a head's dials, together, are from most people's: a hundred for an ordinary one.
    fn leaning(view: &dyn CommittedView, head: EntityId, dials: [i64; 2]) -> i64 {
        let held: Vec<[i64; 3]> = view
            .read_all(FactKey::new(head, MOTIVE))
            .into_iter()
            .filter_map(|f| f.value.as_vec3())
            .collect();
        let dial = |which| {
            let set = held.iter().find(|[w, _, _]| *w == which);
            set.map_or(ORDINARY, |[_, v, _]| *v)
        };
        dials.into_iter().map(dial).sum::<i64>() * 100 / (2 * ORDINARY)
    }
}

impl System for Till {
    fn id(&self) -> SystemId {
        SystemId::new("economy.till")
    }
    fn reads(&self) -> &'static [FactType] {
        TILL_READS
    }
    fn writes(&self) -> &'static [FactType] {
        TILL_WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let basis = ctx.basis_tick();
        let mut out = Vec::new();
        let mut purses = Purses {
            view,
            now: BTreeMap::new(),
            why: BTreeMap::new(),
        };
        let mut push = |key: FactKey, change: Change, why: &'static str, from: Option<FactKey>| {
            out.push(
                Proposal::new(self.id(), key, basis, change, Cause::new(why)).because_of(from),
            );
        };
        let fresh = |fact: FactType| -> Vec<EntityId> {
            match basis {
                0 => Vec::new(),
                b => view
                    .changed_since(fact, b - 1)
                    .unwrap_or_else(|| view.entities_with(fact)),
            }
        };
        // The last deal each made in each good: one may sell and buy of the same within a tick.
        let mut deals: BTreeMap<FactKey, (Value, &'static str, Option<FactKey>)> = BTreeMap::new();
        // What was brought to someone else's store is paid for, as far as its owner can.
        for body in fresh(STORED) {
            for (good, f) in view.read_about(body, STORED) {
                let (true, Some([store, units, _])) =
                    (f.provenance.tick == basis, f.value.as_vec3())
                else {
                    continue;
                };
                let store = EntityId::from_raw(store as u64);
                let Some(owner) = entity(view, FactKey::new(store, OWNER)) else {
                    continue;
                };
                if Self::shares(view, body, owner) {
                    continue;
                }
                let each = int(view, FactKey::pair(store, PRICE, good));
                let due = units * each * self.rules.buy_percent / 100;
                let from = Some(FactKey::pair(body, STORED, good));
                let paid = purses.pay(owner, body, due, "sold", from);
                if paid > 0 {
                    let deal = Value::Vec3([store.raw() as i64, units, paid]);
                    deals.insert(FactKey::pair(body, DEAL, good), (deal, "sold", from));
                }
            }
        }
        // What was taken from one is paid for by whoever meant to pay, and can; else it is taken.
        let mut settled: BTreeSet<EntityId> = BTreeSet::new();
        for body in fresh(TAKEN) {
            let key = FactKey::new(body, TAKEN);
            let Some(f) = view.read(key).filter(|f| f.provenance.tick == basis) else {
                continue;
            };
            let Some([store, good, units]) = f.value.as_vec3() else {
                continue;
            };
            let (store, good) = (
                EntityId::from_raw(store as u64),
                EntityId::from_raw(good as u64),
            );
            settled.insert(body);
            let Some(owner) = entity(view, FactKey::new(store, OWNER)) else {
                continue;
            };
            if units <= 0 || Self::shares(view, body, owner) {
                continue;
            }
            let due = units * int(view, FactKey::pair(store, PRICE, good));
            let means_to = entity(view, FactKey::new(body, ACT_PAY)) == Some(store);
            let mut paid = 0;
            if means_to {
                paid = purses.pay(body, owner, due, "bought", Some(key));
                if let Some(house) = entity(view, FactKey::new(body, HOUSEHOLD)) {
                    paid += purses.pay(house, owner, due - paid, "bought", Some(key));
                }
            }
            if paid < due {
                let what = Change::Set(Value::Entity(good));
                push(
                    FactKey::pair(body, UNPAID, store),
                    what,
                    "not_paid_for",
                    Some(key),
                );
            } else if due > 0 {
                let deal = Value::Vec3([store.raw() as i64, units, -paid]);
                let about = FactKey::pair(body, DEAL, good);
                deals.insert(about, (deal, "bought", Some(key)));
            }
        }
        for (about, (deal, why, from)) in deals {
            push(about, Change::Set(deal), why, from);
        }
        // Coin put straight into someone's hand; and requests to pay that nothing came of.
        for payer in view.entities_with(ACT_PAY) {
            let key = FactKey::new(payer, ACT_PAY);
            let Some(f) = view.read(key) else { continue };
            let much = view.read(FactKey::new(payer, ACT_PAY_MUCH));
            if let (Value::Entity(to), Some(much)) = (f.value, &much) {
                let much = much.value.as_int().unwrap_or(0);
                purses.pay(payer, to, much, "paid", Some(key));
            }
            if much.is_some() {
                push(
                    FactKey::new(payer, ACT_PAY_MUCH),
                    Change::Tombstone,
                    "considered",
                    None,
                );
            }
            if much.is_some() || settled.contains(&payer) || basis >= f.provenance.tick + WAITS {
                push(key, Change::Tombstone, "considered", None);
            }
        }
        // Fines (Amendment A-67): half to whoever was wronged, the rest to the town.
        for town in fresh(SENTENCE) {
            for (who, f) in view.read_about(town, SENTENCE) {
                let Some([1, fine, to]) = f.value.as_vec3().filter(|_| f.provenance.tick == basis)
                else {
                    continue;
                };
                let why = Some(FactKey::pair(town, SENTENCE, who));
                let mut paid = 0;
                if to != 0 {
                    let wronged = EntityId::from_raw(to as u64);
                    paid = purses.pay(who, wronged, fine / 2, "fined", why);
                }
                purses.pay(who, town, fine - paid, "fined", why);
            }
        }
        let hour = self.clock.step(3_600_000).period_ticks.max(1);
        if ctx.tick() % hour == 0 {
            // What the dead leave.
            for dead in view.holding(HEALTH, Value::Int(0)) {
                let owned = view.holding(OWNER, Value::Entity(dead));
                let coin = purses.of(dead);
                if owned.is_empty() && coin == 0 {
                    continue;
                }
                let Some(heir) = Self::heir(view, dead) else {
                    continue;
                };
                let died = Some(FactKey::new(dead, HEALTH));
                purses.pay(dead, heir, coin, "inherited", died);
                let came = FactKey::pair(heir, ESTATE, dead);
                push(came, Change::Set(Value::Int(coin)), "inherited", died);
                for thing in owned {
                    let theirs = Change::Set(Value::Entity(heir));
                    push(FactKey::new(thing, OWNER), theirs, "inherited", died);
                }
            }
        }
        let days = self.rules.dues_days.max(1) as u64 * 86_400_000;
        if ctx.tick() % self.clock.step(days).period_ticks.max(1) == 0 {
            self.gather(view, &mut purses, &mut push);
        }
        let Purses { now, why, .. } = purses;
        for (who, coin) in now {
            if coin == int(view, FactKey::new(who, COIN)) {
                continue;
            }
            let (why, from) = why[&who];
            let change = Change::Set(Value::Int(coin));
            push(FactKey::new(who, COIN), change, why, from);
        }
        out
    }
}

impl Till {
    /// Each town with a living head gathers its dues, and helps its poorest (Vol. III Ch. 5).
    fn gather(
        &self,
        view: &dyn CommittedView,
        purses: &mut Purses,
        push: &mut impl FnMut(FactKey, Change, &'static str, Option<FactKey>),
    ) {
        let r = &self.rules;
        let lives = |e: EntityId| view.read(FactKey::new(e, HEALTH)).map(|f| f.value);
        for town in view.entities_with(HEAD) {
            let Some(head) = entity(view, FactKey::new(town, HEAD)) else {
                continue;
            };
            if lives(head) == Some(Value::Int(0)) {
                continue;
            }
            let held = Some(FactKey::new(town, HEAD));
            let grasping = Self::leaning(view, head, [ACQUISITIVENESS, POWER]);
            let kind = Self::leaning(view, head, [KINDNESS, COMPASSION]);
            let members = view.holding(MEMBER, Value::Entity(town));
            let mut taken = 0;
            for &member in &members {
                let over = (purses.of(member) - r.dues_above).max(0);
                let due = over * r.dues_percent * grasping / 10_000;
                taken += purses.pay(member, town, due, "dues", held);
            }
            // Whoever keeps the town's stores is paid for it, and so is its head.
            for &member in &members {
                let job = entity(view, FactKey::new(member, ROLE));
                let store = job.and_then(|j| entity(view, FactKey::new(j, JOB_TO)));
                let owner = store.and_then(|s| entity(view, FactKey::new(s, OWNER)));
                let serves = owner == Some(town) || member == head;
                if serves && lives(member).is_some_and(|h| h != Value::Int(0)) {
                    purses.pay(town, member, r.wage, "wage", held);
                }
            }
            // Whoever has a household with something put by is not poor.
            let mut poor: Vec<(i64, EntityId)> = members
                .into_iter()
                .filter(|m| lives(*m).is_some_and(|h| h != Value::Int(0)))
                .map(|m| {
                    let house = entity(view, FactKey::new(m, HOUSEHOLD));
                    (purses.of(m) + house.map_or(0, |h| purses.of(h)), m)
                })
                .filter(|(has, _)| *has < r.relief_below)
                .collect();
            poor.sort_unstable();
            let mut given = 0;
            for (_, member) in poor {
                let paid = purses.pay(town, member, r.relief * kind / 100, "relief", held);
                if paid > 0 {
                    given += paid;
                    let much = Change::Set(Value::Int(paid));
                    push(FactKey::pair(member, RELIEF, town), much, "relief", held);
                }
            }
            let gathered = Change::Set(Value::Vec3([taken, given, purses.of(town)]));
            push(FactKey::new(town, DUES), gathered, "gathered", held);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::price;

    #[test]
    fn a_price_follows_how_full_the_store_is() {
        assert_eq!(price(5, 12, 12), 5, "as many as usual: what it is worth");
        assert_eq!(price(5, 12, 0), 10, "none: twice that");
        assert_eq!(price(20, 4, 12), 10, "three times as many: half");
        assert_eq!(price(1, 12, 500), 1, "never nothing");
    }
}
