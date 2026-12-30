//! Hermetic transformations owned by the Living Systems domain (Vol. V Ch. 3 §3.1).
//!
//! Each system declares its read/write sets and cadence, reads committed reality, and emits
//! proposals — mutating nothing directly (Vol. V Ch. 3 §3.1-3.2). Needs are measurements,
//! never behaviors (Vol. III Ch. 2): thermoregulation adjusts a vital fact, it decides
//! nothing.

use crate::schema::{
    AMBIENT_TEMPERATURE, ARISES_FROM_BOND, ARISES_FROM_DEPENDENCE, BODY_HEAT, CONSUMED,
    CONTAINED_IN, DEPENDENCE, DOSE_JUDGED, FALL_HEIGHT, FALL_JUDGED, FATIGUE, FULL, HEALTH, HUNGER,
    IN_VIEW, KIND_ABOVE, KIND_ARISES, KIND_EASE, KIND_HARM, KIND_MET_BY, KIND_RISE, MADE_OF,
    MATERIAL_HABIT, MATERIAL_NUTRITION, MATERIAL_POTENCY, MET_BY_PRESENCE, MOTION_TARGET, NEED,
    NEED_KIND, REST, SIGHT_RANGE, SOCIETY_BOND, TRAVEL_TO,
};
use kernel::fact::{Cause, FactKey, FactType, SystemId};
use kernel::fixed::div_dither;
use kernel::hierarchy::ancestry;
use kernel::identity::EntityId;
use kernel::level::Level;
use kernel::proposal::{Change, Proposal};
use kernel::rng::Rng;
use kernel::system::{Cadence, CommittedView, System, TickContext};
use kernel::time::{SimClock, Step};

/// Reads: the organism's containment (to learn its region) and that region's temperature —
/// both owned by Physical Reality — plus the organism's own body heat. Writes: body heat.
const THERMO_READS: &[FactType] = &[
    CONTAINED_IN,
    AMBIENT_TEMPERATURE,
    BODY_HEAT,
    HEALTH,
    crate::schema::WIND_SPEED,
    crate::schema::ENCLOSED,
    crate::schema::EXPOSURE,
    crate::schema::WETNESS,
];
const THERMO_WRITES: &[FactType] = &[BODY_HEAT];

/// Homeostasis for every organism: body heat is defended toward a metabolic set point while
/// the ambient environment pulls it toward the temperature of whatever region the organism
/// is in (Vol. III Ch. 2, the "warmth" need tracks the environment).
///
/// The canonical cross-domain consumer: for each organism it reads two Physical Reality
/// facts — where the organism is (containment) and how cold it is there (temperature) — and
/// proposes a change only to that organism's Living Systems fact (body heat), touching
/// nothing Physical owns (Vol. III Ch. 12 §12.1). One instance serves the whole world: it
/// discovers the organisms from committed reality — every entity bearing [`BODY_HEAT`] — so
/// an organism born mid-simulation is regulated the tick its body heat commits
/// (Vol. V Ch. 2 §2.1, clause 5).
///
/// **The rule is a pair of time constants** (Amendment A-1): body heat `H` obeys
/// `dH/dt = (S − H)/τ_warm + (A − H)/τ_cold`, set point `S`, ambient `A`. Each step solves it
/// implicitly over the step's simulated duration `dt`:
///
/// ```text
/// H' = (H·τw·τc + dt·τc·S + dt·τw·A) / (τw·τc + dt·τc + dt·τw)
/// ```
///
/// which is stable for any step length and settles at the same equilibrium,
/// `(S·τc + A·τw)/(τc + τw)`, whatever the tick length. The division is rounded without bias
/// ([`kernel::fixed::div_dither`]): at fine tick lengths the per-step change is a fraction of a
/// centidegree, and ordinary rounding would freeze the body short of equilibrium.
pub struct Thermoregulation {
    step: Step,
    set_point_centi_c: i64,
    warm_ms: u64,
    cold_ms: u64,
    chill: Chill,
}

/// How wind and wet hurry a body toward the air (Amendment A-38), world rules: the pull toward
/// ambient grows by one again for every `wind_cm_s` of wind on the body, and by `wet` (hundredths
/// of a percent) when it is soaked through, in proportion as it is wet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chill {
    /// The wind, in cm/s, that doubles how fast a body takes the air's temperature.
    pub wind_cm_s: i64,
    /// How much faster again a soaked body takes it, in hundredths of a percent.
    pub wet: i64,
    /// How people dress against the cold (Amendment A-66), if they do.
    pub clothes: Option<ClothesRules>,
}

kernel::world_rules! {
    /// How people wrap up against the cold, and animals grow their coats (Amendment A-66): the
    /// colder the air, the more slowly a body takes its temperature. Without these a body goes bare.
    pub struct ClothesRules in "rules.clothes" {
        /// Air colder than this, in centidegrees, one dresses against.
        dress_below_centi_c,
        /// For each so many centidegrees below it, one is as well wrapped again.
        layer_centi_c,
    }
}

impl ClothesRules {
    /// How many times as slowly as a bare body one dressed for `ambient` takes its temperature, in
    /// hundredths of a percent.
    pub fn wrap(&self, ambient: i64) -> i64 {
        let below = (self.dress_below_centi_c - ambient).max(0);
        10_000 + below * 10_000 / self.layer_centi_c.max(1)
    }
}

impl Thermoregulation {
    /// Configure homeostasis shared by every organism, stepping as `step` says.
    /// `set_point_centi_c` is the metabolic target; `warm_ms`/`cold_ms` are the time constants
    /// of the pull toward the set point and toward ambient (world-package rules, Vol. IV Ch. 2);
    /// `chill`, how wind and wet hurry the second (Amendment A-38).
    pub const fn new(
        step: Step,
        set_point_centi_c: i64,
        warm_ms: u64,
        cold_ms: u64,
        chill: Chill,
    ) -> Self {
        Self {
            step,
            set_point_centi_c,
            warm_ms: if warm_ms == 0 { 1 } else { warm_ms },
            cold_ms: if cold_ms == 0 { 1 } else { cold_ms },
            chill,
        }
    }

    /// The wind on `organism`, in cm/s: its climate's, met walking up what encloses it — none
    /// once a wall stands between (a walled place lets in only the share of the sky it is
    /// declared open to).
    fn wind_on(view: &dyn CommittedView, organism: EntityId) -> i128 {
        let mut share: i128 = 10_000;
        for place in ancestry(view, organism, CONTAINED_IN).into_iter().skip(1) {
            if let Some(wind) = int(view, FactKey::new(place, crate::schema::WIND_SPEED)) {
                return wind.max(0) as i128 * share / 10_000;
            }
            let walled = view
                .read(FactKey::new(place, crate::schema::ENCLOSED))
                .map(|f| f.value)
                == Some(kernel::value::Value::Bool(true));
            if walled {
                match int(view, FactKey::new(place, crate::schema::EXPOSURE)) {
                    Some(open) => share = share * open.clamp(0, 10_000) as i128 / 10_000,
                    None => return 0,
                }
            }
        }
        0
    }

    /// The time constant of the pull toward ambient for `organism`, in milliseconds: shortened
    /// by the wind on it and by how wet it is (Amendment A-38), lengthened by what it wears (A-66).
    fn cold_ms_of(&self, view: &dyn CommittedView, organism: EntityId, ambient: i64) -> i128 {
        const FULL: i128 = 10_000;
        let wind = if self.chill.wind_cm_s > 0 {
            Self::wind_on(view, organism) * FULL / self.chill.wind_cm_s as i128
        } else {
            0
        };
        let wetness = int(view, FactKey::new(organism, crate::schema::WETNESS))
            .unwrap_or(0)
            .clamp(0, 10_000) as i128;
        let wet = wetness * self.chill.wet.max(0) as i128 / FULL;
        let wrap = self.chill.clothes.map_or(10_000, |c| c.wrap(ambient)) as i128;
        (self.cold_ms as i128 * wrap / (FULL + wind + wet)).max(1)
    }

    /// The temperature of the air around the organism and its current body heat — or `None` if
    /// nothing enclosing it has a temperature.
    fn state_of(&self, view: &dyn CommittedView, organism: EntityId) -> Option<(i64, i64)> {
        // 1. Where am I, and what air is around me? Walk up my containment (a Physical fact) to
        //    the nearest place with a temperature: the room I stand in, or — riding in a cart, or
        //    carried in a bag — the region the cart or the bag is in. Climate is inherited down
        //    the hierarchy (Amendment A-5), so a body feels the air of whatever encloses it.
        let ambient = ancestry(view, organism, CONTAINED_IN)
            .into_iter()
            .skip(1)
            .find_map(|place| {
                view.read(FactKey::new(place, AMBIENT_TEMPERATURE))
                    .and_then(|f| f.value.as_int())
            })?;
        // 2. My own current body heat (a Living fact).
        let current = view
            .read(FactKey::new(organism, BODY_HEAT))?
            .value
            .as_int()?;
        Some((ambient, current))
    }

    /// Body heat after one step from `current`, given `ambient` and the pull toward it `tc`,
    /// rounded without bias.
    fn settle(&self, ambient: i64, current: i64, tc: i128, rng: &mut Rng) -> i64 {
        let (h, s, a) = (
            current as i128,
            self.set_point_centi_c as i128,
            ambient as i128,
        );
        let (tw, dt) = (self.warm_ms as i128, self.step.dt_ms as i128);
        let numerator = h * tw * tc + dt * tc * s + dt * tw * a;
        let denominator = tw * tc + dt * tc + dt * tw;
        div_dither(numerator, denominator, rng) as i64
    }
}

impl System for Thermoregulation {
    fn id(&self) -> SystemId {
        SystemId::new("living.thermoregulation")
    }
    fn reads(&self) -> &'static [FactType] {
        THERMO_READS
    }
    fn writes(&self) -> &'static [FactType] {
        THERMO_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        // The organism roster: every entity bearing body heat (Vol. V Ch. 2 §2.1, clause 5).
        view.entities_with(BODY_HEAT)
            .into_iter()
            .filter(|organism| alive(view, *organism))
            .filter_map(|organism| {
                let (ambient, current) = self.state_of(view, organism)?;
                let tc = self.cold_ms_of(view, organism, ambient);
                let next = self.settle(ambient, current, tc, &mut ctx.rng(organism.raw()));
                Some(Proposal::new(
                    self.id(),
                    FactKey::new(organism, BODY_HEAT),
                    ctx.basis_tick(),
                    Change::Delta(next - current),
                    Cause::new("thermoregulation"),
                ))
            })
            .collect()
    }
}

/// Whether `organism` is alive: its health has not reached zero. An organism without a health
/// fact (a world that does not track it) is alive. Death stops all processing here (Vol. III
/// Ch. 2 §2.8, invariant 7) but never removes the organism.
pub fn alive(view: &dyn CommittedView, organism: EntityId) -> bool {
    view.read(FactKey::new(organism, HEALTH))
        .and_then(|f| f.value.as_int())
        != Some(0)
}

fn int(view: &dyn CommittedView, key: FactKey) -> Option<i64> {
    view.read(key).and_then(|f| f.value.as_int())
}

/// `per_hour × dt`, in the same units, rounded without bias so a slow rate at fine ticks still
/// accumulates (Amendment A-1).
fn over(per_hour: i64, dt_ms: u64, rng: &mut Rng) -> i64 {
    div_dither(per_hour as i128 * dt_ms as i128, 3_600_000, rng) as i64
}

const FATIGUE_READS: &[FactType] = &[HEALTH, FATIGUE, REST, MOTION_TARGET, TRAVEL_TO];
const FATIGUE_WRITES: &[FactType] = &[FATIGUE];

/// Tiring and resting (Vol. III Ch. 2 §2.4; Appendix A, Ruling 15; Amendments A-10, A-20): every
/// living organism's fatigue rises while it is awake and falls while it rests, at the world's
/// rates. It rests when a decider has asked it to and its body is still — not travelling, not
/// falling. Fatigue is a level: written only when it changes course — lying down, getting up,
/// setting off, stopping — and stopped by death.
pub struct Fatigue {
    clock: SimClock,
    step: Step,
    tire_per_hour: i64,
    rest_per_hour: i64,
}

impl Fatigue {
    /// Tire at `tire_per_hour` and recover at `rest_per_hour` (hundredths of a percent), looking
    /// as `step` says on `clock`.
    pub const fn new(clock: SimClock, step: Step, tire_per_hour: i64, rest_per_hour: i64) -> Self {
        Self {
            clock,
            step,
            tire_per_hour,
            rest_per_hour,
        }
    }
}

impl System for Fatigue {
    fn id(&self) -> SystemId {
        SystemId::new("living.fatigue")
    }
    fn reads(&self) -> &'static [FactType] {
        FATIGUE_READS
    }
    fn writes(&self) -> &'static [FactType] {
        FATIGUE_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        view.entities_with(FATIGUE)
            .into_iter()
            .filter_map(|organism| {
                let level = view
                    .read(FactKey::new(organism, FATIGUE))
                    .and_then(|f| Level::from_value(f.value))?;
                let still = view.read(FactKey::new(organism, MOTION_TARGET)).is_none()
                    && view.read(FactKey::new(organism, TRAVEL_TO)).is_none();
                let asked = view.read(FactKey::new(organism, REST)).map(|f| f.value)
                    == Some(kernel::value::Value::Bool(true));
                let resting = asked && still;
                let (rate, why) = if !alive(view, organism) {
                    (0, "died")
                } else if resting {
                    (-self.rest_per_hour, "resting")
                } else {
                    (self.tire_per_hour, "awake")
                };
                (level.per_hour != rate).then(|| {
                    let next = level.from_tick(self.clock, ctx.basis_tick(), 0, FULL, rate);
                    Proposal::new(
                        self.id(),
                        FactKey::new(organism, FATIGUE),
                        ctx.basis_tick(),
                        Change::Set(next.to_value()),
                        Cause::new(why),
                    )
                })
            })
            .collect()
    }
}

kernel::world_rules! {
    /// What blows do to bodies (Vol. III Ch. 2 §2.4; Amendment A-59).
    pub struct BlowRules in "rules.blows" {
        /// Health a blow costs, as a percentage of how hard it lands.
        harm_percent,
    }
}

/// What harms an organism and how it heals — the world's rules (Amendment A-10).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HarmRules {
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
    /// Hunger past which the organism is starving (Amendment A-16).
    pub starving_above: i64,
    /// Health lost per hour while starving.
    pub starving_harm_per_hour: i64,
    /// Health lost per hour in the full heat of a fire (Amendment A-28); less in less.
    pub burn_harm_per_hour: i64,
    /// The heat, of a fire's full heat, that a body bears unharmed (Amendment A-72).
    pub burns_above: i64,
    /// Health lost per hour breathing thick smoke (Amendment A-32); less in thinner.
    pub smoke_harm_per_hour: i64,
    /// Health a blow costs, as a percentage of how hard it lands (Amendment A-59).
    pub blow_harm_percent: i64,
    /// What illness does (Amendment A-115), if there is any.
    pub sickness: Option<crate::illness::SicknessRules>,
    /// What grave wounds leave behind (Amendment A-116), if anything.
    pub injury: Option<crate::vigour::InjuryRules>,
}

const HEALTH_READS: &[FactType] = &[
    crate::schema::SMOKE,
    CONTAINED_IN,
    crate::schema::HEAT_EXPOSURE,
    crate::schema::IMPACT,
    crate::schema::BLOW,
    crate::schema::IMPACT_JUDGED,
    crate::schema::BLOW_JUDGED,
    HUNGER,
    BODY_HEAT,
    HEALTH,
    crate::schema::SICKNESS,
    crate::schema::FAILING,
    crate::schema::INJURY,
    FALL_HEIGHT,
    FALL_JUDGED,
    NEED,
    NEED_KIND,
    KIND_HARM,
];
// At death the organism stops: its senses go, and its body no longer walks where it was going.
const HEALTH_WRITES: &[FactType] = &[
    HEALTH,
    crate::schema::INJURY,
    FALL_JUDGED,
    crate::schema::IMPACT_JUDGED,
    crate::schema::BLOW_JUDGED,
    SIGHT_RANGE,
    TRAVEL_TO,
];

/// Harm and healing (Vol. III Ch. 2 §2.4; Appendix A, Rulings 9 and 15; Amendment A-10). Every
/// living organism's health falls while its body is colder than the world's line, and once for
/// each fall Physical Reality reports beyond the safe drop; it heals slowly while nothing harms it.
/// Health reaching zero is death, chronicled with its cause; with it the organism stops — its
/// sight goes, and the travel it had asked for is cancelled — though its body and history remain
/// (Vol. III Ch. 2 §2.8, invariant 7).
pub struct Health {
    clock: SimClock,
    step: Step,
    rules: HarmRules,
}

impl Health {
    /// Judge harm and healing by `rules`, stepping as `step` says on `clock`.
    pub const fn new(clock: SimClock, step: Step, rules: HarmRules) -> Self {
        Self { clock, step, rules }
    }
}

impl System for Health {
    fn id(&self) -> SystemId {
        SystemId::new("living.health")
    }
    fn reads(&self) -> &'static [FactType] {
        HEALTH_READS
    }
    fn writes(&self) -> &'static [FactType] {
        HEALTH_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        let r = &self.rules;
        let mut out = Vec::new();
        for organism in view.entities_with(HEALTH) {
            let Some(health) = int(view, FactKey::new(organism, HEALTH)).filter(|h| *h > 0) else {
                continue;
            };
            let mut rng = ctx.rng(organism.raw());
            // The cold: degrees below the line, for as long as the step lasts.
            let below = int(view, FactKey::new(organism, BODY_HEAT))
                .map_or(0, |b| (r.hypothermia_below_centi_c - b).max(0));
            let cold = over(
                below * r.cold_harm_per_degree_hour / 100,
                self.step.dt_ms,
                &mut rng,
            );
            // A fall not yet judged: metres beyond the safe drop.
            let mut fall = 0;
            let mut struck: Option<FactType> = None;
            if let Some(f) = view.read(FactKey::new(organism, FALL_HEIGHT)) {
                let judged = int(view, FactKey::new(organism, FALL_JUDGED)).unwrap_or(0);
                if f.provenance.tick as i64 > judged {
                    let beyond = (f.value.as_int().unwrap_or(0) - r.safe_fall_cm).max(0);
                    fall = beyond * r.fall_harm_per_metre / 100;
                    out.push(Proposal::new(
                        self.id(),
                        FactKey::new(organism, FALL_JUDGED),
                        ctx.basis_tick(),
                        Change::Set(kernel::value::Value::Int(f.provenance.tick as i64)),
                        Cause::new("fall_judged"),
                    ));
                }
            }
            // Struck by something falling, not yet judged (Amendment A-31): as a fall from as
            // high strikes.
            if let Some(f) = view.read(FactKey::new(organism, crate::schema::IMPACT)) {
                let judged =
                    int(view, FactKey::new(organism, crate::schema::IMPACT_JUDGED)).unwrap_or(0);
                if f.provenance.tick as i64 > judged {
                    let beyond = (f.value.as_int().unwrap_or(0) - r.safe_fall_cm).max(0);
                    let blow = beyond * r.fall_harm_per_metre / 100;
                    if blow > fall {
                        struck = Some(crate::schema::IMPACT);
                    }
                    fall += blow;
                    out.push(Proposal::new(
                        self.id(),
                        FactKey::new(organism, crate::schema::IMPACT_JUDGED),
                        ctx.basis_tick(),
                        Change::Set(kernel::value::Value::Int(f.provenance.tick as i64)),
                        Cause::new("impact_judged"),
                    ));
                }
            }
            // Struck by someone, not yet judged (Amendment A-59).
            let mut blows = 0;
            if let Some(f) = view.read(FactKey::new(organism, crate::schema::BLOW)) {
                let judged =
                    int(view, FactKey::new(organism, crate::schema::BLOW_JUDGED)).unwrap_or(0);
                if f.provenance.tick as i64 > judged {
                    blows = f.value.as_int().unwrap_or(0).max(0) * r.blow_harm_percent / 100;
                    out.push(Proposal::new(
                        self.id(),
                        FactKey::new(organism, crate::schema::BLOW_JUDGED),
                        ctx.basis_tick(),
                        Change::Set(kernel::value::Value::Int(f.provenance.tick as i64)),
                        Cause::new("blow_judged"),
                    ));
                }
            }
            // Needs felt strongly enough to hurt, as their kinds declare (Amendment A-11).
            let mut aching = 0;
            let mut ached: Option<(i64, EntityId)> = None;
            for (object, level) in view.read_about(organism, NEED) {
                let Some(kernel::value::Value::Entity(kind)) = view
                    .read(FactKey::pair(organism, NEED_KIND, object))
                    .map(|f| f.value)
                else {
                    continue;
                };
                let harm = int(view, FactKey::new(kind, KIND_HARM)).unwrap_or(0);
                let felt = level.value.as_int().unwrap_or(0);
                let ache = over(harm * felt / FULL, self.step.dt_ms, &mut rng);
                if ache > ached.map_or(0, |(a, _)| a) {
                    ached = Some((ache, object));
                }
                aching += ache;
            }
            // Starving (Amendment A-16).
            let hungry = view
                .read(FactKey::new(organism, HUNGER))
                .and_then(|f| Level::from_value(f.value))
                .map_or(0, |l| l.at(self.clock, ctx.tick(), 0, FULL));
            let starving = if hungry > r.starving_above {
                over(r.starving_harm_per_hour, self.step.dt_ms, &mut rng)
            } else {
                0
            };
            // Burns: the heat of a fire, as Physical Reality reports it (Amendment A-28).
            let heat = int(view, FactKey::new(organism, crate::schema::HEAT_EXPOSURE)).unwrap_or(0);
            // What a body bears, a cook at the oven's mouth, does it no harm (Amendment A-72).
            let past = (heat - r.burns_above).max(0);
            let mut burns = over(
                r.burn_harm_per_hour * past / (FULL - r.burns_above).max(1),
                self.step.dt_ms,
                &mut rng,
            );
            // Smoke, breathed where it stands (Amendment A-32): counted with the fire's harm.
            let place = view
                .read(FactKey::new(organism, CONTAINED_IN))
                .and_then(|f| match f.value {
                    kernel::value::Value::Entity(place) => Some(place),
                    _ => None,
                });
            let smoke = place
                .and_then(|p| int(view, FactKey::new(p, crate::schema::SMOKE)))
                .unwrap_or(0);
            burns += over(
                r.smoke_harm_per_hour * smoke / FULL,
                self.step.dt_ms,
                &mut rng,
            );
            // Ill, past the line where it does harm (Amendment A-115).
            let ill = int(view, FactKey::new(organism, crate::schema::SICKNESS)).unwrap_or(0);
            let fever = r.sickness.map_or(0, |s| {
                let past = (ill - s.harms_above).max(0);
                let hourly = s.harm_per_hour * past / (FULL - s.harms_above).max(1);
                over(hourly, self.step.dt_ms, &mut rng)
            });
            let heal = if cold == 0
                && fall == 0
                && blows == 0
                && aching == 0
                && starving == 0
                && burns == 0
                && fever == 0
            {
                over(r.heal_per_hour, self.step.dt_ms, &mut rng)
            } else {
                0
            };
            let next = (health - cold - fall - blows - aching - starving - burns - fever + heal)
                .clamp(0, FULL);
            // The old die of nothing else (Amendment A-117).
            let failing = view
                .read(FactKey::new(organism, crate::schema::FAILING))
                .is_some();
            let next = if failing { 0 } else { next };
            if next == health {
                continue;
            }
            // The cause: the worst of what harmed it, or healing.
            let worst = blows
                .max(fall)
                .max(cold)
                .max(aching)
                .max(starving)
                .max(burns)
                .max(fever);
            let why = match (next, worst) {
                (0, _) if failing => "died_of_age",
                (_, 0) => "healing",
                (0, w) if w == blows => "died_of_blows",
                (_, w) if w == blows => "blows",
                (0, w) if w == burns => "died_of_burns",
                (_, w) if w == burns => "burns",
                (0, w) if w == fever => "died_of_illness",
                (_, w) if w == fever => "ill",
                (0, w) if w == fall => "died_of_a_fall",
                (0, w) if w == cold => "died_of_cold",
                (0, w) if w == starving => "died_of_hunger",
                (0, _) => "died_of_need",
                (_, w) if w == fall => "fall",
                (_, w) if w == cold => "cold",
                (_, w) if w == starving => "starving",
                _ => "need",
            };
            // What it follows from (Amendment A-55): the fire or the smoke, the fall or the blow, the
            // cold, the hunger, or the need.
            let from = if failing {
                Some(FactKey::new(organism, crate::schema::FAILING))
            } else if worst == 0 {
                None
            } else if worst == blows {
                Some(FactKey::new(organism, crate::schema::BLOW))
            } else if worst == burns {
                Some(if heat > 0 {
                    FactKey::new(organism, crate::schema::HEAT_EXPOSURE)
                } else {
                    FactKey::new(place.unwrap_or(organism), crate::schema::SMOKE)
                })
            } else if worst == fever {
                Some(FactKey::new(organism, crate::schema::SICKNESS))
            } else if worst == fall {
                Some(FactKey::new(organism, struck.unwrap_or(FALL_HEIGHT)))
            } else if worst == cold {
                Some(FactKey::new(organism, BODY_HEAT))
            } else if worst == starving {
                Some(FactKey::new(organism, HUNGER))
            } else {
                ached.map(|(_, object)| FactKey::pair(organism, NEED, object))
            };
            out.push(
                Proposal::new(
                    self.id(),
                    FactKey::new(organism, HEALTH),
                    ctx.basis_tick(),
                    Change::Set(kernel::value::Value::Int(next)),
                    Cause::new(why),
                )
                .because_of(from),
            );
            // What a grave wound takes, it does not all give back (Amendment A-116).
            if let Some(i) = r.injury.filter(|_| next > 0 && blows + fall + burns > 0) {
                let beyond = health.min(i.grave_below) - next;
                let was = int(view, FactKey::new(organism, crate::schema::INJURY)).unwrap_or(0);
                let now = (was + beyond.max(0) * i.lasting_percent / 100).min(i.most.max(was));
                if now > was {
                    let key = FactKey::new(organism, crate::schema::INJURY);
                    let set = Change::Set(kernel::value::Value::Int(now));
                    let why = Cause::new("never_came_right");
                    out.push(
                        Proposal::new(self.id(), key, ctx.basis_tick(), set, why).because_of(from),
                    );
                }
            }
            if next == 0 {
                for fact in [SIGHT_RANGE, TRAVEL_TO] {
                    out.push(
                        Proposal::new(
                            self.id(),
                            FactKey::new(organism, fact),
                            ctx.basis_tick(),
                            Change::Tombstone,
                            Cause::new(why),
                        )
                        .because_of(from),
                    );
                }
            }
        }
        out
    }
}

const NEEDS_READS: &[FactType] = &[
    HUNGER,
    crate::schema::INFANT,
    crate::schema::TENDED,
    MATERIAL_NUTRITION,
    BODY_HEAT,
    HEALTH,
    NEED,
    NEED_KIND,
    KIND_ARISES,
    KIND_ABOVE,
    KIND_MET_BY,
    KIND_RISE,
    KIND_EASE,
    SOCIETY_BOND,
    CONTAINED_IN,
    IN_VIEW,
    DEPENDENCE,
    DOSE_JUDGED,
    CONSUMED,
    MADE_OF,
    MATERIAL_POTENCY,
    MATERIAL_HABIT,
];
const NEEDS_WRITES: &[FactType] = &[NEED, NEED_KIND, DEPENDENCE, DOSE_JUDGED, HUNGER];

/// Needs that arise, and the dependence some of them arise from (Vol. III Ch. 2 §2.4;
/// Amendments A-11, A-13). For every living organism, each step:
///
/// - **doses** — a consumption Physical Reality reported and not yet judged builds dependence on
///   each habit-forming material in it (by the material's habit), and marks those materials
///   dosed;
/// - **dependence fades** at the world's daily rate for every substance not dosed;
/// - **arising** — a need of each declared kind comes into being for each thing its origin points
///   at: a kind that arises from a bond, for each person the organism is bonded to (Society's);
///   a kind that arises from dependence, for each substance depended on past the kind's line;
/// - **ending** — a need whose origin is gone ends;
/// - **growing and easing** — a need met by presence eases while its object is in the same place
///   or in view, and grows while it is not; a need met by a dose grows at its rate scaled by the
///   dependence beneath it, and each dose eases it by the kind's measure times the potency.
pub struct Needs {
    clock: SimClock,
    step: Step,
    dependence_fade_per_day: i64,
    hunger_per_hour: i64,
    satiety_reserve: i64,
    family: Option<crate::birth::FamilyRules>,
}

impl Needs {
    /// Needs stepping as `step` says; dependence fading at `dependence_fade_per_day`; hunger
    /// rising at `hunger_per_hour` (Amendment A-16), a meal filling a body up to
    /// `satiety_reserve` past not hungry (Amendment A-52); and little ones fed as `family` says
    /// (Amendment A-119).
    pub const fn new(
        clock: SimClock,
        step: Step,
        dependence_fade_per_day: i64,
        hunger_per_hour: i64,
        satiety_reserve: i64,
        family: Option<crate::birth::FamilyRules>,
    ) -> Self {
        Self {
            clock,
            step,
            dependence_fade_per_day,
            hunger_per_hour,
            satiety_reserve,
            family,
        }
    }
}

impl System for Needs {
    fn id(&self) -> SystemId {
        SystemId::new("living.needs")
    }
    fn reads(&self) -> &'static [FactType] {
        NEEDS_READS
    }
    fn writes(&self) -> &'static [FactType] {
        NEEDS_WRITES
    }
    fn cadence(&self) -> Cadence {
        self.step.cadence()
    }
    fn evaluate(&self, view: &dyn CommittedView, ctx: &TickContext) -> Vec<Proposal> {
        use kernel::value::Value;
        use std::cell::Cell;
        use std::collections::BTreeMap;
        let of_kind = |kind: EntityId, fact| int(view, FactKey::new(kind, fact)).unwrap_or(0);
        let kinds = view.entities_with(KIND_ARISES);
        let first = |arises: i64| {
            kinds
                .iter()
                .copied()
                .find(|k| of_kind(*k, KIND_ARISES) == arises)
        };
        let (from_bond, from_dependence) = (first(ARISES_FROM_BOND), first(ARISES_FROM_DEPENDENCE));
        let mut out = Vec::new();
        let infants = view.entities_with(crate::schema::INFANT);
        for organism in view.entities_with(BODY_HEAT) {
            if !alive(view, organism) {
                // Death stops hunger where it stood (Amendment A-20).
                let hunger = view
                    .read(FactKey::new(organism, HUNGER))
                    .and_then(|f| Level::from_value(f.value));
                if let Some(level) = hunger.filter(|l| l.per_hour != 0) {
                    let stopped = level.from_tick(self.clock, ctx.basis_tick(), 0, FULL, 0);
                    out.push(Proposal::new(
                        self.id(),
                        FactKey::new(organism, HUNGER),
                        ctx.basis_tick(),
                        Change::Set(stopped.to_value()),
                        Cause::new("died"),
                    ));
                }
                continue;
            }
            // What the change being made follows from (Amendment A-55).
            let from: Cell<Option<FactKey>> = Cell::new(None);
            let mut push = |key: FactKey, change, why| {
                out.push(
                    Proposal::new(self.id(), key, ctx.basis_tick(), change, Cause::new(why))
                        .because_of(from.get()),
                );
            };
            let mut rng = ctx.rng(organism.raw());

            // Doses: a consumption not yet judged.
            let mut dosed: BTreeMap<EntityId, i64> = BTreeMap::new(); // material -> potency
            let mut fed = 0; // nutrition eaten
            let mut built: BTreeMap<EntityId, i64> = BTreeMap::new(); // material -> habit
            if let Some(c) = view.read(FactKey::new(organism, CONSUMED)) {
                let judged = int(view, FactKey::new(organism, DOSE_JUDGED)).unwrap_or(0);
                if let (Value::Entity(thing), true) = (c.value, c.provenance.tick as i64 > judged) {
                    from.set(Some(FactKey::new(organism, CONSUMED)));
                    for m in view.read_all(FactKey::new(thing, MADE_OF)) {
                        let Value::Entity(m) = m.value else { continue };
                        dosed.insert(m, int(view, FactKey::new(m, MATERIAL_POTENCY)).unwrap_or(0));
                        fed += int(view, FactKey::new(m, MATERIAL_NUTRITION)).unwrap_or(0);
                        let habit = int(view, FactKey::new(m, MATERIAL_HABIT)).unwrap_or(0);
                        if habit > 0 {
                            built.insert(m, habit);
                        }
                    }
                    let key = FactKey::new(organism, DOSE_JUDGED);
                    push(
                        key,
                        Change::Set(Value::Int(c.provenance.tick as i64)),
                        "dose_judged",
                    );
                }
            }

            // Little ones are fed by whoever looks after them, out of what they have eaten themselves
            // (Amendment A-119).
            if let Some(r) = self.family {
                let little = |e| view.read(FactKey::new(e, crate::schema::INFANT)).is_some();
                let since = ctx.basis_tick().saturating_sub(self.step.period_ticks);
                if little(organism) {
                    let tended = view.read_about(organism, crate::schema::TENDED).into_iter();
                    fed +=
                        r.feeds * tended.filter(|(_, f)| f.provenance.tick > since).count() as i64;
                }
                for child in &infants {
                    let by_me = FactKey::pair(*child, crate::schema::TENDED, organism);
                    if view.read(by_me).is_some_and(|f| f.provenance.tick > since) {
                        fed -= r.feeding_costs;
                    }
                }
            }

            // Hunger: a level rising by the hour, lowered by what was eaten (Amendments A-16,
            // A-20) — as far as the body's reserve past not hungry, below which it is "full", and
            // what is full is hunger that comes later (Amendment A-52). Read as hunger, it is held
            // at nothing. Written only when something is eaten, or the world's rate is not the one
            // it moves at.
            let hunger = view
                .read(FactKey::new(organism, HUNGER))
                .and_then(|f| Level::from_value(f.value));
            if let Some(level) = hunger {
                if fed != 0 || level.per_hour != self.hunger_per_hour {
                    // The meal, and the rate, hold from the committed tick this step reads, as the
                    // state it observes held over the step that follows.
                    let since = ctx.basis_tick();
                    let floor = -self.satiety_reserve.max(0);
                    let now = level.at(self.clock, since, floor, FULL);
                    let next =
                        Level::new((now - fed).clamp(floor, FULL), self.hunger_per_hour, since);
                    let why = if fed > 0 {
                        "ate"
                    } else if fed < 0 {
                        "fed_a_child"
                    } else {
                        "hungry_at_the_worlds_rate"
                    };
                    push(
                        FactKey::new(organism, HUNGER),
                        Change::Set(next.to_value()),
                        why,
                    );
                }
            }

            // Dependence: built by doses, fading without them.
            let mut dependence: BTreeMap<EntityId, i64> = view
                .read_about(organism, DEPENDENCE)
                .into_iter()
                .map(|(m, f)| (m, f.value.as_int().unwrap_or(0)))
                .collect();
            for m in built.keys() {
                dependence.entry(*m).or_insert(0);
            }
            let fade = kernel::fixed::div_dither(
                self.dependence_fade_per_day as i128 * self.step.dt_ms as i128,
                86_400_000,
                &mut rng,
            ) as i64;
            for (m, level) in dependence.iter_mut() {
                let before = view
                    .read(FactKey::pair(organism, DEPENDENCE, *m))
                    .and_then(|f| f.value.as_int());
                let next = match built.get(m) {
                    Some(habit) => (*level + habit).min(FULL),
                    None => (*level - fade).max(0),
                };
                *level = next;
                let key = FactKey::pair(organism, DEPENDENCE, *m);
                match (before, next) {
                    (Some(b), n) if b == n => {}
                    (_, 0) => push(key, Change::Tombstone, "free_of_it"),
                    (_, n) => {
                        let why = if built.contains_key(m) {
                            "dosed"
                        } else {
                            "abstinent"
                        };
                        push(key, Change::Set(Value::Int(n)), why)
                    }
                }
            }

            // What the organism's needs should be about, and of what kind.
            let dose = from.replace(None);
            let mut wanted: BTreeMap<EntityId, EntityId> = BTreeMap::new();
            if let Some(kind) = from_bond {
                for (other, _) in view.read_about(organism, SOCIETY_BOND) {
                    wanted.insert(other, kind);
                }
            }
            if let Some(kind) = from_dependence {
                let line = of_kind(kind, KIND_ABOVE);
                for (m, level) in &dependence {
                    if *level > line {
                        wanted.insert(*m, kind);
                    }
                }
            }
            let held: Vec<(EntityId, i64)> = view
                .read_about(organism, NEED)
                .into_iter()
                .map(|(o, f)| (o, f.value.as_int().unwrap_or(0)))
                .collect();
            for (object, kind) in &wanted {
                from.set(Some(if from_bond == Some(*kind) {
                    FactKey::pair(organism, SOCIETY_BOND, *object)
                } else {
                    FactKey::pair(organism, DEPENDENCE, *object)
                }));
                if !held.iter().any(|(o, _)| o == object) {
                    let key = FactKey::pair(organism, NEED, *object);
                    push(key, Change::Set(Value::Int(0)), "arose");
                    let key = FactKey::pair(organism, NEED_KIND, *object);
                    push(key, Change::Set(Value::Entity(*kind)), "arose");
                }
            }
            let here = view
                .read(FactKey::new(organism, CONTAINED_IN))
                .map(|f| f.value);
            let in_view: Vec<EntityId> = view
                .read_all(FactKey::new(organism, IN_VIEW))
                .into_iter()
                .filter_map(|f| match f.value {
                    Value::Entity(e) => Some(e),
                    _ => None,
                })
                .collect();
            for (object, level) in held {
                from.set(None);
                let Some(kind) = wanted.get(&object).copied() else {
                    push(
                        FactKey::pair(organism, NEED, object),
                        Change::Tombstone,
                        "origin_gone",
                    );
                    let key = FactKey::pair(organism, NEED_KIND, object);
                    push(key, Change::Tombstone, "origin_gone");
                    continue;
                };
                from.set(if of_kind(kind, KIND_MET_BY) == MET_BY_PRESENCE {
                    Some(FactKey::pair(organism, SOCIETY_BOND, object))
                } else {
                    dose.or(Some(FactKey::pair(organism, DEPENDENCE, object)))
                });
                let (next, why) = if of_kind(kind, KIND_MET_BY) == MET_BY_PRESENCE {
                    let together = in_view.contains(&object)
                        || (here.is_some()
                            && view
                                .read(FactKey::new(object, CONTAINED_IN))
                                .map(|f| f.value)
                                == here);
                    let rate = if together {
                        -of_kind(kind, KIND_EASE)
                    } else {
                        of_kind(kind, KIND_RISE)
                    };
                    (
                        level + over(rate, self.step.dt_ms, &mut rng),
                        if together { "together" } else { "apart" },
                    )
                } else {
                    // Met by a dose: grows with the dependence beneath it; a dose eases it.
                    let depth = dependence.get(&object).copied().unwrap_or(0);
                    let grow = over(
                        of_kind(kind, KIND_RISE) * depth / FULL,
                        self.step.dt_ms,
                        &mut rng,
                    );
                    match dosed.get(&object) {
                        Some(potency) => (
                            level - of_kind(kind, KIND_EASE) * potency / FULL + grow,
                            "dosed",
                        ),
                        None => (level + grow, "craving"),
                    }
                };
                let next = next.clamp(0, FULL);
                if next != level {
                    push(
                        FactKey::pair(organism, NEED, object),
                        Change::Set(Value::Int(next)),
                        why,
                    );
                }
            }
        }
        out
    }
}
