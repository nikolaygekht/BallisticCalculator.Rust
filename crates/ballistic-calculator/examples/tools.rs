//! The analysis tools: ballistic coefficient conversion between drag tables, barrel twist and
//! gyroscopic stability, the lead for a moving target, the point-blank range, and the hit
//! probability by Monte Carlo over the shooter's errors.
//!
//! `cargo run -p ballistic-calculator --example tools`
//!
//! The same sample exists in JavaScript (`examples/js/node/tools.mjs`) and in C
//! (`examples/c/tools.c`); all three print the same text.

use ballistic_calculator::tools::hit_probability::{self, HitProbabilityParameters};
use ballistic_calculator::tools::point_blank_range::{self, PointBlankAim};
use ballistic_calculator::tools::{
    ballistic_coefficient_converter, barrel_twist, moving_target_lead,
};
use ballistic_calculator::{
    Ammunition, BallisticCoefficient, DragTableId, Rifle, ShotParameters, Sight,
    TrajectoryCalculator, TrajectoryPoint, Wind, ZeroingParameters,
};
use gehtsoft_measurements::{AngularUnit, DistanceUnit, VelocityUnit, WeightUnit};

mod common;
use common::fixed;

type Result<T> = std::result::Result<T, ballistic_calculator::Error>;

/// .308 Win, 175 gr Sierra MatchKing (as in the trajectory example).
fn ammunition() -> Ammunition {
    Ammunition::with_dimensions(
        WeightUnit::Grain.new(175.0),
        BallisticCoefficient::new(0.243, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
        DistanceUnit::Inch.new(0.308),
        DistanceUnit::Inch.new(1.24),
    )
}

/// A rifle zeroed at `zero_yards`, and its zeroed shot every `step` yards to `maximum` yards.
fn zeroed(zero_yards: f64, step: f64, maximum: f64) -> Result<(Rifle, ShotParameters)> {
    let rifle = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Yard.new(zero_yards)),
    );
    let zero = TrajectoryCalculator::default().calculate_zero_parameters(
        &ammunition(),
        None,
        &rifle,
        &rifle.zero,
        None,
        &[],
        None,
        None,
    )?;
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(step),
        DistanceUnit::Yard.new(maximum),
    );
    shot.apply(&zero);
    Ok((rifle, shot))
}

fn trajectory(zero_yards: f64, step: f64, maximum: f64) -> Result<Vec<TrajectoryPoint>> {
    let (rifle, shot) = zeroed(zero_yards, step, maximum)?;
    TrajectoryCalculator::default().calculate(&ammunition(), &rifle, None, &shot, &[], None)
}

/// A twist as `1:<n> in`.
fn twist(step: gehtsoft_measurements::Distance) -> String {
    format!("1:{} in", fixed(step.value_in(DistanceUnit::Inch), 1))
}

fn main() -> Result<()> {
    let ammunition = ammunition();

    // 1. a ballistic coefficient for another drag table, at a reference velocity or Mach
    println!("Ballistic coefficient conversion:");
    let g7 = BallisticCoefficient::new(0.243, DragTableId::G7);
    let at_velocity = ballistic_coefficient_converter::convert_at_velocity(
        g7,
        DragTableId::G1,
        VelocityUnit::FeetPerSecond.new(2600.0),
        None,
    )?;
    println!(
        "  0.243 G7 at 2600 ft/s = {} {}",
        fixed(at_velocity.value, 3),
        at_velocity.table.name()
    );
    let at_mach = ballistic_coefficient_converter::convert(g7, DragTableId::G1, 1.5)?;
    println!(
        "  0.243 G7 at Mach 1.5  = {} {}",
        fixed(at_mach.value, 3),
        at_mach.table.name()
    );
    println!();

    // 2. barrel twist: the Miller stability factor and the twist for a stability
    println!("Barrel twist, 175 gr, 0.308 in x 1.24 in, standard atmosphere:");
    let stability = barrel_twist::stability(&ammunition, DistanceUnit::Inch.new(10.0), None)?;
    println!("  stability in a 1:10 in barrel: {}", fixed(stability, 2));
    let for_15 = barrel_twist::recommended_twist(&ammunition, 1.5, None)?;
    println!("  the slowest twist for stability 1.5: {}", twist(for_15));
    let r = barrel_twist::recommend(&ammunition, None)?;
    println!(
        "  recommended: {} (SG {}) to {} (SG {}), optimal {} (SG {})",
        twist(r.minimum_twist),
        fixed(r.minimum_stability, 1),
        twist(r.maximum_twist),
        fixed(r.maximum_stability, 1),
        twist(r.optimal_twist),
        fixed(r.optimal_stability, 1)
    );
    println!();

    // 3. the lead for a moving target, with the time of flight from a trajectory
    println!("Moving target lead (zero 100 yd):");
    let points = trajectory(100.0, 100.0, 600.0)?;
    for (index, speed_mph, direction) in [(4, 5.0, 90.0), (4, 3.0, 45.0), (6, 5.0, 90.0)] {
        let p = &points[index];
        let speed = VelocityUnit::MilesPerHour.new(speed_mph);
        let direction = AngularUnit::Degree.new(direction);
        let lead = moving_target_lead::lead(speed, direction, p.time);
        let angle = moving_target_lead::lead_angle(speed, direction, p.time, p.distance);
        println!(
            "  {} yd, flight {} s, {} mph at {}°: lead {} in = {} MOA",
            fixed(p.distance.value_in(DistanceUnit::Yard), 0),
            fixed(p.time.value_in(gehtsoft_measurements::TimeUnit::Second), 3),
            fixed(speed_mph, 0),
            fixed(direction.value_in(AngularUnit::Degree), 0),
            fixed(lead.value_in(DistanceUnit::Inch), 1),
            fixed(angle.value_in(AngularUnit::MOA), 2)
        );
    }
    println!();

    // 4. the point-blank range: where the bullet stays within a vital zone
    let points = trajectory(200.0, 5.0, 500.0)?;
    let pbr =
        point_blank_range::analyze(&points, DistanceUnit::Inch.new(8.0), PointBlankAim::Center)?;
    let yd = |d: gehtsoft_measurements::Distance| fixed(d.value_in(DistanceUnit::Yard), 0);
    println!("Point-blank range, zero 200 yd, 8 in vital zone, aim at the center:");
    println!(
        "  from {} yd to {} yd (danger space {} yd)",
        yd(pbr.minimum_range),
        yd(pbr.maximum_range),
        yd(pbr.danger_space)
    );
    println!(
        "  highest {} in at {} yd; crosses the line of sight at {} and {} yd",
        fixed(pbr.maximum_ordinate.value_in(DistanceUnit::Inch), 1),
        yd(pbr.maximum_ordinate_range),
        pbr.near_zero.map_or("-".to_owned(), yd),
        pbr.far_zero.map_or("-".to_owned(), yd)
    );
    println!();

    // 5. the hit probability at the shot's maximum distance
    let (rifle, shot) = zeroed(100.0, 100.0, 600.0)?;
    let wind = [Wind::new(
        VelocityUnit::MilesPerHour.new(10.0),
        AngularUnit::Degree.new(90.0),
    )];
    let parameters = HitProbabilityParameters {
        target_size: DistanceUnit::Inch.new(12.0),
        muzzle_velocity_deviation_percent: 1.0,
        group_size: AngularUnit::MOA.new(1.0),
        distance_error_percent: 5.0,
        wind_error_percent: 20.0,
        shots: 1000,
        seed: Some(12345),
        ..HitProbabilityParameters::default()
    };
    let hit = hit_probability::estimate(
        &TrajectoryCalculator::default(),
        &ammunition,
        None,
        &rifle,
        &shot,
        &wind,
        &parameters,
        None,
    )?;
    println!("Hit probability, 12 in target at 600 yd, 10 mph crosswind:");
    println!("  errors: velocity 1 %, group 1 MOA, range 5 %, wind 20 %; 1000 shots, seed 12345");
    println!("  probability {} %", fixed(hit.hit_probability * 100.0, 1));
    let shots = |n: Option<usize>| n.map_or("-".to_owned(), |n| n.to_string());
    println!(
        "  shots needed: {} for 50 %, {} for 90 %, {} for 95 %",
        shots(hit.shots_for_50_percent),
        shots(hit.shots_for_90_percent),
        shots(hit.shots_for_95_percent)
    );
    let first = &hit.shots[0];
    println!(
        "  first shot: {} in right, {} in up",
        fixed(-first.horizontal.value_in(DistanceUnit::Inch), 1),
        fixed(first.vertical.value_in(DistanceUnit::Inch), 1)
    );
    Ok(())
}
