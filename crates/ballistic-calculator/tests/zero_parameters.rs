//! Port of the C# `ZeroParametersTest`: `calculate_zero_parameters` solves the vertical and
//! horizontal barrel adjustments by driving the full trajectory, so drift, Coriolis, the wind
//! and the aerodynamic jump are folded into the zero.
//!
//! Not ported: `NullArguments_Throw` (the arguments are references, they cannot be null).

mod common;

use ballistic_calculator::*;
use gehtsoft_measurements::*;

fn ammo() -> Ammunition {
    Ammunition::with_dimensions(
        WeightUnit::Grain.new(168.0),
        BallisticCoefficient::new(0.223, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2700.0),
        DistanceUnit::Inch.new(0.308),
        DistanceUnit::Inch.new(1.210),
    )
}

fn sight() -> Sight {
    Sight {
        sight_height: DistanceUnit::Inch.new(1.5),
        vertical_click: Some(Measurement::zero()),
        horizontal_click: Some(Measurement::zero()),
    }
}

/// With rifling: spin drift is active.
fn rifled_rifle(zero_yd: f64) -> Rifle {
    Rifle::with_rifling(
        sight(),
        ZeroingParameters::new(DistanceUnit::Yard.new(zero_yd)),
        Rifling::new(DistanceUnit::Inch.new(11.0), TwistDirection::Right),
    )
}

/// No rifling: no drift, so the windage comes only from Coriolis (if the latitude is set).
fn plain_rifle(zero_yd: f64) -> Rifle {
    Rifle::new(
        sight(),
        ZeroingParameters::new(DistanceUnit::Yard.new(zero_yd)),
    )
}

#[allow(clippy::too_many_arguments)] // the C# signature
fn calculate_zero(
    cal: &TrajectoryCalculator,
    ammo: &Ammunition,
    atmo: &Atmosphere,
    rifle: &Rifle,
    zero: &ZeroingParameters,
    shot: Option<&ShotParameters>,
    wind: &[Wind],
) -> Result<ZeroCalculatedParameters, ballistic_calculator::Error> {
    cal.calculate_zero_parameters(ammo, Some(atmo), rifle, zero, shot, wind, None, None)
}

/// Reproduces the solver's trajectory (a single row at the zero distance) with the returned
/// adjustments applied, and returns the impact point.
#[allow(clippy::too_many_arguments)] // the C# signature
fn impact_at_zero(
    cal: &TrajectoryCalculator,
    ammo: &Ammunition,
    rifle: &Rifle,
    atmo: &Atmosphere,
    zero: &ZeroingParameters,
    result: &ZeroCalculatedParameters,
    context: Option<&ShotParameters>,
    wind: &[Wind],
) -> TrajectoryPoint {
    let mut shot = ShotParameters::new(zero.distance, zero.distance);
    shot.shot_angle = context.and_then(|c| c.shot_angle);
    shot.barrel_azimuth = context.and_then(|c| c.barrel_azimuth);
    shot.latitude = context.and_then(|c| c.latitude);
    shot.apply(result);
    let trajectory = cal
        .calculate(ammo, rifle, Some(atmo), &shot, wind, None)
        .unwrap();
    trajectory.last().unwrap().clone()
}

/// With no drift and no Coriolis the horizontal solve is a no-op (windage stays `None`) and the
/// vertical adjustment alone puts the impact on aim at the zero distance.
#[test]
fn plain_zero_no_windage_zeroes_vertically() {
    let ammo = ammo();
    let rifle = plain_rifle(100.0);
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();

    let result = calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, None, &[]).unwrap();

    assert!(
        result.zero_windage_adjustment.is_none(),
        "no drift and no Coriolis => nothing to correct horizontally"
    );
    assert!(
        result.zero_drop_adjustment.value_in(AngularUnit::MOA) > 0.0,
        "the barrel is elevated to zero"
    );

    let impact = impact_at_zero(&cal, &ammo, &rifle, &atmo, &rifle.zero, &result, None, &[]);
    common::approx(impact.drop.value_in(DistanceUnit::Inch), 0.0, 0.02, "drop");
    common::approx(
        impact.windage.value_in(DistanceUnit::Inch),
        0.0,
        0.02,
        "windage",
    );
}

/// The returned adjustments actually zero the rifle: driven back through the trajectory the
/// impact lands on the aim point at the zero distance.
#[test]
fn computed_zero_puts_impact_on_aim() {
    let ammo = ammo();
    let rifle = rifled_rifle(200.0);
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();

    let result = calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, None, &[]).unwrap();
    let impact = impact_at_zero(&cal, &ammo, &rifle, &atmo, &rifle.zero, &result, None, &[]);

    common::approx(impact.drop.value_in(DistanceUnit::Inch), 0.0, 0.02, "drop");
    common::approx(
        impact.windage.value_in(DistanceUnit::Inch),
        0.0,
        0.02,
        "windage",
    );
}

/// A right-hand twist drifts right, so the horizontal zero dials a positive (left) correction.
#[test]
fn right_twist_produces_left_windage_correction() {
    let ammo = ammo();
    let rifle = rifled_rifle(1000.0);
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();

    let result = calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, None, &[]).unwrap();

    let windage = result.zero_windage_adjustment.expect("windage adjustment");
    assert!(
        windage.value_in(AngularUnit::MOA) > 0.0,
        "left correction counters the right drift"
    );
}

/// Non-zero impact offsets are honored: the impact lands at the requested offset, not the aim
/// point.
#[test]
fn offsets_land_at_requested_offset() {
    let ammo = ammo();
    let rifle = rifled_rifle(100.0);
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();

    let zero = ZeroingParameters {
        vertical_offset: Some(DistanceUnit::Inch.new(2.0)), // up
        horizontal_offset: Some(DistanceUnit::Inch.new(1.0)), // left
        ..ZeroingParameters::new(DistanceUnit::Yard.new(100.0))
    };

    let result = calculate_zero(&cal, &ammo, &atmo, &rifle, &zero, None, &[]).unwrap();
    let impact = impact_at_zero(&cal, &ammo, &rifle, &atmo, &zero, &result, None, &[]);

    common::approx(impact.drop.value_in(DistanceUnit::Inch), 2.0, 0.02, "drop");
    common::approx(
        impact.windage.value_in(DistanceUnit::Inch),
        1.0,
        0.02,
        "windage",
    );
}

/// Coriolis is folded into the zero: on a smooth-bore (no drift) a set latitude still produces
/// a windage correction (N hemisphere deflects right => positive/left correction).
#[test]
fn coriolis_affects_windage_zero() {
    let ammo = ammo();
    let rifle = plain_rifle(1000.0);
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();

    let no_lat = calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, None, &[]).unwrap();
    assert!(
        no_lat.zero_windage_adjustment.is_none(),
        "no drift, no latitude => no horizontal correction"
    );

    // C# `new ShotParameters { Latitude = 60° }`: only the angles and the latitude are used
    let mut context = ShotParameters::new(Measurement::zero(), Measurement::zero());
    context.latitude = Some(AngularUnit::Degree.new(60.0));
    let with_lat =
        calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, Some(&context), &[]).unwrap();

    let windage = with_lat
        .zero_windage_adjustment
        .expect("windage adjustment");
    assert!(windage.value_in(AngularUnit::MOA) > 0.0);
}

fn crosswind() -> [Wind; 1] {
    [Wind::new(
        VelocityUnit::MilesPerHour.new(12.0),
        AngularUnit::Degree.new(90.0),
    )]
}

/// Zeroing under a crosswind folds the wind deflection (and aero jump) into the zero: the
/// computed adjustments put the impact on aim when re-run under that same wind.
#[test]
fn zero_with_wind_puts_impact_on_aim() {
    let ammo = ammo();
    let rifle = rifled_rifle(300.0);
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();
    let wind = crosswind();

    let result = calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, None, &wind).unwrap();
    let impact = impact_at_zero(
        &cal,
        &ammo,
        &rifle,
        &atmo,
        &rifle.zero,
        &result,
        None,
        &wind,
    );

    common::approx(impact.drop.value_in(DistanceUnit::Inch), 0.0, 0.02, "drop");
    common::approx(
        impact.windage.value_in(DistanceUnit::Inch),
        0.0,
        0.02,
        "windage",
    );
}

/// A crosswind from the right pushes the bullet left, so it adds a rightward (negative)
/// component to the windage zero relative to the calm-air (drift-only, positive) zero.
#[test]
fn wind_shifts_windage_zero() {
    let ammo = ammo();
    let rifle = rifled_rifle(300.0);
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();
    let wind = crosswind();

    let calm = calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, None, &[]).unwrap();
    let windy = calculate_zero(&cal, &ammo, &atmo, &rifle, &rifle.zero, None, &wind).unwrap();

    let calm_moa = calm
        .zero_windage_adjustment
        .map_or(0.0, |a| a.value_in(AngularUnit::MOA));
    let windy_moa = windy
        .zero_windage_adjustment
        .map_or(0.0, |a| a.value_in(AngularUnit::MOA));
    assert!(
        windy_moa < calm_moa,
        "a wind from the right pushes impact left => the correction shifts right ({windy_moa} vs {calm_moa})"
    );
}

/// A zero distance the projectile cannot reach (it slows below the minimum velocity and falls
/// long before) is reported as `ZeroRangeCannotBeReached` (C# `ZeroRangeCantBeReachedException`).
#[test]
fn unreachable_zero_distance_throws_zero_range_cant_be_reached() {
    let cal = TrajectoryCalculator::default();
    let atmo = Atmosphere::default();

    // a slow, very low-BC pellet: nowhere near 1000 yards
    let pellet = Ammunition::new(
        WeightUnit::Grain.new(8.0),
        BallisticCoefficient::new(0.02, DragTableId::G1),
        VelocityUnit::FeetPerSecond.new(600.0),
    );
    let rifle = plain_rifle(1000.0);

    let error = calculate_zero(&cal, &pellet, &atmo, &rifle, &rifle.zero, None, &[]).unwrap_err();
    assert!(
        matches!(
            error,
            ballistic_calculator::Error::ZeroRangeCannotBeReached(_)
        ),
        "{error:?}"
    );
    assert!(!error.to_string().is_empty());
}
