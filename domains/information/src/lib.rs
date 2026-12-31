//! # The information layer — Vol. II Ch. 4; Amendment A-8
//!
//! *Reality is universal. Information is local.* This crate owns what each mind observes,
//! believes, and remembers, and nothing else: it turns reality — as Physical Reality and Living
//! Systems publish it, read by their fact ids and never by importing them — into beliefs that
//! belong to one mind each, carry their pedigree, and go stale when they are not refreshed.
//! Decision systems (`domains/minds`) read these beliefs and never reality (Vol. II Ch. 4,
//! invariant 6).
//!
//! **Domains never import domains** (Vol. V Ch. 1 §1.1, rule 2): this crate depends on `kernel`
//! alone. Its first system, [`systems::Perception`], reads what Physical Reality says is in view
//! and what a body feels of itself, and writes beliefs as facts about a pair (Amendment A-7).

mod amid;
pub mod exile;
pub mod fidelity;
pub mod forget;
pub mod grounds;
pub mod impressions;
pub mod opinions;
pub mod schema;
pub mod seam;
pub mod seeming;
pub mod systems;
pub mod tales;
pub mod talk;
pub mod trade;

use kernel::domain::{Domain, ResolveError, Resolved, ValidationError};
use kernel::fact::{Cardinality, FactType};
use kernel::proposal::Change;
use kernel::system::System;
use kernel::time::SimClock;
use kernel::value::Value;

kernel::world_rules! {
    /// How a mind forgets (Vol. II Ch. 4, *Memory*; Amendment A-54). Without these, it never does.
    pub struct MemoryRules in "rules.memory" {
        /// How many days a thing unseen is remembered.
        remember_days,
        /// How often each mind lets go of what it no longer remembers, in seconds.
        forget_step_seconds,
    }
}

/// The information layer's rules, all from the world package (Vol. IV Ch. 2 §2.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InformationConfig {
    /// The world's clock.
    pub clock: SimClock,
    /// How often minds perceive, in seconds of simulated time.
    pub perception_step_seconds: u64,
    /// The least change of warmth, in centidegrees, a mind notices — of the air around it or of
    /// its own body.
    pub warmth_resolution_centi_c: i64,
    /// The least change of fatigue or health, in hundredths of a percent, a mind notices
    /// (Amendment A-10).
    pub need_resolution: i64,
    /// How minds forget (Amendment A-54), if they do.
    pub memory: Option<MemoryRules>,
    /// What is remembered of what people do (Amendment A-59), if anything is.
    pub tales: Option<tales::TaleRules>,
    /// How long one waits for what one was promised (Amendment A-77), if anyone does.
    pub promises: Option<grounds::PromiseRules>,
    /// What people begrudge one another (Amendments A-79, A-80), if anything.
    pub rivalry: Option<grounds::RivalryRules>,
    /// How talk carries, and how far it is believed (Amendment A-61), if anyone hears.
    pub talk: Option<talk::TalkRules>,
    /// What a deed makes one think of whoever did it (Amendments A-105, A-106), if anything.
    pub opinions: Option<opinions::OpinionRules>,
    /// What someone's name is worth to those who know it (Amendment A-136), if anything.
    pub renown: Option<opinions::RenownRules>,
    /// How people come to be thought of (Amendment A-125), if they do.
    pub impressions: Option<impressions::ImpressionRules>,
    /// How what people are like bears on how they get on (Amendment A-124), if it does.
    pub affinity: Option<systems::AffinityRules>,
    /// How well one can tell how others are (Amendment A-101), if at all.
    pub seeming: Option<seeming::SeemingRules>,
    /// What parents and children are to each other (Amendment A-118), if more than others.
    pub kinship: Option<systems::KinshipRules>,
    /// How often fondness grows or fades, in seconds of simulated time (Amendment A-11).
    pub affection_step_seconds: u64,
    /// Fondness gained per hour in another's sight, at full compatibility, in hundredths of a
    /// percent.
    pub affection_per_hour: i64,
    /// Fondness lost per day out of another's sight.
    pub affection_fade_per_day: i64,
    /// Whether the world has residents, who may cross into the scene knowing their street
    /// (Amendment A-24).
    pub residents: bool,
    /// What the meals in residents' pantries are made of (Amendment A-26), if they have pantries.
    pub meal_material: Option<kernel::identity::EntityId>,
}

/// The information layer, plugged into the kernel as the owner of observation, belief, and
/// memory (Appendix A: "Observation, knowledge, memory, belief (individual)").
pub struct InformationDomain {
    config: InformationConfig,
}

impl InformationDomain {
    /// Configure the layer.
    pub fn new(config: InformationConfig) -> Self {
        Self { config }
    }
}

impl Domain for InformationDomain {
    fn name(&self) -> &'static str {
        "information"
    }

    fn owns(&self, fact_type: FactType) -> bool {
        schema::OWNED.contains(&fact_type)
    }

    fn cardinality(&self, fact_type: FactType) -> Cardinality {
        if fact_type == schema::IN_SIGHT
            || fact_type == schema::IN_EARSHOT
            || fact_type == schema::MADE_OF
            || fact_type == schema::RECIPE_NEEDS
            || fact_type == schema::HELD
            || fact_type == schema::IMPRESSION
            || fact_type == schema::KEEPS
        {
            Cardinality::Many
        } else {
            Cardinality::One
        }
    }

    fn systems(&self) -> Vec<Box<dyn System>> {
        let c = self.config;
        let mut systems: Vec<Box<dyn System>> = vec![
            Box::new(systems::Perception::new(
                c.clock.step(c.perception_step_seconds.saturating_mul(1000)),
                c.warmth_resolution_centi_c,
                c.need_resolution,
            )),
            Box::new(trade::Apprenticeship),
            // Fondness grows with time in each other's sight (Amendment A-11).
            Box::new(systems::Fondness::new(
                c.clock,
                c.clock.step(c.affection_step_seconds.saturating_mul(1000)),
                c.affection_per_hour,
                c.affection_fade_per_day,
                c.kinship,
                c.affinity,
            )),
        ];
        // What is long unseen is forgotten (Amendment A-54).
        if let Some(m) = c.memory {
            let step = m.forget_step_seconds.max(1) as u64;
            systems.push(Box::new(forget::Forgetting::new(
                c.clock,
                c.clock.step(step.saturating_mul(1000)),
                m.remember_days,
            )));
        }
        // What people see one another do (Amendment A-59).
        if let Some(rules) = c.tales {
            let seeing = c.clock.step(c.perception_step_seconds.saturating_mul(1000));
            systems.push(Box::new(tales::Witness::new(c.clock, seeing, rules)));
            let hourly = c.clock.step(3_600_000);
            systems.push(Box::new(tales::Oblivion::new(c.clock, hourly, rules)));
            if let Some(rules) = c.opinions {
                systems.push(Box::new(opinions::Opinions::new(c.clock, rules, c.renown)));
            }
            if let Some(rules) = c.impressions {
                systems.push(Box::new(impressions::Impressions::new(c.clock, rules)));
            }
            systems.push(Box::new(fidelity::Fidelity::new(c.clock)));
            if let Some(rules) = c.promises {
                systems.push(Box::new(grounds::Promises::new(c.clock, hourly, rules)));
            }
            if let Some(rules) = c.rivalry {
                systems.push(Box::new(grounds::Rivalry::new(c.clock, hourly, rules)));
            }
        }
        // What people say to one another (Amendment A-61).
        if let Some(rules) = c.talk {
            let near = c.clock.step(c.perception_step_seconds.saturating_mul(1000));
            systems.push(Box::new(talk::Earshot::new(near, rules)));
            systems.push(Box::new(talk::Hearing::new(
                c.clock,
                rules,
                c.renown.map_or(0, |r| r.trust_percent),
            )));
            if let Some(rules) = c.seeming {
                systems.push(Box::new(seeming::Seeming::new(c.clock, rules)));
            }
            // And what whoever is cast out is told (Amendment A-95).
            systems.push(Box::new(exile::Exile));
        }
        // What residents crossing into the scene know (Amendment A-24).
        if c.residents {
            systems.push(Box::new(seam::Seam::new(c.meal_material)));
        }
        systems
    }

    fn compose(
        &self,
        fact_type: FactType,
        _current: Option<Value>,
        changes: &[Change],
    ) -> Result<Resolved, ResolveError> {
        // A mind holds one belief per thing it is about; one perception forms it. Two at once
        // is a conflict, never silently resolved.
        // Forgetting a thing in the very tick one sees it again is no conflict: the sight stands
        // (Amendment A-54).
        let fresh: Vec<Change> = changes
            .iter()
            .copied()
            .filter(|c| *c != Change::Tombstone)
            .collect();
        let changes = match fresh.is_empty() {
            true => &changes[..changes.len().min(1)],
            false => &fresh[..],
        };
        match changes {
            [Change::Set(v) | Change::Create(v)] => Ok(Resolved::Write(*v)),
            [Change::Tombstone] => Ok(Resolved::Tombstone),
            [_] => Err(ResolveError::new(
                "a belief is set or forgotten, never adjusted",
            )),
            // Seen and told of at once (Amendment A-61): a tale one believes the surer way; anything
            // else as one sees it, which comes last.
            sets if fact_type == schema::TALE => {
                let surest = sets.iter().filter_map(|c| match c {
                    Change::Set(v) => v.as_vec3(),
                    _ => None,
                });
                surest
                    .max()
                    .map(|v| Resolved::Write(Value::Vec3(v)))
                    .ok_or(ResolveError::new("a tale is believed, or not"))
            }
            [.., Change::Set(v)] if talk::told_of(fact_type) || trade::shown(fact_type) => {
                Ok(Resolved::Write(*v))
            }
            _ => Err(ResolveError::new("two competing beliefs about one thing")),
        }
    }

    fn validate_many(&self, fact_type: FactType, values: &[Value]) -> Result<(), ValidationError> {
        let sets = fact_type == schema::IN_SIGHT
            || fact_type == schema::IN_EARSHOT
            || fact_type == schema::MADE_OF;
        if sets && values.iter().any(|v| !matches!(v, Value::Entity(_))) {
            return Err(ValidationError::new("one watches things, not numbers"));
        }
        if fact_type == schema::HELD && values.iter().any(|v| v.as_vec3().is_none()) {
            return Err(ValidationError::new(
                "what a store holds is so many of a material",
            ));
        }
        Ok(())
    }
}
