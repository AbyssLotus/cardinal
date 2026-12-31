//! Judging (Vol. V Ch. 9 §9.3; Vol. III Ch. 9; Amendment A-67): what the head of a town makes of the
//! wrongs they have come to believe in.
//!
//! Now and then the head sits and goes over what they have heard and seen done, by their own people,
//! since they last did. They judge by what they believe, which may be wrong; by what they are like;
//! and by how fond they are of whoever did it, which is unjust, and usual. What they decide is an
//! intent (`society.act.judge`), the same one a player who headed a town would use.

use crate::schema::*;
use crate::traits::OF_STYLE;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::SimClock;
use kernel::value::Value;
use std::collections::BTreeMap;

kernel::world_rules! {
    /// What wrongs come to before a head of ordinary temper (Amendment A-67). Without these, heads
    /// judge no one.
    pub struct JudgeRules in "rules.judging" {
        /// How often a head sits, in days.
        court_days,
        /// How sure they must be of a deed to judge it, in hundredths of a percent.
        sure_above,
        /// What taking what is another's comes to, in coin.
        took,
        /// Striking another.
        struck,
        /// Striking at what is another's.
        broke,
        /// Setting fire to what is another's.
        burned,
        /// Killing another.
        killed,
        /// Demanding money with threats (Amendment A-96).
        extorted,
        /// Plotting against the head themself (Amendment A-98).
        plotted,
        /// Standing up against the head themself (Amendment A-130).
        rose,
        /// How much more it comes to for each time one was judged before, in percent.
        again_percent,
        /// What must come to so much, or more, is not to be paid for: one is cast out.
        banish_above,
    }
}

/// `society.sentence`'s kinds — Society's.
const FINE: i64 = 1;
const BANISH: i64 = 2;
const FULL: i64 = 10_000;
const HOUR_MS: u64 = 3_600_000;
/// When in the day a head sits: at ten.
const SITS_AT: u64 = 10 * HOUR_MS;

const READS: &[FactType] = &[
    AFFECTION,
    DIRECTED,
    FELT_HEADS,
    FELT_HEALTH,
    JUDGED,
    MEANS,
    MOTIVE,
    STYLE,
    TALE,
    TALE_BY,
    TALE_KIND,
    TALE_TO,
    TALE_WHEN,
    TOWN_TERM,
    WALK_SPEED,
];
const WRITES: &[FactType] = &[ACT_JUDGE, JUDGED];

/// Heads of towns, going over what has been done.
pub struct Judging {
    clock: SimClock,
    rules: JudgeRules,
}

/// What one person is to answer for.
#[derive(Default)]
struct Charge {
    /// What it all comes to.
    sum: i64,
    /// The gravest deed: what it comes to, its tale, and whom it was done to.
    worst: Option<(i64, EntityId, EntityId)>,
}

impl Judging {
    /// By `rules`, on `clock`.
    pub const fn new(clock: SimClock, rules: JudgeRules) -> Self {
        Self { clock, rules }
    }

    fn comes_to(&self, kind: i64) -> i64 {
        let r = &self.rules;
        match kind {
            1 => r.took,
            3 => r.struck,
            5 => r.burned,
            6 => r.broke,
            7 => r.killed,
            TALE_EXTORTED => r.extorted,
            TALE_PLOTTED => r.plotted,
            TALE_ROSE => r.rose,
            _ => 0,
        }
    }

    /// Until when `head` lets bygones be bygones of those who were against them, in milliseconds: until they
    /// last made their peace with the town, by giving it a say, or were chosen again (Amendment A-131).
    /// Whoever has no honour does not hold to it.
    fn peace(&self, view: &dyn CommittedView, head: EntityId) -> i64 {
        let term = view.read(FactKey::new(head, TOWN_TERM));
        let term = term.and_then(|f| f.value.as_vec3());
        match term.filter(|[_, since, headed]| since > headed) {
            Some([_, since, _])
                if crate::traits::dial_of(view, head, MOTIVE_HONOR) >= ORDINARY / 2 =>
            {
                self.clock.ms_at(since as u64) as i64
            }
            _ => -1,
        }
    }

    /// How hard `head` is on `who`, in percent of what one of ordinary temper with no liking for
    /// them would be.
    fn hardness(view: &dyn CommittedView, head: EntityId, who: EntityId) -> i64 {
        let dials = view.read_all(FactKey::new(head, MOTIVE));
        let dial = |which: i64| {
            let held = dials.iter().filter_map(|f| f.value.as_vec3());
            let mut held = held.filter(|[m, _, _]| *m == which);
            held.next().map_or(ORDINARY, |[_, v, _]| v)
        };
        let hard = dial(MOTIVE_VENGEANCE) + dial(MOTIVE_ORDER);
        let mild = dial(MOTIVE_KINDNESS) + dial(MOTIVE_COMPASSION);
        let fond = view
            .read(FactKey::pair(head, AFFECTION, who))
            .and_then(|f| f.value.as_int())
            .unwrap_or(0);
        // The honourable let their liking count for less.
        let swayed = fond.clamp(0, FULL) * (100 - dial(MOTIVE_HONOR)) / FULL;
        // And to a stickler the rule is the rule, whoever broke it (Amendment A-123).
        let lawful = crate::traits::dial_of(view, head, OF_STYLE + STYLE_LAWFULNESS);
        let swayed = (swayed * (2 * ORDINARY - lawful) / ORDINARY).min(100);
        let sum = (100 + hard - mild + lawful - ORDINARY).clamp(0, 200) * (100 - swayed) / 100;
        // And one judges as one rules (Amendment A-131): whoever rules by fear is hard on whoever they do
        // not care for, and by favours, easy on their friends.
        let means = view.read(FactKey::new(head, MEANS));
        match means.and_then(|f| f.value.as_int()) {
            Some(crate::politics::FEAR) if fond < FULL / 4 => sum * 3 / 2,
            Some(crate::politics::FAVOUR) if fond > FULL / 2 => sum / 2,
            _ => sum,
        }
    }
}

impl System for Judging {
    fn id(&self) -> SystemId {
        SystemId::new("minds.judging")
    }
    fn reads(&self) -> &'static [FactType] {
        READS
    }
    fn writes(&self) -> &'static [FactType] {
        WRITES
    }
    fn cadence(&self) -> Cadence {
        Cadence::EveryTick
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let hour = self.clock.step(HOUR_MS).period_ticks.max(1);
        let days = self.rules.court_days.max(1) as u64;
        let now = self.clock.ms_at(ctx.tick());
        if ctx.tick() % hour != 0 || now / HOUR_MS % (24 * days) != SITS_AT / HOUR_MS {
            return Vec::new();
        }
        let mut out = Vec::new();
        // What one no longer remembers being done, one need not remember having judged, head of
        // anything still or not (Amendment A-86).
        for one in view.entities_with(JUDGED) {
            for (tale, _) in view.read_about(one, JUDGED) {
                if view.read(FactKey::pair(one, TALE, tale)).is_none() {
                    let judged = FactKey::pair(one, JUDGED, tale);
                    let (gone, why) = (Change::Tombstone, Cause::new("forgotten"));
                    out.push(Proposal::new(
                        self.id(),
                        judged,
                        ctx.basis_tick(),
                        gone,
                        why,
                    ));
                }
            }
        }
        for head in view.entities_with(FELT_HEADS) {
            let well = view.read(FactKey::new(head, FELT_HEALTH));
            let well = well.is_some_and(|f| f.value != Value::Int(0));
            let decides = view.read(FactKey::new(head, WALK_SPEED)).is_some()
                && view.read(FactKey::new(head, DIRECTED)).is_none();
            if !well || !decides {
                continue;
            }
            let who = |tale, fact| match view.read(FactKey::new(tale, fact))?.value {
                Value::Entity(e) => Some(e),
                _ => None,
            };
            let when = |tale| {
                let when = view.read(FactKey::new(tale, TALE_WHEN));
                when.and_then(|f| f.value.as_int()).unwrap_or(0)
            };
            let mut before: BTreeMap<EntityId, i64> = BTreeMap::new();
            for (tale, _) in view.read_about(head, JUDGED) {
                if let Some(by) = who(tale, TALE_BY) {
                    *before.entry(by).or_default() += 1;
                }
            }
            let peace = self.peace(view, head);
            let mut charges: BTreeMap<EntityId, Charge> = BTreeMap::new();
            for (tale, f) in view.read_about(head, TALE) {
                let sure = f.value.as_vec3().map_or(0, |[sure, _, _]| sure);
                let kind = view.read(FactKey::new(tale, TALE_KIND));
                let kind = kind.and_then(|f| f.value.as_int()).unwrap_or(0);
                let (Some(by), Some(to)) = (who(tale, TALE_BY), who(tale, TALE_TO)) else {
                    continue;
                };
                let sum = self.comes_to(kind);
                let known = FactKey::pair(head, JUDGED, tale);
                // Nobody is judge of what they did themself.
                if sum <= 0
                    || by == head
                    // Nor is it anything to them that someone was against whoever headed it before.
                    || ([TALE_PLOTTED, TALE_ROSE].contains(&kind) && (to != head || when(tale) <= peace))
                    || sure < self.rules.sure_above
                    || view.read(known).is_some()
                {
                    continue;
                }
                let charge = charges.entry(by).or_default();
                charge.sum += sum;
                charge.worst = charge.worst.max(Some((sum, tale, to)));
                out.push(
                    Proposal::new(
                        self.id(),
                        known,
                        ctx.basis_tick(),
                        Change::Set(Value::Bool(true)),
                        Cause::new("judged"),
                    )
                    .because(FactKey::pair(head, TALE, tale)),
                );
            }
            for (by, charge) in charges {
                let Some((_, tale, to)) = charge.worst else {
                    continue;
                };
                let again = before.get(&by).copied().unwrap_or(0) * self.rules.again_percent;
                let hard = Self::hardness(view, head, by);
                let sum = charge.sum * (100 + again) / 100 * hard / 100;
                if sum <= 0 {
                    continue; // let off
                }
                // Some would do anything sooner than cast one of their own out (Amendment A-131), for less
                // than a killing.
                let means = view.read(FactKey::new(head, MEANS)).map(|f| f.value);
                let puts_off = means == Some(Value::Int(crate::politics::DRIFT));
                let line = match puts_off && charge.worst.map_or(true, |w| w.0 < self.rules.killed)
                {
                    true => 2 * self.rules.banish_above,
                    false => self.rules.banish_above,
                };
                let kind = match sum >= line {
                    true => BANISH,
                    false => FINE,
                };
                let sentence = Value::Vec3([kind, sum, to.raw() as i64]);
                out.push(
                    Proposal::new(
                        self.id(),
                        FactKey::pair(head, ACT_JUDGE, by),
                        ctx.basis_tick(),
                        Change::Set(sentence),
                        Cause::new("judging"),
                    )
                    .because(FactKey::pair(head, TALE, tale)),
                );
            }
        }
        out
    }
}
