//! What a mind feels about what people did (Vol. III Ch. 2; Amendment A-60).
//!
//! A feeling is about a *believed* deed. Whoever comes to believe that Bob took Alice's lamp may be
//! angry with Bob, whether he did or not; and one who learns nothing feels nothing. How much is the
//! world's to say, in what it holds a deed to be worth (`[norms]`), and the mind's own: whom it was
//! done to, how sure one is, and what one is like.
//!
//! - **Anger** at whoever did wrong; **gratitude** to whoever did good.
//! - **Guilt** over whoever one has wronged; less, the more one was angry with them. **Pride** in
//!   the good one has done.
//! - **Grief** for the dead one was fond of.
//!
//! Each is a level (Amendment A-20) that fades by the world's rules, and is gone when it is spent.

use crate::schema::{
    AFFECTION, ANGER, GRATITUDE, GRIEF, GUILT, HEALTH, MOTIVE, PRIDE, TALE, TALE_BY, TALE_KIND,
    TALE_TO,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};
use kernel::value::Value;
use std::collections::BTreeMap;

const FULL: i64 = 10_000;

kernel::world_rules! {
    /// What a deed is worth to the one it is done to, in hundredths of a percent of all one can
    /// feel: good above nothing, bad below (Vol. III Ch. 6; Amendment A-60). A world's norms.
    pub struct Norms in "norms" {
        /// Taking what is another's.
        took,
        /// Giving another something.
        gave,
        /// Striking another.
        struck,
        /// Mending what is another's.
        mended,
        /// Setting fire to what is another's.
        burned,
        /// Striking at what is another's.
        broke,
        /// Killing another.
        killed,
    }
}

impl Norms {
    /// What the kind of deed a tale tells of is worth.
    pub const fn worth(&self, kind: i64) -> i64 {
        match kind {
            1 => self.took,
            2 => self.gave,
            3 => self.struck,
            4 => self.mended,
            5 => self.burned,
            6 => self.broke,
            7 => self.killed,
            _ => 0,
        }
    }
}

kernel::world_rules! {
    /// How feelings fade, and how far one feels for others (Amendment A-60). Without these and
    /// `[norms]`, no one feels anything about what anyone does.
    pub struct FeelingRules in "rules.feelings" {
        /// How much one takes to heart what is done to a stranger, in percent of what one would if
        /// it were done to oneself. What is done to one's friends, as much more as one is fond.
        stranger_percent,
        /// How much anger fades in a day, in hundredths of a percent.
        anger_fade_per_day,
        /// How much gratitude does.
        gratitude_fade_per_day,
        /// How much guilt does.
        guilt_fade_per_day,
        /// How much pride does.
        pride_fade_per_day,
        /// How much grief does.
        grief_fade_per_day,
        /// The least fondness for the dead that is grieved.
        grief_above,
    }
}

// Motives, as the mind holds them: `[motive, dial, 0]`, ordinary 50.
const STATUS: i64 = 10;
const HONOR: i64 = 12;
const COMPASSION: i64 = 15;
const VENGEANCE: i64 = 16;
const ORDINARY: i64 = 50;

const READS: &[FactType] = &[
    AFFECTION, ANGER, GRATITUDE, GRIEF, GUILT, HEALTH, MOTIVE, PRIDE, TALE, TALE_BY, TALE_KIND,
    TALE_TO,
];
const WRITES: &[FactType] = &[ANGER, GRATITUDE, GRIEF, GUILT, PRIDE];

/// Raises feelings as deeds come to be believed, and lets go of those that are spent.
pub struct Feelings {
    clock: SimClock,
    hourly: Step,
    norms: Norms,
    rules: FeelingRules,
}

impl Feelings {
    /// By `norms` and `rules`; what is spent is let go of as often as `hourly` says.
    pub const fn new(clock: SimClock, hourly: Step, norms: Norms, rules: FeelingRules) -> Self {
        Self {
            clock,
            hourly,
            norms,
            rules,
        }
    }

    fn fade(&self, feeling: FactType) -> i64 {
        let r = &self.rules;
        let per_day = if feeling == ANGER {
            r.anger_fade_per_day
        } else if feeling == GRATITUDE {
            r.gratitude_fade_per_day
        } else if feeling == GUILT {
            r.guilt_fade_per_day
        } else if feeling == PRIDE {
            r.pride_fade_per_day
        } else {
            r.grief_fade_per_day
        };
        -(per_day / 24).max(1)
    }

    fn held(&self, view: &dyn CommittedView, key: FactKey) -> i64 {
        view.read(key)
            .and_then(|f| Level::from_value(f.value))
            .map_or(0, |l| l.at(self.clock, view.tick(), 0, FULL))
    }

    /// What `mind` comes to feel, on believing `tale` more surely by `more`: each feeling, about
    /// whom, and by how much.
    fn stirs(
        &self,
        view: &dyn CommittedView,
        mind: EntityId,
        tale: EntityId,
        more: i64,
    ) -> Vec<(FactKey, i64)> {
        let who = |fact| match view.read(FactKey::new(tale, fact)).map(|f| f.value) {
            Some(Value::Entity(e)) => Some(e),
            _ => None,
        };
        let kind = view
            .read(FactKey::new(tale, TALE_KIND))
            .and_then(|f| f.value.as_int());
        let (Some(kind), Some(to), by) = (kind, who(TALE_TO), who(TALE_BY)) else {
            return Vec::new();
        };
        let fond = |of: EntityId| {
            view.read(FactKey::pair(mind, AFFECTION, of))
                .and_then(|f| f.value.as_int())
                .unwrap_or(0)
        };
        let dials: Vec<[i64; 3]> = view
            .read_all(FactKey::new(mind, MOTIVE))
            .into_iter()
            .filter_map(|f| f.value.as_vec3())
            .collect();
        let dial = |which: i64| {
            dials
                .iter()
                .find(|[m, _, _]| *m == which)
                .map_or(ORDINARY, |[_, d, _]| *d)
        };
        let sure = |v: i64| v * more / FULL;
        let worth = self.norms.worth(kind);
        let mut out = Vec::new();
        let death = kind == 7 || kind == 8;
        if death && mind != to && by != Some(mind) && fond(to) >= self.rules.grief_above {
            out.push((FactKey::pair(mind, GRIEF, to), sure(fond(to))));
        }
        let Some(by) = by else {
            return out;
        };
        if by == mind {
            if worth < 0 {
                // One's conscience: how much honour and other people's pain matter to one. What
                // one thinks was coming to them weighs less.
                let conscience = (dial(HONOR) + dial(COMPASSION)) / 2;
                let deserved = self.held(view, FactKey::pair(mind, ANGER, to));
                let guilt = -worth * conscience / ORDINARY * (FULL - deserved) / FULL;
                out.push((FactKey::pair(mind, GUILT, to), sure(guilt)));
            } else {
                let pride = worth * dial(STATUS).max(dial(HONOR)) / ORDINARY;
                out.push((FactKey::new(mind, PRIDE), sure(pride)));
            }
            return out;
        }
        // How near it comes to one: to oneself, wholly; else as fond as one is of whom it was done
        // to, and at least as a stranger.
        let near = if to == mind {
            FULL
        } else {
            fond(to).max(self.rules.stranger_percent * 100)
        };
        let felt = sure(worth.abs()) * near / FULL;
        if worth < 0 {
            // One is slower to blame a friend.
            let blamed = felt * dial(VENGEANCE) / ORDINARY * (FULL - fond(by) / 2) / FULL;
            out.push((FactKey::pair(mind, ANGER, by), blamed));
        } else {
            out.push((FactKey::pair(mind, GRATITUDE, by), felt));
        }
        out
    }
}

impl System for Feelings {
    fn id(&self) -> SystemId {
        SystemId::new("living.feelings")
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
        let mut out = Vec::new();
        let mut rises: BTreeMap<FactKey, (i64, FactKey)> = BTreeMap::new();
        let minds = match basis {
            0 => None,
            b => view.changed_since(TALE, b - 1),
        }
        .unwrap_or_else(|| view.entities_with(TALE));
        for mind in minds {
            let alive = view
                .read(FactKey::new(mind, HEALTH))
                .and_then(|f| f.value.as_int())
                .is_some_and(|h| h > 0);
            if !alive {
                continue;
            }
            for (tale, f) in view.read_about(mind, TALE) {
                let Some([sure, _, was]) = f.value.as_vec3() else {
                    continue;
                };
                if f.provenance.tick != basis || sure <= was {
                    continue;
                }
                for (key, by) in self.stirs(view, mind, tale, sure - was) {
                    if by > 0 {
                        let from = FactKey::pair(mind, TALE, tale);
                        rises.entry(key).or_insert((0, from)).0 += by;
                    }
                }
            }
        }
        for (key, (by, from)) in &rises {
            let now = (self.held(view, *key) + by).min(FULL);
            let level = Level::new(now, self.fade(key.fact_type), basis);
            out.push(
                Proposal::new(
                    self.id(),
                    *key,
                    basis,
                    Change::Set(level.to_value()),
                    Cause::new("came_to_know"),
                )
                .because(*from),
            );
        }
        if ctx.tick() % self.hourly.period_ticks.max(1) == 0 {
            for feeling in WRITES {
                for mind in view.entities_with(*feeling) {
                    let mut keys: Vec<FactKey> = view
                        .read_about(mind, *feeling)
                        .into_iter()
                        .map(|(about, _)| FactKey::pair(mind, *feeling, about))
                        .collect();
                    keys.push(FactKey::new(mind, *feeling));
                    for key in keys {
                        if rises.contains_key(&key)
                            || view.read(key).is_none()
                            || self.held(view, key) > 0
                        {
                            continue;
                        }
                        out.push(Proposal::new(
                            self.id(),
                            key,
                            basis,
                            Change::Tombstone,
                            Cause::new("faded"),
                        ));
                    }
                }
            }
        }
        out
    }
}
