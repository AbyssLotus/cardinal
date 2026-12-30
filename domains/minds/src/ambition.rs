//! What people want of their lives (Vol. V Ch. 9 §9.3; Amendments A-113, A-114): one thing at a time,
//! for years if need be, and wanted the more, the longer one goes without it.

use crate::schema::*;
use crate::AmbitionRules;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;

/// [`AMBITION`]: to head one's town.
pub const TO_LEAD: i64 = 1;
/// [`AMBITION`]: to have a trade.
pub const A_TRADE: i64 = 2;
/// [`AMBITION`]: to be rich: to have so much coin.
pub const RICHES: i64 = 3;
/// [`AMBITION`]: to be married.
pub const A_FAMILY: i64 = 4;
/// [`AMBITION`]: to live somewhere else than in the town one was in.
pub const AWAY: i64 = 5;

const READS: &[FactType] = &[
    ACT_LEAVE_TOWN,
    AMBITION,
    BONDED,
    FELT_COIN,
    FELT_HEADS,
    FELT_HEALTH,
    FELT_TOWN,
    FELT_YOUTH,
    LEAVING,
    MOTIVE,
    PAST_AMBITION,
    REFUGE,
    TEMPERAMENT,
    WORK_ROLE,
    YEARNING,
];
const WRITES: &[FactType] = &[
    ACT_LEAVE_TOWN,
    AMBITION,
    FULFILMENT,
    LEAVING,
    PAST_AMBITION,
    YEARNING,
];

/// Gives people something to want, and sees whether they have it.
pub struct Ambitions {
    clock: SimClock,
    step: Step,
    rules: AmbitionRules,
}

/// One person, by what they know of themselves.
struct Life<'a> {
    view: &'a dyn CommittedView,
    me: EntityId,
}

impl Life<'_> {
    fn own(&self, fact: FactType) -> Option<Value> {
        self.view.read(FactKey::new(self.me, fact)).map(|f| f.value)
    }
    fn entity(&self, fact: FactType) -> Option<EntityId> {
        match self.own(fact)? {
            Value::Entity(e) => Some(e),
            _ => None,
        }
    }
    fn coin(&self) -> i64 {
        self.own(FELT_COIN).and_then(|v| v.as_int()).unwrap_or(0)
    }
    fn dials(&self, motives: [i64; 2]) -> i64 {
        let held = self.view.read_all(FactKey::new(self.me, MOTIVE));
        let dial = |which| {
            let mut held = held.iter().filter_map(|f| f.value.as_vec3());
            let one = held.find(|[w, _, _]| *w == which);
            one.map_or(ORDINARY, |[_, dial, _]| dial)
        };
        motives.into_iter().map(dial).sum::<i64>() / 2
    }
    fn bound(&self, kinds: &[i64]) -> bool {
        let bonds = self.view.read_about(self.me, BONDED).into_iter();
        let mut bonds = bonds.filter_map(|(_, f)| f.value.as_int());
        bonds.any(|b| kinds.contains(&b))
    }
    /// Whether it has what it wanted.
    fn has(&self, kind: i64, of: i64) -> bool {
        match kind {
            TO_LEAD => self.entity(FELT_HEADS).is_some(),
            A_TRADE => self.entity(WORK_ROLE).is_some(),
            RICHES => self.coin() >= of,
            A_FAMILY => self.bound(&[SPOUSES]),
            AWAY => self.entity(FELT_TOWN).is_some_and(|t| t.raw() as i64 != of),
            _ => false,
        }
    }
}

impl Ambitions {
    /// By `rules`, on `clock`; looked at once an hour.
    pub fn new(clock: SimClock, rules: AmbitionRules) -> Self {
        let step = clock.step(3_600_000);
        Self { clock, step, rules }
    }

    /// What `one` would want of its life, if anything: what matters most to it, of what it has not got.
    /// Not what it wanted last.
    fn wants(&self, one: &Life) -> Option<(i64, i64)> {
        let town = one.entity(FELT_TOWN);
        let heads = one.entity(FELT_HEADS).is_some();
        let past = one.own(PAST_AMBITION).and_then(|v| v.as_int());
        let riches = (one.coin() * self.rules.richer_times).max(self.rules.riches_least);
        let away = town.map_or(0, |t| t.raw() as i64);
        [
            (TO_LEAD, [MOTIVE_POWER, MOTIVE_STATUS], 0, town.is_some()),
            (A_TRADE, [MOTIVE_INDUSTRY; 2], 0, true),
            (RICHES, [MOTIVE_ACQUISITIVENESS; 2], riches, true),
            (A_FAMILY, [MOTIVE_ROMANCE; 2], 0, true),
            (
                AWAY,
                [MOTIVE_CURIOSITY, MOTIVE_INDEPENDENCE],
                away,
                town.is_some() && !heads,
            ),
        ]
        .into_iter()
        .filter(|(kind, _, of, could)| *could && past != Some(*kind) && !one.has(*kind, *of))
        .map(|(kind, motives, of, _)| (one.dials(motives), std::cmp::Reverse(kind), of))
        .filter(|(much, _, _)| *much >= self.rules.driven_above)
        .max()
        .map(|(_, kind, of)| (kind.0, of))
    }
}

/// What it is said of, to have such a thing at last.
const fn came_true(kind: i64) -> &'static str {
    match kind {
        TO_LEAD => "led_at_last",
        A_TRADE => "has_a_trade",
        RICHES => "is_rich",
        A_FAMILY => "has_a_family",
        _ => "got_away",
    }
}

/// And to set one's heart on it.
const fn wished_for(kind: i64) -> &'static str {
    match kind {
        TO_LEAD => "wants_to_lead",
        A_TRADE => "wants_a_trade",
        RICHES => "wants_riches",
        A_FAMILY => "wants_a_family",
        _ => "wants_away",
    }
}

impl System for Ambitions {
    fn id(&self) -> SystemId {
        SystemId::new("minds.ambitions")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let r = &self.rules;
        let basis = ctx.basis_tick();
        let mut out = Vec::new();
        for me in view.entities_with(TEMPERAMENT) {
            let one = Life { view, me };
            let dead = one.own(FELT_HEALTH).and_then(|v| v.as_int()).unwrap_or(0) == 0;
            // Children want other things (Amendment A-117).
            if dead || one.own(FELT_YOUTH).is_some() {
                continue;
            }
            let mut push = |fact, change, why| {
                let key = FactKey::new(me, fact);
                out.push(Proposal::new(
                    self.id(),
                    key,
                    basis,
                    change,
                    Cause::new(why),
                ));
            };
            let level = |value, per_day: i64| {
                let step = (per_day / 24).max(1);
                let step = if value > 0 { -step } else { step };
                Change::Set(Level::new(value, step, basis).to_value())
            };
            let held = view.read(FactKey::new(me, AMBITION));
            let Some((held, [kind, of, _])) = held.and_then(|f| Some((f, f.value.as_vec3()?)))
            else {
                // After one thing, it is a while before one wants another.
                let past = view.read(FactKey::new(me, PAST_AMBITION));
                let since = past.map(|f| self.clock.ms_at(f.provenance.tick));
                let now = self.clock.ms_at(basis);
                let rested = since.map_or(true, |s| {
                    now.saturating_sub(s) >= r.rest_days.max(0) as u64 * 86_400_000
                });
                if let Some((kind, of)) = self.wants(&one).filter(|_| rested) {
                    let what = Value::Vec3([kind, of, 0]);
                    push(AMBITION, Change::Set(what), wished_for(kind));
                    push(YEARNING, level(0, r.yearn_per_day), "wants_it");
                }
                continue;
            };
            let has = one.has(kind, of);
            let age = self.clock.ms_at(basis);
            let age = age.saturating_sub(self.clock.ms_at(held.provenance.tick));
            if has || age >= r.give_up_days.max(0) as u64 * 86_400_000 {
                let why = if has { came_true(kind) } else { "gave_it_up" };
                push(AMBITION, Change::Tombstone, why);
                push(YEARNING, Change::Tombstone, why);
                push(PAST_AMBITION, Change::Set(Value::Int(kind)), why);
                if has {
                    push(FULFILMENT, level(10_000, r.content_per_day), why);
                }
                if one.own(LEAVING).is_some() {
                    push(LEAVING, Change::Tombstone, why);
                }
                continue;
            }
            // Whoever has wanted for long enough to be gone, and knows where to, and has nobody to
            // stay for, goes (Amendment A-114).
            let yearning = one.own(YEARNING).and_then(Level::from_value);
            let yearning = yearning.map_or(0, |l| l.at(self.clock, basis, 0, 10_000));
            if kind == AWAY
                && yearning >= r.leave_above
                && one.own(LEAVING).is_none()
                && one.entity(FELT_HEADS).is_none()
                && !one.bound(&[LOVERS, SPOUSES])
                && !view.read_about(me, REFUGE).is_empty()
            {
                let town = Value::Entity(EntityId::from_raw(of.max(0) as u64));
                push(LEAVING, Change::Set(town), "leaves_for_good");
                push(
                    ACT_LEAVE_TOWN,
                    Change::Set(Value::Bool(true)),
                    "leaves_for_good",
                );
            }
        }
        out
    }
}
