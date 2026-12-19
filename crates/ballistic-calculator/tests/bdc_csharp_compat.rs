//! The bullet drop compensator labels are exactly what the C# library 1.1.14 draws.
//!
//! `tests/data/csharp-written/bdc/` was written by a one-off .NET 8 console on C# 1.1.14: the
//! trajectories of C# `CLAUDE/DEFECTS.md` #1 (.308 175 gr 0.243 G7 at 2600 ft/s, 3 in sight
//! height, 300 yd zero, standard atmosphere) as text (`distance`, `dropAdjustment`,
//! `windageAdjustment`, tab-separated, full precision), and for each the C# `MilDotReticle`
//! BDC labels (`ReticleDrawController.DrawBulletDropCompensator`, near and far, in yards and
//! meters) on a `SvgCanvasFactory.Create("bdc", "5in", "5in")` canvas. The trajectories:
//! `long-zero-5yd` (every 5 yd to 1000 yd, from the muzzle row), `long-zero-1yd` (every yard
//! to 400 yd), `past-zero` (the 5 yd one from 300 yd on: the first row is at the zero). Rust
//! draws the same labels from the same rows and compares byte for byte.

use std::path::{Path, PathBuf};

use ballistic_calculator::TrajectoryPoint;
use ballistic_calculator::reticle::draw::{ReticleDrawController, SvgCanvas};
use ballistic_calculator::reticle::mil_dot_reticle;
use gehtsoft_measurements::{DistanceUnit, Measurement};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data/csharp-written/bdc")
        .join(name)
}

/// The rows of a dumped trajectory (the fields the labels do not read are 0).
fn trajectory(name: &str) -> Vec<TrajectoryPoint> {
    let path = data(&format!("{name}.tsv"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let distance = fields[0].parse().unwrap();
            TrajectoryPoint {
                time: Measurement::zero(),
                distance,
                distance_flat: distance,
                velocity: Measurement::zero(),
                mach: 0.0,
                drop: Measurement::zero(),
                drop_flat: Measurement::zero(),
                windage: Measurement::zero(),
                energy: Measurement::zero(),
                line_of_sight_elevation: Measurement::zero(),
                line_of_departure_elevation: Measurement::zero(),
                drop_adjustment: fields[1].parse().unwrap(),
                windage_adjustment: fields[2].parse().unwrap(),
                optimal_game_weight: Measurement::zero(),
                gyroscopic_stability: None,
            }
        })
        .collect()
}

#[test]
fn bdc_labels_are_the_csharp_labels() {
    let reticle = mil_dot_reticle();
    let mut compared = 0;
    for name in ["long-zero-5yd", "long-zero-1yd", "past-zero"] {
        let rows = trajectory(name);
        for near in [true, false] {
            for (units, unit_name) in [(DistanceUnit::Yard, "yd"), (DistanceUnit::Meter, "m")] {
                let file = format!(
                    "{name}-{}-{unit_name}.svg",
                    if near { "near" } else { "far" }
                );
                let expected = std::fs::read_to_string(data(&file)).unwrap();
                let mut canvas = SvgCanvas::new("bdc", "5in", "5in");
                ReticleDrawController::new(&reticle, &mut canvas)
                    .draw_bullet_drop_compensator(
                        &rows,
                        DistanceUnit::Yard.new(300.0),
                        near,
                        units,
                        if near { "green" } else { "blue" },
                    )
                    .unwrap();
                assert_eq!(canvas.to_svg(), expected, "{file}");
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 12);
    // the cases the files cover
    let near = std::fs::read_to_string(data("long-zero-1yd-near-yd.svg")).unwrap();
    assert!(near.contains(">65/163</text>"), "{near}");
    let far = std::fs::read_to_string(data("past-zero-far-yd.svg")).unwrap();
    assert_eq!(far.matches("<text ").count(), 4);
}
