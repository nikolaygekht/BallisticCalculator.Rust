//! Port of the C# `Tools/MovingTargetLeadTest`. `NullPoint_Throws` is not ported: a
//! `&TrajectoryPoint` cannot be null.

mod common;

use ballistic_calculator::tools::moving_target_lead;
use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

fn mph(v: f64) -> Velocity {
    VelocityUnit::MilesPerHour.new(v)
}

fn deg(a: f64) -> Angle {
    AngularUnit::Degree.new(a)
}

fn seconds(s: f64) -> Time {
    TimeUnit::Second.new(s)
}

/// A full crossing target (90 degrees) leads by exactly speed times time of flight.
#[test]
fn full_crossing_lead_equals_speed_times_tof() {
    let lead = moving_target_lead::lead(mph(10.0), deg(90.0), seconds(1.5));

    let expected_meters = mph(10.0).value_in(VelocityUnit::MetersPerSecond) * 1.5;
    approx(
        lead.value_in(DistanceUnit::Meter),
        expected_meters,
        1e-9,
        "lead",
    );
}

/// Head-on and straight-away targets (0 and 180 degrees) have no crossing component, so no lead.
#[test]
fn no_crossing_component_no_lead() {
    for direction_deg in [0.0, 180.0] {
        let lead = moving_target_lead::lead(mph(15.0), deg(direction_deg), seconds(1.0));
        approx(
            lead.value_in(DistanceUnit::Meter),
            0.0,
            1e-9,
            &format!("{direction_deg} deg"),
        );
    }
}

/// The two crossing directions produce equal-magnitude, opposite-sign leads (left + / right −).
#[test]
fn opposite_crossings_flip_sign() {
    let from_right = moving_target_lead::lead(mph(12.0), deg(90.0), seconds(1.0));
    let from_left = moving_target_lead::lead(mph(12.0), deg(270.0), seconds(1.0));

    assert!(from_right.value_in(DistanceUnit::Meter) > 0.0);
    approx(
        from_left.value_in(DistanceUnit::Meter),
        -from_right.value_in(DistanceUnit::Meter),
        1e-9,
        "from left",
    );
}

/// A partial crossing scales by the sine of the direction.
#[test]
fn partial_crossing_scales_by_sine() {
    let full = moving_target_lead::lead(mph(10.0), deg(90.0), seconds(2.0));
    let partial = moving_target_lead::lead(mph(10.0), deg(30.0), seconds(2.0));

    approx(
        partial.value_in(DistanceUnit::Meter),
        full.value_in(DistanceUnit::Meter) * (std::f64::consts::PI / 6.0).sin(),
        1e-9,
        "partial",
    );
}

/// The angular lead is the arctangent of the linear lead over the range.
#[test]
fn lead_angle_is_atan_of_lead_over_range() {
    let speed = mph(10.0);
    let dir = deg(90.0);
    let tof = seconds(0.6);
    let range = DistanceUnit::Yard.new(300.0);

    let lead = moving_target_lead::lead(speed, dir, tof);
    let angle = moving_target_lead::lead_angle(speed, dir, tof, range);

    let expected =
        (lead.value_in(DistanceUnit::Meter) / range.value_in(DistanceUnit::Meter)).atan();
    approx(angle.value_in(AngularUnit::Radian), expected, 1e-9, "angle");
}

/// The unit of the result is chosen by the caller; the same lead reads consistently across
/// units.
#[test]
fn lead_converts_to_requested_units() {
    let lead = moving_target_lead::lead(mph(20.0), deg(90.0), seconds(1.0));

    let meters = lead.value_in(DistanceUnit::Meter);
    approx(
        lead.value_in(DistanceUnit::Inch),
        meters / 0.0254,
        1e-6,
        "inch",
    );
    approx(
        lead.value_in(DistanceUnit::Centimeter),
        meters * 100.0,
        1e-6,
        "cm",
    );
}

/// The trajectory point functions use the point's time of flight and distance.
#[test]
fn trajectory_point_overloads_use_point_time_and_distance() {
    let ammo = Ammunition::new(
        WeightUnit::Grain.new(168.0),
        BallisticCoefficient::new(0.223, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2700.0),
    );
    let rifle = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    );
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();
    let mut shot =
        ShotParameters::new(DistanceUnit::Yard.new(100.0), DistanceUnit::Yard.new(500.0));
    shot.apply(&zero(&cal, &ammo, &atmo, &rifle, None));

    let traj = cal
        .calculate(&ammo, &rifle, Some(&atmo), &shot, &[], None)
        .unwrap();
    let point = traj
        .iter()
        .find(|p| (p.distance.value_in(DistanceUnit::Yard) - 300.0).abs() < 0.5)
        .expect("a point at 300 yd");

    let speed = mph(8.0);
    let dir = deg(90.0);

    assert_eq!(
        moving_target_lead::lead_at_point(speed, dir, point).value_in(DistanceUnit::Meter),
        moving_target_lead::lead(speed, dir, point.time).value_in(DistanceUnit::Meter)
    );
    assert_eq!(
        moving_target_lead::lead_angle_at_point(speed, dir, point).value_in(AngularUnit::Mil),
        moving_target_lead::lead_angle(speed, dir, point.time, point.distance)
            .value_in(AngularUnit::Mil)
    );
}
