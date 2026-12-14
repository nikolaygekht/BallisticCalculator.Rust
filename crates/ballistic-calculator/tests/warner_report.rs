//! Port of the C# `WarnerReportTest` and its loader `WarnerReportLoader`: accuracy of the two
//! custom-drag-curve paths against real published Doppler-radar reports (Warner Tool Company
//! .338 Flatline 285 gr and 6.5 mm Flatline 123 gr, `tests/data/reference/warner_*.txt`).
//!
//! `the_reports_load` is not a C# test: it checks the loader against both resources.

mod common;

use ballistic_calculator::tools::radar_drag_table_factory::{self, RadarReading};
use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// One row of the report's smoothed "Mach / CD / BC-G1 / BC-G7" summary table.
#[derive(Clone, Debug)]
struct WarnerDragRow {
    mach: f64,
    cd: f64,
    bc_g1: f64,
    bc_g7: f64,
}

impl WarnerDragRow {
    fn bc(&self, table: DragTableId) -> f64 {
        if table == DragTableId::G1 {
            self.bc_g1
        } else {
            self.bc_g7
        }
    }
}

/// One row of the report's "Distance / Velocity / Time" table.
#[derive(Clone, Debug)]
struct WarnerVelocityRow {
    distance: Distance,
    velocity: Velocity,
    time: f64,
}

/// A transcribed Warner Tool Company drag report (`warner_*.txt`): bullet header, the
/// multi-BC/CD summary table and the velocity table.
#[derive(Clone, Debug)]
struct WarnerReport {
    name: String,
    weight: Weight,
    diameter: Distance,
    base_table: DragTableId,
    drag: Vec<WarnerDragRow>,
    velocity: Vec<WarnerVelocityRow>,
}

impl WarnerReport {
    /// The bullet's sectional density - the ballistic coefficient the engine derives from a form
    /// factor of one, and therefore the scale factor between the report's physical CD and the
    /// table synthesized from its BC column.
    fn sectional_density(&self) -> f64 {
        self.weight.value_in(WeightUnit::Grain)
            / 7000.0
            / self.diameter.value_in(DistanceUnit::Inch).powi(2)
    }

    fn muzzle_velocity(&self) -> Velocity {
        self.velocity[0].velocity
    }

    /// The report's multi-BC column as the factory's knots.
    fn bc_curve(&self) -> Vec<BcAtMach> {
        self.drag
            .iter()
            .map(|row| BcAtMach::new(row.mach, row.bc(self.base_table)))
            .collect()
    }

    /// The report's velocity table as radar readings.
    fn radar_readings(&self) -> Vec<RadarReading> {
        self.velocity
            .iter()
            .map(|row| RadarReading::new(row.distance, row.velocity))
            .collect()
    }

    /// Loads `tests/data/reference/<name>.txt` (C# `FromResource`).
    fn from_resource(name: &str) -> WarnerReport {
        let text = reference_text(&format!("{name}.txt"));
        let mut name = None;
        let mut weight = None;
        let mut diameter = None;
        let mut base_table = None;
        let mut drag = Vec::new();
        let mut velocity = Vec::new();

        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = line.split(';').collect();
            match f[0] {
                "bullet" => {
                    name = Some(f[1].to_owned());
                    weight = Some(m::<WeightUnit>(f[2]));
                    diameter = Some(m::<DistanceUnit>(f[3]));
                }
                "base" => base_table = Some(f[1].parse::<DragTableId>().unwrap()),
                "cd" => drag.push(WarnerDragRow {
                    mach: num(f[1]),
                    cd: num(f[2]),
                    bc_g1: num(f[3]),
                    bc_g7: num(f[4]),
                }),
                "v" => velocity.push(WarnerVelocityRow {
                    distance: m(f[1]),
                    velocity: m(f[2]),
                    time: num(f[3]),
                }),
                other => panic!("Unexpected row '{other}' in a Warner report"),
            }
        }

        WarnerReport {
            name: name.expect("bullet"),
            weight: weight.expect("bullet"),
            diameter: diameter.expect("bullet"),
            base_table: base_table.expect("base"),
            drag,
            velocity,
        }
    }
}

/// C# `double.Parse(s, CultureInfo.InvariantCulture)`.
fn num(s: &str) -> f64 {
    dotnet::parse_float(s, true).unwrap_or_else(|| panic!("not a number: {s}"))
}

const REPORTS: [&str; 2] = ["warner_338_flatline", "warner_65_flatline"];
const REPORT_RANGE_YD: f64 = 1500.0;
const STEP_YD: f64 = 100.0;

fn rifle() -> Rifle {
    Rifle::new(
        Sight {
            sight_height: DistanceUnit::Inch.new(1.5),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        },
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    )
}

fn sea_level() -> Atmosphere {
    Atmosphere::default()
}

/// The conditions the reports' velocity tables were shot in: a warm day on a high desert range
/// (6000 ft, 78 F: 0.770 of the standard air density, a density altitude of ~8700 ft). These are
/// representative conditions rather than the logged ones; see the C# doc comment.
fn measured_atmosphere() -> Atmosphere {
    Atmosphere::new(
        DistanceUnit::Foot.new(6000.0),
        PressureUnit::InchesOfMercury.new(23.98),
        TemperatureUnit::Fahrenheit.new(78.0),
        0.25,
    )
}

/// The air density of an atmosphere relative to the engine's standard density.
fn density_factor(atmosphere: &Atmosphere) -> f64 {
    atmosphere
        .density()
        .value_in(DensityUnit::KilogramPerCubicMeter)
        / STANDARD_DENSITY.value_in(DensityUnit::KilogramPerCubicMeter)
}

fn run(ammo: &Ammunition, atmosphere: &Atmosphere, table: &DragTable) -> Vec<TrajectoryPoint> {
    let rifle = rifle();
    let calculator = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(STEP_YD),
        DistanceUnit::Yard.new(REPORT_RANGE_YD),
    );
    shot.apply(&zero(&calculator, ammo, atmosphere, &rifle, Some(table)));
    calculator
        .calculate(ammo, &rifle, Some(atmosphere), &shot, &[], Some(table))
        .unwrap()
}

fn at(trajectory: &[TrajectoryPoint], distance: Distance) -> &TrajectoryPoint {
    trajectory
        .iter()
        .find(|p| {
            (p.distance.value_in(DistanceUnit::Yard) - distance.value_in(DistanceUnit::Yard)).abs()
                < 0.5
        })
        .unwrap_or_else(|| panic!("no trajectory point at {distance}"))
}

/// The report's multi-BC column, synthesized into a custom (GC) drag table. The factory also
/// stamps the entry's ammunition with the form factor of one the curve is run with, so
/// `table.ammunition.ammunition` is the ammunition to shoot it with.
fn multi_bc_table(report: &WarnerReport, base_table: Option<DragTableId>) -> DrgDragTable {
    let mut ammunition = Ammunition::new(
        report.weight,
        BallisticCoefficient::new(1.0, DragTableId::GC),
        report.muzzle_velocity(),
    );
    ammunition.bullet_diameter = Some(report.diameter);
    let entry = AmmunitionLibraryEntry {
        name: report.name.clone(),
        source: None,
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
        ammunition,
    };
    let id = base_table.unwrap_or(report.base_table);
    let knots: Vec<BcAtMach> = report
        .drag
        .iter()
        .map(|r| BcAtMach::new(r.mach, r.bc(id)))
        .collect();
    DrgDragTable::from_bc_curve(entry, id, &knots).unwrap()
}

/// The drag coefficient of a table at a Mach number (C# `table.Find(mach).CalculateDrag(mach)`).
fn drag_at(table: &DrgDragTable, mach: f64) -> f64 {
    table.table.nodes()[table.table.find(mach)].calculate_drag(mach)
}

/// The report's velocity table inverted into a drag curve (at sea level, as the C# tests do).
fn radar_table(report: &WarnerReport) -> DrgDragTable {
    radar_drag_table_factory::create(
        &report.radar_readings(),
        report.weight,
        report.diameter,
        Some(&sea_level()),
        Some(&report.name),
        None,
        None,
    )
    .unwrap()
}

/// The velocity table, inverted back into a drag curve, reproduces the velocity table -
/// including the report's own time of flight, which the inversion never sees.
#[test]
fn radar_table_reproduces_report_velocity_table() {
    for resource in REPORTS {
        let report = WarnerReport::from_resource(resource);
        let table = radar_table(&report);

        // the factory hands back the ammunition to use: GC with a form factor of one
        assert_eq!(
            table.ammunition.ammunition.ballistic_coefficient.value_type,
            BallisticCoefficientValueType::FormFactor
        );

        let trajectory = run(&table.ammunition.ammunition, &sea_level(), &table.table);

        for row in &report.velocity {
            let point = at(&trajectory, row.distance);
            let expected = row.velocity.value_in(VelocityUnit::FeetPerSecond);
            approx(
                point.velocity.value_in(VelocityUnit::FeetPerSecond),
                expected,
                expected * 0.0005,
                &format!("{resource}: velocity@{}", row.distance),
            );
            approx(
                point.time.value_in(TimeUnit::Second),
                row.time,
                0.005,
                &format!("{resource}: time@{}", row.distance),
            );
        }
    }
}

/// The multi-BC column, synthesized into a drag table, reproduces the report's own CD column
/// directly: the factory scales the curve by the bullet's sectional density, so the table holds
/// the projectile's physical drag coefficient just like a drg file does.
#[test]
fn multi_bc_table_reproduces_report_drag_coefficients() {
    for resource in REPORTS {
        let report = WarnerReport::from_resource(resource);
        let table = multi_bc_table(&report, None);

        for row in &report.drag {
            let physical_cd = drag_at(&table, row.mach);
            approx(
                physical_cd,
                row.cd,
                row.cd * 0.005,
                &format!("{resource}: cd@M{}", row.mach),
            );
        }
    }
}

/// The synthesis is an absolute drag curve, so it does not matter which standard curve the
/// report's BC column is referenced to. The reports publish both a G1 and a G7 column for the
/// same measured CD, which is exactly the material for that check.
#[test]
fn multi_bc_table_is_independent_of_the_base_curve() {
    for resource in REPORTS {
        let report = WarnerReport::from_resource(resource);
        let from_g1 = multi_bc_table(&report, Some(DragTableId::G1));
        let from_g7 = multi_bc_table(&report, Some(DragTableId::G7));

        for row in &report.drag {
            let g1 = drag_at(&from_g1, row.mach);
            let g7 = drag_at(&from_g7, row.mach);
            approx(
                g1,
                g7,
                g7 * 0.005,
                &format!("{resource}: base-independent@M{}", row.mach),
            );
        }
    }
}

/// The whole point: given the air density its velocity table was actually measured at, the
/// report's multi-BC column reproduces those measured velocities to 0.5 %. Run at sea level -
/// the density its CD/BC columns are referenced to - it is 10 %+ slow, which is the mismatch that
/// makes the two tables of one report look irreconcilable.
#[test]
fn multi_bc_trajectory_reproduces_report_velocities_at_the_measured_density_altitude() {
    for resource in REPORTS {
        let report = WarnerReport::from_resource(resource);
        let table = multi_bc_table(&report, None);
        let ammunition = &table.ammunition.ammunition;

        let measured = run(ammunition, &measured_atmosphere(), &table.table);
        for row in &report.velocity {
            let expected = row.velocity.value_in(VelocityUnit::FeetPerSecond);
            approx(
                at(&measured, row.distance)
                    .velocity
                    .value_in(VelocityUnit::FeetPerSecond),
                expected,
                expected * 0.005,
                &format!("{resource}: velocity@{}", row.distance),
            );
        }

        // control: the same curve at sea level is far outside that band, so the test above
        // cannot pass by accident.
        let last_row = report.velocity.last().unwrap();
        let sea_level_run = run(ammunition, &sea_level(), &table.table);
        let at_sea_level = at(&sea_level_run, last_row.distance);
        let error = 1.0
            - at_sea_level.velocity.value_in(VelocityUnit::FeetPerSecond)
                / last_row.velocity.value_in(VelocityUnit::FeetPerSecond);
        assert!(
            error > 0.10,
            "{resource}: at sea level the sea-level-referenced drag curve loses 10 %+ of the measured velocity, got {error}"
        );
    }
}

/// Why the two tables of one report disagree: the drag curve recovered from the velocity table
/// is a constant ~0.78 of the curve synthesized from the CD/BC column, at every Mach number. A
/// constant, Mach-independent factor is an air density ratio and nothing else - the CD/BC
/// columns are sea-level referenced, the velocity table was shot at altitude.
///
/// The shapes agreeing to a few percent is the actual cross-validation of the two factories
/// against each other on real data.
#[test]
fn multi_bc_and_radar_tables_differ_only_by_air_density() {
    for resource in REPORTS {
        let report = WarnerReport::from_resource(resource);
        let radar = radar_table(&report);
        let multi_bc = multi_bc_table(&report, None);

        let ratios: Vec<f64> = radar
            .table
            .nodes()
            .iter()
            .map(|node| {
                let mach = node.mach();
                let synthesized = drag_at(&multi_bc, mach);
                node.drag_coefficient() / synthesized
            })
            .collect();

        // C# Enumerable.Average: the sum, then one division
        let mean = ratios.iter().sum::<f64>() / ratios.len() as f64;
        assert!(
            (0.76..=0.80).contains(&mean),
            "{resource}: the velocity table was measured at ~0.78 of the standard air density, got {mean}"
        );
        let max = ratios.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let min = ratios.iter().copied().fold(f64::INFINITY, f64::min);
        let spread = (max - min) / mean;
        assert!(
            spread < 0.04,
            "{resource}: the factor must be Mach-independent - the two curves have the same shape, got {spread}"
        );

        // ... and it is the density of the atmosphere the other tests run in. Not exactly: the
        // ratio above puts both curves on a sea-level Mach axis, while the real measurement had
        // a warmer, faster speed of sound, which shifts the sampled Cd by another ~1.5 %.
        approx(
            density_factor(&measured_atmosphere()),
            mean,
            0.02,
            &format!("{resource}: the measured atmosphere carries that density"),
        );
    }
}

/// The multi-BC table written to a `.drg` file and read back is the same curve and still
/// reproduces the report's velocity table (C# `MultiBcTable_SurvivesTheDrgRoundTrip`).
#[test]
fn multi_bc_table_survives_the_drg_round_trip() {
    for resource in REPORTS {
        let report = WarnerReport::from_resource(resource);
        let built = multi_bc_table(&report, None);

        let mut stream = Vec::new();
        built.write(&mut stream).unwrap();
        let mut loaded = DrgDragTable::read(&stream[..]).unwrap();

        assert_eq!(loaded.table.len(), built.table.len(), "{resource}");
        for (l, b) in loaded.table.nodes().iter().zip(built.table.nodes()) {
            assert_eq!(l.mach(), b.mach(), "{resource}");
            assert_eq!(l.drag_coefficient(), b.drag_coefficient(), "{resource}");
        }

        // the drg header carries no muzzle velocity, so put the report's back before shooting it
        loaded.ammunition.ammunition.muzzle_velocity = report.muzzle_velocity();

        let trajectory = run(
            &loaded.ammunition.ammunition,
            &measured_atmosphere(),
            &loaded.table,
        );
        for row in &report.velocity {
            let expected = row.velocity.value_in(VelocityUnit::FeetPerSecond);
            approx(
                at(&trajectory, row.distance)
                    .velocity
                    .value_in(VelocityUnit::FeetPerSecond),
                expected,
                expected * 0.005,
                &format!("{resource}: velocity@{}", row.distance),
            );
        }
    }
}

/// Both paths of one report, driven end to end, land on the same trajectory once each is given
/// the air density it belongs to: the curve inverted from the velocity table at sea level, and
/// the curve synthesized from the CD column at the measured density altitude. This is the round
/// trip the report's two tables are supposed to describe.
#[test]
fn both_paths_agree_on_the_whole_trajectory() {
    for resource in REPORTS {
        let report = WarnerReport::from_resource(resource);

        let radar = radar_table(&report);
        let from_velocities = run(&radar.ammunition.ammunition, &sea_level(), &radar.table);
        let multi_bc = multi_bc_table(&report, None);
        let from_multi_bc = run(
            &multi_bc.ammunition.ammunition,
            &measured_atmosphere(),
            &multi_bc.table,
        );

        for row in &report.velocity {
            let expected = at(&from_velocities, row.distance)
                .velocity
                .value_in(VelocityUnit::FeetPerSecond);
            approx(
                at(&from_multi_bc, row.distance)
                    .velocity
                    .value_in(VelocityUnit::FeetPerSecond),
                expected,
                expected * 0.005,
                &format!("{resource}: velocity@{}", row.distance),
            );
        }
    }
}

#[test]
fn the_reports_load() {
    let report = WarnerReport::from_resource("warner_338_flatline");
    assert_eq!(report.name, "338 Flatline");
    approx(
        report.weight.value_in(WeightUnit::Grain),
        285.0,
        1e-9,
        "weight",
    );
    approx(
        report.diameter.value_in(DistanceUnit::Inch),
        0.338,
        1e-9,
        "diameter",
    );
    assert_eq!(report.base_table, DragTableId::G7);
    assert_eq!(report.drag.len(), 5);
    assert_eq!(report.velocity.len(), 16);
    approx(report.drag[0].mach, 1.5, 1e-12, "mach");
    approx(report.drag[0].cd, 0.265, 1e-12, "cd");
    approx(report.drag[0].bc(DragTableId::G1), 0.883, 1e-12, "bc g1");
    approx(report.drag[0].bc(report.base_table), 0.462, 1e-12, "bc g7");
    approx(
        report
            .muzzle_velocity()
            .value_in(VelocityUnit::FeetPerSecond),
        3078.8,
        1e-9,
        "muzzle velocity",
    );
    let last = report.velocity.last().unwrap();
    approx(
        last.distance.value_in(DistanceUnit::Yard),
        1500.0,
        1e-9,
        "distance",
    );
    approx(
        last.velocity.value_in(VelocityUnit::FeetPerSecond),
        1994.6,
        1e-9,
        "velocity",
    );
    approx(last.time, 1.814, 1e-12, "time");
    approx(
        report.sectional_density(),
        285.0 / 7000.0 / (0.338 * 0.338),
        1e-12,
        "sectional density",
    );

    let report = WarnerReport::from_resource("warner_65_flatline");
    assert_eq!(report.name, "6.5mm Flatline");
    approx(
        report.weight.value_in(WeightUnit::Grain),
        123.0,
        1e-9,
        "weight",
    );
    approx(
        report.diameter.value_in(DistanceUnit::Inch),
        0.264,
        1e-9,
        "diameter",
    );
    assert_eq!(report.base_table, DragTableId::G1);
    assert_eq!(report.drag.len(), 8);
    assert_eq!(report.velocity.len(), 16);
    approx(report.drag[7].mach, 2.5, 1e-12, "mach");
    approx(report.drag[7].bc(report.base_table), 0.639, 1e-12, "bc g1");
    approx(report.drag[7].bc(DragTableId::G7), 0.320, 1e-12, "bc g7");
    let curve = report.bc_curve();
    assert_eq!(curve.len(), 8);
    assert_eq!(curve[0], BcAtMach::new(1.1, 0.419));
    assert_eq!(curve[7], BcAtMach::new(2.5, 0.639));
    approx(
        report
            .muzzle_velocity()
            .value_in(VelocityUnit::FeetPerSecond),
        3121.5,
        1e-9,
        "muzzle velocity",
    );
}
