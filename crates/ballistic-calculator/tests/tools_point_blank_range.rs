//! Port of the C# `Tools/PointBlankRangeTest`.
//!
//! `NullTrajectory_Throws` is not ported: a Rust slice cannot be null.

mod common;

use ballistic_calculator::tools::point_blank_range::{self, PointBlankAim};
use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

const STEP_YD: f64 = 5.0;

fn trajectory(zero_yd: f64, max_yd: f64) -> Vec<TrajectoryPoint> {
    let ammo = Ammunition::new(
        WeightUnit::Grain.new(168.0),
        BallisticCoefficient::new(0.223, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2700.0),
    );
    let rifle = Rifle::new(
        Sight {
            sight_height: DistanceUnit::Inch.new(1.5),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        },
        ZeroingParameters::new(DistanceUnit::Yard.new(zero_yd)),
    );
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(STEP_YD),
        DistanceUnit::Yard.new(max_yd),
    );
    shot.apply(&zero(&cal, &ammo, &atmo, &rifle, None));
    cal.calculate(&ammo, &rifle, Some(&atmo), &shot, &[], None)
        .unwrap()
}

fn default_trajectory() -> Vec<TrajectoryPoint> {
    trajectory(250.0, 700.0)
}

/// C# `DropInchAt(traj, double yards)`: NaN when there is no point there (which fails any
/// range assertion), so a missing point fails here too.
#[track_caller]
fn drop_inch_at(traj: &[TrajectoryPoint], yards: f64) -> f64 {
    traj.iter()
        .find(|x| (x.distance.value_in(DistanceUnit::Yard) - yards).abs() < 0.5)
        .unwrap_or_else(|| panic!("no trajectory point at {yards} yd"))
        .drop
        .value_in(DistanceUnit::Inch)
}

#[track_caller]
fn drop_inch_at_range(traj: &[TrajectoryPoint], range: Distance) -> f64 {
    drop_inch_at(traj, range.value_in(DistanceUnit::Yard))
}

#[track_caller]
fn in_range(value: f64, min: f64, max: f64, because: &str) {
    assert!(
        value >= min && value <= max,
        "{because}: expected {value} in [{min}, {max}]"
    );
}

fn yd(d: Distance) -> f64 {
    d.value_in(DistanceUnit::Yard)
}

#[test]
fn center_aim_corridor_stays_within_half_and_exits_at_bottom() {
    let traj = default_trajectory();
    let vital = DistanceUnit::Inch.new(10.0); // half = 5 in

    let r = point_blank_range::analyze(&traj, vital, PointBlankAim::Center).unwrap();

    in_range(
        drop_inch_at_range(&traj, r.minimum_range),
        -5.0,
        5.0,
        "drop at minimum range",
    );
    in_range(
        drop_inch_at_range(&traj, r.maximum_range),
        -5.0,
        5.0,
        "drop at maximum range",
    );
    // the point one step past the far edge has dropped out of the bottom of the zone
    let past = drop_inch_at(&traj, yd(r.maximum_range) + STEP_YD);
    assert!(past < -5.0, "one step past the far edge: {past}");

    assert!(yd(r.maximum_range) > yd(r.minimum_range));
    in_range(
        yd(r.maximum_ordinate_range),
        yd(r.minimum_range),
        yd(r.maximum_range),
        "maximum ordinate range",
    );
}

#[test]
fn bottom_aim_corridor_sits_above_line_of_sight() {
    let traj = default_trajectory();
    let vital = DistanceUnit::Inch.new(10.0); // corridor 0 .. 10 in

    let r = point_blank_range::analyze(&traj, vital, PointBlankAim::Bottom).unwrap();

    in_range(
        drop_inch_at_range(&traj, r.minimum_range),
        0.0,
        10.0,
        "drop at minimum range",
    );
    in_range(
        drop_inch_at_range(&traj, r.maximum_range),
        0.0,
        10.0,
        "drop at maximum range",
    );
    // one step past the far edge the path has dropped below the line of sight (below the zone)
    let past = drop_inch_at(&traj, yd(r.maximum_range) + STEP_YD);
    assert!(past < 0.0, "one step past the far edge: {past}");
}

#[test]
fn center_vs_bottom_different_corridors() {
    let traj = default_trajectory();
    let vital = DistanceUnit::Inch.new(10.0);

    let center = point_blank_range::analyze(&traj, vital, PointBlankAim::Center).unwrap();
    let bottom = point_blank_range::analyze(&traj, vital, PointBlankAim::Bottom).unwrap();

    // center allows the path to drop half a zone below the sight line, so it reaches farther;
    // bottom requires the path to stay at or above the sight line, so it starts later
    assert!(yd(center.maximum_range) > yd(bottom.maximum_range));
    assert!(yd(center.minimum_range) < yd(bottom.minimum_range));
}

#[test]
fn danger_space_is_corridor_length() {
    let traj = default_trajectory();
    let r =
        point_blank_range::analyze(&traj, DistanceUnit::Inch.new(8.0), PointBlankAim::default())
            .unwrap();

    approx(
        yd(r.danger_space),
        yd(r.maximum_range) - yd(r.minimum_range),
        1e-6,
        "danger space",
    );
}

#[test]
fn maximum_ordinate_is_peak_drop() {
    let traj = default_trajectory();
    let r = point_blank_range::analyze(
        &traj,
        DistanceUnit::Inch.new(10.0),
        PointBlankAim::default(),
    )
    .unwrap();

    let peak = traj
        .iter()
        .map(|p| p.drop.value_in(DistanceUnit::Inch))
        .fold(f64::NEG_INFINITY, f64::max);
    approx(
        r.maximum_ordinate.value_in(DistanceUnit::Inch),
        peak,
        1e-6,
        "maximum ordinate",
    );
    approx(
        drop_inch_at_range(&traj, r.maximum_ordinate_range),
        peak,
        1e-6,
        "drop at the maximum ordinate range",
    );
}

#[test]
fn larger_vital_zone_reaches_no_less_far() {
    let traj = default_trajectory();
    let small =
        point_blank_range::analyze(&traj, DistanceUnit::Inch.new(6.0), PointBlankAim::default())
            .unwrap();
    let large = point_blank_range::analyze(
        &traj,
        DistanceUnit::Inch.new(12.0),
        PointBlankAim::default(),
    )
    .unwrap();

    assert!(yd(large.maximum_range) >= yd(small.maximum_range));
}

#[test]
fn non_positive_vital_zone_throws() {
    let traj = default_trajectory();
    assert!(matches!(
        point_blank_range::analyze(&traj, DistanceUnit::Inch.new(0.0), PointBlankAim::default()),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
}

#[test]
fn corridor_never_left_within_trajectory_throws() {
    let traj = trajectory(250.0, 200.0);
    // a vital zone far larger than any drop over 200 yd keeps the path inside for the whole run
    assert!(matches!(
        point_blank_range::analyze(
            &traj,
            DistanceUnit::Inch.new(400.0),
            PointBlankAim::default()
        ),
        Err(ballistic_calculator::Error::NoSolution(_))
    ));
}
