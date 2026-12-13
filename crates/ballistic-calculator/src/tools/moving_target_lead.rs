//! The aim-off lead for a moving target (C# `Tools/MovingTargetLead.cs`).
//!
//! The target motion direction uses the same convention as a [`Wind`](crate::Wind) direction:
//! 0° is straight along the line of sight (no lead), 90° is a full crossing from the right and
//! 270° a full crossing from the left. Only the crossing component of the motion produces lead.
//! The result follows the trajectory windage sign (positive left, negative right).
//!
//! The C# time of flight is a `TimeSpan`; here it is a [`Time`] measurement, the type of
//! [`TrajectoryPoint::time`]. Its value is used as is (C# `TotalSeconds`), not truncated to
//! whole `TimeSpan` ticks.
//!
//! ```
//! use ballistic_calculator::tools::moving_target_lead;
//! use gehtsoft_measurements::{AngularUnit, DistanceUnit, TimeUnit, VelocityUnit};
//!
//! let lead = moving_target_lead::lead(
//!     VelocityUnit::MetersPerSecond.new(4.0),
//!     AngularUnit::Degree.new(90.0),
//!     TimeUnit::Second.new(0.5),
//! );
//! assert!((lead.value_in(DistanceUnit::Meter) - 2.0).abs() < 1e-12);
//! ```

use gehtsoft_measurements::{
    Angle, Distance, DistanceUnit, Time, TimeUnit, Velocity, VelocityUnit,
};

use crate::calculator::calculate_adjustment;
use crate::shot::TrajectoryPoint;

/// The linear lead: how far to the side of the target's current position to aim (C#
/// `MovingTargetLead.Lead(speed, direction, TimeSpan)`).
///
/// Equals the target crossing speed times the time of flight, in meters; convert it to the
/// desired units with [`to`](gehtsoft_measurements::Measurement::to) or
/// [`value_in`](gehtsoft_measurements::Measurement::value_in).
pub fn lead(target_speed: Velocity, moving_direction: Angle, time_of_flight: Time) -> Distance {
    let cross_speed_mps =
        target_speed.value_in(VelocityUnit::MetersPerSecond) * moving_direction.sin();
    DistanceUnit::Meter.new(cross_speed_mps * time_of_flight.value_in(TimeUnit::Second))
}

/// The linear lead at a trajectory point, using its time of flight (C#
/// `MovingTargetLead.Lead(speed, direction, TrajectoryPoint)`).
pub fn lead_at_point(
    target_speed: Velocity,
    moving_direction: Angle,
    point: &TrajectoryPoint,
) -> Distance {
    lead(target_speed, moving_direction, point.time)
}

/// The angular lead: the sight hold-off for the moving target at the given range (C#
/// `MovingTargetLead.LeadAngle(speed, direction, TimeSpan, range)`).
///
/// Equals the arctangent of the linear lead over the range (0 when the range is not positive),
/// in radians; convert it to MOA, Mil and so on with
/// [`to`](gehtsoft_measurements::Measurement::to).
pub fn lead_angle(
    target_speed: Velocity,
    moving_direction: Angle,
    time_of_flight: Time,
    range: Distance,
) -> Angle {
    calculate_adjustment(lead(target_speed, moving_direction, time_of_flight), range)
}

/// The angular lead at a trajectory point, using its time of flight and distance (C#
/// `MovingTargetLead.LeadAngle(speed, direction, TrajectoryPoint)`).
pub fn lead_angle_at_point(
    target_speed: Velocity,
    moving_direction: Angle,
    point: &TrajectoryPoint,
) -> Angle {
    lead_angle(target_speed, moving_direction, point.time, point.distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gehtsoft_measurements::AngularUnit;

    #[test]
    fn zero_range_gives_zero_angle() {
        let angle = lead_angle(
            VelocityUnit::MetersPerSecond.new(5.0),
            AngularUnit::Degree.new(90.0),
            TimeUnit::Second.new(1.0),
            DistanceUnit::Meter.new(0.0),
        );
        assert_eq!(angle.value_in(AngularUnit::Radian), 0.0);
    }

    #[test]
    fn time_unit_is_honored() {
        let lead = lead(
            VelocityUnit::MetersPerSecond.new(10.0),
            AngularUnit::Degree.new(90.0),
            TimeUnit::Millisecond.new(500.0),
        );
        assert!((lead.value_in(DistanceUnit::Meter) - 5.0).abs() < 1e-9);
    }
}
