//! The tools (engine `tools` module) and `readDrg`.

use ballistic_calculator as bc;
use ballistic_calculator::tools::{
    ballistic_coefficient_converter, barrel_twist, hit_probability, moving_target_lead,
    point_blank_range, radar_drag_table_factory,
};
use gehtsoft_measurements::{Measurement, VelocityUnit};
use serde::{Deserialize, Serialize};
#[cfg(feature = "js")]
use tsify::{Ts, Tsify};
#[cfg(feature = "js")]
use wasm_bindgen::prelude::*;

use crate::error::FacadeError;
#[cfg(feature = "js")]
use crate::error::{from_serde, internal};
use crate::input::{
    AmmunitionInput, AtmosphereInput, CalculatorOptions, DragTableInput, RifleInput, ShotInput,
    WindInput, atmosphere_opt,
};
#[cfg(feature = "js")]
use crate::measurement::string_argument;
use crate::measurement::{parse, parse_opt, text};
use crate::output::DrgDragTable;
use crate::trajectory::Setup;

// ---------------------------------------------------------------------------------------------
// convertBallisticCoefficient

/// The input of `convertBallisticCoefficient`: give exactly one of `referenceVelocity` and
/// `referenceMach`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ConvertBallisticCoefficientInput {
    /// The coefficient to convert, e.g. `"0.325G7"` (a coefficient, not a form factor, of a
    /// standard table).
    #[cfg_attr(feature = "js", tsify(type = "BallisticCoefficientString"))]
    pub ballistic_coefficient: String,
    /// The standard table to convert to, e.g. `"G1"`.
    #[cfg_attr(feature = "js", tsify(type = "DragTableName"))]
    pub target_table: String,
    /// The velocity the conversion is exact at (the drag curves differ in shape); its Mach
    /// number is taken in `atmosphere`. A supersonic velocity of the intended range band works
    /// best.
    #[cfg_attr(feature = "js", tsify(optional, type = "VelocityString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_velocity: Option<String>,
    /// The Mach number the conversion is exact at, instead of `referenceVelocity`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_mach: Option<f64>,
    /// The atmosphere of `referenceVelocity`; omitted: the engine default.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
}

/// A ballistic coefficient: the result of `convertBallisticCoefficient`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct BallisticCoefficientResult {
    /// The text form, e.g. `"0.65G1"`.
    #[cfg_attr(feature = "js", tsify(type = "BallisticCoefficientString"))]
    pub ballistic_coefficient: String,
    /// The coefficient.
    pub value: f64,
    /// The drag table.
    #[cfg_attr(feature = "js", tsify(type = "DragTableName"))]
    pub table: String,
}

/// The pure part of `convertBallisticCoefficient`.
pub fn convert_bc(
    input: &ConvertBallisticCoefficientInput,
) -> Result<BallisticCoefficientResult, FacadeError> {
    let source = bc::BallisticCoefficient::parse(&input.ballistic_coefficient)
        .map_err(|e| FacadeError::engine_at(e, "ballisticCoefficient"))?;
    let target: bc::DragTableId = input
        .target_table
        .parse()
        .map_err(|e| FacadeError::engine_at(e, "targetTable"))?;
    let converted = match (&input.reference_velocity, input.reference_mach) {
        (Some(velocity), None) => {
            let velocity = parse(velocity, "referenceVelocity")?;
            let atmosphere = atmosphere_opt(input.atmosphere.as_ref(), "atmosphere")?;
            ballistic_coefficient_converter::convert_at_velocity(
                source,
                target,
                velocity,
                atmosphere.as_ref(),
            )?
        }
        (None, Some(mach)) => ballistic_coefficient_converter::convert(source, target, mach)?,
        _ => {
            return Err(FacadeError::invalid_input(
                "give exactly one of referenceVelocity and referenceMach",
            ));
        }
    };
    Ok(BallisticCoefficientResult {
        ballistic_coefficient: converted.to_string(),
        value: converted.value,
        table: converted.table.name().to_owned(),
    })
}

/// Converts a ballistic coefficient to another standard drag table at a reference velocity or
/// Mach number: `BC_target = BC_source · Cd_target(M) / Cd_source(M)`.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `INVALID_BALLISTIC_COEFFICIENT`, `UNKNOWN_DRAG_TABLE`, `INVALID_ARGUMENT` (a form factor, a
/// `GC` table, a non-positive reference).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = convertBallisticCoefficient)]
pub fn convert_ballistic_coefficient(
    input: Ts<ConvertBallisticCoefficientInput>,
) -> Result<Ts<BallisticCoefficientResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    convert_bc(&input)?.into_ts().map_err(internal)
}

// ---------------------------------------------------------------------------------------------
// barrel twist

/// The input of `barrelTwistStability`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct BarrelTwistStabilityInput {
    /// The projectile; the bullet diameter and length are required.
    pub ammunition: AmmunitionInput,
    /// The twist as a step (distance per turn), e.g. `"8in"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub rifling_step: String,
    /// The atmosphere of the temperature/pressure correction; omitted: none (ICAO standard).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
}

/// The result of `barrelTwistStability`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct BarrelTwistStabilityResult {
    /// The Miller gyroscopic stability factor.
    pub stability: f64,
}

/// The pure part of `barrelTwistStability`.
pub fn stability(
    input: &BarrelTwistStabilityInput,
) -> Result<BarrelTwistStabilityResult, FacadeError> {
    let ammunition = input.ammunition.to_engine("ammunition")?;
    let step = parse(&input.rifling_step, "riflingStep")?;
    let atmosphere = atmosphere_opt(input.atmosphere.as_ref(), "atmosphere")?;
    Ok(BarrelTwistStabilityResult {
        stability: barrel_twist::stability(&ammunition, step, atmosphere.as_ref())?,
    })
}

/// The gyroscopic (Miller) stability factor of the projectile fired from a barrel with the
/// given twist.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT` (no bullet diameter or length).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = barrelTwistStability)]
pub fn barrel_twist_stability(
    input: Ts<BarrelTwistStabilityInput>,
) -> Result<Ts<BarrelTwistStabilityResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    stability(&input)?.into_ts().map_err(internal)
}

/// The input of `recommendedTwist`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RecommendedTwistInput {
    /// The projectile; the bullet diameter and length are required.
    pub ammunition: AmmunitionInput,
    /// The gyroscopic stability factor to reach (> 0).
    pub target_stability: f64,
    /// The atmosphere of the temperature/pressure correction; omitted: none (ICAO standard).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
}

/// The result of `recommendedTwist`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RecommendedTwistResult {
    /// The twist as a step (distance per turn), in inches.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub rifling_step: String,
}

/// The pure part of `recommendedTwist`.
pub fn twist_for(input: &RecommendedTwistInput) -> Result<RecommendedTwistResult, FacadeError> {
    let ammunition = input.ammunition.to_engine("ammunition")?;
    let atmosphere = atmosphere_opt(input.atmosphere.as_ref(), "atmosphere")?;
    let step =
        barrel_twist::recommended_twist(&ammunition, input.target_stability, atmosphere.as_ref())?;
    Ok(RecommendedTwistResult {
        rifling_step: step.to_string(),
    })
}

/// The barrel twist (step, distance per turn) needed to reach a gyroscopic stability factor:
/// the inverse of `barrelTwistStability`.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT`.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = recommendedTwist)]
pub fn recommended_twist(
    input: Ts<RecommendedTwistInput>,
) -> Result<Ts<RecommendedTwistResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    twist_for(&input)?.into_ts().map_err(internal)
}

/// The input of `recommendTwist`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RecommendTwistInput {
    /// The projectile; the bullet diameter and length are required.
    pub ammunition: AmmunitionInput,
    /// The atmosphere of the temperature/pressure correction; omitted: none (ICAO standard).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
    /// The stability of the slowest twist; default 1.5.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_stability: Option<f64>,
    /// The stability of the recommended twist; default 2.0.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optimal_stability: Option<f64>,
    /// The stability of the fastest twist; default 3.0.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_stability: Option<f64>,
}

/// A recommended range of barrel twists (as steps: a slower twist is a longer step), the result
/// of `recommendTwist`: `minimumTwist >= optimalTwist >= maximumTwist`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TwistRecommendation {
    /// The slowest twist (longest step) that still reaches `minimumStability`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub minimum_twist: String,
    /// The twist that reaches `optimalStability`: the recommended choice.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub optimal_twist: String,
    /// The fastest twist (shortest step), at `maximumStability`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub maximum_twist: String,
    /// The stability targeted by `minimumTwist`.
    pub minimum_stability: f64,
    /// The stability targeted by `optimalTwist`.
    pub optimal_stability: f64,
    /// The stability targeted by `maximumTwist`.
    pub maximum_stability: f64,
}

/// The pure part of `recommendTwist`.
pub fn twist_range(input: &RecommendTwistInput) -> Result<TwistRecommendation, FacadeError> {
    let ammunition = input.ammunition.to_engine("ammunition")?;
    let atmosphere = atmosphere_opt(input.atmosphere.as_ref(), "atmosphere")?;
    let r = barrel_twist::recommend_with(
        &ammunition,
        atmosphere.as_ref(),
        input
            .minimum_stability
            .unwrap_or(barrel_twist::DEFAULT_MINIMUM_STABILITY),
        input
            .optimal_stability
            .unwrap_or(barrel_twist::DEFAULT_OPTIMAL_STABILITY),
        input
            .maximum_stability
            .unwrap_or(barrel_twist::DEFAULT_MAXIMUM_STABILITY),
    )?;
    Ok(TwistRecommendation {
        minimum_twist: r.minimum_twist.to_string(),
        optimal_twist: r.optimal_twist.to_string(),
        maximum_twist: r.maximum_twist.to_string(),
        minimum_stability: r.minimum_stability,
        optimal_stability: r.optimal_stability,
        maximum_stability: r.maximum_stability,
    })
}

/// The slowest, optimal and fastest barrel twists for the projectile, targeting the given
/// stability factors (defaults 1.5 / 2.0 / 3.0, Litz/Berger practice).
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT` (no bullet dimensions, targets not
/// ordered).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = recommendTwist)]
pub fn recommend_twist(input: Ts<RecommendTwistInput>) -> Result<Ts<TwistRecommendation>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    twist_range(&input)?.into_ts().map_err(internal)
}

// ---------------------------------------------------------------------------------------------
// movingTargetLead

/// The input of `movingTargetLead`. With a trajectory point: `timeOfFlight: point.time,
/// range: point.distance`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct MovingTargetLeadInput {
    /// The target speed, e.g. `"5mph"`.
    #[cfg_attr(feature = "js", tsify(type = "VelocityString"))]
    pub target_speed: String,
    /// The direction of the target motion, like a wind direction: 0° along the line of sight
    /// (no lead), 90° a full crossing from the right, 270° from the left.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub moving_direction: String,
    /// The time of flight to the target.
    #[cfg_attr(feature = "js", tsify(type = "TimeString"))]
    pub time_of_flight: String,
    /// The range to the target (for the angular lead).
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub range: String,
}

/// The result of `movingTargetLead`; the signs follow the windage (+ left, − right).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct MovingTargetLeadResult {
    /// The linear lead, in meters.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub lead: String,
    /// The angular lead (the hold-off), in radians.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub lead_angle: String,
}

/// The pure part of `movingTargetLead`.
pub fn lead(input: &MovingTargetLeadInput) -> Result<MovingTargetLeadResult, FacadeError> {
    let speed = parse(&input.target_speed, "targetSpeed")?;
    let direction = parse(&input.moving_direction, "movingDirection")?;
    let time = parse(&input.time_of_flight, "timeOfFlight")?;
    let range = parse(&input.range, "range")?;
    Ok(MovingTargetLeadResult {
        lead: moving_target_lead::lead(speed, direction, time).to_string(),
        lead_angle: moving_target_lead::lead_angle(speed, direction, time, range).to_string(),
    })
}

/// The aim-off lead for a moving target: the crossing speed times the time of flight, and the
/// matching angle at the range. Convert the results with `convertMeasurement`.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = movingTargetLead)]
pub fn moving_target_lead_js(
    input: Ts<MovingTargetLeadInput>,
) -> Result<Ts<MovingTargetLeadResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    lead(&input)?.into_ts().map_err(internal)
}

// ---------------------------------------------------------------------------------------------
// pointBlankRange

/// The aiming point within the vital zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub enum PointBlankAim {
    /// The line of sight passes through the center of the vital zone (optics); the default.
    #[serde(rename = "center")]
    Center,
    /// The line of sight rests at the bottom of the vital zone (iron sights).
    #[serde(rename = "bottom")]
    Bottom,
}

/// The part of a trajectory row `pointBlankRange` reads.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PointBlankRangePoint {
    /// The distance.
    pub distance: String,
    /// The drop relative to the line of sight.
    pub drop: String,
}

/// The input of `pointBlankRange`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct PointBlankRangeInput {
    /// The trajectory from `calculateTrajectory`, calculated with the intended zero, at the
    /// resolution needed, and extending past the corridor.
    #[cfg_attr(
        feature = "js",
        tsify(type = "Pick<TrajectoryPoint, \"distance\" | \"drop\">[]")
    )]
    pub trajectory: Vec<PointBlankRangePoint>,
    /// The vital zone size (the full target height), e.g. `"8in"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub vital_zone_size: String,
    /// The aim; default `"center"`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aim: Option<PointBlankAim>,
}

/// The point-blank range (danger space) of a trajectory, the result of `pointBlankRange`; all
/// in meters.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct PointBlankRangeResult {
    /// The near edge of the corridor.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub minimum_range: String,
    /// The far edge of the corridor: the maximum point-blank range.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub maximum_range: String,
    /// The length of the corridor.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub danger_space: String,
    /// The highest point of the path above the line of sight.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub maximum_ordinate: String,
    /// The range of the maximum ordinate.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub maximum_ordinate_range: String,
    /// The range where the rising path crosses the line of sight; absent when it never does.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub near_zero: Option<String>,
    /// The range where the falling path crosses the line of sight; absent when it never does.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub far_zero: Option<String>,
}

/// The pure part of `pointBlankRange`.
pub fn point_blank(input: &PointBlankRangeInput) -> Result<PointBlankRangeResult, FacadeError> {
    let trajectory = input
        .trajectory
        .iter()
        .enumerate()
        .map(|(i, p)| {
            Ok(bc::TrajectoryPoint {
                time: Measurement::zero(),
                distance: parse(&p.distance, &format!("trajectory[{i}].distance"))?,
                distance_flat: Measurement::zero(),
                velocity: Measurement::zero(),
                mach: 0.0,
                drop: parse(&p.drop, &format!("trajectory[{i}].drop"))?,
                drop_flat: Measurement::zero(),
                windage: Measurement::zero(),
                energy: Measurement::zero(),
                line_of_sight_elevation: Measurement::zero(),
                line_of_departure_elevation: Measurement::zero(),
                drop_adjustment: Measurement::zero(),
                windage_adjustment: Measurement::zero(),
                optimal_game_weight: Measurement::zero(),
                gyroscopic_stability: None,
            })
        })
        .collect::<Result<Vec<_>, FacadeError>>()?;
    let size = parse(&input.vital_zone_size, "vitalZoneSize")?;
    let aim = match input.aim {
        Some(PointBlankAim::Bottom) => point_blank_range::PointBlankAim::Bottom,
        _ => point_blank_range::PointBlankAim::Center,
    };
    let r = point_blank_range::analyze(&trajectory, size, aim)?;
    Ok(PointBlankRangeResult {
        minimum_range: r.minimum_range.to_string(),
        maximum_range: r.maximum_range.to_string(),
        danger_space: r.danger_space.to_string(),
        maximum_ordinate: r.maximum_ordinate.to_string(),
        maximum_ordinate_range: r.maximum_ordinate_range.to_string(),
        near_zero: r.near_zero.map(|d| d.to_string()),
        far_zero: r.far_zero.map(|d| d.to_string()),
    })
}

/// The maximum point-blank range and the danger space of a trajectory against a vital zone,
/// at the trajectory's own resolution.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `INVALID_ARGUMENT`
/// (a non-positive zone), `NO_SOLUTION` (the path never enters or never leaves the corridor:
/// extend the trajectory or change the zone).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = pointBlankRange)]
pub fn point_blank_range_js(
    input: Ts<PointBlankRangeInput>,
) -> Result<Ts<PointBlankRangeResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    point_blank(&input)?.into_ts().map_err(internal)
}

// ---------------------------------------------------------------------------------------------
// hitProbability

/// How an estimation error of `hitProbability` is given (engine `HitProbabilityErrorMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub enum HitProbabilityErrorMode {
    /// A one-standard-deviation percent of the estimated value (the default).
    #[serde(rename = "percent")]
    Percent,
    /// A one-standard-deviation absolute value (a measurement).
    #[serde(rename = "absolute")]
    Absolute,
}

impl HitProbabilityErrorMode {
    fn to_engine(mode: Option<Self>) -> hit_probability::HitProbabilityErrorMode {
        match mode {
            None | Some(HitProbabilityErrorMode::Percent) => {
                hit_probability::HitProbabilityErrorMode::Percent
            }
            Some(HitProbabilityErrorMode::Absolute) => {
                hit_probability::HitProbabilityErrorMode::Absolute
            }
        }
    }
}

/// The shooter's error budget of `hitProbability` (engine `HitProbabilityParameters`).
///
/// Each estimation error (muzzle velocity, distance, wind) is a percent or an absolute value:
/// its `…Mode` (default `"percent"`) selects which, the value of the other mode is ignored.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct HitProbabilityParameters {
    /// The target size: the diameter of a circular vital zone, e.g. `"10in"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub target_size: String,
    /// Which muzzle velocity deviation is used: `"percent"` (default,
    /// `muzzleVelocityDeviationPercent`) or `"absolute"` (`muzzleVelocityDeviation`).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muzzle_velocity_deviation_mode: Option<HitProbabilityErrorMode>,
    /// The muzzle velocity standard deviation, in percent of the muzzle velocity; default 0.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muzzle_velocity_deviation_percent: Option<f64>,
    /// The muzzle velocity standard deviation as a velocity, the SD of a chronograph string,
    /// e.g. `"15ft/s"`; default 0.
    #[cfg_attr(feature = "js", tsify(optional, type = "VelocityString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muzzle_velocity_deviation: Option<String>,
    /// The shooter's group size, taken as the per-axis standard deviation of the aim (about
    /// 4 MOA ordinary, 1 MOA precision); default 0.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_size: Option<String>,
    /// Widens the horizontal aim scatter for the position (prone 2, kneeling 4, standing 5);
    /// default 1 (supported).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_position_multiplier: Option<f64>,
    /// Widens the vertical aim scatter for the position (prone 2, kneeling 3, standing 4);
    /// default 1 (supported).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_position_multiplier: Option<f64>,
    /// Which distance estimation error is used: `"percent"` (default, `distanceErrorPercent`)
    /// or `"absolute"` (`distanceError`).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_error_mode: Option<HitProbabilityErrorMode>,
    /// The distance estimation error, one standard deviation in percent of the range;
    /// default 0.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_error_percent: Option<f64>,
    /// The distance estimation error, one standard deviation as a distance, e.g. `"25yd"`;
    /// default 0.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_error: Option<String>,
    /// Which wind estimation error is used: `"percent"` (default, `windErrorPercent`) or
    /// `"absolute"` (`windError`).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind_error_mode: Option<HitProbabilityErrorMode>,
    /// The wind estimation error, one standard deviation in percent of the wind's effect (no
    /// error at all without wind); default 0.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind_error_percent: Option<f64>,
    /// The wind estimation error, one standard deviation as a crosswind speed, e.g. `"2mph"`,
    /// applied as a full-value crosswind whatever the true wind is (it scatters the shots even
    /// with no wind); default 0.
    #[cfg_attr(feature = "js", tsify(optional, type = "VelocityString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind_error: Option<String>,
    /// The number of shots to simulate; default 1000.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots: Option<u32>,
    /// A seed (a non-negative safe integer) for a reproducible run; omitted: a random seed
    /// from `Math.random()`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

/// The input of `hitProbability`: a calculation (the target is at `shot.maximumDistance`) and
/// the error budget.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct HitProbabilityInput {
    /// The ammunition.
    pub ammunition: AmmunitionInput,
    /// The rifle.
    pub rifle: RifleInput,
    /// The atmosphere; omitted: the engine default.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
    /// The shot, zeroed; the target is at `maximumDistance`.
    pub shot: ShotInput,
    /// The true winds (the shooter estimates them with the wind error of the parameters).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind: Option<Vec<WindInput>>,
    /// The custom drag table; required for a `GC` ballistic coefficient.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag_table: Option<DragTableInput>,
    /// The calculator settings; `outputUnits.windage` / `outputUnits.drop` set the units of
    /// the impacts.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<CalculatorOptions>,
    /// The shooter's error budget.
    pub parameters: HitProbabilityParameters,
}

/// A simulated impact relative to the target center (+ left, + up).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ShotImpact {
    /// The horizontal miss (+ left), in `outputUnits.windage` or meters.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub horizontal: String,
    /// The vertical miss (+ up), in `outputUnits.drop` or meters.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub vertical: String,
}

/// The result of `hitProbability`. The `shotsFor…` counts are the minimum numbers of shots to
/// hit at least once with that probability; absent when a hit is impossible.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct HitProbabilityResult {
    /// The simulated impacts.
    pub shots: Vec<ShotImpact>,
    /// The single-shot hit probability, 0…1.
    pub hit_probability: f64,
    /// Shots for a 50 % chance of a hit.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots_for50_percent: Option<u32>,
    /// Shots for a 75 % chance of a hit.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots_for75_percent: Option<u32>,
    /// Shots for a 90 % chance of a hit.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots_for90_percent: Option<u32>,
    /// Shots for a 95 % chance of a hit.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots_for95_percent: Option<u32>,
    /// Shots for a 98 % chance of a hit.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots_for98_percent: Option<u32>,
}

/// The pure part of `hitProbability`; `random_seed` gives the seed when the input has none.
pub fn hit(
    input: &HitProbabilityInput,
    random_seed: impl FnOnce() -> u64,
) -> Result<HitProbabilityResult, FacadeError> {
    let setup = Setup::new(
        &input.ammunition,
        &input.rifle,
        input.atmosphere.as_ref(),
        input.wind.as_deref(),
        input.drag_table.as_ref(),
        input.options.as_ref(),
    )?;
    let shot = input.shot.to_engine("shot")?;
    let p = &input.parameters;
    let defaults = hit_probability::HitProbabilityParameters::default();
    let parameters = hit_probability::HitProbabilityParameters {
        target_size: parse(&p.target_size, "parameters.targetSize")?,
        muzzle_velocity_deviation_mode: HitProbabilityErrorMode::to_engine(
            p.muzzle_velocity_deviation_mode,
        ),
        muzzle_velocity_deviation_percent: p
            .muzzle_velocity_deviation_percent
            .unwrap_or(defaults.muzzle_velocity_deviation_percent),
        muzzle_velocity_deviation: parse_opt(
            p.muzzle_velocity_deviation.as_deref(),
            "parameters.muzzleVelocityDeviation",
        )?
        .unwrap_or(defaults.muzzle_velocity_deviation),
        group_size: parse_opt(p.group_size.as_deref(), "parameters.groupSize")?
            .unwrap_or(defaults.group_size),
        horizontal_position_multiplier: p
            .horizontal_position_multiplier
            .unwrap_or(defaults.horizontal_position_multiplier),
        vertical_position_multiplier: p
            .vertical_position_multiplier
            .unwrap_or(defaults.vertical_position_multiplier),
        distance_error_mode: HitProbabilityErrorMode::to_engine(p.distance_error_mode),
        distance_error_percent: p
            .distance_error_percent
            .unwrap_or(defaults.distance_error_percent),
        distance_error: parse_opt(p.distance_error.as_deref(), "parameters.distanceError")?
            .unwrap_or(defaults.distance_error),
        wind_error_mode: HitProbabilityErrorMode::to_engine(p.wind_error_mode),
        wind_error_percent: p.wind_error_percent.unwrap_or(defaults.wind_error_percent),
        wind_error: parse_opt(p.wind_error.as_deref(), "parameters.windError")?
            .unwrap_or(defaults.wind_error),
        shots: p.shots.map_or(defaults.shots, |s| s as usize),
        seed: Some(p.seed.unwrap_or_else(random_seed)),
    };
    let r = hit_probability::estimate(
        &setup.calculator,
        &setup.ammunition,
        setup.atmosphere.as_ref(),
        &setup.rifle,
        &shot,
        &setup.wind,
        &parameters,
        setup.drag_table.as_ref(),
    )?;
    let count = |n: Option<usize>| n.map(|n| u32::try_from(n).unwrap_or(u32::MAX));
    Ok(HitProbabilityResult {
        shots: r
            .shots
            .iter()
            .map(|s| ShotImpact {
                horizontal: text(s.horizontal, setup.units.windage),
                vertical: text(s.vertical, setup.units.drop),
            })
            .collect(),
        hit_probability: r.hit_probability,
        shots_for50_percent: count(r.shots_for_50_percent),
        shots_for75_percent: count(r.shots_for_75_percent),
        shots_for90_percent: count(r.shots_for_90_percent),
        shots_for95_percent: count(r.shots_for_95_percent),
        shots_for98_percent: count(r.shots_for_98_percent),
    })
}

/// A 64-bit seed from two `Math.random()` draws (std has no entropy source on
/// wasm32-unknown-unknown).
#[cfg(feature = "js")]
fn random_seed() -> u64 {
    let draw = || (js_sys::Math::random() * 4_294_967_296.0) as u64;
    (draw() << 32) | draw()
}

/// The hit probability against a target at `shot.maximumDistance`, by Monte Carlo over the
/// shooter's error budget (muzzle velocity, range and wind estimation, aim). Without
/// `parameters.seed` the run is seeded from `Math.random()`; with it the run is reproducible
/// (within this library, not the C# one).
///
/// Throws an `Error` with a `code`: those of `calculateTrajectory`, and `INVALID_ARGUMENT` (a
/// non-positive target size, zero shots, a negative error, a non-positive multiplier).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = hitProbability)]
pub fn hit_probability_js(
    input: Ts<HitProbabilityInput>,
) -> Result<Ts<HitProbabilityResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    hit(&input, random_seed)?.into_ts().map_err(internal)
}

// ---------------------------------------------------------------------------------------------
// radarDragTable, readDrg

/// A downrange velocity measurement (Doppler radar output).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RadarReading {
    /// The distance from the muzzle.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub distance: String,
    /// The velocity measured there.
    #[cfg_attr(feature = "js", tsify(type = "VelocityString"))]
    pub velocity: String,
}

/// The input of `radarDragTable`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RadarDragTableInput {
    /// At least three readings, the velocity strictly decreasing with the distance (flat fire,
    /// still air).
    pub readings: Vec<RadarReading>,
    /// The bullet weight.
    #[cfg_attr(feature = "js", tsify(type = "WeightString"))]
    pub bullet_weight: String,
    /// The bullet diameter.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub bullet_diameter: String,
    /// The atmosphere the data was measured in; omitted: the engine default.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
    /// The name of the projectile; default `"radar"`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The bullet length (not used by the drag curve; needed for spin drift and the
    /// aerodynamic jump).
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bullet_length: Option<String>,
    /// The origin of the data; default `"radar data"`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// The pure part of `radarDragTable`.
pub fn radar(input: &RadarDragTableInput) -> Result<DrgDragTable, FacadeError> {
    let readings = input
        .readings
        .iter()
        .enumerate()
        .map(|(i, r)| {
            Ok(radar_drag_table_factory::RadarReading::new(
                parse(&r.distance, &format!("readings[{i}].distance"))?,
                parse::<VelocityUnit>(&r.velocity, &format!("readings[{i}].velocity"))?,
            ))
        })
        .collect::<Result<Vec<_>, FacadeError>>()?;
    let table = radar_drag_table_factory::create(
        &readings,
        parse(&input.bullet_weight, "bulletWeight")?,
        parse(&input.bullet_diameter, "bulletDiameter")?,
        atmosphere_opt(input.atmosphere.as_ref(), "atmosphere")?.as_ref(),
        input.name.as_deref(),
        parse_opt(input.bullet_length.as_deref(), "bulletLength")?,
        input.source.as_deref(),
    )?;
    Ok(DrgDragTable::from_engine(&table))
}

/// A custom drag table from downrange velocity measurements (Doppler radar data), in the form
/// of a `.drg` file: pass `ammunition` and the table itself (as `dragTable`) to the
/// calculation.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `INVALID_ARGUMENT`
/// (too few readings, a velocity not decreasing, a non-positive weight or diameter),
/// `INVALID_DRAG_TABLE`.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = radarDragTable)]
pub fn radar_drag_table(input: Ts<RadarDragTableInput>) -> Result<Ts<DrgDragTable>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    radar(&input)?.into_ts().map_err(internal)
}

/// The pure part of `readDrg`.
pub fn drg(text: &str) -> Result<DrgDragTable, FacadeError> {
    Ok(DrgDragTable::from_engine(&bc::DrgDragTable::parse(text)?))
}

/// Reads the text of a `.drg` drag table file (a header line `CFM|BRL, name, weight (kg),
/// diameter (m)[, length (m)[, source]]`, then `"<Cd> <Mach>"` lines; a byte order mark is
/// ignored). Pass `ammunition` (form factor `F1GC`, muzzle velocity a 500 m/s placeholder: set
/// yours) and the table itself (as `dragTable`) to the calculation.
///
/// Throws an `Error` with the `code` `INVALID_DRG_FILE`, or `INVALID_INPUT` when `text` is
/// not a string.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = readDrg)]
pub fn read_drg(
    #[wasm_bindgen(unchecked_param_type = "string")] text: JsValue,
) -> Result<Ts<DrgDragTable>, JsValue> {
    let text = string_argument(&text, "text")?;
    drg(&text)?.into_ts().map_err(internal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::DragTableInput;
    use crate::measurement::convert_any;
    use crate::trajectory::tests::{ammunition, rifle, shot};
    use crate::trajectory::{TrajectoryInput, ZeroInput, trajectory, zero};

    const DRG2: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/data/reference/drg2.txt"
    ));
    const SIERRA: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/data/reference/sierra_168_brl.drg"
    ));

    /// The points `readDrg` returns rebuild exactly the table the engine reads.
    #[test]
    fn drg_points_rebuild_the_same_table() {
        for text in [DRG2, SIERRA] {
            let engine = bc::DrgDragTable::parse(text).unwrap();
            let read = drg(text).unwrap();
            let input = DragTableInput {
                points: read.points.clone(),
            };
            assert_eq!(input.to_engine("dragTable").unwrap(), engine.table);
            assert_eq!(
                read.ammunition.to_engine("ammunition").unwrap(),
                engine.ammunition.ammunition
            );
            assert_eq!(read.ammunition.ballistic_coefficient, "F1GC");
        }
        assert_eq!(drg("nonsense").unwrap_err().code, "INVALID_DRG_FILE");
    }

    #[test]
    fn converts_a_ballistic_coefficient() {
        let mut input = ConvertBallisticCoefficientInput {
            ballistic_coefficient: "0.325G7".into(),
            target_table: "G1".into(),
            reference_velocity: Some("2500ft/s".into()),
            reference_mach: None,
            atmosphere: None,
        };
        let r = convert_bc(&input).unwrap();
        assert_eq!(r.table, "G1");
        assert!((r.value - 0.650).abs() < 0.650 * 0.025);
        input.reference_mach = Some(2.0);
        assert_eq!(convert_bc(&input).unwrap_err().code, "INVALID_INPUT");
        input.reference_velocity = None;
        input.target_table = "G9".into();
        assert_eq!(convert_bc(&input).unwrap_err().code, "UNKNOWN_DRAG_TABLE");
    }

    #[test]
    fn barrel_twist_tools() {
        let s = stability(&BarrelTwistStabilityInput {
            ammunition: ammunition(),
            rifling_step: "7in".into(),
            atmosphere: None,
        })
        .unwrap();
        assert!((s.stability - 2.78).abs() < 0.02);
        let t = twist_for(&RecommendedTwistInput {
            ammunition: ammunition(),
            target_stability: s.stability,
            atmosphere: None,
        })
        .unwrap();
        assert!((convert_any(&t.rifling_step, "in").unwrap().1 - 7.0).abs() < 1e-9);
        let r = twist_range(&RecommendTwistInput {
            ammunition: ammunition(),
            atmosphere: None,
            minimum_stability: None,
            optimal_stability: None,
            maximum_stability: None,
        })
        .unwrap();
        assert_eq!(r.optimal_stability, 2.0);
    }

    #[test]
    fn lead_of_a_crossing_target() {
        let r = lead(&MovingTargetLeadInput {
            target_speed: "4m/s".into(),
            moving_direction: "90°".into(),
            time_of_flight: "0.5s".into(),
            range: "100m".into(),
        })
        .unwrap();
        assert!((convert_any(&r.lead, "m").unwrap().1 - 2.0).abs() < 1e-12);
        assert!(convert_any(&r.lead_angle, "rad").unwrap().1 > 0.0);
    }

    fn zeroed_trajectory(step: &str, maximum: &str) -> TrajectoryInput {
        let zero = zero(&ZeroInput {
            ammunition: ammunition(),
            rifle: rifle(),
            atmosphere: None,
            shot: None,
            wind: None,
            drag_table: None,
            accuracy: None,
            options: None,
        })
        .unwrap();
        let mut shot = shot(&zero);
        shot.step = step.into();
        shot.maximum_distance = maximum.into();
        TrajectoryInput {
            ammunition: ammunition(),
            rifle: rifle(),
            atmosphere: None,
            shot,
            wind: None,
            drag_table: None,
            options: None,
        }
    }

    #[test]
    fn point_blank_range_of_a_trajectory() {
        let points = trajectory(&zeroed_trajectory("10yd", "600yd")).unwrap();
        let input = PointBlankRangeInput {
            trajectory: points
                .iter()
                .map(|p| PointBlankRangePoint {
                    distance: p.distance.clone(),
                    drop: p.drop.clone(),
                })
                .collect(),
            vital_zone_size: "8in".into(),
            aim: None,
        };
        let r = point_blank(&input).unwrap();
        let maximum = convert_any(&r.maximum_range, "yd").unwrap().1;
        assert!(maximum > 100.0 && maximum < 600.0, "{maximum}");
        let mut tiny = input.clone();
        tiny.trajectory.truncate(1);
        assert_eq!(point_blank(&tiny).unwrap_err().code, "NO_SOLUTION");
    }

    #[test]
    fn hit_probability_is_reproducible_with_a_seed() {
        let t = zeroed_trajectory("100yd", "500yd");
        let mut input = HitProbabilityInput {
            ammunition: t.ammunition,
            rifle: t.rifle,
            atmosphere: None,
            shot: t.shot,
            wind: None,
            drag_table: None,
            options: None,
            parameters: HitProbabilityParameters {
                target_size: "10in".into(),
                muzzle_velocity_deviation_mode: None,
                muzzle_velocity_deviation_percent: Some(1.0),
                muzzle_velocity_deviation: None,
                group_size: Some("1moa".into()),
                horizontal_position_multiplier: None,
                vertical_position_multiplier: None,
                distance_error_mode: None,
                distance_error_percent: Some(5.0),
                distance_error: None,
                wind_error_mode: None,
                wind_error_percent: None,
                wind_error: None,
                shots: Some(200),
                seed: Some(42),
            },
        };
        let a = hit(&input, || unreachable!("seeded")).unwrap();
        let b = hit(&input, || unreachable!("seeded")).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.shots.len(), 200);
        assert!(a.hit_probability > 0.0 && a.hit_probability <= 1.0);

        // the absolute modes: 5 % of 500 yd is 25 yd, so the same shots
        let mut absolute = input.clone();
        absolute.parameters.distance_error_mode = Some(HitProbabilityErrorMode::Absolute);
        absolute.parameters.distance_error = Some("25yd".into());
        absolute.parameters.distance_error_percent = Some(90.0); // ignored
        let d = hit(&absolute, || unreachable!("seeded")).unwrap();
        assert_eq!(d.hit_probability, a.hit_probability);
        // the absolute wind error scatters without wind
        absolute.parameters.wind_error_mode = Some(HitProbabilityErrorMode::Absolute);
        absolute.parameters.wind_error = Some("2mph".into());
        let e = hit(&absolute, || unreachable!("seeded")).unwrap();
        assert_ne!(e.shots, d.shots);
        absolute.parameters.wind_error = Some("-2mph".into());
        assert_eq!(
            hit(&absolute, || unreachable!("seeded")).unwrap_err().code,
            "INVALID_ARGUMENT"
        );
        absolute.parameters.muzzle_velocity_deviation = Some("x".into());
        absolute.parameters.muzzle_velocity_deviation_mode =
            Some(HitProbabilityErrorMode::Absolute);
        let error = hit(&absolute, || unreachable!("seeded")).unwrap_err();
        assert!(
            error
                .message
                .starts_with("parameters.muzzleVelocityDeviation: ")
        );

        input.parameters.seed = None;
        let c = hit(&input, || 7).unwrap();
        assert_eq!(c.shots.len(), 200);
    }

    #[test]
    fn radar_table_from_readings() {
        let readings = [(0.0, 800.0), (100.0, 760.0), (200.0, 721.0), (300.0, 683.0)]
            .iter()
            .map(|(d, v)| RadarReading {
                distance: format!("{d}m"),
                velocity: format!("{v}m/s"),
            })
            .collect();
        let table = radar(&RadarDragTableInput {
            readings,
            bullet_weight: "175gr".into(),
            bullet_diameter: "0.308in".into(),
            atmosphere: None,
            name: None,
            bullet_length: None,
            source: None,
        })
        .unwrap();
        assert_eq!(table.name, "radar");
        assert!(table.points.len() >= 2);
    }
}
