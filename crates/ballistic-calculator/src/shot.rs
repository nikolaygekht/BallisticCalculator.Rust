//! The shot (C# `ShotParameters`, `ZeroCalculatedParameters`) and the output row
//! (`TrajectoryPoint`).

use gehtsoft_measurements::{
    Angle, AngularUnit, Distance, Energy, Measurement, Time, Velocity, Weight,
};
use serde::{Deserialize, Serialize};

/// The parameters of a shot (C# `ShotParameters`).
///
/// The barrel elevation at launch is `zero_drop_adjustment + shot_drop_adjustment + shot_angle`,
/// the horizontal angle `zero_windage_adjustment + shot_windage_adjustment` (+ left).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShotParameters {
    /// The distance between output rows.
    pub step: Distance,
    /// The distance of the last output row.
    pub maximum_distance: Distance,
    /// The vertical barrel elevation of the zero, from
    /// [`TrajectoryCalculator::calculate_zero_parameters`](crate::TrajectoryCalculator::calculate_zero_parameters)
    /// (or [`apply`](Self::apply)).
    pub zero_drop_adjustment: Angle,
    /// The horizontal adjustment of the zero (+ left); `None` when there is nothing to correct.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_windage_adjustment: Option<Angle>,
    /// Extra elevation dialed for this shot (+ up).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_drop_adjustment: Option<Angle>,
    /// Extra windage dialed for this shot (+ left).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_windage_adjustment: Option<Angle>,
    /// The cant of the rifle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cant_angle: Option<Angle>,
    /// The incline of the line of sight (+ up, − down).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_angle: Option<Angle>,
    /// The compass bearing of the barrel (0° = north, clockwise); only orients the Coriolis
    /// (Eötvös) terms, it does not tilt the trajectory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barrel_azimuth: Option<Angle>,
    /// The geographic latitude (north +, south −); `None` = no Earth rotation effects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<Angle>,
}

impl ShotParameters {
    /// A level shot with rows every `step` up to `maximum_distance`, the zero adjustments not
    /// set yet (zero elevation).
    pub fn new(step: Distance, maximum_distance: Distance) -> Self {
        ShotParameters {
            step,
            maximum_distance,
            zero_drop_adjustment: Measurement::new(0.0, AngularUnit::Radian),
            zero_windage_adjustment: None,
            shot_drop_adjustment: None,
            shot_windage_adjustment: None,
            cant_angle: None,
            shot_angle: None,
            barrel_azimuth: None,
            latitude: None,
        }
    }

    /// Takes the zero adjustments (C# `Apply`).
    pub fn apply(&mut self, zero: &ZeroCalculatedParameters) {
        self.zero_drop_adjustment = zero.zero_drop_adjustment;
        self.zero_windage_adjustment = zero.zero_windage_adjustment;
    }
}

/// The result of zeroing (C# `ZeroCalculatedParameters`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeroCalculatedParameters {
    /// The vertical barrel elevation.
    pub zero_drop_adjustment: Angle,
    /// The horizontal barrel adjustment (+ left); `None` when there is nothing to correct.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_windage_adjustment: Option<Angle>,
}

/// One row of a calculated trajectory (C# `TrajectoryPoint`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrajectoryPoint {
    /// The time of flight, truncated to whole 100 ns ticks like a .NET `TimeSpan`.
    ///
    /// JSON: the .NET `TimeSpan` text, `"00:00:01.2345678"`; a number of milliseconds is read
    /// too (see [`serde_timespan`](crate::time::serde_timespan)).
    #[serde(with = "crate::time::serde_timespan")]
    pub time: Time,
    /// The distance along the line of sight.
    pub distance: Distance,
    /// The horizontal distance.
    pub distance_flat: Distance,
    /// The velocity, in the unit of the muzzle velocity.
    pub velocity: Velocity,
    /// The velocity as a Mach number.
    pub mach: f64,
    /// The drop relative to the line of sight (−sight height at the muzzle).
    pub drop: Distance,
    /// The drop relative to the muzzle (vertical).
    pub drop_flat: Distance,
    /// The windage (left +, right −); includes spin drift and Coriolis when enabled.
    pub windage: Distance,
    /// The kinetic energy.
    pub energy: Energy,
    /// The height of the line of sight above the muzzle.
    pub line_of_sight_elevation: Distance,
    /// The height of the bore line (the trajectory without gravity) relative to the sight.
    pub line_of_departure_elevation: Distance,
    /// The angular drop correction: `atan(drop / distance)`.
    pub drop_adjustment: Angle,
    /// The angular windage correction: `atan(windage / distance)`.
    pub windage_adjustment: Angle,
    /// The optimal game weight (`weight_gr² · v_fps³ · 1.5e-12` lb).
    pub optimal_game_weight: Weight,
    /// The Miller gyroscopic stability at this point; `None` without the rifling and the bullet
    /// dimensions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gyroscopic_stability: Option<f64>,
}
