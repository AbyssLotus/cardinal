//! Impressions (Vol. II Ch. 4; Amendment A-125): what a mind takes another to be like, by what it
//! believes they did.
//!
//! Nobody can see what someone else is like. They see them give their bread away, and think them
//! kind; hear that they lied, and think them a liar. So one may be wrong about people: by having seen
//! them on their one bad day, or by having believed a tale that was not so. An impression is of the
//! same dials a mind has (Amendment A-51), and says where one thinks they stand.

use crate::schema::{
    IMPRESSION, LIVING_HEALTH, MIND_TEMPERAMENT, ORDINARY, TALE, TALE_BY, TALE_KIND,
};
use crate::tales::*;
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::BTreeMap;

kernel::world_rules! {
    /// How people come to be thought of (Amendment A-125). Without these, nobody knows what anyone is
    /// like.
    pub struct ImpressionRules in "rules.impressions" {
        /// How much of the way toward what a deed shows one's idea of someone goes, in percent, for a
        /// deed one is sure of.
        step_percent,
        /// How many days until an idea of someone that nothing bears out is a point nearer to thinking
        /// them like anyone else.
        fade_days,
    }
}

/// A dial of style, among those of the motives — Minds' numbering.
const STYLE: i64 = 100;
const ACQUISITIVE: i64 = 6;
const POWER: i64 = 11;
const HONOR: i64 = 12;
const KINDNESS: i64 = 14;
const COMPASSION: i64 = 15;
/// How plain-spoken someone is.
pub(crate) const CANDOUR: i64 = STYLE + 3;
const BOLDNESS: i64 = STYLE + 4;
const TEMPER: i64 = STYLE + 5;
const FORGIVENESS: i64 = STYLE + 6;
const MEMORY: i64 = STYLE + 7;
const FIRMNESS: i64 = STYLE + 8;
const LAWFULNESS: i64 = STYLE + 9;
const DISCRETION: i64 = STYLE + 10;

const LOW: i64 = 0;
const HIGH: i64 = 100;

/// What a deed of `kind` shows of whoever did it: which dials, and which way.
const fn shows(kind: i64) -> &'static [(i64, i64)] {
    match kind {
        TOOK => &[(HONOR, LOW), (LAWFULNESS, LOW)],
        BROKE | BURNED => &[(TEMPER, HIGH), (LAWFULNESS, LOW)],
        STRUCK => &[(TEMPER, HIGH), (COMPASSION, LOW)],
        KILLED => &[(COMPASSION, LOW), (TEMPER, HIGH), (LAWFULNESS, LOW)],
        INSULTED => &[(TEMPER, HIGH), (KINDNESS, LOW)],
        THREATENED => &[(TEMPER, HIGH), (BOLDNESS, HIGH)],
        EXTORTED => &[(ACQUISITIVE, HIGH), (HONOR, LOW), (BOLDNESS, HIGH)],
        PLOTTED => &[(POWER, HIGH), (HONOR, LOW)],
        ROSE => &[(BOLDNESS, HIGH), (POWER, HIGH)],
        STOOD_BY => &[(BOLDNESS, HIGH), (HONOR, HIGH)],
        HEARD_OUT => &[(KINDNESS, HIGH), (FORGIVENESS, HIGH)],
        BLAMED => &[(FIRMNESS, LOW), (CANDOUR, LOW)],
        LIED => &[(CANDOUR, LOW), (HONOR, LOW)],
        FORSOOK => &[(MEMORY, LOW), (HONOR, LOW)],
        KEPT => &[(MEMORY, HIGH), (HONOR, HIGH)],
        BETRAYED => &[(DISCRETION, LOW)],
        UNFAITHFUL => &[(HONOR, LOW)],
        REFUSED => &[(FIRMNESS, HIGH), (KINDNESS, LOW)],
        REPROACHED => &[(CANDOUR, HIGH), (FIRMNESS, HIGH)],
        APOLOGISED => &[(HONOR, HIGH), (FIRMNESS, LOW)],
        PLEADED => &[(KINDNESS, HIGH), (FORGIVENESS, HIGH)],
        GAVE | MENDED | COMFORTED | TENDED => &[(KINDNESS, HIGH)],
        COURTED => &[(BOLDNESS, HIGH)],
        FINED | BANISHED => &[(LAWFULNESS, HIGH), (FIRMNESS, HIGH)],
        _ => &[],
    }
}

const READS: &[FactType] = &[
    IMPRESSION,
    LIVING_HEALTH,
    MIND_TEMPERAMENT,
    TALE,
    TALE_BY,
    TALE_KIND,
];
const WRITES: &[FactType] = &[IMPRESSION];

/// Forms each mind's idea of others, as it learns what they did.
pub struct Impressions {
    daily: Step,
    rules: ImpressionRules,
}

impl Impressions {
    /// By `rules`, on `clock`.
    pub fn new(clock: SimClock, rules: ImpressionRules) -> Self {
        Self {
            daily: clock.step(86_400_000),
            rules,
        }
    }
}

/// Where `mind` thinks `of`'s dial `which` stands: as anyone's does, if it has no idea.
pub fn thinks(view: &dyn CommittedView, mind: EntityId, of: EntityId, which: i64) -> i64 {
    let held = view.read_all(FactKey::pair(mind, IMPRESSION, of));
    let mut held = held.into_iter().filter_map(|f| f.value.as_vec3());
    held.find(|[w, _, _]| *w == which)
        .map_or(ORDINARY, |[_, dial, _]| dial)
}

impl System for Impressions {
    fn id(&self) -> SystemId {
        SystemId::new("information.impressions")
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
        let basis = ctx.basis_tick();
        if basis == 0 {
            return Vec::new();
        }
        // Where each idea of someone stands, and what moved it: (mind, whom, dial).
        let mut moved: BTreeMap<(EntityId, EntityId, i64), (i64, FactKey)> = BTreeMap::new();
        for mind in view.changed_since(TALE, basis - 1).unwrap_or_default() {
            let person = view.read(FactKey::new(mind, MIND_TEMPERAMENT)).is_some();
            if !person || int(view, FactKey::new(mind, LIVING_HEALTH)).unwrap_or(0) == 0 {
                continue;
            }
            for (tale, f) in view.read_about(mind, TALE) {
                let Some([sure, _, was]) = f.value.as_vec3() else {
                    continue;
                };
                if f.provenance.tick != basis || sure <= was {
                    continue;
                }
                let kind = int(view, FactKey::new(tale, TALE_KIND)).unwrap_or(0);
                let by = entity(view, FactKey::new(tale, TALE_BY)).filter(|by| *by != mind);
                let Some(by) = by else {
                    continue;
                };
                // They did not do it after all: one thinks of them more as of anyone.
                if kind == CLEARED {
                    for f in view.read_all(FactKey::pair(mind, IMPRESSION, by)) {
                        if let Some([which, dial, _]) = f.value.as_vec3() {
                            let from = FactKey::pair(mind, TALE, tale);
                            let slot = moved.entry((mind, by, which)).or_insert((dial, from));
                            slot.0 += (ORDINARY - slot.0) * self.rules.step_percent / 100;
                        }
                    }
                }
                for (which, toward) in shows(kind) {
                    let from = FactKey::pair(mind, TALE, tale);
                    let new = || (thinks(view, mind, by, *which), from);
                    let slot = moved.entry((mind, by, *which)).or_insert_with(new);
                    let far = (toward - slot.0) * self.rules.step_percent * (sure - was);
                    slot.0 += far / 100 / SURE;
                }
            }
        }
        let mut out = Vec::new();
        let mut put = |mind, whom, which, then: i64, why, from: Option<FactKey>| {
            let key = FactKey::pair(mind, IMPRESSION, whom);
            let was = thinks(view, mind, whom, which);
            if then == was {
                return;
            }
            let mut push = |change| {
                let one = Proposal::new(self.id(), key, basis, change, Cause::new(why));
                out.push(one.because_of(from));
            };
            if was != ORDINARY {
                push(Change::Remove(Value::Vec3([which, was, 0])));
            }
            if then != ORDINARY {
                push(Change::Add(Value::Vec3([which, then, 0])));
            }
        };
        for (&(mind, whom, which), &(then, from)) in &moved {
            put(
                mind,
                whom,
                which,
                then.clamp(LOW, HIGH),
                "judged_by_it",
                Some(from),
            );
        }
        let every = self.daily.period_ticks.max(1) * self.rules.fade_days.max(1) as u64;
        if ctx.tick() % every == 0 {
            for mind in view.entities_with(IMPRESSION) {
                for (whom, f) in view.read_about(mind, IMPRESSION) {
                    let Some([which, was, _]) = f.value.as_vec3() else {
                        continue;
                    };
                    if !moved.contains_key(&(mind, whom, which)) {
                        let then = was + (ORDINARY - was).signum();
                        put(mind, whom, which, then, "time", None);
                    }
                }
            }
        }
        out
    }
}
