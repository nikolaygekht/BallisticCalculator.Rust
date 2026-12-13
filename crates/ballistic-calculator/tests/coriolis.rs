//! Port of the C# `CoriolisTest`: the Earth-rotation (Coriolis / Eötvös) deflection and the
//! azimuth-frame decoupling (see the C# `CLAUDE/CORIOLIS.md` for the model and the reference
//! data).

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// Earth rotation, rad/s.
const OMEGA: f64 = 7.2921159e-5;
/// m/s².
const G_MPS: f64 = 9.80665;

/// Kestrel 5700 reference configuration (CORIOLIS.md §6.5).
fn kestrel_config() -> (Ammunition, Rifle, Atmosphere) {
    let ammunition = Ammunition::new(
        WeightUnit::Grain.new(69.0),
        BallisticCoefficient::new(0.365, DragTableId::G1),
        VelocityUnit::FeetPerSecond.new(2600.0),
    );
    let rifle = Rifle::new(
        Sight {
            sight_height: DistanceUnit::Inch.new(3.2),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        },
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    );
    let atmosphere = Atmosphere::new(
        DistanceUnit::Foot.new(0.0),
        PressureUnit::InchesOfMercury.new(29.92),
        TemperatureUnit::Fahrenheit.new(59.0),
        0.0,
    );
    (ammunition, rifle, atmosphere)
}

fn kestrel_shot(sight_angle: Angle, lat_deg: Option<f64>, az_deg: Option<f64>) -> ShotParameters {
    let mut shot = ShotParameters::new(DistanceUnit::Yard.new(1.0), DistanceUnit::Yard.new(2000.0));
    shot.zero_drop_adjustment = sight_angle;
    shot.latitude = lat_deg.map(|v| AngularUnit::Degree.new(v));
    shot.barrel_azimuth = az_deg.map(|v| AngularUnit::Degree.new(v));
    shot
}

/// The first row within half a yard of `yards`.
fn point_at(trajectory: &[TrajectoryPoint], yards: f64) -> &TrajectoryPoint {
    trajectory
        .iter()
        .find(|p| (p.distance.value_in(DistanceUnit::Yard) - yards).abs() < 0.5)
        .unwrap_or_else(|| panic!("no row at {yards} yd"))
}

/// Calculates the Kestrel configuration with the given latitude and azimuth.
fn kestrel_trajectory(
    calculator: &TrajectoryCalculator,
    (ammunition, rifle, atmosphere): &(Ammunition, Rifle, Atmosphere),
    sight_angle: Angle,
    lat_deg: Option<f64>,
    az_deg: Option<f64>,
) -> Vec<TrajectoryPoint> {
    calculator
        .calculate(
            ammunition,
            rifle,
            Some(atmosphere),
            &kestrel_shot(sight_angle, lat_deg, az_deg),
            &[],
            None,
        )
        .unwrap()
}

/// The zero sight angle of the Kestrel configuration.
fn kestrel_sight_angle(
    calculator: &TrajectoryCalculator,
    (ammunition, rifle, atmosphere): &(Ammunition, Rifle, Atmosphere),
) -> Angle {
    zero(calculator, ammunition, atmosphere, rifle, None).zero_drop_adjustment
}

/// §6.1 — Azimuth robustness. With the §3 decoupling, a non-zero azimuth without latitude is a
/// pure no-op: the trajectory must be numerically identical to the Az=0 run (this identity
/// replaces the old azimuth-90 divide-by-zero collapse).
#[test]
fn azimuth_without_latitude_is_identical_to_zero() {
    for az_deg in [0.0, 90.0, 180.0, 270.0] {
        let template = Template::load("g1_nowind");
        let calculator = TrajectoryCalculator::default();
        let sight_angle = zero(
            &calculator,
            &template.ammunition,
            &template.atmosphere,
            &template.rifle,
            None,
        )
        .zero_drop_adjustment;

        let shot = |az: Option<f64>| {
            let mut shot =
                ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(1000.0));
            shot.zero_drop_adjustment = sight_angle;
            shot.barrel_azimuth = az.map(|v| AngularUnit::Degree.new(v));
            shot
        };
        let run = |az: Option<f64>| {
            calculator
                .calculate(
                    &template.ammunition,
                    &template.rifle,
                    Some(&template.atmosphere),
                    &shot(az),
                    &[],
                    None,
                )
                .unwrap()
        };

        let with_az = run(Some(az_deg));
        let baseline = run(None);

        assert!(with_az.len() > 1, "az {az_deg}: length");
        // C# `NotContainNulls`: every one of the (1000 / 50 + 1) rows is filled
        assert_eq!(with_az.len(), 21, "az {az_deg}: rows");
        assert!(
            with_az
                .last()
                .unwrap()
                .distance
                .value_in(DistanceUnit::Yard)
                > 900.0,
            "az {az_deg}: last distance"
        );

        assert_eq!(with_az.len(), baseline.len(), "az {az_deg}: length");
        for (i, (a, b)) in with_az.iter().zip(&baseline).enumerate() {
            assert_eq!(a.distance, b.distance, "az {az_deg}: distance @{i}");
            assert_eq!(a.drop, b.drop, "az {az_deg}: drop @{i}");
            assert_eq!(a.windage, b.windage, "az {az_deg}: windage @{i}");
        }
    }
}

/// Kestrel's Coriolis-on elevation hold at 2000 yd with azimuth 0/180 (i.e. Eötvös = 0,
/// sin az = 0). This is the pure ballistic drop-in-MOA for this config and appears as the
/// expected elevation of every az ∈ {0, 180} row below. It is NOT a tolerance — it is the
/// reference the azimuth-dependent Eötvös swing is measured against so that our own drag
/// baseline cancels. Value read from the PR #47 Kestrel 5700 table (CORIOLIS.md §6.5).
const KESTREL_BASELINE_ELEVATION_MOA: f64 = -222.52;

/// §6.3/§6.5 — Kestrel 5700 acceptance at 2000 yd (PR #47 table, CORIOLIS.md §6.5).
///
/// The windage baseline is zero (no wind, no spin drift), so it is asserted absolutely: in
/// angular form `atan(Ω·sinφ·TOF)`, only our time of flight vs Kestrel's; the 0.15 MOA window
/// covers the long-range G1-vs-Kestrel drag divergence and the 0.01 MOA table rounding.
///
/// The elevation is dominated by the ballistic drop (≈ −222.52 MOA), so the azimuth-driven
/// Eötvös *swing* is asserted as a delta vs our own Coriolis-off baseline (0 for az 0/180,
/// ±1.88 for az 90/270); the 0.12 MOA window covers the residual.
#[test]
fn kestrel_acceptance() {
    // TOF/drag divergence + 0.01 MOA table rounding
    const WINDAGE_TOLERANCE_MOA: f64 = 0.15;
    // baseline mismatch + 0.01 MOA table rounding
    const EOTVOS_TOLERANCE_MOA: f64 = 0.12;

    let cases = [
        (45.0, 0.0, -1.03, -222.52),
        (0.0, 0.0, 0.00, -222.52),
        (90.0, 0.0, -1.46, -222.52),
        (45.0, 90.0, -1.03, -220.64),
        (45.0, 180.0, -1.03, -222.52),
        (45.0, 270.0, -1.03, -224.40),
        (30.0, 0.0, -0.73, -222.52),
        (60.0, 0.0, -1.27, -222.52),
        (-45.0, 0.0, 1.03, -222.52),
        (-45.0, 90.0, 1.03, -220.64),
        (-45.0, 180.0, 1.03, -222.52),
        (-45.0, 270.0, 1.03, -224.40),
    ];
    for (lat_deg, az_deg, exp_windage_moa, exp_elevation_moa) in cases {
        let config = kestrel_config();
        let calculator = TrajectoryCalculator::default();
        let sight_angle = kestrel_sight_angle(&calculator, &config);

        let on = kestrel_trajectory(
            &calculator,
            &config,
            sight_angle,
            Some(lat_deg),
            Some(az_deg),
        );
        let off = kestrel_trajectory(&calculator, &config, sight_angle, None, None);

        let p_on = point_at(&on, 2000.0);
        let p_off = point_at(&off, 2000.0);

        let at = format!("lat {lat_deg} az {az_deg}");
        approx(
            p_on.windage_adjustment.value_in(AngularUnit::MOA),
            exp_windage_moa,
            WINDAGE_TOLERANCE_MOA,
            &format!("{at}: windage"),
        );

        let exp_swing = exp_elevation_moa - KESTREL_BASELINE_ELEVATION_MOA;
        let got_swing = p_on.drop_adjustment.value_in(AngularUnit::MOA)
            - p_off.drop_adjustment.value_in(AngularUnit::MOA);
        approx(
            got_swing,
            exp_swing,
            EOTVOS_TOLERANCE_MOA,
            &format!("{at}: Eötvös swing"),
        );
    }
}

/// §6.4 — Closed-form unit guard: the horizontal deflection must equal exactly
/// −Ω·sinφ·Range·TOF (deflecting right in the N hemisphere ⇒ negative in our sign).
#[test]
fn closed_form_windage_equals_omega_sin_phi_range_tof() {
    let config = kestrel_config();
    let calculator = TrajectoryCalculator::default();
    let sight_angle = kestrel_sight_angle(&calculator, &config);

    let on = kestrel_trajectory(&calculator, &config, sight_angle, Some(45.0), Some(0.0));
    let p = point_at(&on, 1000.0);

    let sin_phi = AngularUnit::Degree.new(45.0).sin();
    let expected = -(OMEGA
        * sin_phi
        * p.distance.value_in(DistanceUnit::Meter)
        * p.time.value_in(TimeUnit::Second));

    // 1e-6 m tolerates the TimeSpan tick truncation on the output time vs the internal
    // full-precision time of flight (both feed the same formula); the windage itself is ~0.1 m
    approx(
        p.windage.value_in(DistanceUnit::Meter),
        expected,
        1e-6,
        "windage",
    );
}

/// §6.4 — Closed-form unit guard: the Eötvös vertical must scale the *gravitational fall* (the
/// deviation below the vacuum bore line, `line_of_departure_elevation`) by exactly
/// g_eff/g = 1 − 2Ω·cosφ·sin(az)·V₀/g — leaving the bore geometry untouched.
#[test]
fn closed_form_drop_scaled_by_eotvos_ratio() {
    let config = kestrel_config();
    let calculator = TrajectoryCalculator::default();
    let sight_angle = kestrel_sight_angle(&calculator, &config);

    let on = kestrel_trajectory(&calculator, &config, sight_angle, Some(45.0), Some(90.0));
    let off = kestrel_trajectory(&calculator, &config, sight_angle, None, None);

    let p_on = point_at(&on, 1000.0);
    let p_off = point_at(&off, 1000.0);

    let cos_phi = AngularUnit::Degree.new(45.0).cos();
    let sin_az = AngularUnit::Degree.new(90.0).sin();
    let v0_mps = config
        .0
        .muzzle_velocity
        .value_in(VelocityUnit::MetersPerSecond);
    let v_ratio = 1.0 - 2.0 * OMEGA * cos_phi * sin_az * v0_mps / G_MPS;

    // the fall below the vacuum bore line (the line of departure is Coriolis-independent)
    let fall_on = p_on.drop_flat.value_in(DistanceUnit::Meter)
        - p_on
            .line_of_departure_elevation
            .value_in(DistanceUnit::Meter);
    let fall_off = p_off.drop_flat.value_in(DistanceUnit::Meter)
        - p_off
            .line_of_departure_elevation
            .value_in(DistanceUnit::Meter);

    approx(fall_on / fall_off, v_ratio, 1e-9, "fall ratio");
}

// Ballistic Explorer absolute acceptance (multi-range, all output points) lives in
// `trajectory.rs` (`coriolis_trajectory`), driven by the be_coriolis_* templates.

/// §6.5 — Sign / hemisphere coverage sanity checks derived from the closed form: N hemisphere
/// deflects right (windage < 0), S left (> 0), equator ≈ 0 horizontal, East lowers drop, West
/// raises it, and the Eötvös swing is hemisphere-symmetric.
#[test]
fn sign_and_hemisphere_coverage() {
    let config = kestrel_config();
    let calculator = TrajectoryCalculator::default();
    let sight_angle = kestrel_sight_angle(&calculator, &config);

    let windage = |lat: Option<f64>, az: Option<f64>| {
        point_at(
            &kestrel_trajectory(&calculator, &config, sight_angle, lat, az),
            2000.0,
        )
        .windage
        .value_in(DistanceUnit::Meter)
    };
    let drop = |lat: Option<f64>, az: Option<f64>| {
        point_at(
            &kestrel_trajectory(&calculator, &config, sight_angle, lat, az),
            2000.0,
        )
        .drop_flat
        .value_in(DistanceUnit::Meter)
    };

    // horizontal: N right (negative), S left (positive), equator ~ zero
    assert!(windage(Some(45.0), Some(0.0)) < 0.0, "N deflects right");
    assert!(windage(Some(-45.0), Some(0.0)) > 0.0, "S deflects left");
    approx(windage(Some(0.0), Some(0.0)), 0.0, 1e-9, "equator");
    // the hemisphere flips the horizontal sign symmetrically
    approx(
        windage(Some(45.0), Some(0.0)),
        -windage(Some(-45.0), Some(0.0)),
        1e-9,
        "hemisphere symmetry",
    );

    // vertical: East lifts (less drop → less negative), West lowers (more negative)
    let drop_east = drop(Some(45.0), Some(90.0));
    let drop_west = drop(Some(45.0), Some(270.0));
    let drop_north = drop(Some(45.0), Some(0.0));
    assert!(drop_east > drop_north, "East lifts");
    assert!(drop_west < drop_north, "West lowers");
    // Eötvös is hemisphere-symmetric (cos φ is even): lat −45 East == lat +45 East
    approx(
        drop(Some(-45.0), Some(90.0)),
        drop_east,
        1e-9,
        "Eötvös symmetry",
    );
    // the pole has no Eötvös (cos 90 = 0)
    approx(drop(Some(90.0), Some(90.0)), drop_north, 1e-9, "pole");
}
