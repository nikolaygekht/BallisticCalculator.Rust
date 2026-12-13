//! Port of the C# `StandardDragTableReferenceTest`: validates the less common standard drag
//! tables (RA4, GI, G5, G6) end to end against reference trajectories produced by an
//! independent ballistics program.
//!
//! The reference files are the original program output (tab-separated "Report Trace" format,
//! Latin-1) kept verbatim; the BC's [`DragTableId`] is supplied per file because the ballistic
//! coefficient text parser cannot round-trip "RA4".

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// The settings and the rows of a "Report Trace" file.
#[derive(Debug, Default)]
struct Reference {
    bc: f64,
    muzzle_velocity_fps: f64,
    weight_grain: f64,
    sight_height_inch: f64,
    zero_yards: f64,
    temperature_f: f64,
    pressure_in_hg: f64,
    humidity_percent: f64,
    altitude_feet: f64,
    /// Range (yd), velocity (ft/s), path (in), drift (in).
    points: Vec<(f64, f64, f64, f64)>,
}

/// C# `double.Parse(s, NumberStyles.Float, CultureInfo.InvariantCulture)`.
fn num(s: &str) -> f64 {
    dotnet::parse_float(s, false).unwrap_or_else(|| panic!("`{s}` is not a number"))
}

fn parse(resource: &str) -> Reference {
    let path = reference_path(&format!("{resource}.txt"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    // Latin-1: every byte is the code point of the same value
    let text: String = bytes.iter().map(|&b| char::from(b)).collect();

    let mut r = Reference::default();
    for line in text.lines() {
        let t: Vec<&str> = line
            .split('\t')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if t.is_empty() {
            continue;
        }

        // a data row starts with an integer range value
        if t[0].parse::<i32>().is_ok() {
            // Range Velocity Energy Path Drop Drift TOF CDFC Mntum ZeroAdj
            r.points.push((num(t[0]), num(t[1]), num(t[3]), num(t[5])));
            continue;
        }

        for i in 0..t.len() {
            match t[i] {
                "Muzzle Vel:" => r.muzzle_velocity_fps = num(t[i + 1]),
                "Bullet Wgt:" => r.weight_grain = num(t[i + 1]),
                "Sight Height:" => r.sight_height_inch = num(t[i + 1]),
                "Zeroed Rng:" => r.zero_yards = num(t[i + 1]),
                "Temperature:" => r.temperature_f = num(t[i + 1]),
                "Pressure:" => r.pressure_in_hg = num(t[i + 1]),
                "Humidity:" => r.humidity_percent = num(t[i + 1]),
                "Altitude:" => r.altitude_feet = num(t[i + 1]),
                other if other.ends_with("BC:") => r.bc = num(t[i + 1]),
                _ => {}
            }
        }
    }
    r
}

/// Tolerances are ~2x the observed worst-case deviation per table (see the printed actuals).
/// GI (a very old, coarse drag model) diverges most; the modern boat-tail tables (G5/G6) and the
/// rimfire RA4 track the reference to well under 0.1 MOA.
#[test]
fn matches_reference_trajectory() {
    let cases = [
        ("ref_ra4", DragTableId::RA4, 0.30, 0.15),
        ("ref_gi", DragTableId::GI, 0.50, 0.30),
        ("ref_g5", DragTableId::G5, 0.20, 0.10),
        ("ref_g6", DragTableId::G6, 0.20, 0.10),
    ];
    for (resource, table, velocity_tolerance_pct, drop_tolerance_moa) in cases {
        let reference = parse(resource);

        let ammunition = Ammunition::new(
            WeightUnit::Grain.new(reference.weight_grain),
            BallisticCoefficient::new(reference.bc, table),
            VelocityUnit::FeetPerSecond.new(reference.muzzle_velocity_fps),
        );
        let rifle = Rifle::new(
            Sight {
                sight_height: DistanceUnit::Inch.new(reference.sight_height_inch),
                vertical_click: Some(Measurement::zero()),
                horizontal_click: Some(Measurement::zero()),
            },
            ZeroingParameters::new(DistanceUnit::Yard.new(reference.zero_yards)),
        );
        let atmosphere = Atmosphere::new(
            DistanceUnit::Foot.new(reference.altitude_feet),
            PressureUnit::InchesOfMercury.new(reference.pressure_in_hg),
            TemperatureUnit::Fahrenheit.new(reference.temperature_f),
            reference.humidity_percent / 100.0,
        );

        let calculator = TrajectoryCalculator::default();
        let mut shot = ShotParameters::new(
            DistanceUnit::Yard.new(50.0),
            DistanceUnit::Yard.new(reference.points.last().unwrap().0),
        );
        shot.zero_drop_adjustment =
            zero(&calculator, &ammunition, &atmosphere, &rifle, None).zero_drop_adjustment;

        let trajectory = calculator
            .calculate(&ammunition, &rifle, Some(&atmosphere), &shot, &[], None)
            .unwrap();

        assert_eq!(
            trajectory.len(),
            reference.points.len(),
            "{resource}: row count"
        );

        let mut worst_vel_pct: f64 = 0.0;
        let mut worst_drop_moa: f64 = 0.0;
        for (point, &(range_yd, velocity_fps, path_inch, _)) in
            trajectory.iter().zip(&reference.points)
        {
            approx(
                point.distance.value_in(DistanceUnit::Yard),
                range_yd,
                0.5,
                &format!("{resource}: distance @{range_yd}"),
            );

            let vel_pct = if velocity_fps == 0.0 {
                0.0
            } else {
                (point.velocity.value_in(VelocityUnit::FeetPerSecond) - velocity_fps).abs()
                    / velocity_fps
                    * 100.0
            };
            worst_vel_pct = worst_vel_pct.max(vel_pct);

            let drop_err_inch = (point.drop.value_in(DistanceUnit::Inch) - path_inch).abs();
            let drop_err_moa = if range_yd < 1.0 {
                0.0
            } else {
                Measurement::<AngularUnit>::convert(
                    drop_err_inch / (range_yd / 100.0),
                    AngularUnit::InchesPer100Yards,
                    AngularUnit::MOA,
                )
            };
            worst_drop_moa = worst_drop_moa.max(drop_err_moa);
        }

        println!(
            "{resource} ({table}): worst velocity {worst_vel_pct:.3}%, worst drop {worst_drop_moa:.3} MOA over {} points",
            trajectory.len()
        );

        assert!(
            worst_vel_pct < velocity_tolerance_pct,
            "{resource}: muzzle-to-1000yd velocity should track the reference: \
             expected < {velocity_tolerance_pct}%, got {worst_vel_pct}%"
        );
        assert!(
            worst_drop_moa < drop_tolerance_moa,
            "{resource}: drop (path vs line of sight) should track the reference: \
             expected < {drop_tolerance_moa} MOA, got {worst_drop_moa} MOA"
        );
    }
}
