//! Helpers shared by the integration tests: the reference data of the C# tests
//! (`tests/data/reference/`, copied from `BallisticCalculator.Test/resources/`) and the loader of
//! its reference trajectory tables (C# `TableLoader.cs`).
#![allow(dead_code)] // not every test file uses every helper

use ballistic_calculator::*;
use gehtsoft_measurements::*;

/// The path of a reference file.
pub fn reference_path(name: &str) -> String {
    format!(
        "{}/../../tests/data/reference/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// The text of a reference file, without the byte order mark.
pub fn reference_text(name: &str) -> String {
    let text =
        std::fs::read_to_string(reference_path(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned()
}

/// A `.drg` reference file.
pub fn reference_drg(name: &str) -> DrgDragTable {
    DrgDragTable::parse(&reference_text(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// `actual` is within `tolerance` of `expected` (AwesomeAssertions `BeApproximately`).
#[track_caller]
pub fn approx(actual: f64, expected: f64, tolerance: f64, because: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{because}: expected {expected} ± {tolerance}, got {actual}"
    );
}

/// A measurement from its text form; panics on bad test data.
#[track_caller]
pub fn m<U: Unit>(text: &str) -> Measurement<U> {
    Measurement::parse(text).unwrap_or_else(|e| panic!("{e}"))
}

/// The shot settings of a reference table (`shot;<angle>;<cant>[;<azimuth>[;<latitude>]]`).
#[derive(Clone, Debug, Default)]
pub struct ShotTemplate {
    pub shot_angle: Option<Angle>,
    pub cant_angle: Option<Angle>,
    pub barrel_azimuth: Option<Angle>,
    pub latitude: Option<Angle>,
}

/// One row of a reference trajectory.
#[derive(Clone, Debug)]
pub struct TemplatePoint {
    pub time: f64,
    pub distance: Distance,
    pub velocity: Velocity,
    pub mach: f64,
    pub drop: Distance,
    pub windage: Distance,
    pub energy: Energy,
}

/// A reference trajectory table (C# `TableLoader`).
#[derive(Clone, Debug)]
pub struct Template {
    pub ammunition: Ammunition,
    pub rifle: Rifle,
    pub atmosphere: Atmosphere,
    pub wind: Option<Wind>,
    pub shot: Option<ShotTemplate>,
    pub trajectory: Vec<TemplatePoint>,
}

impl Template {
    /// Loads `tests/data/reference/<name>.txt`.
    pub fn load(name: &str) -> Template {
        let text = reference_text(&format!("{name}.txt"));
        let mut ammunition = None;
        let mut rifle = None;
        let mut atmosphere = None;
        let mut wind = None;
        let mut shot = None;
        let mut units: Vec<String> = Vec::new();
        let mut trajectory = Vec::new();

        for line in text.lines() {
            let csv: Vec<&str> = line.split(';').collect();
            if csv.is_empty() || csv[0].is_empty() {
                continue;
            }
            match csv[0] {
                "ammo" => {
                    let bc: BallisticCoefficient = csv[1].parse().unwrap();
                    ammunition = Some(if csv.len() < 6 {
                        Ammunition::new(m(csv[2]), bc, m(csv[3]))
                    } else {
                        Ammunition::with_dimensions(m(csv[2]), bc, m(csv[3]), m(csv[4]), m(csv[5]))
                    });
                }
                "rifle" => {
                    let sight = Sight {
                        sight_height: m(csv[1]),
                        vertical_click: Some(Measurement::zero()),
                        horizontal_click: Some(Measurement::zero()),
                    };
                    let zero = ZeroingParameters::new(m(csv[2]));
                    rifle = Some(if csv.len() < 5 {
                        Rifle::new(sight, zero)
                    } else {
                        let direction = if csv[4] == "left" {
                            TwistDirection::Left
                        } else {
                            TwistDirection::Right
                        };
                        Rifle::with_rifling(sight, zero, Rifling::new(m(csv[3]), direction))
                    });
                }
                "wind" => wind = Some(Wind::new(m(csv[1]), m(csv[2]))),
                "atmosphere" => {
                    atmosphere = Some(Atmosphere::new(
                        m(csv[4]),
                        m(csv[3]),
                        m(csv[1]),
                        dotnet::parse_float(csv[2], true).unwrap() / 100.0,
                    ));
                }
                "shot" => {
                    let optional = |i: usize| {
                        csv.get(i)
                            .filter(|s| !s.trim().is_empty())
                            .map(|s| m::<AngularUnit>(s))
                    };
                    shot = Some(ShotTemplate {
                        shot_angle: Some(m(csv[1])),
                        cant_angle: Some(m(csv[2])),
                        barrel_azimuth: optional(3),
                        latitude: optional(4),
                    });
                }
                first if first.starts_with(|c: char| c.is_ascii_digit()) => {
                    assert!(
                        !units.is_empty(),
                        "the header with the unit names for the table is not found"
                    );
                    let with_unit = |i: usize| format!("{}{}", csv[i], units[i]);
                    trajectory.push(TemplatePoint {
                        distance: m(&with_unit(0)),
                        drop: m(&with_unit(1)),
                        windage: m(&with_unit(3)),
                        velocity: m(&with_unit(5)),
                        mach: dotnet::parse_float(csv[6], true).unwrap(),
                        energy: m(&with_unit(7)),
                        time: dotnet::parse_float(csv[8], true).unwrap(),
                    });
                }
                _ => units.extend(csv.iter().map(|s| (*s).to_owned())),
            }
        }

        Template {
            ammunition: ammunition.expect("ammo"),
            rifle: rifle.expect("rifle"),
            atmosphere: atmosphere.expect("atmosphere"),
            wind,
            shot,
            trajectory,
        }
    }

    /// The wind as a slice for the calculator (empty when the table has none).
    pub fn winds(&self) -> Vec<Wind> {
        self.wind.iter().cloned().collect()
    }
}

/// The tolerances of a trajectory comparison.
#[derive(Clone, Copy, Debug)]
pub struct Tolerance {
    /// Distance and velocity, relative.
    pub velocity: f64,
    /// Drop, in MOA (converted to inches at the row's distance).
    pub drop_moa: f64,
    /// Windage, in MOA; `None` = not compared.
    pub windage_moa: Option<f64>,
    /// The smallest linear tolerance in inches (C# floors at 0.001 in some tests).
    pub minimum_inch: f64,
    /// Skip the drop/windage comparison of the first (muzzle) row.
    pub skip_first_row: bool,
}

/// MOA at `distance` in inches: C# `Convert(moa, MOA, InchesPer100Yards) * yards / 100`.
pub fn moa_in_inches(moa: f64, distance: Distance) -> f64 {
    Measurement::<AngularUnit>::convert(moa, AngularUnit::MOA, AngularUnit::InchesPer100Yards)
        * distance.value_in(DistanceUnit::Yard)
        / 100.0
}

/// Compares a calculated trajectory row by row with a reference table, as the C# tests do.
#[track_caller]
pub fn assert_trajectory(trajectory: &[TrajectoryPoint], template: &Template, t: Tolerance) {
    assert_eq!(trajectory.len(), template.trajectory.len(), "row count");
    for (i, (point, expected)) in trajectory.iter().zip(&template.trajectory).enumerate() {
        let at = format!("@{:.0}", point.distance);
        approx(
            point.distance.value_in(expected.distance.unit()),
            expected.distance.value(),
            expected.distance.value() * t.velocity,
            &format!("distance {at}"),
        );
        approx(
            point.velocity.value_in(expected.velocity.unit()),
            expected.velocity.value(),
            expected.velocity.value() * t.velocity,
            &format!("velocity {at}"),
        );
        if i == 0 && t.skip_first_row {
            continue;
        }
        let drop_tolerance = moa_in_inches(t.drop_moa, expected.distance).max(t.minimum_inch);
        approx(
            point.drop.value_in(DistanceUnit::Inch),
            expected.drop.value_in(DistanceUnit::Inch),
            drop_tolerance,
            &format!("drop {at}"),
        );
        if let Some(windage_moa) = t.windage_moa {
            let windage_tolerance =
                moa_in_inches(windage_moa, expected.distance).max(t.minimum_inch);
            approx(
                point.windage.value_in(DistanceUnit::Inch),
                expected.windage.value_in(DistanceUnit::Inch),
                windage_tolerance,
                &format!("windage {at}"),
            );
        }
    }
}

/// `calculate_zero_parameters` with the defaults of the C# optional arguments.
pub fn zero(
    calculator: &TrajectoryCalculator,
    ammunition: &Ammunition,
    atmosphere: &Atmosphere,
    rifle: &Rifle,
    table: Option<&DragTable>,
) -> ZeroCalculatedParameters {
    calculator
        .calculate_zero_parameters(
            ammunition,
            Some(atmosphere),
            rifle,
            &rifle.zero,
            None,
            &[],
            table,
            None,
        )
        .unwrap()
}
