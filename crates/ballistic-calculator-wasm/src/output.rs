//! The result objects of the calculation, converted from the engine types.

use ballistic_calculator as bc;
use serde::{Deserialize, Serialize};
#[cfg(feature = "js")]
use tsify::Tsify;

use crate::input::{AmmunitionInput, DragTableInput, DragTablePoint, Units};
use crate::measurement::{text, text_opt};

/// The result of `calculateZero` (engine `ZeroCalculatedParameters`). Its properties have the
/// names of the `ShotInput` ones, so it can be spread into a shot:
/// `{ ...zero, step: "100yd", maximumDistance: "1000yd" }`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ZeroResult {
    /// The vertical barrel elevation (in `outputUnits.angle`, or radians).
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub zero_drop_adjustment: String,
    /// The horizontal barrel adjustment (+ left); absent when there is nothing to correct.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_windage_adjustment: Option<String>,
}

impl ZeroResult {
    /// The result form of the engine zero.
    pub fn from_engine(zero: &bc::ZeroCalculatedParameters, units: &Units) -> Self {
        ZeroResult {
            zero_drop_adjustment: text(zero.zero_drop_adjustment, units.angle),
            zero_windage_adjustment: text_opt(zero.zero_windage_adjustment, units.angle),
        }
    }
}

/// One row of a calculated trajectory (engine `TrajectoryPoint`). The measurements are in
/// `options.outputUnits`, or else in the engine's units (meters, the muzzle velocity's unit,
/// joules, radians, pounds, seconds).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TrajectoryPoint {
    /// The time of flight (truncated to whole 100 ns ticks, like a .NET `TimeSpan`).
    #[cfg_attr(feature = "js", tsify(type = "TimeString"))]
    pub time: String,
    /// The distance along the line of sight.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub distance: String,
    /// The horizontal distance.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub distance_flat: String,
    /// The velocity.
    #[cfg_attr(feature = "js", tsify(type = "VelocityString"))]
    pub velocity: String,
    /// The velocity as a Mach number.
    pub mach: f64,
    /// The drop relative to the line of sight (−sight height at the muzzle).
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub drop: String,
    /// The drop relative to the muzzle (vertical).
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub drop_flat: String,
    /// The windage (left +, right −), including spin drift and Coriolis when they apply.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub windage: String,
    /// The kinetic energy.
    #[cfg_attr(feature = "js", tsify(type = "EnergyString"))]
    pub energy: String,
    /// The height of the line of sight above the muzzle.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub line_of_sight_elevation: String,
    /// The height of the bore line (the trajectory without gravity) relative to the sight.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub line_of_departure_elevation: String,
    /// The angular drop correction: `atan(drop / distance)`.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub drop_adjustment: String,
    /// The angular windage correction: `atan(windage / distance)`.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub windage_adjustment: String,
    /// The optimal game weight.
    #[cfg_attr(feature = "js", tsify(type = "WeightString"))]
    pub optimal_game_weight: String,
    /// The Miller gyroscopic stability at this point; absent without the rifling and the bullet
    /// dimensions.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gyroscopic_stability: Option<f64>,
}

impl TrajectoryPoint {
    /// The result form of an engine row.
    pub fn from_engine(point: &bc::TrajectoryPoint, units: &Units) -> Self {
        TrajectoryPoint {
            time: text(point.time, units.time),
            distance: text(point.distance, units.distance),
            distance_flat: text(point.distance_flat, units.distance),
            velocity: text(point.velocity, units.velocity),
            mach: point.mach,
            drop: text(point.drop, units.drop),
            drop_flat: text(point.drop_flat, units.drop),
            windage: text(point.windage, units.windage),
            energy: text(point.energy, units.energy),
            line_of_sight_elevation: text(point.line_of_sight_elevation, units.drop),
            line_of_departure_elevation: text(point.line_of_departure_elevation, units.drop),
            drop_adjustment: text(point.drop_adjustment, units.angle),
            windage_adjustment: text(point.windage_adjustment, units.angle),
            optimal_game_weight: text(point.optimal_game_weight, units.weight),
            gyroscopic_stability: point.gyroscopic_stability,
        }
    }
}

/// A custom drag table with the projectile it was measured for: the result of `readDrg` and
/// `radarDragTable` (engine `DrgDragTable`). Pass `ammunition` as the shot's ammunition (its
/// ballistic coefficient is the form factor `F1GC`) and the object itself as `dragTable`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DrgDragTable {
    /// The name of the projectile.
    pub name: String,
    /// Where the data comes from.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The projectile; its muzzle velocity is a placeholder (500 m/s) for a `.drg` file.
    pub ammunition: AmmunitionInput,
    /// The drag curve.
    pub points: Vec<DragTablePoint>,
}

impl DrgDragTable {
    /// The result form of an engine table.
    pub fn from_engine(drg: &bc::DrgDragTable) -> Self {
        DrgDragTable {
            name: drg.ammunition.name.clone(),
            source: drg.ammunition.source.clone(),
            ammunition: AmmunitionInput::from_engine(&drg.ammunition.ammunition),
            points: DragTableInput::points_of(&drg.table),
        }
    }
}
