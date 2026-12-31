//! A minimal, dependency-free parser for the world-file format (Vol. IV Ch. 1 §1.2).
//!
//! The package layout is "conceptual, not prescriptive" (Vol. IV Ch. 1 §1.2), so this is one
//! concrete surface: a small sectioned `key = value` text format, parsed with only the
//! standard library so the engine keeps its zero-dependency, offline build. Packages remain
//! pure data — this reads declarations, it never executes them (Vol. IV Ch. 1, invariant 6).

use crate::model::{
    AdjacencySpec, BodySpec, ClockRules, ContainmentSpec, DepositSpec, ExposureSpec, FacingSpec,
    Flag, FlagSpec, InformationRules, JobSpec, JobWork, LivingRules, MadeOfSpec, Manifest,
    MaterialProperty, MaterialSpec, MindsRules, MotionSpec, NeedKindSpec, OrganismSpec,
    PhysicalRules, PortalDangerSpec, PortalSpec, PositionSpec, RecipeSpec, RegionMembershipSpec,
    RegionSpec, ResidentSpec, ResidentsRules, ResourcesRules, SocietyRules, TerrainSpec,
    TravelSpec, WaterSpec, WorldPackage,
};
use crate::version::{EngineReq, Version};
use economy::TradeRules;
use information::grounds::{PromiseRules, RivalryRules};
use information::tales::TaleRules;
use information::talk::TalkRules;
use information::MemoryRules;
use kernel::rules::{RuleError, Table};
use living::company::CompanyRules;
use living::feelings::Norms;
use living::feelings::{FearRules, FeelingRules};
use living::purpose::PurposeRules;
use living::systems::BlowRules;
use living::systems::ClothesRules;
use minds::judge::JudgeRules;
use minds::traits::{Trait, OF_STYLE};
use minds::BiddingRules;
use minds::PostRules;
use minds::RegardRules;
use minds::SafetyRules;
use minds::{ExileRules, QuarrelRules, SchemeRules, SpeechRules};
use society::judgement::JudgementRules;
use society::rule::HeadRules;
use society::strangers::StrangerRules;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// A failure to parse a world file, with a 1-based line number and a reason.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParseError {
    /// The 1-based line number the error was found on (0 if not line-specific).
    pub line: usize,
    /// A human-readable explanation.
    pub reason: String,
}

impl ParseError {
    fn at(line: usize, reason: impl Into<String>) -> Self {
        Self {
            line,
            reason: reason.into(),
        }
    }
}

impl From<RuleError> for ParseError {
    fn from(e: RuleError) -> Self {
        Self::at(e.line, e.reason)
    }
}

/// The sections that are tables of rules a domain declares (Amendment A-54).
const RULE_TABLES: &[&str] = &[
    MemoryRules::SECTION,
    SafetyRules::SECTION,
    PurposeRules::SECTION,
    JudgeRules::SECTION,
    JudgementRules::SECTION,
    ClothesRules::SECTION,
    PostRules::SECTION,
    TradeRules::SECTION,
    BiddingRules::SECTION,
    RegardRules::SECTION,
    SpeechRules::SECTION,
    CompanyRules::SECTION,
    TalkRules::SECTION,
    FeelingRules::SECTION,
    FearRules::SECTION,
    Norms::SECTION,
    BlowRules::SECTION,
    TaleRules::SECTION,
    QuarrelRules::SECTION,
    HeadRules::SECTION,
    minds::politics::PowerRules::SECTION,
    society::gatherings::GatheringRules::SECTION,
    minds::GuestRules::SECTION,
    StrangerRules::SECTION,
    ExileRules::SECTION,
    SchemeRules::SECTION,
    PromiseRules::SECTION,
    RivalryRules::SECTION,
    information::systems::AffinityRules::SECTION,
    information::impressions::ImpressionRules::SECTION,
    minds::RearingRules::SECTION,
    information::systems::KinshipRules::SECTION,
    living::birth::FamilyRules::SECTION,
    living::ages::AgeRules::SECTION,
    minds::NursingRules::SECTION,
    living::vigour::InjuryRules::SECTION,
    living::illness::SicknessRules::SECTION,
    minds::AmbitionRules::SECTION,
    minds::CharacterRules::SECTION,
    minds::NatureRules::SECTION,
    living::feelings::HeartbreakRules::SECTION,
    living::feelings::ShockRules::SECTION,
    culture::passing::PassingRules::SECTION,
    culture::names::NameRules::SECTION,
    living::feelings::NursedRules::SECTION,
    minds::ReturnRules::SECTION,
    information::opinions::RenownRules::SECTION,
    minds::WatchedRules::SECTION,
    minds::CourtingRules::SECTION,
    minds::SecretRules::SECTION,
    minds::DisgraceRules::SECTION,
    minds::EsteemRules::SECTION,
    living::feelings::BetrayalRules::SECTION,
    living::feelings::ShameRules::SECTION,
    information::opinions::OpinionRules::SECTION,
    minds::PrideRules::SECTION,
    minds::ComfortRules::SECTION,
    minds::MourningRules::SECTION,
    minds::SpiritRules::SECTION,
    information::seeming::SeemingRules::SECTION,
    living::feelings::SlightRules::SECTION,
    living::mood::MoodRules::SECTION,
];

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "world-file parse error (line {}): {}",
            self.line, self.reason
        )
    }
}

/// What the traits named in `words`, each with how much of it one has, make of one's dials; or why
/// nobody could be all of them (Amendment A-122).
fn take_on(traits: &[Trait], words: &[(String, i64)]) -> Result<Vec<(i64, i64)>, String> {
    let mut one: Vec<&Trait> = Vec::new();
    let mut moves: Vec<(i64, i64)> = Vec::new();
    for (name, much) in words {
        let named = traits.iter().find(|t| t.name == *name);
        let named = named.ok_or_else(|| format!("no trait named {name:?}"))?;
        if let Some(other) = one.iter().find(|t| t.name == *name || t.clashes(named)) {
            return Err(format!("nobody is both {} and {name}", other.name));
        }
        one.push(named);
        for (dial, by) in &named.moves {
            match moves.iter_mut().find(|(d, _)| d == dial) {
                Some((_, sum)) => *sum += by * much / 100,
                None => moves.push((*dial, by * much / 100)),
            }
        }
    }
    Ok(moves)
}

/// Parse a world file into a [`WorldPackage`].
///
/// Recognised sections: `[manifest]`, `[clock]` (`tick_seconds` or `tick_ms`, and
/// `day_seconds`), `[rules.physical]`, `[rules.living]`, `[regions]`
/// (`region_id = temperature[, elevation]`), `[organisms]`
/// (`organism_id = region_id, body_heat`), `[containment]` (`child_id = parent_id`),
/// `[adjacency]`, `[exposure]`, `[positions]`, `[portals]`, `[portal_danger]`, `[materials]`
/// (`material_id = property:value, …`), `[made_of]` (`object_id = material_id[, …]`),
/// `[in_region]` (`location_id = region_id[, …]`), `[bodies]`
/// (`entity_id = half_width, half_depth, height`), `[facing]` (`entity_id = degrees`), and
/// `[motion]` (`entity_id = x, y, z, seconds`), `[flags]` (`entity_id = flag[, …]`, flags
/// `solid`, `opaque`, `enclosed`, `mobile`, `closed`), `[portal_pairs]` (`portal = portal`),
/// `[terrain]` (`region_id = spacing, columns, h h h …` row-major), `[travel]`
/// (`entity_id = target_id, speed`), and `[places]` (`place_id = container_id` or `none`).
/// Blank lines and `#` comments are ignored. A missing required field is an error — the
/// loader never fabricates defaults (Vol. IV Ch. 2).
pub fn parse_world(text: &str) -> Result<WorldPackage, ParseError> {
    let mut section = String::new();
    let mut id: Option<String> = None;
    let mut version: Option<Version> = None;
    let mut engine: Option<EngineReq> = None;
    let mut domains: Option<Vec<String>> = None;
    let mut tick_ms: Option<u64> = None;
    let mut day_seconds: Option<u64> = None;
    let mut environment_step_seconds: Option<u64> = None;
    let mut amplitude: Option<i64> = None;
    let mut temperature_variability: Option<i64> = None;
    let mut weather_persistence_seconds: Option<u64> = None;
    let mut illumination_peak: Option<i64> = None;
    let mut humidity_baseline: Option<i64> = None;
    let mut humidity_variability: Option<i64> = None;
    let mut pressure_sea_level: Option<i64> = None;
    let mut pressure_elevation_factor: Option<i64> = None;
    let mut pressure_variability: Option<i64> = None;
    let mut wind_per_decapascal: Option<i64> = None;
    let mut fall_danger_per_meter: Option<i64> = None;
    let mut thermal_mass_reference: Option<i64> = None;
    let mut gravity_cm_s2: Option<i64> = None;
    let mut step_height_cm: Option<i64> = None;
    let mut max_slope_percent: Option<i64> = None;
    let mut clamber_slope_percent: Option<i64> = None;
    let mut clamber_speed_percent: Option<i64> = None;
    let mut nav_cell_cm: Option<i64> = None;
    let mut reach_cm: Option<i64> = None;
    let mut indoor_coupling_seconds: Option<u64> = None;
    let mut sight_step_seconds: Option<u64> = None;
    let mut sight_min_illumination: Option<i64> = None;
    let mut carry_limit_kg: Option<i64> = None;
    let mut hand_strike_percent: Option<i64> = None;
    let mut tool_strike_percent_per_kg: Option<i64> = None;
    let mut strike_scale: Option<i64> = None;
    let mut wreckage_height_cm: Option<i64> = None;
    let mut mend_scale: Option<i64> = None;
    let mut default_strength: Option<i64> = None;
    let mut fire_step_seconds: Option<u64> = None;
    let mut fire_grow_per_hour: Option<i64> = None;
    let mut burn_per_hour: Option<i64> = None;
    let mut fire_reach_cm: Option<i64> = None;
    let mut ignition_heat: Option<i64> = None;
    let mut ignite_intensity: Option<i64> = None;
    let mut rain_above: Option<i64> = None;
    let mut douse_per_hour: Option<i64> = None;
    let mut wall_thickness_cm: Option<i64> = None;
    let mut wind_force_divisor: Option<i64> = None;
    let mut wind_damage_scale: Option<i64> = None;
    let mut wind_hold_per_kg: Option<i64> = None;
    let mut wind_carry_cm_per_hour: Option<i64> = None;
    let mut gale_below: Option<i64> = None;
    let mut gale_per_decapascal: Option<i64> = None;
    let mut year_days: Option<u64> = None;
    let mut start_day: Option<u64> = None;
    let mut latitude_centi_deg: Option<i64> = None;
    let mut axial_tilt_centi_deg: Option<i64> = None;
    let mut seasonal_amplitude_centi_c: Option<i64> = None;
    let mut seasonal_lag_days: Option<u64> = None;
    let mut lunar_month_seconds: Option<u64> = None;
    let mut moon_phase_at_start: Option<i64> = None;
    let mut moonlight_peak: Option<i64> = None;
    let mut cloud_above: Option<i64> = None;
    let mut cloud_shade: Option<i64> = None;
    let mut cloud_damp: Option<i64> = None;
    let mut rain_per_hour: Option<i64> = None;
    let mut snow_below_centi_c: Option<i64> = None;
    let mut fog_above: Option<i64> = None;
    let mut fog_wind_below_cm_s: Option<i64> = None;
    let mut humidity_per_degree: Option<i64> = None;
    let mut diurnal_coldest_seconds: Option<u64> = None;
    let mut diurnal_warmest_seconds: Option<u64> = None;
    let mut climate_mixing_seconds: Option<u64> = None;
    let mut front_distance_cm: Option<i64> = None;
    let mut opening_air_speed_cm_s: Option<i64> = None;
    let mut draught_percent: Option<i64> = None;
    let mut open_air_height_cm: Option<i64> = None;
    let mut soak_per_mm: Option<i64> = None;
    let mut ground_drying_per_hour: Option<i64> = None;
    let mut snow_melt_mm_per_degree_hour: Option<i64> = None;
    let mut wetting_per_hour: Option<i64> = None;
    let mut drying_per_hour: Option<i64> = None;
    let mut dry_by_heat_per_hour: Option<i64> = None;
    let mut tide_amplitude_cm: Option<i64> = None;
    let mut tidal_period_seconds: Option<u64> = None;
    let mut ice_mm_per_degree_hour: Option<i64> = None;
    let mut wade_depth_cm: Option<i64> = None;
    let mut ice_bears_mm: Option<i64> = None;
    let mut bare_hand_hardness: Option<i64> = None;
    let mut pit_half_width_cm: Option<i64> = None;
    let mut tool_wear: Option<i64> = None;
    let mut hand_tool_quality: Option<i64> = None;
    let mut go_seconds: Option<i64> = None;
    let mut storms: Vec<(u64, i64, i64, i64)> = Vec::new();
    let mut latitudes: Vec<(u64, i64)> = Vec::new();
    let mut humidities: Vec<(u64, i64)> = Vec::new();
    let mut ground_water: Vec<(u64, i64)> = Vec::new();
    let mut wear: Vec<(u64, i64)> = Vec::new();
    let mut ground: Vec<(u64, u64)> = Vec::new();
    let mut quarries: Vec<(u64, i64, [i64; 3], i64)> = Vec::new();
    let mut waters: Vec<WaterSpec> = Vec::new();
    let mut drains: Vec<(u64, u64)> = Vec::new();
    let mut floods: Vec<(u64, Vec<u64>)> = Vec::new();
    let mut burn_harm: Option<i64> = None;
    let mut burns_above: Option<i64> = None;
    let mut smoke_harm: Option<i64> = None;
    let mut chill_wind: Option<i64> = None;
    let mut wet_chill: Option<i64> = None;
    let mut fire_warmth_per_hour: Option<i64> = None;
    let mut smoke_per_hour: Option<i64> = None;
    let mut smoke_clear_per_hour: Option<i64> = None;
    let mut fire_fan_wind_cm_s: Option<i64> = None;
    let mut fires: Vec<(u64, i64, bool)> = Vec::new();
    let mut strength: Vec<(u64, i64)> = Vec::new();
    let mut ages: Vec<(u64, i64, bool)> = Vec::new();
    let mut perception_step_seconds: Option<u64> = None;
    let mut warmth_resolution: Option<i64> = None;
    let mut senses: Vec<(u64, i64)> = Vec::new();
    let mut knows: Vec<(u64, Vec<u64>)> = Vec::new();
    let mut think_step_seconds: Option<u64> = None;
    let mut cold_below: Option<i64> = None;
    let mut trust_half_age_seconds: Option<u64> = None;
    let mut retry_seconds: Option<u64> = None;
    let mut hop_cost: Option<i64> = None;
    let mut walk_cost_per_hour: Option<i64> = None;
    let mut routine_value: Option<i64> = None;
    let mut switch_margin: Option<i64> = None;
    let mut minds: Vec<(u64, i64)> = Vec::new();
    let mut routines: Vec<(u64, i64, i64, u64)> = Vec::new();
    let mut metabolism_step_seconds: Option<u64> = None;
    let mut set_point: Option<i64> = None;
    let mut warm_response_seconds: Option<u64> = None;
    let mut cold_response_seconds: Option<u64> = None;
    let mut tire_per_hour: Option<i64> = None;
    let mut rest_per_hour: Option<i64> = None;
    let mut hypothermia_below: Option<i64> = None;
    let mut cold_harm: Option<i64> = None;
    let mut safe_fall: Option<i64> = None;
    let mut fall_harm: Option<i64> = None;
    let mut heal_per_hour: Option<i64> = None;
    let mut need_resolution: Option<i64> = None;
    let mut tired_above: Option<i64> = None;
    let mut rested_below: Option<i64> = None;
    let mut fatigue: Vec<(u64, i64)> = Vec::new();
    let mut affection_step: Option<u64> = None;
    let mut affection_per_hour: Option<i64> = None;
    let mut affection_fade: Option<i64> = None;
    let mut need_above: Option<i64> = None;
    let mut need_weight: Option<i64> = None;
    let mut hungry_above: Option<i64> = None;
    let mut work_value: Option<i64> = None;
    let mut repair_value: Option<i64> = None;
    let mut repair_below: Option<i64> = None;
    let mut commitment_percent: Option<i64> = None;
    let mut cold_cost_percent: Option<i64> = None;
    let mut cold_harms: Option<i64> = None;
    let mut urgency_doubling: Option<i64> = None;
    let mut urgency_points: Option<i64> = None;
    let mut motives: Vec<(u64, Vec<(i64, i64)>)> = Vec::new();
    let mut style: Vec<(u64, Vec<(i64, i64)>)> = Vec::new();
    let mut tired_margin: Option<i64> = None;
    let mut sleep_hours: Option<(i64, i64)> = None;
    let mut courtship_step: Option<u64> = None;
    let mut bond_above: Option<i64> = None;
    let mut part_below: Option<i64> = None;
    let mut temperament: Vec<(u64, [i64; 3])> = Vec::new();
    let mut traits: Vec<Trait> = Vec::new();
    let mut characters: Vec<(u64, Vec<(String, i64)>)> = Vec::new();
    let mut character_lines: Vec<usize> = Vec::new();
    let mut kin: Vec<(u64, u64, i64)> = Vec::new();
    let mut need_kinds: Vec<NeedKindSpec> = Vec::new();
    let mut dependence: Vec<(u64, u64, i64)> = Vec::new();
    let mut deposits: Vec<DepositSpec> = Vec::new();
    let mut stores: Vec<(u64, Vec<(u64, i64)>)> = Vec::new();
    let mut units: Vec<(u64, [i64; 3])> = Vec::new();
    let mut recipes: Vec<RecipeSpec> = Vec::new();
    let mut jobs: Vec<JobSpec> = Vec::new();
    let mut roles: Vec<(u64, u64)> = Vec::new();
    let mut owners: Vec<(u64, u64)> = Vec::new();
    let mut residents: Vec<ResidentSpec> = Vec::new();
    let mut larders: Vec<(u64, i64)> = Vec::new();
    let mut r_sleep: Option<(i64, i64)> = None;
    let mut r_work: Option<(i64, i64)> = None;
    let mut r_hungry: Option<i64> = None;
    let mut r_meal: Option<i64> = None;
    let mut r_meals_per_shift: Option<i64> = None;
    let mut r_meal_minutes: Option<i64> = None;
    let mut r_walk: Option<i64> = None;
    let mut r_spread: Option<i64> = None;
    let mut r_body: Option<[i64; 3]> = None;
    let mut r_sight: Option<i64> = None;
    let mut r_meal_material: Option<u64> = None;
    let mut r_pantry_body: Option<[i64; 3]> = None;
    let mut pantries: Vec<(u64, u64)> = Vec::new();
    let mut residency: Vec<(u64, i64)> = Vec::new();
    let mut has_residents_rules = false;
    let mut curiosity: Vec<(u64, i64)> = Vec::new();
    let mut likes: Vec<(u64, u64, i64)> = Vec::new();
    let mut home: Vec<(u64, u64)> = Vec::new();
    let mut worth: Vec<(u64, i64)> = Vec::new();
    let mut purses: Vec<(u64, i64)> = Vec::new();
    let mut households: Vec<(u64, Vec<u64>)> = Vec::new();
    let mut towns: Vec<(u64, Vec<u64>)> = Vec::new();
    let mut governments: Vec<(String, [i64; 3])> = Vec::new();
    let mut governed: Vec<(u64, String, usize)> = Vec::new();
    let mut gatherings: Vec<(u64, u64, i64)> = Vec::new();
    let mut customs: Vec<(u64, [i64; 3])> = Vec::new();
    let mut regrow_step: Option<u64> = None;
    let mut dependence_fade: Option<i64> = None;
    let mut hunger_per_hour: Option<i64> = None;
    let mut satiety_reserve: Option<i64> = None;
    let mut starving_above: Option<i64> = None;
    let mut starving_harm: Option<i64> = None;
    let mut hunger: Vec<(u64, i64)> = Vec::new();
    let mut regions: Vec<RegionSpec> = Vec::new();
    let mut organisms: Vec<OrganismSpec> = Vec::new();
    let mut containment: Vec<ContainmentSpec> = Vec::new();
    let mut adjacency: Vec<AdjacencySpec> = Vec::new();
    let mut exposure: Vec<ExposureSpec> = Vec::new();
    let mut positions: Vec<PositionSpec> = Vec::new();
    let mut portals: Vec<PortalSpec> = Vec::new();
    let mut portal_danger: Vec<PortalDangerSpec> = Vec::new();
    let mut materials: Vec<MaterialSpec> = Vec::new();
    let mut made_of: Vec<MadeOfSpec> = Vec::new();
    let mut in_region: Vec<RegionMembershipSpec> = Vec::new();
    let mut bodies: Vec<BodySpec> = Vec::new();
    let mut facing: Vec<FacingSpec> = Vec::new();
    let mut motion: Vec<MotionSpec> = Vec::new();
    let mut flags: Vec<FlagSpec> = Vec::new();
    let mut portal_pairs: Vec<(u64, u64)> = Vec::new();
    let mut terrain: Vec<TerrainSpec> = Vec::new();
    let mut travel: Vec<TravelSpec> = Vec::new();
    let mut places: Vec<(u64, Option<u64>)> = Vec::new();
    let mut tables: BTreeMap<&'static str, Table> = BTreeMap::new();
    let mut names: BTreeMap<u64, String> = BTreeMap::new();
    let mut pieces: BTreeMap<u64, String> = BTreeMap::new();
    let mut name_lists: [Vec<String>; 2] = Default::default();

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = name.trim().to_string();
            continue;
        }
        let (key, value) = split_kv(line, line_no)?;
        match section.as_str() {
            "manifest" => match key {
                "id" => id = Some(value.to_string()),
                "version" => {
                    version = Some(
                        Version::parse(value)
                            .map_err(|e| ParseError::at(line_no, e.to_string()))?,
                    )
                }
                "engine" => {
                    engine = Some(
                        EngineReq::parse(value)
                            .map_err(|e| ParseError::at(line_no, e.to_string()))?,
                    )
                }
                "domains" => {
                    domains = Some(
                        value
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect(),
                    )
                }
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown manifest key {other:?}"),
                    ))
                }
            },
            "clock" => match key {
                // The tick may be declared in whole seconds or in milliseconds — one or the
                // other — so an hour-long tick and a tenth-of-a-second tick both read naturally.
                "tick_seconds" | "tick_ms" => {
                    if tick_ms.is_some() {
                        return Err(ParseError::at(
                            line_no,
                            "declare the tick length once, as tick_seconds or tick_ms",
                        ));
                    }
                    let n: u64 = parse_num(value, line_no)?;
                    let ms = if key == "tick_seconds" {
                        n.checked_mul(1000)
                            .ok_or_else(|| ParseError::at(line_no, "tick length overflows"))?
                    } else {
                        n
                    };
                    if ms == 0 {
                        return Err(ParseError::at(
                            line_no,
                            "a tick must last some time (zero length)",
                        ));
                    }
                    tick_ms = Some(ms);
                }
                "day_seconds" => day_seconds = Some(parse_num(value, line_no)?),
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown clock key {other:?}"),
                    ))
                }
            },
            "rules.physical" => match key {
                "environment_step_seconds" => {
                    environment_step_seconds = Some(parse_num(value, line_no)?)
                }
                "diurnal_amplitude_centi_c" => amplitude = Some(parse_num(value, line_no)?),
                "temperature_variability_centi_c" => {
                    temperature_variability = Some(parse_num(value, line_no)?)
                }
                "weather_persistence_seconds" => {
                    weather_persistence_seconds = Some(parse_num(value, line_no)?)
                }
                "illumination_peak" => illumination_peak = Some(parse_num(value, line_no)?),
                "humidity_baseline" => humidity_baseline = Some(parse_num(value, line_no)?),
                "humidity_variability" => humidity_variability = Some(parse_num(value, line_no)?),
                "pressure_sea_level" => pressure_sea_level = Some(parse_num(value, line_no)?),
                "pressure_elevation_factor" => {
                    pressure_elevation_factor = Some(parse_num(value, line_no)?)
                }
                "pressure_variability" => pressure_variability = Some(parse_num(value, line_no)?),
                "wind_per_decapascal" => wind_per_decapascal = Some(parse_num(value, line_no)?),
                "fall_danger_per_meter" => fall_danger_per_meter = Some(parse_num(value, line_no)?),
                "thermal_mass_reference" => {
                    thermal_mass_reference = Some(parse_num(value, line_no)?)
                }
                "gravity_cm_s2" => gravity_cm_s2 = Some(parse_num(value, line_no)?),
                "step_height_cm" => step_height_cm = Some(parse_num(value, line_no)?),
                "max_slope_percent" => max_slope_percent = Some(parse_num(value, line_no)?),
                "clamber_slope_percent" => clamber_slope_percent = Some(parse_num(value, line_no)?),
                "clamber_speed_percent" => clamber_speed_percent = Some(parse_num(value, line_no)?),
                "nav_cell_cm" => nav_cell_cm = Some(parse_num(value, line_no)?),
                "reach_cm" => reach_cm = Some(parse_num(value, line_no)?),
                "indoor_coupling_seconds" => {
                    indoor_coupling_seconds = Some(parse_num(value, line_no)?)
                }
                "sight_step_seconds" => sight_step_seconds = Some(parse_num(value, line_no)?),
                "sight_min_illumination" => {
                    sight_min_illumination = Some(parse_num(value, line_no)?)
                }
                "carry_limit_kg" => carry_limit_kg = Some(parse_num(value, line_no)?),
                "hand_strike_percent" => hand_strike_percent = Some(parse_num(value, line_no)?),
                "tool_strike_percent_per_kg" => {
                    tool_strike_percent_per_kg = Some(parse_num(value, line_no)?)
                }
                "strike_scale" => strike_scale = Some(parse_num(value, line_no)?),
                "wreckage_height_cm" => wreckage_height_cm = Some(parse_num(value, line_no)?),
                "mend_scale" => mend_scale = Some(parse_num(value, line_no)?),
                "fire_step_seconds" => fire_step_seconds = Some(parse_num(value, line_no)?),
                "fire_grow_per_hour" => fire_grow_per_hour = Some(parse_num(value, line_no)?),
                "burn_per_hour" => burn_per_hour = Some(parse_num(value, line_no)?),
                "fire_reach_cm" => fire_reach_cm = Some(parse_num(value, line_no)?),
                "ignition_heat" => ignition_heat = Some(parse_num(value, line_no)?),
                "ignite_intensity" => ignite_intensity = Some(parse_num(value, line_no)?),
                "rain_above" => rain_above = Some(parse_num(value, line_no)?),
                "douse_per_hour" => douse_per_hour = Some(parse_num(value, line_no)?),
                "wall_thickness_cm" => wall_thickness_cm = Some(parse_num(value, line_no)?),
                "fire_warmth_per_hour" => fire_warmth_per_hour = Some(parse_num(value, line_no)?),
                "smoke_per_hour" => smoke_per_hour = Some(parse_num(value, line_no)?),
                "smoke_clear_per_hour" => smoke_clear_per_hour = Some(parse_num(value, line_no)?),
                "fire_fan_wind_cm_s" => fire_fan_wind_cm_s = Some(parse_num(value, line_no)?),
                "wind_force_divisor" => wind_force_divisor = Some(parse_num(value, line_no)?),
                "wind_damage_scale" => wind_damage_scale = Some(parse_num(value, line_no)?),
                "wind_hold_per_kg" => wind_hold_per_kg = Some(parse_num(value, line_no)?),
                "wind_carry_cm_per_hour" => {
                    wind_carry_cm_per_hour = Some(parse_num(value, line_no)?)
                }
                "gale_below" => gale_below = Some(parse_num(value, line_no)?),
                "gale_per_decapascal" => gale_per_decapascal = Some(parse_num(value, line_no)?),
                "year_days" => year_days = Some(parse_num(value, line_no)?),
                "start_day" => start_day = Some(parse_num(value, line_no)?),
                "latitude_centi_deg" => latitude_centi_deg = Some(parse_num(value, line_no)?),
                "axial_tilt_centi_deg" => axial_tilt_centi_deg = Some(parse_num(value, line_no)?),
                "seasonal_amplitude_centi_c" => {
                    seasonal_amplitude_centi_c = Some(parse_num(value, line_no)?)
                }
                "seasonal_lag_days" => seasonal_lag_days = Some(parse_num(value, line_no)?),
                "lunar_month_seconds" => lunar_month_seconds = Some(parse_num(value, line_no)?),
                "moon_phase_at_start" => moon_phase_at_start = Some(parse_num(value, line_no)?),
                "moonlight_peak" => moonlight_peak = Some(parse_num(value, line_no)?),
                "cloud_above" => cloud_above = Some(parse_num(value, line_no)?),
                "cloud_shade" => cloud_shade = Some(parse_num(value, line_no)?),
                "cloud_damp" => cloud_damp = Some(parse_num(value, line_no)?),
                "rain_per_hour" => rain_per_hour = Some(parse_num(value, line_no)?),
                "snow_below_centi_c" => snow_below_centi_c = Some(parse_num(value, line_no)?),
                "fog_above" => fog_above = Some(parse_num(value, line_no)?),
                "fog_wind_below_cm_s" => fog_wind_below_cm_s = Some(parse_num(value, line_no)?),
                "humidity_per_degree" => humidity_per_degree = Some(parse_num(value, line_no)?),
                "diurnal_coldest_seconds" => {
                    diurnal_coldest_seconds = Some(parse_num(value, line_no)?)
                }
                "diurnal_warmest_seconds" => {
                    diurnal_warmest_seconds = Some(parse_num(value, line_no)?)
                }
                "climate_mixing_seconds" => {
                    climate_mixing_seconds = Some(parse_num(value, line_no)?)
                }
                "front_distance_cm" => front_distance_cm = Some(parse_num(value, line_no)?),
                "opening_air_speed_cm_s" => {
                    opening_air_speed_cm_s = Some(parse_num(value, line_no)?)
                }
                "draught_percent" => draught_percent = Some(parse_num(value, line_no)?),
                "open_air_height_cm" => open_air_height_cm = Some(parse_num(value, line_no)?),
                "soak_per_mm" => soak_per_mm = Some(parse_num(value, line_no)?),
                "ground_drying_per_hour" => {
                    ground_drying_per_hour = Some(parse_num(value, line_no)?)
                }
                "snow_melt_mm_per_degree_hour" => {
                    snow_melt_mm_per_degree_hour = Some(parse_num(value, line_no)?)
                }
                "wetting_per_hour" => wetting_per_hour = Some(parse_num(value, line_no)?),
                "drying_per_hour" => drying_per_hour = Some(parse_num(value, line_no)?),
                "dry_by_heat_per_hour" => dry_by_heat_per_hour = Some(parse_num(value, line_no)?),
                "tide_amplitude_cm" => tide_amplitude_cm = Some(parse_num(value, line_no)?),
                "tidal_period_seconds" => tidal_period_seconds = Some(parse_num(value, line_no)?),
                "ice_mm_per_degree_hour" => {
                    ice_mm_per_degree_hour = Some(parse_num(value, line_no)?)
                }
                "wade_depth_cm" => wade_depth_cm = Some(parse_num(value, line_no)?),
                "ice_bears_mm" => ice_bears_mm = Some(parse_num(value, line_no)?),
                "bare_hand_hardness" => bare_hand_hardness = Some(parse_num(value, line_no)?),
                "pit_half_width_cm" => pit_half_width_cm = Some(parse_num(value, line_no)?),
                "tool_wear" => tool_wear = Some(parse_num(value, line_no)?),
                "hand_tool_quality" => hand_tool_quality = Some(parse_num(value, line_no)?),
                "go_seconds" => go_seconds = Some(parse_num(value, line_no)?),
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown physical rule {other:?}"),
                    ))
                }
            },
            "rules.living" => match key {
                "metabolism_step_seconds" => {
                    metabolism_step_seconds = Some(parse_num(value, line_no)?)
                }
                "set_point_centi_c" => set_point = Some(parse_num(value, line_no)?),
                "warm_response_seconds" => warm_response_seconds = Some(parse_num(value, line_no)?),
                "cold_response_seconds" => cold_response_seconds = Some(parse_num(value, line_no)?),
                "tire_per_hour" => tire_per_hour = Some(parse_num(value, line_no)?),
                "rest_per_hour" => rest_per_hour = Some(parse_num(value, line_no)?),
                "hypothermia_below_centi_c" => hypothermia_below = Some(parse_num(value, line_no)?),
                "cold_harm_per_degree_hour" => cold_harm = Some(parse_num(value, line_no)?),
                "safe_fall_cm" => safe_fall = Some(parse_num(value, line_no)?),
                "fall_harm_per_metre" => fall_harm = Some(parse_num(value, line_no)?),
                "heal_per_hour" => heal_per_hour = Some(parse_num(value, line_no)?),
                "dependence_fade_per_day" => dependence_fade = Some(parse_num(value, line_no)?),
                "hunger_per_hour" => hunger_per_hour = Some(parse_num(value, line_no)?),
                "satiety_reserve" => satiety_reserve = Some(parse_num(value, line_no)?),
                "starving_above" => starving_above = Some(parse_num(value, line_no)?),
                "starving_harm_per_hour" => starving_harm = Some(parse_num(value, line_no)?),
                "strength" => default_strength = Some(parse_num(value, line_no)?),
                "burn_harm_per_hour" => burn_harm = Some(parse_num(value, line_no)?),
                "burns_above" => burns_above = Some(parse_num(value, line_no)?),
                "smoke_harm_per_hour" => smoke_harm = Some(parse_num(value, line_no)?),
                "chill_wind_cm_s" => chill_wind = Some(parse_num(value, line_no)?),
                "wet_chill_percent" => wet_chill = Some(parse_num(value, line_no)?),
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown living rule {other:?}"),
                    ))
                }
            },
            "rules.information" => match key {
                "perception_step_seconds" => {
                    perception_step_seconds = Some(parse_num(value, line_no)?)
                }
                "warmth_resolution_centi_c" => warmth_resolution = Some(parse_num(value, line_no)?),
                "need_resolution" => need_resolution = Some(parse_num(value, line_no)?),
                "affection_step_seconds" => affection_step = Some(parse_num(value, line_no)?),
                "affection_per_hour" => affection_per_hour = Some(parse_num(value, line_no)?),
                "affection_fade_per_day" => affection_fade = Some(parse_num(value, line_no)?),
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown information rule {other:?}"),
                    ))
                }
            },
            "rules.minds" => match key {
                "think_step_seconds" => think_step_seconds = Some(parse_num(value, line_no)?),
                "cold_below_centi_c" => cold_below = Some(parse_num(value, line_no)?),
                "retry_seconds" => retry_seconds = Some(parse_num(value, line_no)?),
                "trust_half_age_seconds" => {
                    trust_half_age_seconds = Some(parse_num(value, line_no)?)
                }
                "hop_cost" => hop_cost = Some(parse_num(value, line_no)?),
                "walk_cost_per_hour" => walk_cost_per_hour = Some(parse_num(value, line_no)?),
                "routine_value" => routine_value = Some(parse_num(value, line_no)?),
                "switch_margin" => switch_margin = Some(parse_num(value, line_no)?),
                "tired_above" => tired_above = Some(parse_num(value, line_no)?),
                "rested_below" => rested_below = Some(parse_num(value, line_no)?),
                "need_above" => need_above = Some(parse_num(value, line_no)?),
                "need_weight" => need_weight = Some(parse_num(value, line_no)?),
                "hungry_above" => hungry_above = Some(parse_num(value, line_no)?),
                "work_value" => work_value = Some(parse_num(value, line_no)?),
                "repair_value" => repair_value = Some(parse_num(value, line_no)?),
                "repair_below" => repair_below = Some(parse_num(value, line_no)?),
                "commitment_percent" => commitment_percent = Some(parse_num(value, line_no)?),
                "cold_cost_percent" => cold_cost_percent = Some(parse_num(value, line_no)?),
                "cold_harms_centi_c" => cold_harms = Some(parse_num(value, line_no)?),
                "urgency_doubling" => urgency_doubling = Some(parse_num(value, line_no)?),
                "urgency_points" => urgency_points = Some(parse_num(value, line_no)?),
                "tired_margin" => tired_margin = Some(parse_num(value, line_no)?),
                "sleep_hours" => sleep_hours = Some(parse_hours(value, line_no)?),
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown minds rule {other:?}"),
                    ))
                }
            },
            "rules.society" => match key {
                "courtship_step_seconds" => courtship_step = Some(parse_num(value, line_no)?),
                "bond_above" => bond_above = Some(parse_num(value, line_no)?),
                "part_below" => part_below = Some(parse_num(value, line_no)?),
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown society rule {other:?}"),
                    ))
                }
            },
            // What things are called (Amendment A-56): `id = name`.
            "names" => {
                let id: u64 = parse_num(key, line_no)?;
                if names.insert(id, value.to_string()).is_some() {
                    return Err(ParseError::at(line_no, format!("{id} is named twice")));
                }
            }
            // What one piece of a material is called: `material = a loaf of bread`.
            "pieces" => {
                pieces.insert(parse_num(key, line_no)?, value.to_string());
            }
            // Names for the residents no one named: `given` and `family`, each a list of words.
            "name_lists" => {
                let list = match key {
                    "given" => &mut name_lists[0],
                    "family" => &mut name_lists[1],
                    other => {
                        return Err(ParseError::at(
                            line_no,
                            format!("no list of {other:?} names"),
                        ))
                    }
                };
                list.extend(value.split_whitespace().map(str::to_string));
            }
            "kin" => {
                let [other, fond] = parse_ints::<2>(value, line_no, "kin, fondness")?;
                kin.push((parse_num(key, line_no)?, other as u64, fond));
            }
            "temperament" => {
                let mind: u64 = parse_num(key, line_no)?;
                temperament.push((mind, parse_ints::<3>(value, line_no, "a, b, c")?));
            }
            // What a world calls people by (Amendment A-122): `trait = dial:+points, dial:-points`.
            "traits" => {
                let mut moves = Vec::new();
                for part in value.split(',') {
                    let (name, by) = part.split_once(':').ok_or_else(|| {
                        ParseError::at(line_no, format!("expected dial:points, got {part:?}"))
                    })?;
                    let dial = minds::traits::dial_named(name.trim()).ok_or_else(|| {
                        ParseError::at(line_no, format!("no dial named {:?}", name.trim()))
                    })?;
                    let by: i64 = parse_num(by.trim().trim_start_matches('+'), line_no)?;
                    if by == 0 || by.abs() > 50 {
                        return Err(ParseError::at(line_no, "a trait moves a dial by 1 to 50"));
                    }
                    moves.push((dial, by));
                }
                if traits.iter().any(|t| t.name == key) {
                    return Err(ParseError::at(line_no, format!("two traits named {key:?}")));
                }
                traits.push(Trait {
                    name: key.to_string(),
                    moves,
                });
            }
            // What each mind is like, in those words: `mind = trait, very trait, mildly trait`.
            "character" => {
                let mind: u64 = parse_num(key, line_no)?;
                let words = value.split(',').map(|part| {
                    let part = part.trim();
                    let much = part.split_once(' ').and_then(|(word, name)| {
                        Some((name.trim().to_string(), minds::traits::how_much(word)?))
                    });
                    much.unwrap_or((part.to_string(), 100))
                });
                characters.push((mind, words.collect()));
                character_lines.push(line_no);
            }
            // A mind's motives and style (Amendment A-51): `mind = name:dial, name:dial`.
            "motives" | "style" => {
                let mind: u64 = parse_num(key, line_no)?;
                let names = if section == "motives" {
                    minds::schema::MOTIVES
                } else {
                    minds::schema::STYLES
                };
                let mut dials = Vec::new();
                for part in value.split(',') {
                    let (name, dial) = part.split_once(':').ok_or_else(|| {
                        ParseError::at(line_no, format!("expected name:dial, got {part:?}"))
                    })?;
                    let code = names
                        .iter()
                        .find(|(n, _)| *n == name.trim())
                        .map(|(_, c)| *c)
                        .ok_or_else(|| {
                            ParseError::at(line_no, format!("no {section} named {:?}", name.trim()))
                        })?;
                    let dial: i64 = parse_num(dial, line_no)?;
                    if !(0..=100).contains(&dial) {
                        return Err(ParseError::at(line_no, "a dial runs from 0 to 100"));
                    }
                    dials.push((code, dial));
                }
                if section == "motives" {
                    motives.push((mind, dials));
                } else {
                    style.push((mind, dials));
                }
            }
            "rules.resources" => match key {
                "regrow_step_seconds" => regrow_step = Some(parse_num(value, line_no)?),
                other => {
                    return Err(ParseError::at(
                        line_no,
                        format!("unknown resources rule {other:?}"),
                    ))
                }
            },
            "deposits" => {
                let id: u64 = parse_num(key, line_no)?;
                deposits.push(parse_deposit(id, value, line_no)?);
            }
            // Stores (Amendment A-50): `store = MxN MxN`, so many units of each material, or
            // nothing for an empty one.
            "stores" => {
                let id: u64 = parse_num(key, line_no)?;
                let mut held = Vec::new();
                for item in value.split_whitespace() {
                    let (material, count) = item.split_once('x').ok_or_else(|| {
                        ParseError::at(line_no, format!("a store holds MxN, not {item:?}"))
                    })?;
                    let count: i64 = parse_num(count, line_no)?;
                    if count < 0 {
                        return Err(ParseError::at(
                            line_no,
                            "a store holds no less than nothing",
                        ));
                    }
                    held.push((parse_num(material, line_no)?, count));
                }
                stores.push((id, held));
            }
            // The size of a unit of a material kept in stores (Amendment A-50): `material = XxYxZ`.
            "units" => {
                let material: u64 = parse_num(key, line_no)?;
                let dims = value
                    .split('x')
                    .map(|n| parse_num(n, line_no))
                    .collect::<Result<Vec<i64>, _>>()?;
                let [x, y, z] = dims[..] else {
                    return Err(ParseError::at(line_no, "a unit is XxYxZ"));
                };
                if x <= 0 || y <= 0 || z <= 0 {
                    return Err(ParseError::at(line_no, "a unit has a size"));
                }
                units.push((material, [x, y, z]));
            }
            "recipes" => {
                let id: u64 = parse_num(key, line_no)?;
                recipes.push(parse_recipe(id, value, line_no)?);
            }
            "jobs" => {
                let id: u64 = parse_num(key, line_no)?;
                jobs.push(parse_job(id, value, line_no)?);
            }
            "roles" => roles.push((parse_num(key, line_no)?, parse_num(value, line_no)?)),
            "owners" => owners.push((parse_num(key, line_no)?, parse_num(value, line_no)?)),
            "rules.residents" => {
                has_residents_rules = true;
                match key {
                    "sleep_hours" => r_sleep = Some(parse_hours(value, line_no)?),
                    "work_hours" => r_work = Some(parse_hours(value, line_no)?),
                    "hungry_above" => r_hungry = Some(parse_num(value, line_no)?),
                    "meal_nutrition" => r_meal = Some(parse_num(value, line_no)?),
                    "meals_per_shift" => r_meals_per_shift = Some(parse_num(value, line_no)?),
                    "meal_minutes" => r_meal_minutes = Some(parse_num(value, line_no)?),
                    "walk_speed_cm_s" => r_walk = Some(parse_num(value, line_no)?),
                    "hours_spread_minutes" => r_spread = Some(parse_num(value, line_no)?),
                    "body" => {
                        let body =
                            parse_ints::<3>(value, line_no, "half_width, half_depth, height")?;
                        if body.iter().any(|v| *v < 0) {
                            return Err(ParseError::at(
                                line_no,
                                "a body's size cannot be negative",
                            ));
                        }
                        r_body = Some(body);
                    }
                    "sight_cm" => r_sight = Some(parse_num(value, line_no)?),
                    "meal_material" => r_meal_material = Some(parse_num(value, line_no)?),
                    "pantry_body" => {
                        r_pantry_body = Some(parse_ints::<3>(
                            value,
                            line_no,
                            "half_width, half_depth, height",
                        )?)
                    }
                    other => {
                        return Err(ParseError::at(
                            line_no,
                            format!("unknown residents rule {other:?}"),
                        ))
                    }
                }
            }
            "residents" => {
                let id: u64 = parse_num(key, line_no)?;
                residents.push(parse_resident(id, value, line_no)?);
            }
            "larders" => {
                // home = meals[, pantry:id]
                let home: u64 = parse_num(key, line_no)?;
                let mut parts = value.split(',').map(str::trim);
                let meals = parse_num(parts.next().unwrap_or(""), line_no)?;
                larders.push((home, meals));
                for part in parts {
                    match part.split_once(':') {
                        Some(("pantry", id)) => {
                            pantries.push((home, parse_num(id.trim(), line_no)?))
                        }
                        _ => {
                            return Err(ParseError::at(
                                line_no,
                                format!("a larder takes meals, then pantry:id, not {part:?}"),
                            ))
                        }
                    }
                }
            }
            "residency" => {
                let rung = match value {
                    "city" => society::schema::CITY,
                    "scene" => society::schema::SCENE,
                    other => {
                        return Err(ParseError::at(
                            line_no,
                            format!("a place is at the city tier or in the scene, not {other:?}"),
                        ))
                    }
                };
                residency.push((parse_num(key, line_no)?, rung));
            }
            "curiosity" => curiosity.push((parse_num(key, line_no)?, parse_num(value, line_no)?)),
            "home" => home.push((parse_num(key, line_no)?, parse_num(value, line_no)?)),
            "likes" => {
                // mind = material:worth, material:worth
                let mind: u64 = parse_num(key, line_no)?;
                for part in value.split(',') {
                    let (m, w) = part.split_once(':').ok_or_else(|| {
                        ParseError::at(line_no, format!("expected material:worth, got {part:?}"))
                    })?;
                    likes.push((mind, parse_num(m, line_no)?, parse_num(w, line_no)?));
                }
            }
            "hunger" => {
                let organism: u64 = parse_num(key, line_no)?;
                hunger.push((organism, parse_num(value, line_no)?));
            }
            "dependence" => {
                let organism: u64 = parse_num(key, line_no)?;
                let [material, level] = parse_ints::<2>(value, line_no, "material, level")?;
                dependence.push((organism, material as u64, level));
            }
            "need_kinds" => {
                let id: u64 = parse_num(key, line_no)?;
                need_kinds.push(parse_need_kind(id, value, line_no)?);
            }
            "fatigue" => {
                let organism: u64 = parse_num(key, line_no)?;
                fatigue.push((organism, parse_num(value, line_no)?));
            }
            "minds" => {
                let mind: u64 = parse_num(key, line_no)?;
                minds.push((mind, parse_num(value, line_no)?));
            }
            "routines" => {
                let mind: u64 = parse_num(key, line_no)?;
                let [from, to, target] =
                    parse_ints::<3>(value, line_no, "from_hour, to_hour, where")?;
                if !(0..=24).contains(&from) || !(0..=24).contains(&to) || target < 0 {
                    return Err(ParseError::at(
                        line_no,
                        "a routine is from_hour, to_hour (0-24), where",
                    ));
                }
                routines.push((mind, from, to, target as u64));
            }
            "senses" => {
                let organism: u64 = parse_num(key, line_no)?;
                senses.push((organism, parse_num(value, line_no)?));
            }
            "ages" => {
                // person = years[, bears] (A-117)
                let (years, bears) = match value.split_once(',') {
                    Some((years, word)) if word.trim() == "bears" => (years.trim(), true),
                    Some((_, word)) => {
                        let what = format!("expected `bears`, not {:?}", word.trim());
                        return Err(ParseError::at(line_no, what));
                    }
                    None => (value, false),
                };
                let who: u64 = parse_num(key, line_no)?;
                ages.push((who, parse_num(years, line_no)?, bears));
            }
            "strength" => {
                let organism: u64 = parse_num(key, line_no)?;
                strength.push((organism, parse_num(value, line_no)?));
            }
            "water" => {
                // place = pond|river|sea, depth cm, bank cm, catchment m², drain seconds (A-39)
                let id: u64 = parse_num(key, line_no)?;
                let mut parts = value.split(',').map(str::trim);
                let kind = match parts.next().unwrap_or("") {
                    "pond" => 1,
                    "river" => 2,
                    "sea" => 3,
                    other => {
                        return Err(ParseError::at(
                            line_no,
                            format!("water is a pond, a river, or the sea, not {other:?}"),
                        ))
                    }
                };
                let rest: Vec<&str> = parts.collect();
                let [depth_cm, bank_cm, catchment_m2, drain_seconds] =
                    parse_ints::<4>(&rest.join(","), line_no, "depth, bank, catchment, drain")?;
                if depth_cm < 0 || bank_cm < depth_cm || catchment_m2 < 0 || drain_seconds <= 0 {
                    return Err(ParseError::at(
                        line_no,
                        "water stands below its banks, drains in time, and has no less than no land",
                    ));
                }
                waters.push(WaterSpec {
                    id,
                    kind,
                    depth_cm,
                    bank_cm,
                    catchment_m2,
                    drain_seconds,
                });
            }
            "drains" => {
                let from: u64 = parse_num(key, line_no)?;
                drains.push((from, parse_num(value, line_no)?));
            }
            "floods" => {
                let water: u64 = parse_num(key, line_no)?;
                let places = value
                    .split(',')
                    .map(|p| parse_num(p.trim(), line_no))
                    .collect::<Result<Vec<u64>, _>>()?;
                floods.push((water, places));
            }
            "ground" => {
                // place = what its ground is made of (Amendment A-42)
                ground.push((parse_num(key, line_no)?, parse_num(value, line_no)?));
            }
            "quarry" => {
                // material = units a pit holds, unit size XxYxZ, units an hour (A-42, A-49)
                let material: u64 = parse_num(key, line_no)?;
                let parts: Vec<&str> = value.split(',').map(str::trim).collect();
                let [units, size, work] = parts[..] else {
                    return Err(ParseError::at(line_no, "a quarry is units, XxYxZ, rate"));
                };
                let dims = size
                    .split('x')
                    .map(|n| parse_num(n, line_no))
                    .collect::<Result<Vec<i64>, _>>()?;
                let [x, y, z] = dims[..] else {
                    return Err(ParseError::at(line_no, "a size is XxYxZ"));
                };
                quarries.push((
                    material,
                    parse_num(units, line_no)?,
                    [x, y, z],
                    parse_num(work, line_no)?,
                ));
            }
            "wear" => {
                // workplace = how fast it wears in use, hundredths of a percent an hour (A-46)
                let workplace: u64 = parse_num(key, line_no)?;
                let per_hour: i64 = parse_num(value, line_no)?;
                if per_hour < 0 {
                    return Err(ParseError::at(line_no, "wear is not negative"));
                }
                wear.push((workplace, per_hour));
            }
            "ground_water" => {
                // climate = how wet its ground begins, hundredths of a percent (Amendment A-41)
                let climate: u64 = parse_num(key, line_no)?;
                let wet: i64 = parse_num(value, line_no)?;
                if !(0..=10_000).contains(&wet) {
                    return Err(ParseError::at(
                        line_no,
                        "ground water lies between 0 and 10000",
                    ));
                }
                ground_water.push((climate, wet));
            }
            "humidity" => {
                // climate = normal humidity, hundredths of a percent (Amendment A-35)
                let climate: u64 = parse_num(key, line_no)?;
                let normal: i64 = parse_num(value, line_no)?;
                if !(0..=10_000).contains(&normal) {
                    return Err(ParseError::at(
                        line_no,
                        "a humidity lies between 0 and 10000",
                    ));
                }
                humidities.push((climate, normal));
            }
            "latitude" => {
                // place = hundredths of a degree north (Amendment A-34)
                let place: u64 = parse_num(key, line_no)?;
                let latitude: i64 = parse_num(value, line_no)?;
                if !(-9_000..=9_000).contains(&latitude) {
                    return Err(ParseError::at(
                        line_no,
                        "a latitude lies between the poles, -9000 to 9000",
                    ));
                }
                latitudes.push((place, latitude));
            }
            "storms" => {
                // region = from hour, hours, wind cm/s
                let region: u64 = parse_num(key, line_no)?;
                let [from, hours, wind] =
                    parse_ints::<3>(value, line_no, "from hour, hours, wind")?;
                if hours <= 0 || wind < 0 {
                    return Err(ParseError::at(
                        line_no,
                        "a storm blows for a while, at a wind",
                    ));
                }
                storms.push((region, from, hours, wind));
            }
            "fires" => {
                // thing = fierceness[, kept]
                let thing: u64 = parse_num(key, line_no)?;
                let mut parts = value.split(',').map(str::trim);
                let fierce = parse_num(parts.next().unwrap_or(""), line_no)?;
                let kept = match parts.next() {
                    None => false,
                    Some("kept") => true,
                    Some(other) => {
                        return Err(ParseError::at(
                            line_no,
                            format!("a fire is kept or not, not {other:?}"),
                        ))
                    }
                };
                fires.push((thing, fierce, kept));
            }
            "worth" => worth.push((parse_num(key, line_no)?, parse_num(value, line_no)?)),
            "purses" => purses.push((parse_num(key, line_no)?, parse_num(value, line_no)?)),
            "households" | "towns" => {
                let members = value
                    .split(',')
                    .map(|t| parse_num(t.trim(), line_no))
                    .collect::<Result<Vec<u64>, _>>()?;
                let list = if section == "towns" {
                    &mut towns
                } else {
                    &mut households
                };
                list.push((parse_num(key, line_no)?, members));
            }
            // The ways a town may be governed (Amendment A-129): `name = way[, N days][, N seats]`.
            "governments" => {
                let mut parts = value.split(',').map(str::trim);
                let way = parts.next().unwrap_or_default();
                let named = society::rule::WAYS.iter().find(|(name, _)| *name == way);
                let Some((_, by)) = named else {
                    let why = format!("no way of coming by a head named {way:?}");
                    return Err(ParseError::at(line_no, why));
                };
                let mut how = [*by, 0, 0];
                for part in parts {
                    let (many, of) = part.split_once(' ').unwrap_or((part, ""));
                    let many: i64 = parse_num(many, line_no)?;
                    let at = match of.trim() {
                        "days" => 1,
                        "seats" => 2,
                        _ => {
                            let why = format!("expected so many days or seats, got {part:?}");
                            return Err(ParseError::at(line_no, why));
                        }
                    };
                    if many <= 0 || how[at] != 0 {
                        return Err(ParseError::at(
                            line_no,
                            "days and seats are given once, and some",
                        ));
                    }
                    how[at] = many;
                }
                if governments.iter().any(|(name, _)| name == key) {
                    let why = format!("two governments named {key:?}");
                    return Err(ParseError::at(line_no, why));
                }
                if governments.len() == minds::politics::GOVERNMENTS {
                    return Err(ParseError::at(
                        line_no,
                        "more governments than anyone can know of",
                    ));
                }
                governments.push((key.to_string(), how));
            }
            // Where a town comes together (Amendment A-133): `town = thing or place[, N days]`.
            "gatherings" => {
                let (at, days) = value.split_once(',').unwrap_or((value, "0 days"));
                let days = days.trim();
                let Some(days) = days.strip_suffix("days") else {
                    let why = format!("expected so many days, got {days:?}");
                    return Err(ParseError::at(line_no, why));
                };
                let days: i64 = parse_num(days.trim(), line_no)?;
                if days < 0 {
                    return Err(ParseError::at(line_no, "days are not fewer than none"));
                }
                let town = parse_num(key, line_no)?;
                gatherings.push((town, parse_num(at.trim(), line_no)?, days));
            }
            // What a town's people hold to (Amendment A-134): `town = never|well deed occasion strength`.
            "customs" => {
                let words: Vec<&str> = value.split_whitespace().collect();
                let [how, deed, when, much] = words[..] else {
                    let why = format!(
                        "expected never or well, a deed, when, and how much, got {value:?}"
                    );
                    return Err(ParseError::at(line_no, why));
                };
                let sign = match how {
                    "never" => -1,
                    "well" => 1,
                    _ => {
                        let why = format!("a deed is done never, or well, not {how:?}");
                        return Err(ParseError::at(line_no, why));
                    }
                };
                let named = |all: &[(&str, i64)], name: &str| {
                    let found = all.iter().find(|(n, _)| *n == name).map(|(_, id)| *id);
                    found.ok_or_else(|| {
                        ParseError::at(line_no, format!("there is no custom about {name:?}"))
                    })
                };
                let deed = named(culture::DEEDS, deed)?;
                let when = named(culture::OCCASIONS, when)?;
                let much: i64 = parse_num(much, line_no)?;
                if !(1..=10_000).contains(&much) {
                    let why = "a custom is held by more than nothing, and at most wholly (10000)";
                    return Err(ParseError::at(line_no, why));
                }
                let town: u64 = parse_num(key, line_no)?;
                let twice = |(t, [d, w, _]): &(u64, [i64; 3])| (*t, *d, *w) == (town, deed, when);
                if customs.iter().any(twice) {
                    return Err(ParseError::at(
                        line_no,
                        "the town holds something of that already",
                    ));
                }
                customs.push((town, [deed, when, sign * much]));
            }
            "government" => {
                governed.push((parse_num(key, line_no)?, value.to_string(), line_no));
            }
            "knows" => {
                let mind: u64 = parse_num(key, line_no)?;
                let things = value
                    .split(',')
                    .map(|t| parse_num(t.trim(), line_no))
                    .collect::<Result<Vec<u64>, _>>()?;
                knows.push((mind, things));
            }
            "regions" => {
                let region_id: u64 = parse_num(key, line_no)?;
                let (temp, elevation) = parse_region_values(value, line_no)?;
                regions.push(RegionSpec {
                    id: region_id,
                    temperature_centi_c: temp,
                    elevation,
                });
            }
            "organisms" => {
                let organism_id: u64 = parse_num(key, line_no)?;
                let (region_id, body_heat) = split_pair(value, line_no)?;
                organisms.push(OrganismSpec {
                    id: organism_id,
                    region_id,
                    body_heat_centi_c: body_heat,
                });
            }
            "containment" => {
                let child_id: u64 = parse_num(key, line_no)?;
                let parent_id: u64 = parse_num(value, line_no)?;
                containment.push(ContainmentSpec {
                    child_id,
                    parent_id,
                });
            }
            "adjacency" => {
                let a: u64 = parse_num(key, line_no)?;
                let b: u64 = parse_num(value, line_no)?;
                adjacency.push(AdjacencySpec { a, b });
            }
            "exposure" => {
                let region_id: u64 = parse_num(key, line_no)?;
                let exp: i64 = parse_num(value, line_no)?;
                exposure.push(ExposureSpec {
                    region_id,
                    exposure: exp,
                });
            }
            "positions" => {
                let entity_id: u64 = parse_num(key, line_no)?;
                let (x, y, z) = parse_position_values(value, line_no)?;
                positions.push(PositionSpec { entity_id, x, y, z });
            }
            "portals" => {
                let portal_id: u64 = parse_num(key, line_no)?;
                let (host_region, dest_region, x, y, z) = parse_portal_values(value, line_no)?;
                portals.push(PortalSpec {
                    portal_id,
                    host_region,
                    dest_region,
                    x,
                    y,
                    z,
                });
            }
            "portal_danger" => {
                let portal_id: u64 = parse_num(key, line_no)?;
                let danger: i64 = parse_num(value, line_no)?;
                portal_danger.push(PortalDangerSpec { portal_id, danger });
            }
            "materials" => {
                let id: u64 = parse_num(key, line_no)?;
                let properties = parse_material_properties(value, line_no)?;
                materials.push(MaterialSpec { id, properties });
            }
            "made_of" => {
                let object_id: u64 = parse_num(key, line_no)?;
                for material in value.split(',') {
                    let material_id: u64 = parse_num(material, line_no)?;
                    made_of.push(MadeOfSpec {
                        object_id,
                        material_id,
                    });
                }
            }
            "in_region" => {
                let location_id: u64 = parse_num(key, line_no)?;
                for region in value.split(',') {
                    let region_id: u64 = parse_num(region, line_no)?;
                    // Lying within oneself says nothing and would only be a typo for another
                    // id; refuse it here rather than seed a meaningless fact (the region queries
                    // would tolerate it, but a package should not carry it).
                    if region_id == location_id {
                        return Err(ParseError::at(
                            line_no,
                            format!("entity {location_id} cannot be a region of itself"),
                        ));
                    }
                    in_region.push(RegionMembershipSpec {
                        location_id,
                        region_id,
                    });
                }
            }
            "bodies" => {
                let entity_id: u64 = parse_num(key, line_no)?;
                let [half_width, half_depth, height] =
                    parse_ints::<3>(value, line_no, "half_width, half_depth, height")?;
                if half_width < 0 || half_depth < 0 || height < 0 {
                    return Err(ParseError::at(line_no, "a body's size cannot be negative"));
                }
                bodies.push(BodySpec {
                    entity_id,
                    half_width,
                    half_depth,
                    height,
                });
            }
            "facing" => {
                let entity_id: u64 = parse_num(key, line_no)?;
                facing.push(FacingSpec {
                    entity_id,
                    heading: parse_degrees(value, line_no)?,
                });
            }
            "motion" => {
                let entity_id: u64 = parse_num(key, line_no)?;
                let [x, y, z, seconds] = parse_ints::<4>(value, line_no, "x, y, z, seconds")?;
                if seconds < 0 {
                    return Err(ParseError::at(line_no, "arrival cannot be in the past"));
                }
                motion.push(MotionSpec {
                    entity_id,
                    target: [x, y, z],
                    seconds: seconds as u64,
                });
            }
            "flags" => {
                let entity_id: u64 = parse_num(key, line_no)?;
                let mut list = Vec::new();
                for name in value.split(',') {
                    list.push(match name.trim() {
                        "solid" => Flag::Solid,
                        "opaque" => Flag::Opaque,
                        "enclosed" => Flag::Enclosed,
                        "mobile" => Flag::Mobile,
                        "closed" => Flag::Closed,
                        "paved" => Flag::Paved,
                        other => {
                            return Err(ParseError::at(
                                line_no,
                                format!(
                                "unknown flag {other:?} (solid, opaque, enclosed, mobile, closed)"
                            ),
                            ))
                        }
                    });
                }
                flags.push(FlagSpec {
                    entity_id,
                    flags: list,
                });
            }
            "portal_pairs" => {
                let a: u64 = parse_num(key, line_no)?;
                let b: u64 = parse_num(value, line_no)?;
                portal_pairs.push((a, b));
            }
            "terrain" => {
                let region_id: u64 = parse_num(key, line_no)?;
                let mut parts = value.splitn(3, ',');
                let mut next = |what: &str| {
                    parts.next().ok_or_else(|| {
                        ParseError::at(
                            line_no,
                            format!("expected `spacing, columns, heights…` ({what})"),
                        )
                    })
                };
                let spacing: i64 = parse_num(next("spacing")?, line_no)?;
                let columns: usize = parse_num(next("columns")?, line_no)?;
                let heights = next("heights")?
                    .split_whitespace()
                    .map(|h| parse_num(h, line_no))
                    .collect::<Result<Vec<i64>, _>>()?;
                if spacing <= 0
                    || columns == 0
                    || heights.is_empty()
                    || heights.len() % columns != 0
                {
                    return Err(ParseError::at(
                        line_no,
                        "terrain needs a positive spacing and whole rows of heights",
                    ));
                }
                terrain.push(TerrainSpec {
                    region_id,
                    spacing,
                    columns,
                    heights,
                });
            }
            "places" => {
                let place: u64 = parse_num(key, line_no)?;
                let within = match value.trim() {
                    "none" => None,
                    v => Some(parse_num(v, line_no)?),
                };
                places.push((place, within));
            }
            "travel" => {
                let entity_id: u64 = parse_num(key, line_no)?;
                let [target, speed_cm_s] = parse_ints::<2>(value, line_no, "target, speed")?;
                if target < 0 || speed_cm_s <= 0 {
                    return Err(ParseError::at(
                        line_no,
                        "travel needs a target id and a positive speed",
                    ));
                }
                travel.push(TravelSpec {
                    entity_id,
                    target: target as u64,
                    speed_cm_s,
                });
            }
            // Rules a domain declares as a table (Amendment A-54).
            other if RULE_TABLES.contains(&other) => {
                let name = RULE_TABLES.iter().find(|t| **t == other).expect("found");
                let table = tables.entry(name).or_default();
                if table
                    .insert(key.to_string(), (parse_num(value, line_no)?, line_no))
                    .is_some()
                {
                    return Err(ParseError::at(
                        line_no,
                        format!("{key:?} is declared twice"),
                    ));
                }
            }
            "" => {
                return Err(ParseError::at(
                    line_no,
                    "key/value appears before any [section]",
                ))
            }
            other => {
                return Err(ParseError::at(
                    line_no,
                    format!("unknown section {other:?}"),
                ))
            }
        }
    }

    let manifest = Manifest {
        id: require(id, "manifest.id")?,
        version: require(version, "manifest.version")?,
        engine: require(engine, "manifest.engine")?,
        domains: require(domains, "manifest.domains")?,
    };
    let clock = ClockRules {
        tick_ms: require(tick_ms, "clock.tick_seconds (or clock.tick_ms)")?,
        day_seconds: require(day_seconds, "clock.day_seconds")?,
    };
    let physical_rules = PhysicalRules {
        environment_step_seconds: require(
            environment_step_seconds,
            "rules.physical.environment_step_seconds",
        )?,
        diurnal_amplitude_centi_c: require(amplitude, "rules.physical.diurnal_amplitude_centi_c")?,
        temperature_variability_centi_c: require(
            temperature_variability,
            "rules.physical.temperature_variability_centi_c",
        )?,
        weather_persistence_seconds: require(
            weather_persistence_seconds,
            "rules.physical.weather_persistence_seconds",
        )?,
        illumination_peak: require(illumination_peak, "rules.physical.illumination_peak")?,
        humidity_baseline: require(humidity_baseline, "rules.physical.humidity_baseline")?,
        humidity_variability: require(humidity_variability, "rules.physical.humidity_variability")?,
        pressure_sea_level: require(pressure_sea_level, "rules.physical.pressure_sea_level")?,
        pressure_elevation_factor: require(
            pressure_elevation_factor,
            "rules.physical.pressure_elevation_factor",
        )?,
        pressure_variability: require(pressure_variability, "rules.physical.pressure_variability")?,
        wind_per_decapascal: require(wind_per_decapascal, "rules.physical.wind_per_decapascal")?,
        fall_danger_per_meter: require(
            fall_danger_per_meter,
            "rules.physical.fall_danger_per_meter",
        )?,
        thermal_mass_reference: require(
            thermal_mass_reference,
            "rules.physical.thermal_mass_reference",
        )?,
        gravity_cm_s2: require(gravity_cm_s2, "rules.physical.gravity_cm_s2")?,
        step_height_cm: require(step_height_cm, "rules.physical.step_height_cm")?,
        max_slope_percent: require(max_slope_percent, "rules.physical.max_slope_percent")?,
        clamber_slope_percent: require(
            clamber_slope_percent,
            "rules.physical.clamber_slope_percent",
        )?,
        clamber_speed_percent: require(
            clamber_speed_percent,
            "rules.physical.clamber_speed_percent",
        )?,
        nav_cell_cm: require(nav_cell_cm, "rules.physical.nav_cell_cm")?,
        reach_cm: require(reach_cm, "rules.physical.reach_cm")?,
        indoor_coupling_seconds: require(
            indoor_coupling_seconds,
            "rules.physical.indoor_coupling_seconds",
        )?,
        sight_step_seconds: require(sight_step_seconds, "rules.physical.sight_step_seconds")?,
        sight_min_illumination: require(
            sight_min_illumination,
            "rules.physical.sight_min_illumination",
        )?,
        carry_limit_kg: require(carry_limit_kg, "rules.physical.carry_limit_kg")?,
        hand_strike_percent: require(hand_strike_percent, "rules.physical.hand_strike_percent")?,
        tool_strike_percent_per_kg: require(
            tool_strike_percent_per_kg,
            "rules.physical.tool_strike_percent_per_kg",
        )?,
        strike_scale: require(strike_scale, "rules.physical.strike_scale")?,
        wreckage_height_cm: require(wreckage_height_cm, "rules.physical.wreckage_height_cm")?,
        mend_scale: require(mend_scale, "rules.physical.mend_scale")?,
        fire_step_seconds: require(fire_step_seconds, "rules.physical.fire_step_seconds")?,
        fire_grow_per_hour: require(fire_grow_per_hour, "rules.physical.fire_grow_per_hour")?,
        burn_per_hour: require(burn_per_hour, "rules.physical.burn_per_hour")?,
        fire_reach_cm: require(fire_reach_cm, "rules.physical.fire_reach_cm")?,
        ignition_heat: require(ignition_heat, "rules.physical.ignition_heat")?,
        ignite_intensity: require(ignite_intensity, "rules.physical.ignite_intensity")?,
        rain_above: require(rain_above, "rules.physical.rain_above")?,
        douse_per_hour: require(douse_per_hour, "rules.physical.douse_per_hour")?,
        wall_thickness_cm: require(wall_thickness_cm, "rules.physical.wall_thickness_cm")?,
        fire_warmth_per_hour: require(fire_warmth_per_hour, "rules.physical.fire_warmth_per_hour")?,
        smoke_per_hour: require(smoke_per_hour, "rules.physical.smoke_per_hour")?,
        smoke_clear_per_hour: require(smoke_clear_per_hour, "rules.physical.smoke_clear_per_hour")?,
        fire_fan_wind_cm_s: require(fire_fan_wind_cm_s, "rules.physical.fire_fan_wind_cm_s")?,
        wind_force_divisor: require(wind_force_divisor, "rules.physical.wind_force_divisor")?,
        wind_damage_scale: require(wind_damage_scale, "rules.physical.wind_damage_scale")?,
        wind_hold_per_kg: require(wind_hold_per_kg, "rules.physical.wind_hold_per_kg")?,
        wind_carry_cm_per_hour: require(
            wind_carry_cm_per_hour,
            "rules.physical.wind_carry_cm_per_hour",
        )?,
        gale_below: require(gale_below, "rules.physical.gale_below")?,
        gale_per_decapascal: require(gale_per_decapascal, "rules.physical.gale_per_decapascal")?,
        year_days: require(year_days, "rules.physical.year_days")?,
        start_day: require(start_day, "rules.physical.start_day")?,
        latitude_centi_deg: require(latitude_centi_deg, "rules.physical.latitude_centi_deg")?,
        axial_tilt_centi_deg: require(axial_tilt_centi_deg, "rules.physical.axial_tilt_centi_deg")?,
        seasonal_amplitude_centi_c: require(
            seasonal_amplitude_centi_c,
            "rules.physical.seasonal_amplitude_centi_c",
        )?,
        seasonal_lag_days: require(seasonal_lag_days, "rules.physical.seasonal_lag_days")?,
        lunar_month_seconds: require(lunar_month_seconds, "rules.physical.lunar_month_seconds")?,
        moon_phase_at_start: require(moon_phase_at_start, "rules.physical.moon_phase_at_start")?,
        moonlight_peak: require(moonlight_peak, "rules.physical.moonlight_peak")?,
        cloud_above: require(cloud_above, "rules.physical.cloud_above")?,
        cloud_shade: require(cloud_shade, "rules.physical.cloud_shade")?,
        cloud_damp: require(cloud_damp, "rules.physical.cloud_damp")?,
        rain_per_hour: require(rain_per_hour, "rules.physical.rain_per_hour")?,
        snow_below_centi_c: require(snow_below_centi_c, "rules.physical.snow_below_centi_c")?,
        fog_above: require(fog_above, "rules.physical.fog_above")?,
        fog_wind_below_cm_s: require(fog_wind_below_cm_s, "rules.physical.fog_wind_below_cm_s")?,
        humidity_per_degree: require(humidity_per_degree, "rules.physical.humidity_per_degree")?,
        diurnal_coldest_seconds: require(
            diurnal_coldest_seconds,
            "rules.physical.diurnal_coldest_seconds",
        )?,
        diurnal_warmest_seconds: require(
            diurnal_warmest_seconds,
            "rules.physical.diurnal_warmest_seconds",
        )?,
        climate_mixing_seconds: require(
            climate_mixing_seconds,
            "rules.physical.climate_mixing_seconds",
        )?,
        front_distance_cm: require(front_distance_cm, "rules.physical.front_distance_cm")?,
        opening_air_speed_cm_s: require(
            opening_air_speed_cm_s,
            "rules.physical.opening_air_speed_cm_s",
        )?,
        draught_percent: require(draught_percent, "rules.physical.draught_percent")?,
        open_air_height_cm: require(open_air_height_cm, "rules.physical.open_air_height_cm")?,
        soak_per_mm: require(soak_per_mm, "rules.physical.soak_per_mm")?,
        ground_drying_per_hour: require(
            ground_drying_per_hour,
            "rules.physical.ground_drying_per_hour",
        )?,
        snow_melt_mm_per_degree_hour: require(
            snow_melt_mm_per_degree_hour,
            "rules.physical.snow_melt_mm_per_degree_hour",
        )?,
        wetting_per_hour: require(wetting_per_hour, "rules.physical.wetting_per_hour")?,
        drying_per_hour: require(drying_per_hour, "rules.physical.drying_per_hour")?,
        dry_by_heat_per_hour: require(dry_by_heat_per_hour, "rules.physical.dry_by_heat_per_hour")?,
        tide_amplitude_cm: require(tide_amplitude_cm, "rules.physical.tide_amplitude_cm")?,
        tidal_period_seconds: require(tidal_period_seconds, "rules.physical.tidal_period_seconds")?,
        ice_mm_per_degree_hour: require(
            ice_mm_per_degree_hour,
            "rules.physical.ice_mm_per_degree_hour",
        )?,
        wade_depth_cm: require(wade_depth_cm, "rules.physical.wade_depth_cm")?,
        ice_bears_mm: require(ice_bears_mm, "rules.physical.ice_bears_mm")?,
        bare_hand_hardness: require(bare_hand_hardness, "rules.physical.bare_hand_hardness")?,
        pit_half_width_cm: require(pit_half_width_cm, "rules.physical.pit_half_width_cm")?,
        tool_wear: require(tool_wear, "rules.physical.tool_wear")?,
        hand_tool_quality: require(hand_tool_quality, "rules.physical.hand_tool_quality")?,
        go_seconds: require(go_seconds, "rules.physical.go_seconds")?,
    };
    let minds_rules = match (
        think_step_seconds,
        cold_below,
        trust_half_age_seconds,
        hop_cost,
        routine_value,
        switch_margin,
    ) {
        (None, None, None, None, None, None) => None,
        _ => Some(MindsRules {
            think_step_seconds: require(think_step_seconds, "rules.minds.think_step_seconds")?,
            cold_below_centi_c: require(cold_below, "rules.minds.cold_below_centi_c")?,
            retry_seconds: require(retry_seconds, "rules.minds.retry_seconds")?,
            trust_half_age_seconds: require(
                trust_half_age_seconds,
                "rules.minds.trust_half_age_seconds",
            )?,
            hop_cost: require(hop_cost, "rules.minds.hop_cost")?,
            walk_cost_per_hour: require(walk_cost_per_hour, "rules.minds.walk_cost_per_hour")?,
            routine_value: require(routine_value, "rules.minds.routine_value")?,
            switch_margin: require(switch_margin, "rules.minds.switch_margin")?,
            tired_above: require(tired_above, "rules.minds.tired_above")?,
            rested_below: require(rested_below, "rules.minds.rested_below")?,
            need_above: require(need_above, "rules.minds.need_above")?,
            need_weight: require(need_weight, "rules.minds.need_weight")?,
            hungry_above: require(hungry_above, "rules.minds.hungry_above")?,
            work_value: require(work_value, "rules.minds.work_value")?,
            tired_margin: require(tired_margin, "rules.minds.tired_margin")?,
            sleep_hours: require(sleep_hours, "rules.minds.sleep_hours")?,
            repair_value: require(repair_value, "rules.minds.repair_value")?,
            repair_below: require(repair_below, "rules.minds.repair_below")?,
            commitment_percent: require(commitment_percent, "rules.minds.commitment_percent")?,
            cold_cost_percent: require(cold_cost_percent, "rules.minds.cold_cost_percent")?,
            cold_harms_centi_c: require(cold_harms, "rules.minds.cold_harms_centi_c")?,
            urgency_doubling: require(urgency_doubling, "rules.minds.urgency_doubling")?,
            urgency_points: require(urgency_points, "rules.minds.urgency_points")?,
        }),
    };
    let resources_rules = regrow_step.map(|regrow_step_seconds| ResourcesRules {
        regrow_step_seconds,
    });
    let society_rules = match (courtship_step, bond_above, part_below) {
        (None, None, None) => None,
        _ => Some(SocietyRules {
            courtship_step_seconds: require(
                courtship_step,
                "rules.society.courtship_step_seconds",
            )?,
            bond_above: require(bond_above, "rules.society.bond_above")?,
            part_below: require(part_below, "rules.society.part_below")?,
        }),
    };
    let information_rules = match (perception_step_seconds, warmth_resolution, need_resolution) {
        (None, None, None) => None,
        _ => Some(InformationRules {
            perception_step_seconds: require(
                perception_step_seconds,
                "rules.information.perception_step_seconds",
            )?,
            warmth_resolution_centi_c: require(
                warmth_resolution,
                "rules.information.warmth_resolution_centi_c",
            )?,
            need_resolution: require(need_resolution, "rules.information.need_resolution")?,
            affection_step_seconds: require(
                affection_step,
                "rules.information.affection_step_seconds",
            )?,
            affection_per_hour: require(
                affection_per_hour,
                "rules.information.affection_per_hour",
            )?,
            affection_fade_per_day: require(
                affection_fade,
                "rules.information.affection_fade_per_day",
            )?,
        }),
    };
    let living_rules = match (
        metabolism_step_seconds,
        set_point,
        warm_response_seconds,
        cold_response_seconds,
    ) {
        (None, None, None, None) => None,
        _ => Some(LivingRules {
            metabolism_step_seconds: require(
                metabolism_step_seconds,
                "rules.living.metabolism_step_seconds",
            )?,
            set_point_centi_c: require(set_point, "rules.living.set_point_centi_c")?,
            warm_response_seconds: require(
                warm_response_seconds,
                "rules.living.warm_response_seconds",
            )?,
            cold_response_seconds: require(
                cold_response_seconds,
                "rules.living.cold_response_seconds",
            )?,
            tire_per_hour: require(tire_per_hour, "rules.living.tire_per_hour")?,
            rest_per_hour: require(rest_per_hour, "rules.living.rest_per_hour")?,
            hypothermia_below_centi_c: require(
                hypothermia_below,
                "rules.living.hypothermia_below_centi_c",
            )?,
            cold_harm_per_degree_hour: require(
                cold_harm,
                "rules.living.cold_harm_per_degree_hour",
            )?,
            safe_fall_cm: require(safe_fall, "rules.living.safe_fall_cm")?,
            fall_harm_per_metre: require(fall_harm, "rules.living.fall_harm_per_metre")?,
            heal_per_hour: require(heal_per_hour, "rules.living.heal_per_hour")?,
            dependence_fade_per_day: require(
                dependence_fade,
                "rules.living.dependence_fade_per_day",
            )?,
            hunger_per_hour: require(hunger_per_hour, "rules.living.hunger_per_hour")?,
            satiety_reserve: require(satiety_reserve, "rules.living.satiety_reserve")?,
            starving_above: require(starving_above, "rules.living.starving_above")?,
            starving_harm_per_hour: require(starving_harm, "rules.living.starving_harm_per_hour")?,
            strength: default_strength,
            burn_harm_per_hour: require(burn_harm, "rules.living.burn_harm_per_hour")?,
            burns_above: require(burns_above, "rules.living.burns_above")?,
            smoke_harm_per_hour: require(smoke_harm, "rules.living.smoke_harm_per_hour")?,
            chill_wind_cm_s: require(chill_wind, "rules.living.chill_wind_cm_s")?,
            wet_chill_percent: require(wet_chill, "rules.living.wet_chill_percent")?,
        }),
    };

    // A section left out is what it governs left out; one begun must be whole.
    let mut table = |name: &'static str| tables.remove(name);
    let memory_rules = table(MemoryRules::SECTION)
        .map(MemoryRules::from_table)
        .transpose()?;
    let tale_rules = table(TaleRules::SECTION)
        .map(TaleRules::from_table)
        .transpose()?;
    let promise_rules = table(PromiseRules::SECTION)
        .map(PromiseRules::from_table)
        .transpose()?;
    let rivalry_rules = table(RivalryRules::SECTION)
        .map(RivalryRules::from_table)
        .transpose()?;
    let quarrel_rules = table(QuarrelRules::SECTION)
        .map(QuarrelRules::from_table)
        .transpose()?;
    let head_rules = table(HeadRules::SECTION)
        .map(HeadRules::from_table)
        .transpose()?;
    let power_rules = table(minds::politics::PowerRules::SECTION)
        .map(minds::politics::PowerRules::from_table)
        .transpose()?;
    let mut government: Vec<(u64, [i64; 3])> = Vec::new();
    for (town, name, line) in governed {
        let Some((_, how)) = governments.iter().find(|(known, _)| *known == name) else {
            return Err(ParseError::at(
                line,
                format!("no government named {name:?}"),
            ));
        };
        government.push((town, *how));
    }
    let stranger_rules = table(StrangerRules::SECTION)
        .map(StrangerRules::from_table)
        .transpose()?;
    let gathering_rules = table(society::gatherings::GatheringRules::SECTION)
        .map(society::gatherings::GatheringRules::from_table)
        .transpose()?;
    let guest_rules = table(minds::GuestRules::SECTION)
        .map(minds::GuestRules::from_table)
        .transpose()?;
    let exile_rules = table(ExileRules::SECTION)
        .map(ExileRules::from_table)
        .transpose()?;
    let scheme_rules = table(SchemeRules::SECTION)
        .map(SchemeRules::from_table)
        .transpose()?;
    let mood_rules = table(living::mood::MoodRules::SECTION)
        .map(living::mood::MoodRules::from_table)
        .transpose()?;
    let slight_rules = table(living::feelings::SlightRules::SECTION)
        .map(living::feelings::SlightRules::from_table)
        .transpose()?;
    let seeming_rules = table(information::seeming::SeemingRules::SECTION)
        .map(information::seeming::SeemingRules::from_table)
        .transpose()?;
    let spirit_rules = table(minds::SpiritRules::SECTION)
        .map(minds::SpiritRules::from_table)
        .transpose()?;
    let mourning_rules = table(minds::MourningRules::SECTION)
        .map(minds::MourningRules::from_table)
        .transpose()?;
    let comfort_rules = table(minds::ComfortRules::SECTION)
        .map(minds::ComfortRules::from_table)
        .transpose()?;
    let pride_rules = table(minds::PrideRules::SECTION)
        .map(minds::PrideRules::from_table)
        .transpose()?;
    let opinion_rules = table(information::opinions::OpinionRules::SECTION)
        .map(information::opinions::OpinionRules::from_table)
        .transpose()?;
    let shame_rules = table(living::feelings::ShameRules::SECTION)
        .map(living::feelings::ShameRules::from_table)
        .transpose()?;
    let betrayal_rules = table(living::feelings::BetrayalRules::SECTION)
        .map(living::feelings::BetrayalRules::from_table)
        .transpose()?;
    let esteem_rules = table(minds::EsteemRules::SECTION)
        .map(minds::EsteemRules::from_table)
        .transpose()?;
    let disgrace_rules = table(minds::DisgraceRules::SECTION)
        .map(minds::DisgraceRules::from_table)
        .transpose()?;
    let secret_rules = table(minds::SecretRules::SECTION)
        .map(minds::SecretRules::from_table)
        .transpose()?;
    let courting_rules = table(minds::CourtingRules::SECTION)
        .map(minds::CourtingRules::from_table)
        .transpose()?;
    let nursed_rules = table(living::feelings::NursedRules::SECTION)
        .map(living::feelings::NursedRules::from_table)
        .transpose()?;
    let return_rules = table(minds::ReturnRules::SECTION)
        .map(minds::ReturnRules::from_table)
        .transpose()?;
    let name_rules = table(culture::names::NameRules::SECTION)
        .map(culture::names::NameRules::from_table)
        .transpose()?;
    let renown_rules = table(information::opinions::RenownRules::SECTION)
        .map(information::opinions::RenownRules::from_table)
        .transpose()?;
    let watched_rules = table(minds::WatchedRules::SECTION)
        .map(minds::WatchedRules::from_table)
        .transpose()?;
    let passing_rules = table(culture::passing::PassingRules::SECTION)
        .map(culture::passing::PassingRules::from_table)
        .transpose()?;
    let shock_rules = table(living::feelings::ShockRules::SECTION)
        .map(living::feelings::ShockRules::from_table)
        .transpose()?;
    let heartbreak_rules = table(living::feelings::HeartbreakRules::SECTION)
        .map(living::feelings::HeartbreakRules::from_table)
        .transpose()?;
    for ((mind, words), line) in characters.iter().zip(character_lines) {
        let has = take_on(&traits, words).map_err(|why| ParseError::at(line, why))?;
        for (dial, by) in has {
            let (of, code) = match dial >= OF_STYLE {
                true => (&mut style, dial - OF_STYLE),
                false => (&mut motives, dial),
            };
            if !of.iter().any(|(who, _)| who == mind) {
                of.push((*mind, Vec::new()));
            }
            let own = of.iter_mut().find(|(who, _)| who == mind);
            let own = &mut own.expect("just put there").1;
            match own.iter_mut().find(|(c, _)| *c == code) {
                Some((_, held)) => *held = (*held + by).clamp(0, 100),
                None => own.push((code, (minds::schema::ORDINARY + by).clamp(0, 100))),
            }
        }
    }
    let nature_rules = table(minds::NatureRules::SECTION)
        .map(minds::NatureRules::from_table)
        .transpose()?;
    let character_rules = table(minds::CharacterRules::SECTION)
        .map(minds::CharacterRules::from_table)
        .transpose()?;
    let ambition_rules = table(minds::AmbitionRules::SECTION)
        .map(minds::AmbitionRules::from_table)
        .transpose()?;
    let sickness_rules = table(living::illness::SicknessRules::SECTION)
        .map(living::illness::SicknessRules::from_table)
        .transpose()?;
    let injury_rules = table(living::vigour::InjuryRules::SECTION)
        .map(living::vigour::InjuryRules::from_table)
        .transpose()?;
    let nursing_rules = table(minds::NursingRules::SECTION)
        .map(minds::NursingRules::from_table)
        .transpose()?;
    let age_rules = table(living::ages::AgeRules::SECTION)
        .map(living::ages::AgeRules::from_table)
        .transpose()?;
    let family_rules = table(living::birth::FamilyRules::SECTION)
        .map(living::birth::FamilyRules::from_table)
        .transpose()?;
    let kinship_rules = table(information::systems::KinshipRules::SECTION)
        .map(information::systems::KinshipRules::from_table)
        .transpose()?;
    let rearing_rules = table(minds::RearingRules::SECTION)
        .map(minds::RearingRules::from_table)
        .transpose()?;
    let impression_rules = table(information::impressions::ImpressionRules::SECTION)
        .map(information::impressions::ImpressionRules::from_table)
        .transpose()?;
    let affinity_rules = table(information::systems::AffinityRules::SECTION)
        .map(information::systems::AffinityRules::from_table)
        .transpose()?;
    let fear_rules = table(FearRules::SECTION)
        .map(FearRules::from_table)
        .transpose()?;
    let blow_rules = table(BlowRules::SECTION)
        .map(BlowRules::from_table)
        .transpose()?;
    let norms = table(Norms::SECTION).map(Norms::from_table).transpose()?;
    let feeling_rules = table(FeelingRules::SECTION)
        .map(FeelingRules::from_table)
        .transpose()?;
    let talk_rules = table(TalkRules::SECTION)
        .map(TalkRules::from_table)
        .transpose()?;
    let company_rules = table(CompanyRules::SECTION)
        .map(CompanyRules::from_table)
        .transpose()?;
    let speech_rules = table(SpeechRules::SECTION)
        .map(SpeechRules::from_table)
        .transpose()?;
    let regard_rules = table(RegardRules::SECTION)
        .map(RegardRules::from_table)
        .transpose()?;
    let bidding_rules = table(BiddingRules::SECTION)
        .map(BiddingRules::from_table)
        .transpose()?;
    let trade_rules = table(TradeRules::SECTION)
        .map(TradeRules::from_table)
        .transpose()?;
    let post_rules = table(PostRules::SECTION)
        .map(PostRules::from_table)
        .transpose()?;
    let clothes_rules = table(ClothesRules::SECTION)
        .map(ClothesRules::from_table)
        .transpose()?;
    let judgement_rules = table(JudgementRules::SECTION)
        .map(JudgementRules::from_table)
        .transpose()?;
    let judge_rules = table(JudgeRules::SECTION)
        .map(JudgeRules::from_table)
        .transpose()?;
    let purpose_rules = table(PurposeRules::SECTION)
        .map(PurposeRules::from_table)
        .transpose()?;
    let safety_rules = table(SafetyRules::SECTION)
        .map(SafetyRules::from_table)
        .transpose()?;

    Ok(WorldPackage {
        manifest,
        clock,
        physical_rules,
        living_rules,
        information_rules,
        memory_rules,
        safety_rules,
        purpose_rules,
        judge_rules,
        judgement_rules,
        clothes_rules,
        post_rules,
        trade_rules,
        bidding_rules,
        regard_rules,
        speech_rules,
        company_rules,
        talk_rules,
        feeling_rules,
        norms,
        blow_rules,
        tale_rules,
        fear_rules,
        affinity_rules,
        impression_rules,
        rearing_rules,
        kinship_rules,
        family_rules,
        age_rules,
        nursing_rules,
        injury_rules,
        sickness_rules,
        ambition_rules,
        character_rules,
        nature_rules,
        traits,
        characters,
        heartbreak_rules,
        shock_rules,
        passing_rules,
        name_rules,
        nursed_rules,
        return_rules,
        renown_rules,
        watched_rules,
        courting_rules,
        secret_rules,
        disgrace_rules,
        esteem_rules,
        betrayal_rules,
        shame_rules,
        opinion_rules,
        pride_rules,
        comfort_rules,
        mourning_rules,
        spirit_rules,
        seeming_rules,
        slight_rules,
        mood_rules,
        promise_rules,
        rivalry_rules,
        quarrel_rules,
        head_rules,
        power_rules,
        stranger_rules,
        exile_rules,
        gathering_rules,
        guest_rules,
        scheme_rules,
        names: crate::names::Names::new(
            names,
            pieces,
            &name_lists[0],
            &name_lists[1],
            &residents.iter().map(|r| (r.id, r.home)).collect::<Vec<_>>(),
        ),
        minds_rules,
        society_rules,
        resources_rules,
        regions,
        organisms,
        containment,
        adjacency,
        exposure,
        positions,
        portals,
        portal_danger,
        materials,
        made_of,
        in_region,
        bodies,
        facing,
        motion,
        flags,
        portal_pairs,
        terrain,
        travel,
        places,
        senses,
        strength,
        ages,
        fires,
        storms,
        latitudes,
        humidities,
        ground_water,
        wear,
        ground,
        quarries,
        waters,
        drains,
        floods,
        knows,
        minds,
        temperament,
        kin,
        motives,
        style,
        need_kinds,
        deposits,
        stores,
        units,
        recipes,
        jobs,
        roles,
        owners,
        residents_rules: if has_residents_rules {
            Some(ResidentsRules {
                sleep_hours: require(r_sleep, "rules.residents.sleep_hours")?,
                work_hours: require(r_work, "rules.residents.work_hours")?,
                hungry_above: require(r_hungry, "rules.residents.hungry_above")?,
                meal_nutrition: require(r_meal, "rules.residents.meal_nutrition")?,
                meals_per_shift: require(r_meals_per_shift, "rules.residents.meals_per_shift")?,
                meal_minutes: require(r_meal_minutes, "rules.residents.meal_minutes")?,
                walk_speed_cm_s: require(r_walk, "rules.residents.walk_speed_cm_s")?,
                hours_spread_minutes: require(r_spread, "rules.residents.hours_spread_minutes")?,
                body: require(r_body, "rules.residents.body")?,
                sight_cm: require(r_sight, "rules.residents.sight_cm")?,
                meal_material: r_meal_material,
                pantry_body: r_pantry_body,
            })
        } else {
            None
        },
        residents,
        larders,
        pantries,
        residency,
        curiosity,
        likes,
        home,
        worth,
        purses,
        households,
        towns,
        governments,
        government,
        gatherings,
        customs,
        hunger,
        dependence,
        fatigue,
        routines,
    })
}

/// Parse a deposit: `made_of:M, size:XxYxZ, per_day:N, cap:N, stock:N, rate:N` (Amendments A-15,
/// A-49, A-50). Every field is required.
fn parse_deposit(id: u64, value: &str, line_no: usize) -> Result<DepositSpec, ParseError> {
    let (mut made_of, mut size, mut per_day, mut cap, mut stock) = (None, None, None, None, None);
    let mut extra = DepositSpec::default();
    for part in value.split(',') {
        let (k, v) = part
            .split_once(':')
            .ok_or_else(|| ParseError::at(line_no, format!("expected key:value, got {part:?}")))?;
        match k.trim() {
            "made_of" => made_of = Some(parse_num(v.trim(), line_no)?),
            "size" => {
                let dims = v
                    .trim()
                    .split('x')
                    .map(|n| parse_num(n, line_no))
                    .collect::<Result<Vec<i64>, _>>()?;
                let [x, y, z] = dims[..] else {
                    return Err(ParseError::at(line_no, "a size is XxYxZ"));
                };
                size = Some([x, y, z]);
            }
            "per_day" => per_day = Some(parse_num(v.trim(), line_no)?),
            "cap" => cap = Some(parse_num(v.trim(), line_no)?),
            "stock" => stock = Some(parse_num(v.trim(), line_no)?),
            // How it renews, how poor it is, and how hard it is to work (Amendment A-41).
            "renewal" => {
                extra.renewal = Some(match v.trim() {
                    "nonrenewable" => 1,
                    "renewable" => 2,
                    "threshold" => 3,
                    "flow" => 4,
                    other => {
                        return Err(ParseError::at(
                            line_no,
                            format!("a deposit renews as nonrenewable, renewable, threshold, or flow, not {other:?}"),
                        ))
                    }
                })
            }
            "floor" => extra.floor = Some(parse_num(v.trim(), line_no)?),
            // A node's rate an hour, and how many work it at once (Amendment A-49).
            "rate" => extra.rate = Some(parse_num(v.trim(), line_no)?),
            "slots" => extra.slots = Some(parse_num(v.trim(), line_no)?),
            "grows" => {
                let parts = v
                    .trim()
                    .split('/')
                    .map(|n| parse_num(n, line_no))
                    .collect::<Result<Vec<i64>, _>>()?;
                let [from, full, water] = parts[..] else {
                    return Err(ParseError::at(line_no, "grows is FROM/FULL/WATER"));
                };
                if full <= from {
                    return Err(ParseError::at(line_no, "it grows fully warmer than it begins"));
                }
                extra.grows = Some([from, full, water]);
            }
            other => {
                return Err(ParseError::at(
                    line_no,
                    format!("unknown deposit field {other:?}"),
                ))
            }
        }
    }
    let missing = |name: &str| ParseError::at(line_no, format!("deposit {id} lacks {name}"));
    // What is taken as it is, is a store (Amendment A-50).
    if extra.rate.is_none() {
        return Err(missing(
            "rate (a deposit is a node; what is taken as it is goes under [stores])",
        ));
    }
    Ok(DepositSpec {
        id,
        made_of: made_of.ok_or_else(|| missing("made_of"))?,
        size: size.ok_or_else(|| missing("size"))?,
        per_day: per_day.ok_or_else(|| missing("per_day"))?,
        cap: cap.ok_or_else(|| missing("cap"))?,
        stock: stock.ok_or_else(|| missing("stock"))?,
        ..extra
    })
}

/// Parse a recipe: `needs:MxN MxN, makes:M, size:XxYxZ, at:E, takes:S` (Amendment A-17) — so
/// many things of each material, the product's material and size, the workplace, and the
/// seconds in the making. Every field is required.
fn parse_recipe(id: u64, value: &str, line_no: usize) -> Result<RecipeSpec, ParseError> {
    let (mut needs, mut makes, mut size, mut at, mut takes) = (None, None, None, None, None);
    let (mut heat, mut power, mut wind, mut tool, mut count) = (false, None, None, None, None);
    let pair = |s: &str| -> Result<(i64, i64), ParseError> {
        let (a, b) = s
            .split_once('x')
            .ok_or_else(|| ParseError::at(line_no, format!("expected MxN, got {s:?}")))?;
        Ok((parse_num(a, line_no)?, parse_num(b, line_no)?))
    };
    for part in value.split(',') {
        let (k, v) = part
            .split_once(':')
            .ok_or_else(|| ParseError::at(line_no, format!("expected key:value, got {part:?}")))?;
        match k.trim() {
            "needs" => {
                let mut list = Vec::new();
                for item in v.split_whitespace() {
                    let (material, count) = pair(item)?;
                    if material < 0 || count <= 0 {
                        return Err(ParseError::at(line_no, "a recipe needs some of a material"));
                    }
                    list.push((material as u64, count));
                }
                needs = Some(list);
            }
            "makes" => makes = Some(parse_num(v.trim(), line_no)?),
            "size" => {
                let dims = v
                    .trim()
                    .split('x')
                    .map(|n| parse_num(n, line_no))
                    .collect::<Result<Vec<i64>, _>>()?;
                let [x, y, z] = dims[..] else {
                    return Err(ParseError::at(line_no, "a size is XxYxZ"));
                };
                size = Some([x, y, z]);
            }
            "at" => at = Some(parse_num(v.trim(), line_no)?),
            "takes" => takes = Some(parse_num(v.trim(), line_no)?),
            // What else the making needs, and how many it makes (Amendment A-43).
            "heat" => heat = matches!(v.trim(), "yes" | "true"),
            "power" => power = Some(parse_num(v.trim(), line_no)?),
            "wind" => wind = Some(parse_num(v.trim(), line_no)?),
            "tool" => tool = Some(parse_num(v.trim(), line_no)?),
            "count" => count = Some(parse_num(v.trim(), line_no)?),
            other => {
                return Err(ParseError::at(
                    line_no,
                    format!("unknown recipe field {other:?}"),
                ))
            }
        }
    }
    let missing = |name: &str| ParseError::at(line_no, format!("recipe {id} lacks {name}"));
    Ok(RecipeSpec {
        id,
        needs: needs.ok_or_else(|| missing("needs"))?,
        makes: makes.ok_or_else(|| missing("makes"))?,
        size: size.ok_or_else(|| missing("size"))?,
        at: at.ok_or_else(|| missing("at"))?,
        takes_seconds: takes.ok_or_else(|| missing("takes"))?,
        heat,
        power,
        wind,
        tool,
        count,
    })
}

/// Parse a job: `carry:M, from:E, to:P, keep:N, hours:A-B` or `make:R, to:P, keep:N, hours:A-B`
/// (Amendment A-18). The mechanism is the engine's closed set; every field it needs is required.
fn parse_job(id: u64, value: &str, line_no: usize) -> Result<JobSpec, ParseError> {
    let (mut carry, mut make, mut from, mut to, mut keep, mut hours) =
        (None, None, None, None, None, None);
    for part in value.split(',') {
        let (k, v) = part
            .split_once(':')
            .ok_or_else(|| ParseError::at(line_no, format!("expected key:value, got {part:?}")))?;
        let v = v.trim();
        match k.trim() {
            "carry" => carry = Some(parse_num(v, line_no)?),
            "make" => make = Some(parse_num(v, line_no)?),
            "from" => from = Some(parse_num(v, line_no)?),
            "to" => to = Some(parse_num(v, line_no)?),
            "keep" => keep = Some(parse_num(v, line_no)?),
            "hours" => hours = Some(parse_hours(v, line_no)?),
            other => {
                return Err(ParseError::at(
                    line_no,
                    format!("unknown job field {other:?}"),
                ))
            }
        }
    }
    let missing = |name: &str| ParseError::at(line_no, format!("job {id} lacks {name}"));
    let work = match (carry, make) {
        (Some(material), None) => JobWork::Carry {
            material,
            from: from.ok_or_else(|| missing("from"))?,
        },
        (None, Some(recipe)) => JobWork::Make { recipe },
        _ => {
            return Err(ParseError::at(
                line_no,
                format!("job {id} must either carry or make"),
            ))
        }
    };
    Ok(JobSpec {
        id,
        work,
        to: to.ok_or_else(|| missing("to"))?,
        keep: keep.ok_or_else(|| missing("keep"))?,
        hours: hours.ok_or_else(|| missing("hours"))?,
    })
}

/// Parse a resident (Amendment A-23): `home:H[, work:W][, hunger:N]`.
fn parse_resident(id: u64, value: &str, line_no: usize) -> Result<ResidentSpec, ParseError> {
    let (mut home, mut work, mut hunger) = (None, None, 0);
    for part in value.split(',') {
        let (k, v) = part
            .split_once(':')
            .ok_or_else(|| ParseError::at(line_no, format!("expected key:value, got {part:?}")))?;
        match k.trim() {
            "home" => home = Some(parse_num(v, line_no)?),
            "work" => work = Some(parse_num(v, line_no)?),
            "hunger" => hunger = parse_num(v, line_no)?,
            other => {
                return Err(ParseError::at(
                    line_no,
                    format!("unknown resident field {other:?}"),
                ))
            }
        }
    }
    Ok(ResidentSpec {
        id,
        home: home.ok_or_else(|| ParseError::at(line_no, format!("resident {id} lacks home")))?,
        work,
        hunger,
    })
}

/// Parse a kind of need: `arises:bond|dependence, met_by:presence|dose, rise:N, ease:N, harm:N`
/// (Amendment A-11). Every field is required; the mechanisms are the engine's closed set.
fn parse_need_kind(id: u64, value: &str, line_no: usize) -> Result<NeedKindSpec, ParseError> {
    let (mut arises, mut met_by, mut rise, mut ease, mut harm) = (None, None, None, None, None);
    let mut above = None;
    for part in value.split(',') {
        let (k, v) = part
            .split_once(':')
            .ok_or_else(|| ParseError::at(line_no, format!("expected key:value, got {part:?}")))?;
        match (k.trim(), v.trim()) {
            ("arises", "bond") => arises = Some(1),
            ("arises", "dependence") => arises = Some(2),
            ("met_by", "presence") => met_by = Some(1),
            ("met_by", "dose") => met_by = Some(2),
            ("rise", n) => rise = Some(parse_num(n, line_no)?),
            ("ease", n) => ease = Some(parse_num(n, line_no)?),
            ("harm", n) => harm = Some(parse_num(n, line_no)?),
            ("above", n) => above = Some(parse_num(n, line_no)?),
            (k, v) => {
                return Err(ParseError::at(
                    line_no,
                    format!("unknown need-kind field {k}:{v}"),
                ))
            }
        }
    }
    let field = |v: Option<i64>, name: &str| {
        v.ok_or_else(|| ParseError::at(line_no, format!("need kind {id} lacks {name}")))
    };
    let arises = field(arises, "arises")?;
    // A kind that arises from dependence must say past what dependence it arises.
    let above = if arises == 2 {
        field(above, "above")?
    } else {
        above.unwrap_or(0)
    };
    Ok(NeedKindSpec {
        id,
        above,
        arises,
        met_by: field(met_by, "met_by")?,
        rise: field(rise, "rise")?,
        ease: field(ease, "ease")?,
        harm: field(harm, "harm")?,
    })
}

/// Parse exactly `N` comma-separated integers, naming the expected shape in any error.
fn parse_ints<const N: usize>(
    value: &str,
    line_no: usize,
    shape: &str,
) -> Result<[i64; N], ParseError> {
    let parts: Vec<&str> = value.split(',').collect();
    if parts.len() != N {
        return Err(ParseError::at(line_no, format!("expected `{shape}`")));
    }
    let mut out = [0i64; N];
    for (slot, part) in out.iter_mut().zip(parts) {
        *slot = parse_num(part, line_no)?;
    }
    Ok(out)
}

/// Parse a compass bearing in degrees — a whole number or up to two decimal places, possibly
/// negative (`90`, `22.5`, `-45`) — into hundredths of a degree.
fn parse_degrees(value: &str, line_no: usize) -> Result<i64, ParseError> {
    let v = value.trim();
    let bad = || {
        ParseError::at(
            line_no,
            format!("expected degrees like 90 or 22.5, got {v:?}"),
        )
    };
    let (negative, digits) = match v.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, v),
    };
    // A decimal point must have digits after it: "1." is a typo, not a bearing.
    let (whole, frac) = match digits.split_once('.') {
        Some((_, "")) => return Err(bad()),
        Some((w, f)) => (w, f),
        None => (digits, ""),
    };
    if whole.is_empty() || frac.len() > 2 || !frac.chars().all(|c| c.is_ascii_digit()) {
        return Err(bad());
    }
    let whole: i64 = whole.parse().map_err(|_| bad())?;
    let frac: i64 = if frac.is_empty() {
        0
    } else {
        format!("{frac:0<2}").parse().map_err(|_| bad())?
    };
    let centi = whole
        .checked_mul(100)
        .and_then(|w| w.checked_add(frac))
        .ok_or_else(bad)?;
    Ok(if negative { -centi } else { centi })
}

/// Parse a material line's value: a comma-separated list of `property:value` pairs, e.g.
/// `density:700, hardness:3000, flammability:7000`. A material declares only the properties it
/// exposes (Vol. III Ch. 1 §1.9); an unknown property name is an error, never ignored.
fn parse_material_properties(
    value: &str,
    line_no: usize,
) -> Result<Vec<(MaterialProperty, i64)>, ParseError> {
    let mut out = Vec::new();
    for pair in value.split(',') {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        let colon = pair
            .find(':')
            .ok_or_else(|| ParseError::at(line_no, "expected `property:value`"))?;
        let name = pair[..colon].trim();
        let raw = pair[colon + 1..].trim();
        let property = match name {
            "density" => MaterialProperty::Density,
            "hardness" => MaterialProperty::Hardness,
            "thermal_capacity" => MaterialProperty::ThermalCapacity,
            "flammability" => MaterialProperty::Flammability,
            "conductivity" => MaterialProperty::Conductivity,
            "toxicity" => MaterialProperty::Toxicity,
            "edible" => MaterialProperty::Edible,
            "potency" => MaterialProperty::Potency,
            "habit" => MaterialProperty::Habit,
            "nutrition" => MaterialProperty::Nutrition,
            "tool" => MaterialProperty::ToolQuality,
            other => {
                return Err(ParseError::at(
                    line_no,
                    format!("unknown material property {other:?}"),
                ))
            }
        };
        out.push((property, parse_num(raw, line_no)?));
    }
    Ok(out)
}

fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(idx) => &line[..idx],
        None => line,
    }
}

fn split_kv(line: &str, line_no: usize) -> Result<(&str, &str), ParseError> {
    let idx = line
        .find('=')
        .ok_or_else(|| ParseError::at(line_no, "expected `key = value`"))?;
    let key = line[..idx].trim();
    let value = line[idx + 1..].trim();
    if key.is_empty() {
        return Err(ParseError::at(line_no, "empty key"));
    }
    Ok((key, value))
}

/// Parse `temperature` or `temperature, elevation` for a region line.
fn parse_region_values(value: &str, line_no: usize) -> Result<(i64, Option<i64>), ParseError> {
    let mut parts = value.split(',');
    let temp = parse_num(
        parts
            .next()
            .ok_or_else(|| ParseError::at(line_no, "expected a temperature"))?,
        line_no,
    )?;
    let elevation = match parts.next() {
        Some(e) => Some(parse_num(e, line_no)?),
        None => None,
    };
    if parts.next().is_some() {
        return Err(ParseError::at(
            line_no,
            "expected `temperature` or `temperature, elevation`",
        ));
    }
    Ok((temp, elevation))
}

/// Parse `x, y` or `x, y, z` for a position line (z optional).
fn parse_position_values(
    value: &str,
    line_no: usize,
) -> Result<(i64, i64, Option<i64>), ParseError> {
    let mut parts = value.split(',');
    let x = parse_num(
        parts
            .next()
            .ok_or_else(|| ParseError::at(line_no, "expected `x, y[, z]`"))?,
        line_no,
    )?;
    let y = parse_num(
        parts
            .next()
            .ok_or_else(|| ParseError::at(line_no, "expected `x, y[, z]`"))?,
        line_no,
    )?;
    let z = match parts.next() {
        Some(zs) => Some(parse_num(zs, line_no)?),
        None => None,
    };
    if parts.next().is_some() {
        return Err(ParseError::at(line_no, "expected `x, y` or `x, y, z`"));
    }
    Ok((x, y, z))
}

/// Parse `host, dest, x, y` or `host, dest, x, y, z` for a portal line (z optional).
fn parse_portal_values(
    value: &str,
    line_no: usize,
) -> Result<(u64, u64, i64, i64, Option<i64>), ParseError> {
    let mut parts = value.split(',');
    let mut next = |what: &str| -> Result<&str, ParseError> {
        parts.next().ok_or_else(|| {
            ParseError::at(
                line_no,
                format!("expected `host, dest, x, y[, z]` ({what})"),
            )
        })
    };
    let host: u64 = parse_num(next("host")?, line_no)?;
    let dest: u64 = parse_num(next("dest")?, line_no)?;
    let x: i64 = parse_num(next("x")?, line_no)?;
    let y: i64 = parse_num(next("y")?, line_no)?;
    let z = match parts.next() {
        Some(zs) => Some(parse_num(zs, line_no)?),
        None => None,
    };
    if parts.next().is_some() {
        return Err(ParseError::at(
            line_no,
            "expected `host, dest, x, y` or `host, dest, x, y, z`",
        ));
    }
    Ok((host, dest, x, y, z))
}

/// Parse a `"a, b"` pair of numbers (used for `organism_id = region_id, body_heat`).
fn split_pair(value: &str, line_no: usize) -> Result<(u64, i64), ParseError> {
    let mut parts = value.split(',');
    let a = parts
        .next()
        .ok_or_else(|| ParseError::at(line_no, "expected `region_id, body_heat`"))?;
    let b = parts
        .next()
        .ok_or_else(|| ParseError::at(line_no, "expected `region_id, body_heat`"))?;
    if parts.next().is_some() {
        return Err(ParseError::at(
            line_no,
            "expected exactly `region_id, body_heat`",
        ));
    }
    Ok((parse_num(a, line_no)?, parse_num(b, line_no)?))
}

fn parse_num<T: FromStr>(value: &str, line_no: usize) -> Result<T, ParseError> {
    value
        .trim()
        .parse()
        .map_err(|_| ParseError::at(line_no, format!("expected a number, got {value:?}")))
}

/// Parse hours of the day `FROM-TO`, each a whole hour 0–24; the window wraps past midnight when
/// `FROM > TO`.
fn parse_hours(value: &str, line_no: usize) -> Result<(i64, i64), ParseError> {
    let (a, b) = value
        .trim()
        .split_once('-')
        .ok_or_else(|| ParseError::at(line_no, "hours are FROM-TO"))?;
    let (a, b): (i64, i64) = (parse_num(a, line_no)?, parse_num(b, line_no)?);
    if !(0..=24).contains(&a) || !(0..=24).contains(&b) {
        return Err(ParseError::at(line_no, "hours lie within a day"));
    }
    Ok((a, b))
}

fn require<T>(opt: Option<T>, what: &str) -> Result<T, ParseError> {
    opt.ok_or_else(|| ParseError::at(0, format!("missing required field {what}")))
}

#[cfg(test)]
mod tests {
    use super::parse_world;
    use crate::model::{Flag, MaterialProperty};

    const HEADER: &str = "\
[manifest]
id = world.test
version = 0.1.0
engine = >=0.0, <1.0
domains = physical
[clock]
tick_seconds = 3600
day_seconds = 86400
[rules.physical]
environment_step_seconds = 3600
diurnal_amplitude_centi_c = 400
temperature_variability_centi_c = 300
weather_persistence_seconds = 21600
illumination_peak = 10000
humidity_baseline = 5500
humidity_variability = 800
pressure_sea_level = 10130
pressure_elevation_factor = 1
pressure_variability = 60
wind_per_decapascal = 1
fall_danger_per_meter = 1500
thermal_mass_reference = 1000
gravity_cm_s2 = 981
step_height_cm = 40
max_slope_percent = 100
clamber_slope_percent = 200
clamber_speed_percent = 20
nav_cell_cm = 50
reach_cm = 75
indoor_coupling_seconds = 14400
sight_step_seconds = 1
sight_min_illumination = 50
carry_limit_kg = 25
hand_strike_percent = 50
tool_strike_percent_per_kg = 50
strike_scale = 300
wreckage_height_cm = 20
mend_scale = 300
fire_step_seconds = 10
fire_grow_per_hour = 20000
burn_per_hour = 30000
fire_reach_cm = 300
ignition_heat = 3000
ignite_intensity = 2000
rain_above = 9000
douse_per_hour = 40000
wall_thickness_cm = 20
fire_warmth_per_hour = 2000
smoke_per_hour = 40000
smoke_clear_per_hour = 5000
fire_fan_wind_cm_s = 1000
wind_force_divisor = 3200
wind_damage_scale = 16
wind_hold_per_kg = 100
wind_carry_cm_per_hour = 20000
gale_below = 400
gale_per_decapascal = 50
year_days = 0
start_day = 0
latitude_centi_deg = 0
axial_tilt_centi_deg = 0
seasonal_amplitude_centi_c = 0
seasonal_lag_days = 0
lunar_month_seconds = 0
moon_phase_at_start = 0
moonlight_peak = 0
cloud_above = 7000
cloud_shade = 7500
cloud_damp = 6000
rain_per_hour = 1000
snow_below_centi_c = 100
fog_above = 9500
fog_wind_below_cm_s = 300
humidity_per_degree = 400
diurnal_coldest_seconds = 0
diurnal_warmest_seconds = 43200
climate_mixing_seconds = 0
front_distance_cm = 0
opening_air_speed_cm_s = 5
draught_percent = 1000
open_air_height_cm = 1000
soak_per_mm = 300
ground_drying_per_hour = 30
snow_melt_mm_per_degree_hour = 5
wetting_per_hour = 20000
drying_per_hour = 1500
dry_by_heat_per_hour = 20000
tide_amplitude_cm = 0
tidal_period_seconds = 0
ice_mm_per_degree_hour = 2
wade_depth_cm = 50
ice_bears_mm = 80
bare_hand_hardness = 1000
pit_half_width_cm = 100
tool_wear = 0
hand_tool_quality = 50
go_seconds = 5
[regions]
1 = 1500
";

    #[test]
    fn materials_and_composition_parse() {
        let text = format!(
            "{HEADER}\
[materials]
700 = density:700, hardness:3000, flammability:7000
[made_of]
1 = 700
"
        );
        let pkg = parse_world(&text).expect("parses");
        assert_eq!(pkg.materials.len(), 1);
        assert_eq!(pkg.materials[0].id, 700);
        assert_eq!(
            pkg.materials[0].properties,
            vec![
                (MaterialProperty::Density, 700),
                (MaterialProperty::Hardness, 3000),
                (MaterialProperty::Flammability, 7000),
            ]
        );
        assert_eq!(pkg.made_of.len(), 1);
        assert_eq!(pkg.made_of[0].object_id, 1);
        assert_eq!(pkg.made_of[0].material_id, 700);
    }

    #[test]
    fn a_recipe_parses_what_it_needs_makes_where_and_how_long() {
        let text = format!(
            "{HEADER}\
[recipes]
950 = needs:704x2 706x1, makes:707, size:10x10x5, at:122, takes:3600   # a pie
"
        );
        let pkg = parse_world(&text).expect("parses");
        let r = &pkg.recipes[0];
        assert_eq!(r.id, 950);
        assert_eq!(r.needs, vec![(704, 2), (706, 1)]);
        assert_eq!(
            (r.makes, r.size, r.at, r.takes_seconds),
            (707, [10, 10, 5], 122, 3600)
        );
    }

    #[test]
    fn a_recipe_without_a_workplace_is_refused() {
        let text = format!(
            "{HEADER}\
[recipes]
950 = needs:704x2, makes:707, size:10x10x5, takes:3600
"
        );
        let err = parse_world(&text).expect_err("no workplace");
        assert!(err.reason.contains("lacks at"), "got: {}", err.reason);
    }

    #[test]
    fn wants_parse_likes_homes_owners_and_curiosity() {
        let text = format!(
            "{HEADER}\
[owners]
121 = 2002
[curiosity]
2011 = 100
[likes]
2005 = 701:150, 702:20
[home]
2005 = 104
"
        );
        let pkg = parse_world(&text).expect("parses");
        assert_eq!(pkg.owners, vec![(121, 2002)]);
        assert_eq!(pkg.curiosity, vec![(2011, 100)]);
        assert_eq!(pkg.likes, vec![(2005, 701, 150), (2005, 702, 20)]);
        assert_eq!(pkg.home, vec![(2005, 104)]);
    }

    #[test]
    fn region_memberships_parse_one_link_per_region() {
        let text = format!(
            "{HEADER}\
[in_region]
3 = 900, 901     # the farmhouse lies in a climate zone and a watershed
4 = 902
"
        );
        let pkg = parse_world(&text).expect("parses");
        let links: Vec<(u64, u64)> = pkg
            .in_region
            .iter()
            .map(|m| (m.location_id, m.region_id))
            .collect();
        assert_eq!(links, vec![(3, 900), (3, 901), (4, 902)]);
    }

    #[test]
    fn a_location_cannot_be_its_own_region() {
        let text = format!(
            "{HEADER}\
[in_region]
5 = 900, 5
"
        );
        let err = parse_world(&text).expect_err("must reject self-membership");
        assert!(
            err.reason.contains("region of itself"),
            "got: {}",
            err.reason
        );
    }

    #[test]
    fn an_unknown_material_property_is_rejected() {
        // No silent defaults: a property the engine does not model is an error, not ignored
        // (Vol. IV Ch. 2, missing/unknown is failure).
        let text = format!(
            "{HEADER}\
[materials]
700 = density:700, sparkliness:9000
"
        );
        let err = parse_world(&text).expect_err("must reject unknown property");
        assert!(
            err.reason.contains("sparkliness"),
            "error should name the offending property, got: {}",
            err.reason
        );
    }

    #[test]
    fn the_clock_takes_seconds_or_milliseconds_but_not_both() {
        let tenth = HEADER.replace("tick_seconds = 3600", "tick_ms = 100");
        assert_eq!(parse_world(&tenth).expect("parses").clock.tick_ms, 100);
        assert_eq!(parse_world(HEADER).unwrap().clock.tick_ms, 3_600_000);
        let both = HEADER.replace("tick_seconds = 3600", "tick_seconds = 3600\ntick_ms = 100");
        assert!(parse_world(&both).is_err(), "two tick lengths is ambiguous");
        let zero = HEADER.replace("tick_seconds = 3600", "tick_seconds = 0");
        assert!(parse_world(&zero).is_err(), "time must pass");
        let none = HEADER.replace("tick_seconds = 3600\n", "");
        let err = parse_world(&none).expect_err("no default tick length");
        assert!(
            err.reason.contains("clock.tick_seconds"),
            "got {}",
            err.reason
        );
    }

    #[test]
    fn bodies_facing_and_motion_parse() {
        let text = format!(
            "{HEADER}\
[bodies]
10 = 25, 15, 175      # a person: 50 cm wide, 30 cm deep, 1.75 m tall
[facing]
10 = 90
11 = 22.5
12 = -45
[motion]
10 = 1000, 0, 0, 30
"
        );
        let pkg = parse_world(&text).expect("parses");
        assert_eq!(
            pkg.bodies,
            vec![crate::model::BodySpec {
                entity_id: 10,
                half_width: 25,
                half_depth: 15,
                height: 175
            }]
        );
        let headings: Vec<i64> = pkg.facing.iter().map(|f| f.heading).collect();
        assert_eq!(headings, vec![9_000, 2_250, -4_500]);
        assert_eq!(pkg.motion[0].target, [1000, 0, 0]);
        assert_eq!(pkg.motion[0].seconds, 30);
        for bad in ["10 = 1.234", "10 = east", "10 = 1."] {
            let t = format!("{HEADER}[facing]\n{bad}\n");
            assert!(parse_world(&t).is_err(), "{bad} must be rejected");
        }
        let neg = format!("{HEADER}[bodies]\n10 = -1, 1, 1\n");
        assert!(parse_world(&neg).is_err(), "negative size");
    }

    #[test]
    fn constraints_terrain_and_travel_parse() {
        let text = format!(
            "{HEADER}\
[flags]
5 = enclosed
30 = solid, opaque
1000 = closed, opaque
10 = mobile
[portal_pairs]
1000 = 1001
[terrain]
1 = 500, 3, 0 10 20  5 15 25
[travel]
10 = 2, 140
"
        );
        let pkg = parse_world(&text).expect("parses");
        assert_eq!(pkg.flags.len(), 4);
        assert_eq!(pkg.flags[1].flags, vec![Flag::Solid, Flag::Opaque]);
        assert_eq!(pkg.portal_pairs, vec![(1000, 1001)]);
        assert_eq!(pkg.terrain[0].heights, vec![0, 10, 20, 5, 15, 25]);
        assert_eq!(pkg.terrain[0].columns, 3);
        assert_eq!(pkg.travel[0].target, 2);
        let ragged = format!("{HEADER}[terrain]\n1 = 500, 3, 0 10 20 5\n");
        assert!(parse_world(&ragged).is_err(), "rows must be whole");
        let unknown = format!("{HEADER}[flags]\n1 = sticky\n");
        assert!(parse_world(&unknown).is_err());
    }
}
