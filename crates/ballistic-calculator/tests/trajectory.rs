//! Port of the C# `TrajectoryCalculatorTest`: zeroing, the reference trajectories (JBM / Hornady
//! / Ballistic Explorer tables), custom and `.drg` drag tables, bad coefficients.

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

#[test]
fn zero1() {
    let cases = [
        (
            0.365,
            DragTableId::G1,
            2600.0,
            VelocityUnit::FeetPerSecond,
            100.0,
            DistanceUnit::Yard,
            5.674,
        ),
        (
            0.365,
            DragTableId::G1,
            2600.0,
            VelocityUnit::FeetPerSecond,
            25.0,
            DistanceUnit::Yard,
            12.84,
        ),
        (
            0.365,
            DragTableId::G1,
            2600.0,
            VelocityUnit::FeetPerSecond,
            375.0,
            DistanceUnit::Yard,
            12.78,
        ),
        (
            0.47,
            DragTableId::G7,
            725.0,
            VelocityUnit::MetersPerSecond,
            200.0,
            DistanceUnit::Meter,
            8.171,
        ),
    ];
    for (bc, table, mv, mv_unit, zero_distance, zero_unit, expected_moa) in cases {
        let ammunition = Ammunition::new(
            WeightUnit::Grain.new(69.0),
            BallisticCoefficient::new(bc, table),
            mv_unit.new(mv),
        );
        let rifle = Rifle::new(
            Sight::new(DistanceUnit::Inch.new(3.2)),
            ZeroingParameters::new(zero_unit.new(zero_distance)),
        );
        let angle = zero(
            &TrajectoryCalculator::default(),
            &ammunition,
            &Atmosphere::default(),
            &rifle,
            None,
        )
        .zero_drop_adjustment;
        approx(angle.value_in(AngularUnit::MOA), expected_moa, 5e-2, "zero");
    }
}

#[test]
fn zero_with_offset() {
    for (offset, expected_moa) in [
        (None, 5.489),
        (Some(0.0), 5.489),
        (Some(-2.0), 3.579),
        (Some(-0.5), 5.012),
        (Some(1.0), 6.444),
    ] {
        let ammunition = Ammunition::new(
            WeightUnit::Grain.new(69.0),
            BallisticCoefficient::new(0.355, DragTableId::G1),
            VelocityUnit::FeetPerSecond.new(2600.0),
        );
        let mut rifle = Rifle::new(
            Sight::new(DistanceUnit::Inch.new(3.0)),
            ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
        );
        rifle.zero.vertical_offset = offset.map(|o| DistanceUnit::Inch.new(o));
        let angle = zero(
            &TrajectoryCalculator::default(),
            &ammunition,
            &Atmosphere::default(),
            &rifle,
            None,
        )
        .zero_drop_adjustment;
        approx(
            angle.value_in(AngularUnit::MOA),
            expected_moa,
            5e-2,
            &format!("offset {offset:?}"),
        );
    }
}

/// Zeroes the template, then calculates it with its shot angle / cant (and Coriolis when asked).
fn run_template(
    template: &Template,
    maximum_yards: f64,
    coriolis: bool,
    table: Option<&DragTable>,
    wind: bool,
) -> Vec<TrajectoryPoint> {
    let calculator = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(50.0),
        DistanceUnit::Yard.new(maximum_yards),
    );
    shot.zero_drop_adjustment = zero(
        &calculator,
        &template.ammunition,
        &template.atmosphere,
        &template.rifle,
        table,
    )
    .zero_drop_adjustment;
    if let Some(s) = &template.shot {
        shot.shot_angle = s.shot_angle;
        shot.cant_angle = s.cant_angle;
        if coriolis {
            shot.barrel_azimuth = s.barrel_azimuth;
            shot.latitude = s.latitude;
        }
    }
    let winds = if wind { template.winds() } else { Vec::new() };
    calculator
        .calculate(
            &template.ammunition,
            &template.rifle,
            Some(&template.atmosphere),
            &shot,
            &winds,
            table,
        )
        .unwrap()
}

#[test]
fn trajectory_test() {
    // (name, velocity accuracy, drop MOA, windage MOA) — see the C# comments on g1_nowind_up
    let cases = [
        ("g1_nowind", 0.0015, 0.10, 0.05),
        ("g1_nowind_up", 0.0015, 0.20, 0.05),
        ("g1_nowind_up_supersonic", 0.0015, 0.10, 0.05),
        ("g1_twist", 0.0015, 0.10, 0.015),
        ("g7_nowind", 0.0015, 0.10, 0.05),
        ("g1_wind", 0.0015, 0.10, 0.10),
        ("g1_wind_hot", 0.0015, 0.10, 0.10),
        ("g1_wind_cold", 0.0015, 0.10, 0.05),
    ];
    for (name, velocity, drop_moa, windage_moa) in cases {
        let template = Template::load(name);
        let trajectory = run_template(&template, 1000.0, false, None, true);
        let tolerance = Tolerance {
            velocity,
            drop_moa,
            windage_moa: Some(windage_moa),
            minimum_inch: 0.001,
            skip_first_row: false,
        };
        println!("{name}");
        assert_trajectory(&trajectory, &template, tolerance);
    }
}

/// Coriolis / Eötvös against Ballistic Explorer, to 2000 yd.
#[test]
fn coriolis_trajectory_test() {
    for name in [
        "be_coriolis_off",
        "be_coriolis_north",
        "be_coriolis_east",
        "be_coriolis_west",
        "be_coriolis_pole",
        "be_coriolis_south",
    ] {
        let template = Template::load(name);
        // C# passes no wind here
        let trajectory = run_template(&template, 2000.0, true, None, false);
        let tolerance = Tolerance {
            velocity: 0.005,
            drop_moa: 0.4,
            windage_moa: Some(0.05),
            minimum_inch: 0.001,
            skip_first_row: false,
        };
        println!("{name}");
        assert_trajectory(&trajectory, &template, tolerance);
    }
}

/// Gyroscopic stability: present and growing downrange with rifling + bullet dimensions.
#[test]
fn gyroscopic_stability_output() {
    let calculator = TrajectoryCalculator::default();
    let atmosphere = Atmosphere::default();
    let sight = Sight::new(DistanceUnit::Inch.new(2.0));
    let zeroing = ZeroingParameters::new(DistanceUnit::Yard.new(100.0));

    let ammo_full = Ammunition::with_dimensions(
        WeightUnit::Grain.new(220.0),
        BallisticCoefficient::new(0.325, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
        DistanceUnit::Inch.new(0.308),
        DistanceUnit::Inch.new(1.630),
    );
    let rifle_full = Rifle::with_rifling(
        sight.clone(),
        zeroing.clone(),
        Rifling::new(DistanceUnit::Inch.new(7.0), TwistDirection::Right),
    );
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    shot.zero_drop_adjustment =
        zero(&calculator, &ammo_full, &atmosphere, &rifle_full, None).zero_drop_adjustment;
    let trajectory = calculator
        .calculate(&ammo_full, &rifle_full, Some(&atmosphere), &shot, &[], None)
        .unwrap();

    let sg: Vec<f64> = trajectory
        .iter()
        .map(|p| p.gyroscopic_stability.unwrap())
        .collect();
    approx(sg[0], 2.78, 0.03, "muzzle Sg matches Miller");
    assert!(sg[sg.len() - 1] > sg[0]);
    assert!(sg.windows(2).all(|w| w[1] >= w[0]));

    let ammo_bare = Ammunition::new(
        WeightUnit::Grain.new(220.0),
        BallisticCoefficient::new(0.325, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
    );
    let rifle_bare = Rifle::new(sight, zeroing);
    let mut shot2 = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    shot2.zero_drop_adjustment =
        zero(&calculator, &ammo_bare, &atmosphere, &rifle_bare, None).zero_drop_adjustment;
    let trajectory2 = calculator
        .calculate(
            &ammo_bare,
            &rifle_bare,
            Some(&atmosphere),
            &shot2,
            &[],
            None,
        )
        .unwrap();
    assert_eq!(trajectory2.last().unwrap().gyroscopic_stability, None);
}

/// A standard table passed as a custom (GC) one gives the same trajectory.
#[test]
fn custom_table() {
    let mut template = Template::load("g1_nowind");
    let table = DragTable::standard(template.ammunition.ballistic_coefficient.table).unwrap();
    template.ammunition.ballistic_coefficient = BallisticCoefficient::new(
        template.ammunition.ballistic_coefficient.value,
        DragTableId::GC,
    );
    // C# passes no wind to Calculate here
    let trajectory = run_template(&template, 1000.0, false, Some(table), false);
    let tolerance = Tolerance {
        velocity: 0.005,
        drop_moa: 0.2,
        windage_moa: Some(0.2),
        minimum_inch: 0.0,
        skip_first_row: false,
    };
    assert_trajectory(&trajectory, &template, tolerance);
}

#[test]
fn custom_table_not_specified() {
    let mut template = Template::load("g1_nowind");
    template.ammunition.ballistic_coefficient = BallisticCoefficient::new(
        template.ammunition.ballistic_coefficient.value,
        DragTableId::GC,
    );
    let calculator = TrajectoryCalculator::default();

    let result = calculator.calculate_zero_parameters(
        &template.ammunition,
        Some(&template.atmosphere),
        &template.rifle,
        &template.rifle.zero,
        None,
        &[],
        None,
        None,
    );
    assert_eq!(
        result,
        Err(ballistic_calculator::Error::CustomDragTableRequired)
    );

    let mut shot =
        ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(1000.0));
    shot.zero_drop_adjustment = AngularUnit::MOA.new(10.0);
    let result = calculator.calculate(
        &template.ammunition,
        &template.rifle,
        Some(&template.atmosphere),
        &shot,
        &[],
        None,
    );
    assert_eq!(
        result,
        Err(ballistic_calculator::Error::CustomDragTableRequired)
    );
}

/// A coefficient which is not a positive finite number is rejected.
#[test]
fn unusable_ballistic_coefficient() {
    for coefficient in [0.0, -0.325, f64::NAN, f64::INFINITY] {
        let mut template = Template::load("g1_nowind");
        template.ammunition.ballistic_coefficient =
            BallisticCoefficient::new(coefficient, DragTableId::G1);
        let calculator = TrajectoryCalculator::default();
        let mut shot =
            ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(1000.0));
        shot.zero_drop_adjustment = AngularUnit::MOA.new(10.0);

        let result = calculator.calculate(
            &template.ammunition,
            &template.rifle,
            Some(&template.atmosphere),
            &shot,
            &[],
            None,
        );
        assert_eq!(
            result,
            Err(ballistic_calculator::Error::UnusableBallisticCoefficient),
            "{coefficient}"
        );
        let result = calculator.calculate_zero_parameters(
            &template.ammunition,
            Some(&template.atmosphere),
            &template.rifle,
            &template.rifle.zero,
            None,
            &[],
            None,
            None,
        );
        assert_eq!(
            result,
            Err(ballistic_calculator::Error::UnusableBallisticCoefficient),
            "{coefficient}"
        );
    }
}

/// C# `MyDrag`: the .30 Lapua AP492 curve, coded by hand.
fn my_drag() -> DragTable {
    let points = [
        (0.000, 0.180),
        (0.400, 0.178),
        (0.500, 0.154),
        (0.600, 0.129),
        (0.700, 0.131),
        (0.800, 0.136),
        (0.825, 0.140),
        (0.850, 0.144),
        (0.875, 0.153),
        (0.900, 0.177),
        (0.925, 0.226),
        (0.950, 0.260),
        (0.975, 0.349),
        (1.000, 0.427),
        (1.025, 0.450),
        (1.050, 0.452),
        (1.075, 0.450),
        (1.100, 0.447),
        (1.150, 0.437),
        (1.200, 0.429),
        (1.300, 0.418),
        (1.400, 0.406),
        (1.500, 0.394),
        (1.600, 0.382),
        (1.800, 0.359),
        (2.000, 0.339),
        (2.200, 0.321),
        (2.400, 0.301),
        (2.600, 0.280),
        (3.000, 0.250),
        (4.000, 0.200),
        (5.000, 0.180),
    ];
    let points: Vec<DragTablePoint> = points
        .iter()
        .map(|&(m, cd)| DragTablePoint::new(m, cd))
        .collect();
    DragTable::custom(&points).unwrap()
}

/// Custom1 / Custom2: meters, drop from the second row, no windage.
fn run_custom(
    template: &Template,
    table: &DragTable,
    step_m: f64,
    maximum_m: f64,
) -> Vec<TrajectoryPoint> {
    let calculator = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Meter.new(step_m),
        DistanceUnit::Meter.new(maximum_m),
    );
    shot.zero_drop_adjustment = zero(
        &calculator,
        &template.ammunition,
        &template.atmosphere,
        &template.rifle,
        Some(table),
    )
    .zero_drop_adjustment;
    if let Some(s) = &template.shot {
        shot.shot_angle = s.shot_angle;
        shot.cant_angle = s.cant_angle;
    }
    calculator
        .calculate(
            &template.ammunition,
            &template.rifle,
            Some(&template.atmosphere),
            &shot,
            &template.winds(),
            Some(table),
        )
        .unwrap()
}

#[test]
fn custom1() {
    let template = Template::load("custom");
    let table = my_drag();
    let trajectory = run_custom(&template, &table, 50.0, 500.0);
    let tolerance = Tolerance {
        velocity: 0.015,
        drop_moa: 0.25,
        windage_moa: None,
        minimum_inch: 0.0,
        skip_first_row: true,
    };
    assert_trajectory(&trajectory, &template, tolerance);
}

#[test]
fn custom2() {
    let template = Template::load("custom2");
    let drg = reference_drg("drg2.txt");
    let trajectory = run_custom(&template, &drg.table, 100.0, 1500.0);
    let tolerance = Tolerance {
        velocity: 0.015,
        drop_moa: 0.25,
        windage_moa: None,
        minimum_inch: 0.0,
        skip_first_row: true,
    };
    assert_trajectory(&trajectory, &template, tolerance);
}

/// C# `RunTo1000Yards`.
fn run_to_1000_yards(ammunition: &Ammunition, table: Option<&DragTable>) -> Vec<TrajectoryPoint> {
    let calculator = TrajectoryCalculator::default();
    let rifle = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    );
    let atmosphere = Atmosphere::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    shot.apply(&zero(&calculator, ammunition, &atmosphere, &rifle, table));
    calculator
        .calculate(ammunition, &rifle, Some(&atmosphere), &shot, &[], table)
        .unwrap()
}

/// The Sierra 168 gr MatchKing BRL radar table against its published G7 BC 0.218.
#[test]
fn real_drg_file_trajectory_matches_published_bc() {
    let drg = reference_drg("sierra_168_brl.drg");
    let mut from_file = drg.ammunition.ammunition.clone(); // GC, form factor 1
    from_file.muzzle_velocity = VelocityUnit::FeetPerSecond.new(2700.0);
    let published = Ammunition {
        ballistic_coefficient: BallisticCoefficient::new(0.218, DragTableId::G7),
        ..from_file.clone()
    };

    let radar = run_to_1000_yards(&from_file, Some(&drg.table));
    let g7 = run_to_1000_yards(&published, None);

    assert_eq!(radar.len(), g7.len());
    for (r, g) in radar.iter().zip(&g7) {
        let expected = g.velocity.value_in(VelocityUnit::FeetPerSecond);
        approx(
            r.velocity.value_in(VelocityUnit::FeetPerSecond),
            expected,
            expected * 0.0075,
            "velocity",
        );
        let yards = g.distance.value_in(DistanceUnit::Yard);
        if yards <= 0.0 {
            continue;
        }
        approx(
            r.drop.value_in(DistanceUnit::Inch),
            g.drop.value_in(DistanceUnit::Inch),
            moa_in_inches(0.35, g.distance),
            &format!("drop @{yards}"),
        );
    }
}

/// The CFM counterpart of Custom2: the .30 Lapua AP492 radar file vs its reference trajectory.
#[test]
fn custom1_from_cfm_drg_file() {
    let template = Template::load("custom");
    let drg = reference_drg("drg.txt");
    approx(
        drg.ammunition
            .ammunition
            .ballistic_coefficient_value()
            .unwrap(),
        template.ammunition.ballistic_coefficient_value().unwrap(),
        0.005,
        "the file's metadata belongs to the reference load",
    );

    let calculator = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Meter.new(50.0),
        DistanceUnit::Meter.new(500.0),
    );
    shot.zero_drop_adjustment = zero(
        &calculator,
        &template.ammunition,
        &template.atmosphere,
        &template.rifle,
        Some(&drg.table),
    )
    .zero_drop_adjustment;
    let trajectory = calculator
        .calculate(
            &template.ammunition,
            &template.rifle,
            Some(&template.atmosphere),
            &shot,
            &[],
            Some(&drg.table),
        )
        .unwrap();

    assert_eq!(trajectory.len(), template.trajectory.len());
    for (point, expected) in trajectory.iter().zip(&template.trajectory) {
        let v = expected.velocity.value();
        approx(
            point.velocity.value_in(expected.velocity.unit()),
            v,
            v * 0.02,
            "velocity",
        );
        let yards = expected.distance.value_in(DistanceUnit::Yard);
        if yards <= 0.0 {
            continue;
        }
        approx(
            point.drop.value_in(DistanceUnit::Inch),
            expected.drop.value_in(DistanceUnit::Inch),
            moa_in_inches(0.7, expected.distance),
            "drop",
        );
    }
}
