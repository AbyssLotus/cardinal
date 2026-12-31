//! # Living Systems domain -- Vol. III Ch. 2
//!
//! Owns (Appendix A): vital state, metabolism, lifecycle, capability, inheritance, death. The
//! first capability is sight range ([`schema::SIGHT_RANGE`], Amendment A-8).
//!
//! Must be cleanly absent when disabled (Vol. IV Ch. 2 selection): worlds that switch this
//! domain off carry no trace of it, and Physical Reality runs byte-identically whether or
//! not this domain is present (Vol. III Ch. 12, invariant 7).
//!
//! **Domains never import domains** (Vol. V Ch. 1 §1.1, rule 2; Vol. III Ch. 12, inv. 1).
//! This crate depends on `kernel` and nothing else in the workspace. Its first system,
//! [`systems::Thermoregulation`], *consumes* two Physical Reality facts — an organism's
//! containment ([`schema::CONTAINED_IN`], to learn its region) and that region's temperature
//! ([`schema::AMBIENT_TEMPERATURE`]) — but by their published ids, reading committed reality,
//! never calling or importing the physical crate (Vol. III Ch. 12 §12.1).
//!
//! ## First slice (Vol. V Ch. 10 §10.4)
//! The first cross-domain interaction: organisms whose [`schema::BODY_HEAT`] is defended
//! toward a metabolic set point while the temperature of the region they inhabit pulls it
//! toward ambient — two domains meeting only in the fact store.

pub mod ages;
pub mod birth;
pub mod company;
pub mod composition;
pub mod feelings;
pub mod illness;
pub mod mood;
pub mod purpose;
pub mod schema;
pub mod seam;
pub mod systems;
pub mod vigour;

use kernel::domain::{Domain, ResolveError, Resolved, ValidationError};
use kernel::fact::FactType;
use kernel::proposal::Change;
use kernel::system::System;
use kernel::time::SimClock;
use kernel::value::Value;

/// The Living Systems domain, plugged into the kernel (Appendix A owner of vital state).
///
/// Configured with one set of metabolic rules shared by every organism. It carries no
/// organism list: its single system discovers the organisms from committed reality — every
/// entity bearing body heat — each tick (Vol. V Ch. 2 §2.1, clause 5). Each organism's
/// region is a Physical containment fact it reads at run time, not domain configuration.
/// Per-species rules keyed on declared categories are a later refinement (Vol. IV Ch. 2
/// §2.2).
pub struct LivingDomain {
    config: LivingConfig,
}

/// The tunable metabolic rules the living domain consumes, all sourced from the world package
/// (Vol. IV Ch. 2 §2.2). Rates are time constants in simulated time (Vol. II Ch. 2,
/// Amendment A-1), so a body cools at the same pace whatever the world's tick length.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LivingConfig {
    /// The world's clock: how much simulated time one tick lasts.
    pub clock: SimClock,
    /// How often metabolism steps, in seconds of simulated time (rounded to whole ticks).
    pub metabolism_step_seconds: u64,
    /// Metabolic set-point body heat, in centidegrees Celsius.
    pub set_point_centi_c: i64,
    /// Time constant of the pull toward the set point, in seconds: the time over which the
    /// body would close most of the gap on its own (larger = slower).
    pub warm_response_seconds: u64,
    /// Time constant of the pull toward the ambient temperature, in seconds (larger = slower).
    pub cold_response_seconds: u64,
    /// How much fatigue an awake organism gathers per hour, in hundredths of a percent
    /// (Amendment A-10).
    pub tire_per_hour: i64,
    /// How much fatigue a resting organism sheds per hour.
    pub rest_per_hour: i64,
    /// Body heat, in centidegrees, below which the cold harms.
    pub hypothermia_below_centi_c: i64,
    /// Health lost per degree below that line, per hour.
    pub cold_harm_per_degree_hour: i64,
    /// The highest fall, in centimetres, that does no harm.
    pub safe_fall_cm: i64,
    /// Health lost per metre fallen beyond the safe drop.
    pub fall_harm_per_metre: i64,
    /// Health recovered per hour while nothing harms the organism.
    pub heal_per_hour: i64,
    /// Dependence on a substance lost per day without it, in hundredths of a percent
    /// (Amendment A-13).
    pub dependence_fade_per_day: i64,
    /// Hunger gathered per hour, in hundredths of a percent (Amendment A-16).
    pub hunger_per_hour: i64,
    /// How far past "not hungry" a meal can fill a body, in hundredths of a percent of hunger
    /// (Amendment A-52): what is eaten beyond the hunger is kept, up to this, and is hunger that
    /// comes later; beyond it, it is lost.
    pub satiety_reserve: i64,
    /// Hunger past which an organism is starving.
    pub starving_above: i64,
    /// Health lost per hour while starving.
    pub starving_harm_per_hour: i64,
    /// Health lost per hour in the full heat of a fire (Amendment A-28).
    pub burn_harm_per_hour: i64,
    /// The heat, of a fire's full heat, that a body bears unharmed (Amendment A-72).
    pub burns_above: i64,
    /// Health lost per hour breathing thick smoke (Amendment A-32).
    pub smoke_harm_per_hour: i64,
    /// How lonely one grows with no one to talk to (Amendment A-61), if one does.
    pub company: Option<company::CompanyRules>,
    /// What one feels about what people do (Amendment A-60), if anything.
    pub feelings: Option<(feelings::Norms, feelings::FeelingRules)>,
    /// Whom people come to be afraid of (Amendment A-87), if anyone.
    pub fear: Option<feelings::FearRules>,
    /// What moods are made of (Amendment A-101), if anyone has one.
    pub mood: Option<mood::MoodRules>,
    /// What it is to be found out (Amendment A-107), if anything.
    pub shame: Option<feelings::ShameRules>,
    /// What it is to lose whom one loves (Amendment A-111), if anything.
    pub heartbreak: Option<feelings::HeartbreakRules>,
    /// What it is to see what one holds to broken, or kept (Amendment A-134), if anything.
    pub shock: Option<feelings::ShockRules>,
    /// What the cast out nurse (Amendment A-137), if anything.
    pub nursed: Option<feelings::NursedRules>,
    /// How much more it hurts from someone one trusted (Amendment A-106), in percent.
    pub betrayal: Option<feelings::BetrayalRules>,
    /// What it is to be slighted when one is proud (Amendment A-104).
    pub slights: Option<feelings::SlightRules>,
    /// The illness that goes about (Amendment A-115), if one does.
    pub sickness: Option<illness::SicknessRules>,
    /// What grave wounds leave behind (Amendment A-116), if anything.
    pub injury: Option<vigour::InjuryRules>,
    /// How long lives are (Amendment A-117), if anyone is of any age.
    pub ages: Option<ages::AgeRules>,
    /// How families grow (Amendment A-118), if they do.
    pub family: Option<birth::FamilyRules>,
    /// What a blow does to a body (Amendment A-59). Without it, nothing.
    pub blows: Option<systems::BlowRules>,
    /// How restless one grows without one's craft (Amendment A-58), if one does.
    pub purpose: Option<purpose::PurposeRules>,
    /// How wind and wet hurry a body toward the air's temperature (Amendment A-38).
    pub chill: systems::Chill,
    /// How far a resident sees once they cross into the scene, in centimetres (Amendment A-24) —
    /// if the world has residents.
    pub resident_sight_cm: Option<i64>,
    /// How strong the world's people are, unless declared otherwise (Amendment A-27): given to a
    /// resident crossing into the scene.
    pub strength: Option<i64>,
}

impl LivingDomain {
    /// Configure the domain with shared metabolic rules.
    pub fn new(config: LivingConfig) -> Self {
        Self { config }
    }
}

impl Domain for LivingDomain {
    fn name(&self) -> &'static str {
        "living"
    }

    fn owns(&self, fact_type: FactType) -> bool {
        fact_type == schema::BODY_HEAT
            || fact_type == schema::SIGHT_RANGE
            || fact_type == schema::STRENGTH
            || fact_type == schema::FATIGUE
            || fact_type == schema::HUNGER
            || fact_type == schema::RESTLESSNESS
            || fact_type == schema::LONELINESS
            || fact_type == schema::MOOD
            || fact_type == schema::HEALTH
            || fact_type == schema::REST
            || fact_type == schema::FALL_JUDGED
            || fact_type == schema::IMPACT_JUDGED
            || fact_type == schema::BLOW_JUDGED
            || schema::NEED_FACTS.contains(&fact_type)
            || schema::FEELINGS.contains(&fact_type)
            || schema::AILMENTS.contains(&fact_type)
            || schema::LIVES.contains(&fact_type)
    }

    fn systems(&self) -> Vec<Box<dyn System>> {
        // One instance for the whole world; it iterates every organism it finds in reality.
        let c = self.config;
        let step = c.clock.step(c.metabolism_step_seconds.saturating_mul(1000));
        let mut systems: Vec<Box<dyn System>> = vec![
            Box::new(systems::Thermoregulation::new(
                step,
                c.set_point_centi_c,
                c.warm_response_seconds.saturating_mul(1000),
                c.cold_response_seconds.saturating_mul(1000),
                c.chill,
            )),
            // Tiring and resting, and what harm and healing do to health (Amendment A-10).
            Box::new(systems::Fatigue::new(
                c.clock,
                step,
                c.tire_per_hour,
                c.rest_per_hour,
            )),
            // Needs that arise, grow, ease, and end (Amendment A-11).
            Box::new(systems::Needs::new(
                c.clock,
                step,
                c.dependence_fade_per_day,
                c.hunger_per_hour,
                c.satiety_reserve,
                c.family,
            )),
            Box::new(systems::Health::new(
                c.clock,
                step,
                systems::HarmRules {
                    hypothermia_below_centi_c: c.hypothermia_below_centi_c,
                    cold_harm_per_degree_hour: c.cold_harm_per_degree_hour,
                    safe_fall_cm: c.safe_fall_cm,
                    fall_harm_per_metre: c.fall_harm_per_metre,
                    heal_per_hour: c.heal_per_hour,
                    starving_above: c.starving_above,
                    starving_harm_per_hour: c.starving_harm_per_hour,
                    burn_harm_per_hour: c.burn_harm_per_hour,
                    burns_above: c.burns_above,
                    smoke_harm_per_hour: c.smoke_harm_per_hour,
                    blow_harm_percent: c.blows.map_or(0, |b| b.harm_percent),
                    sickness: c.sickness,
                    injury: c.injury,
                },
            )),
        ];
        // Illness, the care of it, and what it and old wounds leave one (Amendments A-115, A-116).
        if let Some(rules) = c.sickness {
            systems.push(Box::new(illness::Illness::new(c.clock, rules)));
        }
        if let Some(rules) = c.ages {
            systems.push(Box::new(ages::Ages::new(c.clock, rules)));
            if let Some(family) = c.family {
                systems.push(Box::new(birth::Births::new(c.clock, rules, family)));
            }
        }
        if c.sickness.is_some() || c.family.is_some() {
            systems.push(Box::new(illness::Tending));
        }
        if c.sickness.is_some() || c.injury.is_some() || c.ages.is_some() {
            systems.push(Box::new(vigour::Vigour::new(
                c.clock,
                vigour::Takes {
                    sickness: c.sickness,
                    ages: c.ages,
                    family: c.family,
                },
            )));
        }
        // What days without one's craft do (Amendment A-58).
        if let Some(rules) = c.purpose {
            systems.push(Box::new(purpose::Restlessness::new(c.clock, step, rules)));
        }
        // What silence does (Amendment A-61).
        if let Some(rules) = c.company {
            systems.push(Box::new(company::Loneliness::new(c.clock, step, rules)));
        }
        // What one feels about what people do (Amendment A-60).
        if let Some((norms, rules)) = c.feelings {
            let hourly = c.clock.step(3_600_000);
            systems.push(Box::new(feelings::Feelings::new(
                c.clock,
                hourly,
                norms,
                rules,
                feelings::Moves {
                    fear: c.fear,
                    comfort_percent: c.mood.map_or(0, |m| m.comfort_percent),
                    slights: c.slights,
                    shame: c.shame,
                    betrayal: c.betrayal,
                    heartbreak: c.heartbreak,
                    shock: c.shock,
                    nursed: c.nursed,
                },
            )));
        }
        // And what it all comes to (Amendment A-101).
        if let Some(rules) = c.mood {
            systems.push(Box::new(mood::Moods::new(c.clock, rules)));
        }
        // The vital state of residents crossing into the scene (Amendment A-24).
        if let Some(sight) = c.resident_sight_cm {
            systems.push(Box::new(seam::Seam::new(
                c.set_point_centi_c,
                sight,
                c.strength,
            )));
        }
        systems
    }

    fn compose(
        &self,
        fact_type: FactType,
        current: Option<Value>,
        changes: &[Change],
    ) -> Result<Resolved, ResolveError> {
        if fact_type == schema::BODY_HEAT {
            composition::compose_body_heat(current, changes)
        } else if fact_type == schema::SIGHT_RANGE
            || fact_type == schema::STRENGTH
            || fact_type == schema::HUNGER
            || fact_type == schema::RESTLESSNESS
            || fact_type == schema::LONELINESS
            || fact_type == schema::MOOD
            || fact_type == schema::FATIGUE
            || fact_type == schema::HEALTH
            || fact_type == schema::FALL_JUDGED
            || fact_type == schema::IMPACT_JUDGED
            || fact_type == schema::BLOW_JUDGED
            || fact_type == schema::REST
            || schema::NEED_FACTS.contains(&fact_type)
            || schema::FEELINGS.contains(&fact_type)
            || schema::AILMENTS.contains(&fact_type)
            || schema::LIVES.contains(&fact_type)
        {
            composition::compose_capability(current, changes)
        } else {
            Err(ResolveError::new(
                "living: fact type not owned by this domain",
            ))
        }
    }

    fn validate(&self, fact_type: FactType, value: &Resolved) -> Result<(), ValidationError> {
        if fact_type == schema::BODY_HEAT {
            if let Resolved::Write(Value::Int(centi_c)) = value {
                if *centi_c < schema::BODY_HEAT_FLOOR_CENTI_C {
                    return Err(ValidationError::new(
                        "body heat resolved below absolute zero",
                    ));
                }
            }
        }
        if fact_type == schema::STRENGTH {
            if let Resolved::Write(v) = value {
                if !v.as_int().is_some_and(|n| (0..=schema::FULL).contains(&n)) {
                    return Err(ValidationError::new("strength is 0..=100%"));
                }
            }
        }
        let numeric = fact_type == schema::HEALTH
            || fact_type == schema::SIGHT_RANGE
            || fact_type == schema::FALL_JUDGED
            || (schema::NEED_FACTS.contains(&fact_type) && fact_type != schema::NEED_KIND);
        if numeric && matches!(value, Resolved::Write(v) if v.as_int().is_none()) {
            return Err(ValidationError::new("this living fact is a number"));
        }
        // Hunger and fatigue are levels (Amendment A-20), standing within 0..=100% — hunger down to
        // the body's reserve past not hungry (Amendment A-52).
        if fact_type == schema::FATIGUE || fact_type == schema::HUNGER {
            if let Resolved::Write(v) = value {
                let level = kernel::level::Level::from_value(*v)
                    .ok_or(ValidationError::new("hunger and fatigue are levels"))?;
                let floor = if fact_type == schema::HUNGER {
                    -self.config.satiety_reserve.max(0)
                } else {
                    0
                };
                if !(floor..=schema::FULL).contains(&level.value) {
                    return Err(ValidationError::new("a level resolved outside its range"));
                }
            }
        }
        if fact_type == schema::HEALTH
            || fact_type == schema::NEED
            || fact_type == schema::DEPENDENCE
        {
            if let Resolved::Write(Value::Int(v)) = value {
                if !(0..=schema::FULL).contains(v) {
                    return Err(ValidationError::new(
                        "a need or health resolved outside 0..=100%",
                    ));
                }
            }
        }
        if fact_type == schema::REST {
            if let Resolved::Write(v) = value {
                if !matches!(v, Value::Bool(_)) {
                    return Err(ValidationError::new("rest is asked for yes or no"));
                }
            }
        }
        if fact_type == schema::SIGHT_RANGE {
            if let Resolved::Write(Value::Int(cm)) = value {
                if *cm < 0 {
                    return Err(ValidationError::new("sight range resolved negative"));
                }
            }
        }
        Ok(())
    }
}
