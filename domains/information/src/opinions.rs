//! What people think of one another, apart from how fond of them they are (Vol. II Ch. 4; Amendments
//! A-105, A-106).
//!
//! **Respect** is what one makes of the kind of person someone is, by what they are known to have done,
//! to anyone. What one minds is one's own affair: to one, a theft is worse than a blow. **Trust** is what
//! one makes of their word, by how they have kept it. Both can be had for someone one does not like, and
//! be wanting in someone one loves; and both follow belief, not truth.

use crate::schema::*;
use crate::tales::{
    entity, int, BANISHED, BETRAYED, BROKE, BURNED, CLEARED, COMFORTED, EXTORTED, FORSOOK, GAVE,
    KEPT, KILLED, LIED, MENDED, STRUCK, TENDED, TOOK, UNFAITHFUL,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::{BTreeMap, BTreeSet};

kernel::world_rules! {
    /// What a deed makes one think of whoever did it (Amendments A-105, A-106), to one who minds such
    /// things as most do, in hundredths of a percent. Without these, nothing.
    pub struct OpinionRules in "rules.opinions" {
        /// Less respect: for taking what is another's, or breaking or burning it.
        theft,
        /// Less respect: for striking someone, or frightening money out of them.
        violence,
        /// Less respect: for killing.
        killing,
        /// Less respect: for lying, and for breaking one's word or a confidence.
        falsehood,
        /// More respect: for giving, mending, and comforting.
        kindness,
        /// More respect, and more trust, for keeping one's word to one.
        kept,
        /// Less trust: for a word not kept to one, or a confidence broken.
        broken,
        /// Less trust: for being caught in a lie.
        lied,
        /// How much of either is gone in a day with nothing new to go by.
        fade_per_day,
    }
}

kernel::world_rules! {
    /// What someone's name is worth to those who know it (Amendment A-136). Without these, nothing.
    pub struct RenownRules in "rules.renown" {
        /// How much of it goes into what one comes to make of them, with nothing better to go by, in percent.
        respect_percent,
        /// And into how far one believes them.
        trust_percent,
    }
}

const FULL: i64 = 10_000;
const ORDINARY: i64 = 50;
// The motives by which one minds what others do — Minds'.
const HONOR: i64 = 12;
const KINDNESS: i64 = 14;
const COMPASSION: i64 = 15;

const READS: &[FactType] = &[
    FELT_ANGER,
    LIVING_HEALTH,
    MIND_MOTIVE,
    MIND_TEMPERAMENT,
    NAME,
    RESPECT,
    TALE,
    TALE_BY,
    TALE_KIND,
    TALE_TO,
    TRUST,
];
const WRITES: &[FactType] = &[RESPECT, TRUST];

/// Moves what people think of each other, as they learn what each has done.
pub struct Opinions {
    clock: SimClock,
    daily: Step,
    rules: OpinionRules,
    renown: Option<RenownRules>,
}

impl Opinions {
    /// By `rules`, on `clock`.
    pub fn new(clock: SimClock, rules: OpinionRules, renown: Option<RenownRules>) -> Self {
        let daily = clock.step(86_400_000);
        Self {
            clock,
            daily,
            rules,
            renown,
        }
    }

    /// What `mind` makes of `by` having done `kind` to `to`: how much more respect, and trust.
    fn makes_of(
        &self,
        view: &dyn CommittedView,
        mind: EntityId,
        kind: i64,
        by: EntityId,
        to: EntityId,
    ) -> [i64; 2] {
        let r = &self.rules;
        let dials = view.read_all(FactKey::new(mind, MIND_MOTIVE));
        let minds = |which: i64, worth: i64| {
            let mut dials = dials.iter().filter_map(|f| f.value.as_vec3());
            let dial = dials
                .find(|[m, _, _]| *m == which)
                .map_or(ORDINARY, |[_, dial, _]| dial);
            worth * dial / ORDINARY
        };
        // What is done to someone one is angry with, one minds the less.
        let angry = view
            .read(FactKey::pair(mind, FELT_ANGER, to))
            .and_then(|f| Level::from_value(f.value))
            .map_or(0, |l| l.at(self.clock, view.tick(), 0, FULL));
        let wrong = |which, worth| -minds(which, worth) * (FULL - angry) / FULL;
        let own = |worth: i64| if to == mind { worth } else { 0 };
        match kind {
            TOOK | BROKE | BURNED => [wrong(HONOR, r.theft), 0],
            STRUCK | EXTORTED => [wrong(COMPASSION, r.violence), 0],
            KILLED => [wrong(COMPASSION, r.killing), 0],
            LIED => [wrong(HONOR, r.falsehood), -r.lied],
            FORSOOK | BETRAYED | UNFAITHFUL => [wrong(HONOR, r.falsehood), own(-r.broken)],
            GAVE | MENDED | COMFORTED | TENDED => [minds(KINDNESS, r.kindness), 0],
            KEPT => [minds(HONOR, r.kept), own(r.kept)],
            // It was not so, after all: what one thought worse of them for is half undone.
            CLEARED => {
                let low = int(view, FactKey::pair(mind, RESPECT, by)).unwrap_or(0);
                [(-low).max(0) / 2, 0]
            }
            _ => [0, 0],
        }
    }
}

impl System for Opinions {
    fn id(&self) -> SystemId {
        SystemId::new("information.opinions")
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
        let minds = match basis {
            0 => None,
            b => view.changed_since(TALE, b - 1),
        }
        .unwrap_or_else(|| view.entities_with(TALE));
        let mut moved: BTreeMap<FactKey, (i64, FactKey)> = BTreeMap::new();
        for mind in minds {
            if view.read(FactKey::new(mind, MIND_TEMPERAMENT)).is_none()
                || int(view, FactKey::new(mind, LIVING_HEALTH)).unwrap_or(0) == 0
            {
                continue;
            }
            for (tale, f) in view.read_about(mind, TALE) {
                let Some([sure, _, was]) = f.value.as_vec3() else {
                    continue;
                };
                if f.provenance.tick != basis || sure <= was {
                    continue;
                }
                let who = |fact| entity(view, FactKey::new(tale, fact));
                let (Some(kind), Some(by), Some(to)) = (
                    int(view, FactKey::new(tale, TALE_KIND)),
                    who(TALE_BY).filter(|by| *by != mind),
                    who(TALE_TO),
                ) else {
                    continue;
                };
                // Whoever says of themself that they were cast out is the better thought of for it (Amendment
                // A-138).
                if let (BANISHED, Some([_, from, _])) = (kind, f.value.as_vec3()) {
                    if from == to.raw() as i64 && to != mind {
                        let from = FactKey::pair(mind, TALE, tale);
                        for fact in WRITES {
                            let key = FactKey::pair(mind, *fact, to);
                            moved.entry(key).or_insert((0, from)).0 += self.rules.kept;
                        }
                    }
                    continue;
                }
                let made = self.makes_of(view, mind, kind, by, to);
                for (fact, more) in WRITES.iter().zip(made) {
                    let more = more * (sure - was) / FULL;
                    if more != 0 {
                        let from = FactKey::pair(mind, TALE, tale);
                        let key = FactKey::pair(mind, *fact, by);
                        moved.entry(key).or_insert((0, from)).0 += more;
                    }
                }
            }
        }
        let mut out = Vec::new();
        let mut set = |key, now: i64, why, from| {
            let change = match now {
                0 => Change::Tombstone,
                now => Change::Set(Value::Int(now)),
            };
            out.push(
                Proposal::new(self.id(), key, basis, change, Cause::new(why)).because_of(from),
            );
        };
        for (key, (more, from)) in &moved {
            let was = int(view, *key).unwrap_or(0);
            let now = (was + more).clamp(-FULL, FULL);
            if now != was {
                let why = if now > was {
                    "thought_better"
                } else {
                    "thought_worse"
                };
                set(*key, now, why, Some(*from));
            }
        }
        if ctx.tick() % self.daily.period_ticks.max(1) == 0 {
            // With nothing new to go by, one comes round to what everybody thinks of them (Amendment A-136), or
            // to thinking nothing much.
            let heed = self.renown.map_or(0, |r| r.respect_percent);
            let mut keys: BTreeSet<FactKey> = BTreeSet::new();
            for (fact, of) in [(RESPECT, RESPECT), (TRUST, TRUST), (NAME, RESPECT)] {
                if fact == NAME && heed == 0 {
                    continue;
                }
                for mind in view.entities_with(fact) {
                    let whom = view.read_about(mind, fact).into_iter().map(|(who, _)| who);
                    // One's own name is no opinion of oneself.
                    let whom = whom.filter(|who| *who != mind);
                    keys.extend(whom.map(|who| FactKey::pair(mind, of, who)));
                }
            }
            for key in keys.into_iter().filter(|key| !moved.contains_key(key)) {
                let was = int(view, key).unwrap_or(0);
                let name = key.about.filter(|_| key.fact_type == RESPECT);
                let name = name.and_then(|who| int(view, FactKey::pair(key.entity, NAME, who)));
                let to = name.unwrap_or(0) * heed / 100;
                let step = self.rules.fade_per_day.max(1);
                let now = was + (to - was).clamp(-step, step);
                if now != was {
                    let why = if to == 0 { "time" } else { "by_their_name" };
                    set(
                        key,
                        now,
                        why,
                        name.and(key.about)
                            .map(|who| FactKey::pair(key.entity, NAME, who)),
                    );
                }
            }
        }
        out
    }
}
