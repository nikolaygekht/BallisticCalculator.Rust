//! The trajectory calculator (C# `Calculations/TrajectoryCalculator.cs`, `BallisticMath.cs`).
//!
//! Ported **literally**: the same units inside the loop, the same order of operations, division
//! where C# divides. Comments marked "C#:" quote the reasons given in the original.

use gehtsoft_measurements::math::kinetic_energy;
use gehtsoft_measurements::{
    AccelerationUnit, Angle, AngularUnit, Distance, DistanceUnit, Measurement, PressureUnit,
    TemperatureUnit, TimeUnit, Velocity, VelocityUnit, Weight, WeightUnit,
};
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::atmosphere::Atmosphere;
use crate::data::{Ammunition, Rifle, TwistDirection, Wind, ZeroingParameters};
use crate::drag::{DragTable, DragTableId};
use crate::shot::{ShotParameters, TrajectoryPoint, ZeroCalculatedParameters};
use crate::time::{TICK_SECONDS, timespan_seconds};

/// The numerical integration scheme (C# `IntegrationMethod`).
///
/// JSON: `"euler"`, `"midpointRK2"` (the strings of the wasm facade).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum IntegrationMethod {
    /// Semi-implicit (symplectic) Euler, the original scheme.
    #[serde(rename = "euler")]
    Euler,
    /// Midpoint (second-order Runge-Kutta): two drag evaluations per step, so the step can be
    /// about ten times coarser at equal accuracy.
    #[default]
    #[serde(rename = "midpointRK2")]
    MidpointRK2,
}

/// The drop below which the calculation stops (C# `MaximumDrop`, 10000 ft).
pub const MAXIMUM_DROP: Distance = Measurement::new(10000.0, DistanceUnit::Foot);

/// The velocity below which the calculation stops (C# `MinimumVelocity`, 50 ft/s), total or
/// horizontal.
pub const MINIMUM_VELOCITY: Velocity = Measurement::new(50.0, VelocityUnit::FeetPerSecond);

/// `(π/8)·(ρ0/144)`, the constant of the drag law.
pub(crate) const PIR: f64 = 2.08551e-04;

/// C#: line-of-sight tolerance (m) for emitting an output row: a step is shortened to land on
/// the requested range, and this lets the row emit when it lands a hair short.
const RANGE_EMIT_EPSILON_METERS: f64 = 1e-3;

/// C#: the floor (s) of the integration time step, one `TimeSpan` tick — the quantization
/// returns zero for a sub-tick step, which would stall the loop.
const MINIMUM_TIME_STEP_SECONDS: f64 = TICK_SECONDS;

/// The trajectory calculator (C# `TrajectoryCalculator`).
///
/// The methods take `&self` and keep no state, so one configured instance can be shared between
/// threads (it is `Send + Sync`).
#[derive(Clone, Debug, PartialEq)]
pub struct TrajectoryCalculator {
    /// The largest integration step (default 1 m).
    pub maximum_calculation_step_size: Distance,
    /// The integration scheme (default midpoint RK2).
    pub integrator: IntegrationMethod,
}

impl Default for TrajectoryCalculator {
    fn default() -> Self {
        TrajectoryCalculator {
            maximum_calculation_step_size: DistanceUnit::Meter.new(1.0),
            integrator: IntegrationMethod::MidpointRK2,
        }
    }
}

/// C# `BallisticMath.CalculateAdjustment`: `atan(linear / distance)`, 0 when the distance is
/// not positive.
pub(crate) fn calculate_adjustment(linear: Distance, distance: Distance) -> Angle {
    if distance.value() > 0.0 {
        Measurement::<AngularUnit>::atan(linear / distance)
    } else {
        AngularUnit::Radian.new(0.0)
    }
}

/// C# `BallisticMath.OptimalGameWeight`: `weight_gr² · v_fps³ · 1.5e-12` lb.
pub(crate) fn optimal_game_weight(weight: Weight, velocity: Velocity) -> Weight {
    WeightUnit::Pound.new(
        weight.value_in(WeightUnit::Grain).powf(2.0)
            * velocity.value_in(VelocityUnit::FeetPerSecond).powf(3.0)
            * 1.5e-12,
    )
}

/// The drag table of the ammunition: the standard one, or the custom one passed in (required
/// for `GC`, C# `ValidateDragTable`).
fn validate_drag_table<'a>(
    ammunition: &Ammunition,
    drag_table: Option<&'a DragTable>,
) -> Result<&'a DragTable, Error> {
    if ammunition.ballistic_coefficient.table == DragTableId::GC {
        drag_table.ok_or(Error::CustomDragTableRequired)
    } else {
        DragTable::standard(ammunition.ballistic_coefficient.table)
    }
}

impl TrajectoryCalculator {
    /// Calculates the vertical and horizontal barrel adjustments that zero the rifle at
    /// `zero.distance` (C# `CalculateZeroParameters`; note the argument order: ammunition,
    /// **atmosphere, rifle**, zero).
    ///
    /// The impact is put on the aim point, offset by the zeroing offsets. The full
    /// [`calculate`](Self::calculate) trajectory is driven, so spin drift, Coriolis, the wind
    /// and the aerodynamic jump are all in the zero. `zero.ammunition` / `zero.atmosphere`
    /// override the arguments when set; `atmosphere` `None` is the default atmosphere. Of `shot`
    /// only the shot angle, the azimuth and the latitude are used. `accuracy` defaults to
    /// 0.1 mm.
    #[allow(clippy::too_many_arguments)] // the C# signature
    pub fn calculate_zero_parameters(
        &self,
        ammunition: &Ammunition,
        atmosphere: Option<&Atmosphere>,
        rifle: &Rifle,
        zero: &ZeroingParameters,
        shot: Option<&ShotParameters>,
        wind: &[Wind],
        drag_table: Option<&DragTable>,
        accuracy: Option<Distance>,
    ) -> Result<ZeroCalculatedParameters, Error> {
        let zero_ammunition = zero.ammunition.as_ref().unwrap_or(ammunition);
        let default_atmosphere;
        let zero_atmosphere = match (zero.atmosphere.as_ref(), atmosphere) {
            (Some(a), _) | (None, Some(a)) => a,
            (None, None) => {
                default_atmosphere = Atmosphere::default();
                &default_atmosphere
            }
        };
        let accuracy_millimeters = accuracy
            .unwrap_or(DistanceUnit::Millimeter.new(0.1))
            .value_in(DistanceUnit::Millimeter);

        let vertical_target = zero.vertical_offset.unwrap_or(Measurement::zero());
        let horizontal_target = zero.horizontal_offset.unwrap_or(Measurement::zero());
        let zero_distance_meters = zero.distance.value_in(DistanceUnit::Meter);

        // a single output row exactly at the zero distance (the range clamp lands it there)
        let mut solve_shot = ShotParameters::new(zero.distance, zero.distance);
        solve_shot.shot_angle = shot.and_then(|s| s.shot_angle);
        solve_shot.barrel_azimuth = shot.and_then(|s| s.barrel_azimuth);
        solve_shot.latitude = shot.and_then(|s| s.latitude);

        let mut drop_adjustment: Angle = Measurement::zero();
        // stays None when there is no horizontal effect to correct
        let mut windage_adjustment: Option<Angle> = None;

        for _approximation in 0..100 {
            solve_shot.zero_drop_adjustment = drop_adjustment;
            solve_shot.zero_windage_adjustment = windage_adjustment;

            let trajectory = match self.calculate(
                zero_ammunition,
                rifle,
                Some(zero_atmosphere),
                &solve_shot,
                wind,
                drag_table,
            ) {
                Ok(trajectory) => trajectory,
                // C#: the correction has walked the barrel elevation past the vertical, so the
                // launch no longer sends the projectile downrange
                Err(Error::TrajectoryCannotBeCalculated(_)) => {
                    return Err(Error::ZeroRangeCannotBeReached(
                        "the barrel elevation required to reach the zero distance no longer sends the projectile downrange",
                    ));
                }
                Err(e) => return Err(e),
            };

            let impact = trajectory.iter().rev().find(|point| {
                (point.distance.value_in(DistanceUnit::Meter) - zero_distance_meters).abs() < 0.05
            });
            let Some(impact) = impact else {
                return Err(Error::ZeroRangeCannotBeReached(
                    "the projectile cannot reach the zero distance",
                ));
            };

            // C#: miss at the zero distance: +vertical ⇒ impact below target ⇒ raise;
            // +horizontal ⇒ impact right of target (windage is left +) ⇒ tilt left. Newton step:
            // the linear miss over the zero distance is (to first order) the exact correction.
            let vertical_miss = vertical_target - impact.drop;
            let horizontal_miss = horizontal_target - impact.windage;

            let vertical_ok =
                vertical_miss.abs().value_in(DistanceUnit::Millimeter) < accuracy_millimeters;
            let horizontal_ok =
                horizontal_miss.abs().value_in(DistanceUnit::Millimeter) < accuracy_millimeters;
            if vertical_ok && horizontal_ok {
                return Ok(ZeroCalculatedParameters {
                    zero_drop_adjustment: drop_adjustment,
                    zero_windage_adjustment: windage_adjustment,
                });
            }

            if !vertical_ok {
                drop_adjustment += calculate_adjustment(vertical_miss, zero.distance);
            }
            if !horizontal_ok {
                windage_adjustment = Some(
                    windage_adjustment.unwrap_or(Measurement::zero())
                        + calculate_adjustment(horizontal_miss, zero.distance),
                );
            }
        }

        Err(Error::ZeroRangeCannotBeReached(
            "the projectile cannot be zeroed at the specified distance",
        ))
    }

    /// Calculates the trajectory (C# `Calculate`): rows every `shot.step` from the muzzle up to
    /// `shot.maximum_distance`; fewer when the projectile slows below
    /// [`MINIMUM_VELOCITY`] or drops below [`MAXIMUM_DROP`] first.
    ///
    /// `atmosphere` `None` is the default atmosphere; `wind` may be empty; `drag_table` is
    /// required (only) for a `GC` ballistic coefficient.
    pub fn calculate(
        &self,
        ammunition: &Ammunition,
        rifle: &Rifle,
        atmosphere: Option<&Atmosphere>,
        shot: &ShotParameters,
        wind: &[Wind],
        drag_table: Option<&DragTable>,
    ) -> Result<Vec<TrajectoryPoint>, Error> {
        let range_to = shot.maximum_distance;
        let step = shot.step;
        // not in C# (a zero step fails there on the row array size): a step must advance
        if !step.value().is_finite() || step.value() <= 0.0 {
            return Err(Error::InvalidArgument(
                "the step must be a positive finite distance",
            ));
        }
        if !range_to.value().is_finite() || range_to.value() < 0.0 {
            return Err(Error::InvalidArgument(
                "the maximum distance must be a finite, non-negative distance",
            ));
        }
        let calculation_step = self.calculation_step(step);

        let default_atmosphere;
        let atmosphere = match atmosphere {
            Some(a) => a,
            None => {
                default_atmosphere = Atmosphere::default();
                &default_atmosphere
            }
        };
        let drag_table = validate_drag_table(ammunition, drag_table)?;

        let mut stability_coefficient = 1.0;
        let calculate_drift = match (
            &rifle.rifling,
            ammunition.bullet_diameter,
            ammunition.bullet_length,
        ) {
            (Some(_), Some(_), Some(_)) => {
                stability_coefficient =
                    calculate_stability_coefficient(ammunition, rifle, atmosphere);
                true
            }
            _ => false,
        };

        // C#: new TrajectoryPoint[(int)(Math.Floor(rangeTo / step)) + 1]; an array that does
        // not fit an int fails in C# as well
        let rows = (range_to / step).floor();
        if rows >= f64::from(i32::MAX) {
            return Err(Error::InvalidArgument("too many output rows for the step"));
        }
        let capacity = rows as usize + 1;
        let mut trajectory_points: Vec<TrajectoryPoint> = Vec::with_capacity(capacity.min(100_000));

        let barrel_azimuth = shot.barrel_azimuth.unwrap_or(AngularUnit::Radian.new(0.0));

        // the dialed sight settings accumulated into the initial barrel orientation
        // vertical: zero elevation + per-shot elevation clicks + line-of-sight incline
        let mut barrel_elevation = shot.zero_drop_adjustment;
        if let Some(a) = shot.shot_drop_adjustment {
            barrel_elevation += a;
        }
        let has_shot_angle = shot.shot_angle.is_some();
        if let Some(a) = shot.shot_angle {
            barrel_elevation += a;
        }

        // horizontal: zero windage + per-shot windage clicks; positive tilts the barrel left
        let mut windage_angle = shot
            .zero_windage_adjustment
            .unwrap_or(AngularUnit::Radian.new(0.0));
        if let Some(a) = shot.shot_windage_adjustment {
            windage_angle += a;
        }

        let line_of_sight = shot.shot_angle.unwrap_or(AngularUnit::Radian.new(0.0));
        let line_of_sight_tan = line_of_sight.tan();
        let line_of_departure_tan = barrel_elevation.tan();
        let line_of_sight_cos = line_of_sight.cos();
        let line_of_sight_sin = line_of_sight.sin();

        // C#: performance-critical section, raw doubles. Units:
        //   velocity (vx, vy, vz, wx, wy, wz) — in vel_unit (the muzzle velocity's unit)
        //   position (rx, ry, rz)              — in meters
        //   altitude (alt_value)               — in alt_unit (the atmosphere's unit)
        //   time (dt)                          — in seconds, truncated to TimeSpan ticks
        let vel_unit = ammunition.muzzle_velocity.unit();
        let vel0 = ammunition.muzzle_velocity.value();
        let sight_height_meters = rifle.sight.sight_height.value_in(DistanceUnit::Meter);
        let calc_step_meters = calculation_step.value_in(DistanceUnit::Meter);
        let step_meters = step.value_in(DistanceUnit::Meter);
        let range_to_meters = range_to.value_in(DistanceUnit::Meter);

        let barrel_elev_cos = barrel_elevation.cos();
        let barrel_elev_sin = barrel_elevation.sin();
        let barrel_az_sin = barrel_azimuth.sin();
        let windage_cos = windage_angle.cos();
        let windage_sin = windage_angle.sin();

        // velocity: x toward the target, y vertical, z lateral (vel_unit); the azimuth does NOT
        // tilt the muzzle vector, it only orients the Coriolis terms
        let mut vx = vel0 * barrel_elev_cos * windage_cos;
        let mut vy = vel0 * barrel_elev_sin;
        let mut vz = vel0 * barrel_elev_cos * windage_sin;

        // position: x toward the target, y drop, z windage (m)
        let mut rx = 0.0;
        let mut ry = -sight_height_meters;
        let mut rz = 0.0;

        // wind (vel_unit)
        let (mut wx, mut wy, mut wz) = (0.0, 0.0, 0.0);
        let mut current_wind = 0;
        let mut next_wind_range_meters = 1e7;
        if let Some(first) = wind.first() {
            if wind.len() > 1
                && let Some(range) = first.maximum_range
            {
                next_wind_range_meters = range.value_in(DistanceUnit::Meter);
            }
            (wx, wy, wz) = wind_vector_raw(shot, first, vel_unit);
        }

        // drag: PIR * (vel_unit → fps) / BC — all constant multipliers combined
        let adjust_to_fps =
            Measurement::<VelocityUnit>::convert(1.0, vel_unit, VelocityUnit::FeetPerSecond);

        // C#: a zero or negative coefficient makes the drag infinite or negative and the
        // integration meaningless
        let ballistic_coefficient = ammunition.ballistic_coefficient_value()?;
        if !ballistic_coefficient.is_finite() || ballistic_coefficient <= 0.0 {
            return Err(Error::UnusableBallisticCoefficient);
        }

        let ballistic_factor = 1.0 / ballistic_coefficient;
        let accumulated_factor = PIR * adjust_to_fps * ballistic_factor;

        // gravity in vel_unit per second (e.g. ~32.17 ft/s²)
        let earth_gravity = Measurement::<VelocityUnit>::convert(
            Measurement::<AccelerationUnit>::convert(
                1.0,
                AccelerationUnit::EarthGravity,
                AccelerationUnit::MeterPerSecondSquare,
            ),
            VelocityUnit::MetersPerSecond,
            vel_unit,
        );

        let maximum_range_meters = range_to_meters + calc_step_meters / line_of_sight_cos;
        let maximum_drop_meters = MAXIMUM_DROP.value_in(DistanceUnit::Meter);
        let minimum_velocity = MINIMUM_VELOCITY.value_in(vel_unit);

        // C#: the altitude is tracked in its original unit to preserve the per-step meter →
        // alt_unit floating point pattern of the original Measurement arithmetic
        let alt_unit = atmosphere.altitude().unit();
        let mut alt_value = atmosphere.altitude().value();
        let meter_to_alt_unit =
            Measurement::<DistanceUnit>::convert(1.0, DistanceUnit::Meter, alt_unit);
        let mut alt_meters = atmosphere.altitude().value_in(DistanceUnit::Meter);
        let mut last_at_alt_meters = -1e9;

        let mut distance_meters = 0.0; // along the line of sight
        let mut next_range_dist_meters = 0.0;

        let mut drag_node: Option<usize> = None;
        let mut time_seconds: f64 = 0.0;

        let (mut density_factor, mach_measurement) =
            atmosphere.at_altitude(Measurement::new(alt_value, alt_unit));
        let mut mach_in_vel_unit = mach_measurement.value_in(vel_unit);

        // drift constants
        let rifling_direction = rifle.rifling.as_ref().map(|r| r.direction);
        let drift_direction: f64 = if calculate_drift {
            if rifling_direction == Some(TwistDirection::Right) {
                -1.0
            } else {
                1.0
            }
        } else {
            0.0
        };
        let drift_factor = if calculate_drift {
            1.25 * (stability_coefficient + 1.2)
        } else {
            0.0
        };
        let inch_to_meter =
            Measurement::<DistanceUnit>::convert(1.0, DistanceUnit::Inch, DistanceUnit::Meter);

        // Coriolis / Eötvös: closed-form corrections per output point (TOF, velocity and range
        // are not perturbed)
        let coriolis = shot.latitude.is_some();
        const CORIOLIS_OMEGA: f64 = 7.2921159e-5; // Earth rotation, rad/s
        let sin_lat = shot.latitude.map_or(0.0, |l| l.sin());
        let cos_lat = shot.latitude.map_or(0.0, |l| l.cos());
        // windage: Δwindage_m = coef * range_m * TOF_s, right in the N hemisphere
        let coriolis_h_coef = CORIOLIS_OMEGA * sin_lat;
        // vertical Eötvös as the gravity ratio g_eff / g: east lifts, west lowers
        let v0mps = ammunition
            .muzzle_velocity
            .value_in(VelocityUnit::MetersPerSecond);
        let coriolis_v_ratio = if coriolis {
            1.0 - 2.0 * CORIOLIS_OMEGA * cos_lat * barrel_az_sin * v0mps / 9.80665
        } else {
            1.0
        };

        // aerodynamic (crosswind) jump, Litz Eq 5.4: Y[MOA/mph] = 0.01·Sg − 0.0024·L + 0.032,
        // gated like spin drift, from the muzzle crosswind (the first wind zone)
        let mut aero_jump_angle_rad = 0.0;
        if calculate_drift
            && let (Some(first), Some(length), Some(diameter)) = (
                wind.first(),
                ammunition.bullet_length,
                ammunition.bullet_diameter,
            )
        {
            let length_calibers =
                length.value_in(DistanceUnit::Inch) / diameter.value_in(DistanceUnit::Inch);
            let aero_jump_moa_per_mph =
                0.01 * stability_coefficient - 0.0024 * length_calibers + 0.032;
            let cross_from_right_mph =
                (first.velocity * first.direction.sin()).value_in(VelocityUnit::MilesPerHour);
            let vertical_jump_sign = if rifling_direction == Some(TwistDirection::Right) {
                1.0
            } else {
                -1.0
            };
            let aero_jump_moa = aero_jump_moa_per_mph * cross_from_right_mph * vertical_jump_sign;
            aero_jump_angle_rad = Measurement::<AngularUnit>::convert(
                aero_jump_moa,
                AngularUnit::MOA,
                AngularUnit::Radian,
            );
        }

        // C#: vel_unit → m/s by division (not by multiplying with the reciprocal), to match
        // Measurement.In(MPS)
        let mps_to_vel =
            Measurement::<VelocityUnit>::convert(1.0, VelocityUnit::MetersPerSecond, vel_unit);

        let mut velocity_mag = (vx * vx + vy * vy + vz * vz).sqrt();

        while distance_meters <= maximum_range_meters {
            if (alt_meters - last_at_alt_meters).abs() > 1.0 {
                let (factor, mach) = atmosphere.at_altitude(Measurement::new(alt_value, alt_unit));
                density_factor = factor;
                mach_in_vel_unit = mach.value_in(vel_unit);
                last_at_alt_meters = alt_meters;
            }

            // C#: a non-finite velocity means the integration has blown up; checked explicitly
            // because the limits below compare false against NaN
            if !velocity_mag.is_finite() {
                return Err(Error::TrajectoryCannotBeCalculated(
                    "the projectile velocity is not a finite number - check the ballistic coefficient and the drag table",
                ));
            }

            // C#: vx is tested too: the step is derived from vx, so a projectile whose
            // horizontal velocity has decayed would keep the loop alive with an ever growing dt
            if vx < minimum_velocity || velocity_mag < minimum_velocity || ry < -maximum_drop_meters
            {
                break;
            }

            if rx >= next_wind_range_meters {
                current_wind += 1;
                (wx, wy, wz) = wind_vector_raw(shot, &wind[current_wind], vel_unit);
                next_wind_range_meters = match wind[current_wind].maximum_range {
                    Some(range) if current_wind != wind.len() - 1 => {
                        range.value_in(DistanceUnit::Meter)
                    }
                    _ => 1e7,
                };
            }

            if distance_meters >= next_range_dist_meters - RANGE_EMIT_EPSILON_METERS {
                let mut windage_m = rz;
                if calculate_drift {
                    windage_m += drift_factor
                        * time_seconds.powf(1.83)
                        * drift_direction
                        * inch_to_meter
                        * line_of_sight_cos;
                }

                let distance_meas = DistanceUnit::Meter.new(distance_meters);

                // C#: Coriolis/Eötvös modifies gravity, which acts only on the fall below the
                // vacuum bore line, so the fall is scaled by g_eff/g and the bore line (hence the
                // exact −sightHeight muzzle drop) is untouched; ry itself is never changed
                let mut ry_effective = ry;
                if coriolis {
                    // deflects right in the N hemisphere; windage is left + ⇒ subtract
                    windage_m -= coriolis_h_coef * distance_meters * time_seconds;
                    let bore_line = rx * line_of_departure_tan - sight_height_meters;
                    ry_effective = bore_line + (ry - bore_line) * coriolis_v_ratio;
                }

                let mut drop_flat_m = ry_effective; // vs the muzzle (vertical)
                let mut drop_m = ry_effective; // vs the line of sight (perpendicular)
                if has_shot_angle {
                    // C#: inclined fire: drop perpendicular to the line of sight; the resulting
                    // sightHeight*(cos-1) term is intentional (it pins the muzzle drop to exactly
                    // −sightHeight). Do not "simplify".
                    let y = ry_effective + sight_height_meters;
                    let y_rotated = -rx * line_of_sight_sin + y * line_of_sight_cos;
                    drop_m = y_rotated - sight_height_meters;
                }

                // aerodynamic jump: a constant angle ⇒ a vertical offset linear in range
                if aero_jump_angle_rad != 0.0 {
                    drop_m += aero_jump_angle_rad * distance_meters;
                    drop_flat_m += aero_jump_angle_rad * rx;
                }

                let windage_meas = DistanceUnit::Meter.new(windage_m);
                let drop_meas = DistanceUnit::Meter.new(drop_m);
                let velocity_out = Measurement::new(velocity_mag, vel_unit);
                let time = timespan_seconds(time_seconds).ok_or(
                    Error::TrajectoryCannotBeCalculated("the time of flight is out of range"),
                )?;

                trajectory_points.push(TrajectoryPoint {
                    time: TimeUnit::Second.new(time),
                    distance: distance_meas,
                    distance_flat: DistanceUnit::Meter.new(rx),
                    velocity: velocity_out,
                    mach: velocity_mag / mach_in_vel_unit,
                    drop: drop_meas,
                    drop_flat: DistanceUnit::Meter.new(drop_flat_m),
                    windage: windage_meas,
                    energy: kinetic_energy(ammunition.weight, velocity_out),
                    line_of_sight_elevation: DistanceUnit::Meter.new(rx * line_of_sight_tan),
                    line_of_departure_elevation: DistanceUnit::Meter
                        .new(rx * line_of_departure_tan - sight_height_meters),
                    drop_adjustment: calculate_adjustment(drop_meas, distance_meas),
                    windage_adjustment: calculate_adjustment(windage_meas, distance_meas),
                    optimal_game_weight: optimal_game_weight(ammunition.weight, velocity_out),
                    // downrange Sg grows as (v0/v)^1.25
                    gyroscopic_stability: calculate_drift
                        .then(|| stability_coefficient * (vel0 / velocity_mag).powf(1.25)),
                });

                next_range_dist_meters += step_meters;
                if trajectory_points.len() == capacity {
                    break;
                }
            }

            // --- the physics integration step ---

            // C#: shorten only the sub-step that would cross the next output range, so the row
            // lands (near-)exactly on the requested distance
            let mut effective_calc_step = calc_step_meters;
            let step_to_next_range = (next_range_dist_meters - distance_meters) * line_of_sight_cos;
            if step_to_next_range > 0.0 && step_to_next_range < effective_calc_step {
                effective_calc_step = step_to_next_range;
            }

            // C#: dt goes through TimeSpan (tick truncation), floored at one tick
            let mut dt = timespan_seconds(effective_calc_step / (vx / mps_to_vel)).ok_or(
                Error::TrajectoryCannotBeCalculated("the integration time step is out of range"),
            )?;
            if dt < MINIMUM_TIME_STEP_SECONDS {
                dt = MINIMUM_TIME_STEP_SECONDS;
            }

            let rx_before = rx;

            let dry;
            match self.integrator {
                IntegrationMethod::Euler => {
                    // semi-implicit Euler: the position uses the just-updated velocity
                    let vax = vx - wx;
                    let vay = vy - wy;
                    let vaz = vz - wz;

                    let velocity_adj = (vax * vax + vay * vay + vaz * vaz).sqrt();
                    let current_mach = velocity_adj / mach_in_vel_unit;

                    let node = walk_drag_node(drag_table, &mut drag_node, current_mach);

                    let drag = accumulated_factor
                        * density_factor
                        * drag_table.nodes()[node].calculate_drag(current_mach)
                        * velocity_adj;
                    let factor = dt * drag;

                    vx -= factor * vax;
                    vy = vy - factor * vay - earth_gravity * dt;
                    vz -= factor * vaz;

                    let drx = vx / mps_to_vel * dt;
                    dry = vy / mps_to_vel * dt;
                    let drz = vz / mps_to_vel * dt;

                    rx += drx;
                    ry += dry;
                    rz += drz;
                }
                IntegrationMethod::MidpointRK2 => {
                    // midpoint RK2: a1 at the start, half a step to the midpoint, a2 there;
                    // the velocity advances by a2·dt, the position by the midpoint velocity·dt
                    let (a1x, a1y, a1z) = acceleration(
                        (vx, vy, vz),
                        (wx, wy, wz),
                        accumulated_factor,
                        density_factor,
                        mach_in_vel_unit,
                        earth_gravity,
                        drag_table,
                        &mut drag_node,
                    );

                    let half = dt * 0.5;
                    let vmx = vx + a1x * half;
                    let vmy = vy + a1y * half;
                    let vmz = vz + a1z * half;

                    let (a2x, a2y, a2z) = acceleration(
                        (vmx, vmy, vmz),
                        (wx, wy, wz),
                        accumulated_factor,
                        density_factor,
                        mach_in_vel_unit,
                        earth_gravity,
                        drag_table,
                        &mut drag_node,
                    );

                    vx += a2x * dt;
                    vy += a2y * dt;
                    vz += a2z * dt;

                    rx += vmx / mps_to_vel * dt;
                    dry = vmy / mps_to_vel * dt;
                    rz += vmz / mps_to_vel * dt;
                    ry += dry;
                }
            }

            // C#: every termination condition is reached through rx; a step that does not
            // move it forward would spin the loop forever
            if rx <= rx_before {
                return Err(Error::TrajectoryCannotBeCalculated(
                    "the trajectory cannot be calculated for the specified parameters",
                ));
            }

            distance_meters = rx / line_of_sight_cos;
            alt_value += dry * meter_to_alt_unit; // alt_unit (the Measurement operator+ FP path)
            alt_meters += dry;

            velocity_mag = (vx * vx + vy * vy + vz * vz).sqrt();
            time_seconds += dt;
        }

        Ok(trajectory_points)
    }

    /// C# `GetCalculationStep`: half the output step, divided down by powers of ten when it is
    /// larger than the maximum step.
    fn calculation_step(&self, step: Distance) -> Distance {
        calculation_step(step, self.maximum_calculation_step_size)
    }
}

/// C# `GetCalculationStep(step, maximumStep)`.
pub(crate) fn calculation_step(step: Distance, maximum_step: Distance) -> Distance {
    // do it twice for increased accuracy of the velocity calculation and 10 times per step
    let mut step = step / 2.0;
    if step > maximum_step {
        let step_order = step.value().log10().floor() as i32;
        let maximum_order = maximum_step.value_in(step.unit()).log10().floor() as i32;
        step /= 10f64.powf(f64::from(step_order - maximum_order + 1));
    }
    step
}

/// Moves the drag node cursor to the node of `mach` (finding it first if there is none yet),
/// clamped to the ends of the table (C#: custom tables may not reach down to Mach 0).
#[inline]
fn walk_drag_node(table: &DragTable, cursor: &mut Option<usize>, mach: f64) -> usize {
    let nodes = table.nodes();
    let mut node = cursor.unwrap_or_else(|| table.find(mach));
    while node > 0 && nodes[node].mach() > mach {
        node -= 1;
    }
    while node + 1 < nodes.len() && nodes[node + 1].mach() <= mach {
        node += 1;
    }
    *cursor = Some(node);
    node
}

/// Drag + gravity acceleration (vel_unit per second) at the velocity `v` (C# `Acceleration`).
#[allow(clippy::too_many_arguments)] // the C# signature
#[inline]
fn acceleration(
    (vx, vy, vz): (f64, f64, f64),
    (wx, wy, wz): (f64, f64, f64),
    accumulated_factor: f64,
    density_factor: f64,
    mach_in_vel_unit: f64,
    earth_gravity: f64,
    drag_table: &DragTable,
    cursor: &mut Option<usize>,
) -> (f64, f64, f64) {
    let vax = vx - wx;
    let vay = vy - wy;
    let vaz = vz - wz;

    let velocity_adj = (vax * vax + vay * vay + vaz * vaz).sqrt();
    let mach = velocity_adj / mach_in_vel_unit;

    let node = walk_drag_node(drag_table, cursor, mach);

    let drag = accumulated_factor
        * density_factor
        * drag_table.nodes()[node].calculate_drag(mach)
        * velocity_adj;
    (-drag * vax, -drag * vay - earth_gravity, -drag * vaz)
}

/// The wind vector in vel_unit, decomposed with the sight + shot angle and the cant
/// (C# `WindVectorRaw`).
fn wind_vector_raw(shot: &ShotParameters, wind: &Wind, units: VelocityUnit) -> (f64, f64, f64) {
    let mut shot_angle = shot.zero_drop_adjustment;
    if let Some(a) = shot.shot_drop_adjustment {
        shot_angle += a;
    }
    if let Some(a) = shot.shot_angle {
        shot_angle += a;
    }

    let sight_cosine = shot_angle.cos();
    let sight_sine = shot_angle.sin();
    let cant = shot.cant_angle.unwrap_or(AngularUnit::Radian.new(0.0));
    let cant_cosine = cant.cos();
    let cant_sine = cant.sin();

    let range_velocity = (wind.velocity * wind.direction.cos()).value_in(units);
    let cross_component = (wind.velocity * wind.direction.sin()).value_in(units);

    let range_factor = -range_velocity * sight_sine;

    (
        range_velocity * sight_cosine,
        range_factor * cant_cosine + cross_component * cant_sine,
        cross_component * cant_cosine - range_factor * cant_sine,
    )
}

/// The Miller stability coefficient Sg (C# `CalculateStabilityCoefficient`); requires the
/// rifling and both bullet dimensions.
fn calculate_stability_coefficient(
    ammunition: &Ammunition,
    rifle: &Rifle,
    atmosphere: &Atmosphere,
) -> f64 {
    let (Some(rifling), Some(diameter), Some(length)) = (
        rifle.rifling.as_ref(),
        ammunition.bullet_diameter,
        ammunition.bullet_length,
    ) else {
        return 1.0;
    };
    let weight = ammunition.weight.value_in(WeightUnit::Grain);
    let diameter = diameter.value_in(DistanceUnit::Inch);
    let twist = rifling.rifling_step.value_in(DistanceUnit::Inch) / diameter;
    let length = length.value_in(DistanceUnit::Inch) / diameter;
    let sd =
        30.0 * weight / (twist.powf(2.0) * diameter.powf(3.0) * length * (1.0 + length.powf(2.0)));
    let fv = (ammunition
        .muzzle_velocity
        .value_in(VelocityUnit::FeetPerSecond)
        / 2800.0)
        .powf(1.0 / 3.0);

    let ft = atmosphere
        .temperature()
        .value_in(TemperatureUnit::Fahrenheit);
    let pt = atmosphere
        .pressure()
        .value_in(PressureUnit::InchesOfMercury);
    let ftp = ((ft + 460.0) / (59.0 + 460.0)) * (29.92 / pt);
    sd * fv * ftp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculation_step_is_half_then_powers_of_ten() {
        let max = DistanceUnit::Meter.new(1.0);
        // 25 yd → 12.5 yd → /100 → 0.125 yd (~11 cm)
        let s = calculation_step(DistanceUnit::Yard.new(25.0), max);
        assert_eq!(s.unit(), DistanceUnit::Yard);
        assert!((s.value() - 0.125).abs() < 1e-12);
        // below the maximum: just halved
        let s = calculation_step(DistanceUnit::Meter.new(1.0), max);
        assert_eq!(s.value(), 0.5);
    }
}
