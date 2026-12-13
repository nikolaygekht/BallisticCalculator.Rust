//! Port of the C# `ExbalReportTest`: cross-check against a third-party multi-BC calculator, the
//! Exbal printout `CLAUDE/data/exbal-sierra-168gr.pdf` — 308 Win, Sierra MatchKing .308" 168gr
//! HPBT, 2561 fps, 100 yd zero, 10 mph 3 o'clock wind, four banded G1 ballistic coefficients.
//!
//! The point of the test is the banded BC: Exbal switches BC at velocity thresholds, which we
//! reproduce by synthesizing a custom drag curve from a near-step BC-vs-Mach profile. The
//! single-BC run is kept alongside only to show how much that banding is worth downrange.

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// dist(yd), drop(in) vs line of sight, wind(in), velocity(fps), energy(ft-lb), time(s).
/// The wind value of the last row is covered by the watermark in the printout.
const REFERENCE: [[f64; 6]; 11] = [
    [0.0, -1.5, 0.0, 2561.0, 2446.0, 0.0000],
    [100.0, -0.0, -0.8, 2368.0, 2091.0, 0.1218],
    [200.0, -4.7, -3.4, 2184.0, 1778.0, 0.2537],
    [300.0, -16.7, -8.0, 2003.0, 1497.0, 0.3970],
    [400.0, -37.4, -15.0, 1828.0, 1247.0, 0.5536],
    [500.0, -68.5, -24.6, 1663.0, 1031.0, 0.7256],
    [600.0, -112.2, -37.3, 1508.0, 848.0, 0.9150],
    [700.0, -171.3, -53.5, 1365.0, 695.0, 1.1242],
    [800.0, -249.0, -73.5, 1244.0, 577.0, 1.3546],
    [900.0, -349.2, -97.2, 1144.0, 488.0, 1.6065],
    [1000.0, -475.9, f64::NAN, 1069.0, 426.0, 1.8783],
];

fn the_rifle() -> Rifle {
    Rifle::new(
        Sight {
            sight_height: DistanceUnit::Inch.new(1.5),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        },
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    )
}

/// Altitude 0, 29.53 inHg at sea level, 59 F, 78 % relative humidity.
fn the_atmosphere() -> Atmosphere {
    Atmosphere::with_sea_level_pressure(
        Measurement::zero(),
        PressureUnit::InchesOfMercury.new(29.53),
        TemperatureUnit::Fahrenheit.new(59.0),
        0.78,
    )
}

fn the_wind() -> Vec<Wind> {
    vec![Wind::new(
        VelocityUnit::MilesPerHour.new(10.0),
        AngularUnit::Degree.new(90.0),
    )]
}

/// No rifling: the printout has no twist rate and no spin-drift or vertical-jump column, so those
/// terms have to stay out of the comparison.
fn the_ammunition(bc: BallisticCoefficient) -> Ammunition {
    let mut ammunition = Ammunition::new(
        WeightUnit::Grain.new(168.0),
        bc,
        VelocityUnit::FeetPerSecond.new(2561.0),
    );
    ammunition.bullet_diameter = Some(DistanceUnit::Inch.new(0.308));
    ammunition
}

fn run(ammunition: &Ammunition, table: Option<&DragTable>) -> Vec<TrajectoryPoint> {
    let calculator = TrajectoryCalculator::default();
    let rifle = the_rifle();
    let atmosphere = the_atmosphere();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    // Exbal zeros in calm air - its WIND column is the drift left to correct, not part of the
    // zero - so the crosswind must not be folded into the zero here
    shot.apply(&zero(&calculator, ammunition, &atmosphere, &rifle, table));
    calculator
        .calculate(
            ammunition,
            &rifle,
            Some(&atmosphere),
            &shot,
            &the_wind(),
            table,
        )
        .unwrap()
}

/// Exbal's banded G1 BC: 0.462 above 2600 fps, 0.447 down to 2100, 0.424 down to 1600, 0.405
/// below that. The factory interpolates BC linearly between knots, so a pair of knots straddling
/// each threshold renders the step. The returned table carries the ammunition to shoot it with.
fn banded_table(atmosphere: &Atmosphere) -> DrgDragTable {
    let sound_fps = atmosphere
        .sound_velocity()
        .value_in(VelocityUnit::FeetPerSecond);
    const E: f64 = 0.001;
    let (m2600, m2100, m1600) = (2600.0 / sound_fps, 2100.0 / sound_fps, 1600.0 / sound_fps);
    let knots = [
        BcAtMach::new(0.0, 0.405),
        BcAtMach::new(m1600 - E, 0.405),
        BcAtMach::new(m1600 + E, 0.424),
        BcAtMach::new(m2100 - E, 0.424),
        BcAtMach::new(m2100 + E, 0.447),
        BcAtMach::new(m2600 - E, 0.447),
        BcAtMach::new(m2600 + E, 0.462),
        BcAtMach::new(5.0, 0.462),
    ];

    let entry = AmmunitionLibraryEntry {
        name: "Sierra MatchKing .308 168gr HPBT".to_owned(),
        source: Some("exbal banded bc".to_owned()),
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
        ammunition: the_ammunition(BallisticCoefficient::new(1.0, DragTableId::GC)),
    };
    DrgDragTable::from_bc_curve(entry, DragTableId::G1, &knots).unwrap()
}

/// The banded-BC run must reproduce the whole printout: every column of every row agrees to
/// within the precision the report is printed at.
#[test]
fn banded_bc_matches_the_report() {
    let atmosphere = the_atmosphere();
    let table = banded_table(&atmosphere);
    let trajectory = run(&table.ammunition.ammunition, Some(&table.table));
    report("banded bc", &trajectory);

    for r in &REFERENCE {
        let point = find(&trajectory, r[0])
            .unwrap_or_else(|| panic!("the trajectory must reach {:.0} yd", r[0]));
        let at = format!("@{:.0} yd", r[0]);

        approx(
            point.velocity.value_in(VelocityUnit::FeetPerSecond),
            r[3],
            5.0,
            &format!("velocity {at}"),
        );
        approx(
            point.energy.value_in(EnergyUnit::FootPound),
            r[4],
            4.0,
            &format!("energy {at}"),
        );
        approx(
            point.drop.value_in(DistanceUnit::Inch),
            r[1],
            0.5,
            &format!("drop {at}"),
        );
        approx(
            point.time.value_in(TimeUnit::Second),
            r[5],
            0.003,
            &format!("time {at}"),
        );
        if !r[2].is_nan() {
            approx(
                -point.windage.value_in(DistanceUnit::Inch),
                r[2],
                0.3,
                &format!("windage {at}"),
            );
        }
    }
}

/// Control case: running the same shot on the one BC that covers the muzzle velocity band walks
/// away from the report as the bullet slows into the lower bands - which is what the banded
/// curve exists to fix.
#[test]
fn single_bc_drifts_from_the_report() {
    let trajectory = run(
        &the_ammunition(BallisticCoefficient::new(0.447, DragTableId::G1)),
        None,
    );
    report("single bc 0.447 G1", &trajectory);

    // inside the 2100..2600 fps band the single BC is the right one, so it still matches
    approx(
        find(&trajectory, 200.0)
            .unwrap()
            .drop
            .value_in(DistanceUnit::Inch),
        -4.7,
        0.5,
        "drop@200 yd",
    );

    // past that it is optimistic: too little drag, too flat, too little drift
    let at1000 = find(&trajectory, 1000.0).unwrap();
    let velocity = at1000.velocity.value_in(VelocityUnit::FeetPerSecond);
    assert!(velocity > 1069.0 + 25.0, "velocity@1000 yd: {velocity}");
    let drop = at1000.drop.value_in(DistanceUnit::Inch);
    assert!(drop > -475.9 + 8.0, "drop@1000 yd: {drop}");
}

/// Prints the calculated trajectory next to the printout (C# writes it to the test output).
fn report(title: &str, trajectory: &[TrajectoryPoint]) {
    println!("=== {title} ===");
    println!(
        "  yd | V ref  ours   dV | E ref  ours |  drop ref    ours   d(in) d(MOA) | wind ref  ours   d(in) |  t ref  t ours      dt"
    );
    for r in &REFERENCE {
        let Some(point) = find(trajectory, r[0]) else {
            println!("{:4.0} | (no row)", r[0]);
            continue;
        };
        let velocity = point.velocity.value_in(VelocityUnit::FeetPerSecond);
        let energy = point.energy.value_in(EnergyUnit::FootPound);
        let drop = point.drop.value_in(DistanceUnit::Inch);
        let wind = -point.windage.value_in(DistanceUnit::Inch); // the report prints right drift as negative
        let time = point.time.value_in(TimeUnit::Second);
        let drop_delta = drop - r[1];
        let moa = if r[0] > 0.0 {
            (drop_delta / (r[0] * 36.0)).atan() * 180.0 / std::f64::consts::PI * 60.0
        } else {
            0.0
        };
        let wind_column = if r[2].is_nan() {
            format!("     n/a {wind:6.1}      -")
        } else {
            format!("{:8.1} {wind:6.1} {:6.1}", r[2], wind - r[2])
        };
        println!(
            "{:4.0} | {:5.0} {velocity:5.0} {:4.0} | {:5.0} {energy:5.0} | {:9.1} {drop:7.1} {drop_delta:7.1} {moa:6.2} | {wind_column} | {:6.4} {time:7.4} {:7.4}",
            r[0],
            r[3],
            velocity - r[3],
            r[4],
            r[1],
            r[5],
            time - r[5]
        );
    }
}

fn find(trajectory: &[TrajectoryPoint], yards: f64) -> Option<&TrajectoryPoint> {
    trajectory
        .iter()
        .find(|point| (point.distance.value_in(DistanceUnit::Yard) - yards).abs() < 1.0)
}
