//! Zeroes a rifle and prints a trajectory table: atmosphere, two wind zones, Coriolis, spin
//! drift, and the results in shooter's units.
//!
//! `cargo run -p ballistic-calculator --example trajectory`
//!
//! The same sample exists in JavaScript (`examples/js/node/trajectory.mjs`) and in C
//! (`examples/c/trajectory.c`); all three print the same text.

use ballistic_calculator::{
    Ammunition, Atmosphere, BallisticCoefficient, DragTableId, Rifle, Rifling, ShotParameters,
    Sight, TrajectoryCalculator, TwistDirection, Wind, ZeroingParameters,
};
use gehtsoft_measurements::{
    AngularUnit, DistanceUnit, EnergyUnit, PressureUnit, TemperatureUnit, TimeUnit, VelocityUnit,
    WeightUnit,
};

mod common;
use common::fixed;

fn main() -> Result<(), ballistic_calculator::Error> {
    // .308 Win, 175 gr Sierra MatchKing: the bullet diameter and length enable the spin drift
    // and the stability factor
    let ammunition = Ammunition::with_dimensions(
        WeightUnit::Grain.new(175.0),
        BallisticCoefficient::new(0.243, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
        DistanceUnit::Inch.new(0.308),
        DistanceUnit::Inch.new(1.24),
    );
    let mut sight = Sight::new(DistanceUnit::Inch.new(1.6));
    sight.vertical_click = Some(AngularUnit::MOA.new(0.25));
    sight.horizontal_click = Some(AngularUnit::MOA.new(0.25));
    let rifle = Rifle::with_rifling(
        sight,
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
        Rifling::new(DistanceUnit::Inch.new(10.0), TwistDirection::Right),
    );
    // the station pressure (as a shooter's weather meter shows it), humidity as a fraction
    let atmosphere = Atmosphere::new(
        DistanceUnit::Foot.new(1500.0),
        PressureUnit::InchesOfMercury.new(29.53),
        TemperatureUnit::Fahrenheit.new(68.0),
        0.5,
    );
    let calculator = TrajectoryCalculator::default();

    // 1. the barrel elevation that puts the bullet on the line of sight at the zero distance
    let zero = calculator.calculate_zero_parameters(
        &ammunition,
        Some(&atmosphere),
        &rifle,
        &rifle.zero,
        None,
        &[],
        None,
        None,
    )?;

    // 2. the shot: every 100 yd to 1000 yd, with the zero applied; Coriolis needs the azimuth
    //    of the barrel and the latitude
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    shot.apply(&zero);
    shot.barrel_azimuth = Some(AngularUnit::Degree.new(270.0));
    shot.latitude = Some(AngularUnit::Degree.new(45.0));
    // the wind zones, in the order of their maximum ranges (the last one has none)
    let wind = [
        Wind::up_to(
            VelocityUnit::MilesPerHour.new(10.0),
            AngularUnit::Degree.new(90.0),
            DistanceUnit::Yard.new(500.0),
        ),
        Wind::new(
            VelocityUnit::MilesPerHour.new(15.0),
            AngularUnit::Degree.new(60.0),
        ),
    ];
    let trajectory =
        calculator.calculate(&ammunition, &rifle, Some(&atmosphere), &shot, &wind, None)?;

    println!("Trajectory: .308 Win, 175 gr Sierra MatchKing, BC 0.243 G7, 2600 ft/s");
    println!("Atmosphere: 1500 ft, 29.53 inHg, 68 °F, 50 % humidity");
    println!(
        "Zero at 100 yd: elevation {} MOA",
        fixed(zero.zero_drop_adjustment.value_in(AngularUnit::MOA), 2)
    );
    println!(
        "Wind: 10 mph from 90° up to 500 yd, then 15 mph from 60°; latitude 45°, azimuth 270°"
    );
    println!("Wind > 0: the bullet is to the left of the aim point");
    println!(
        "The zero is made without wind: the aerodynamic jump of the crosswind lifts the bullet (see 100 yd)"
    );
    println!();
    println!(" Range   Drop   Drop   Wind   Wind Velocity  Energy   Time");
    println!("  (yd)   (in)  (MOA)   (in)  (MOA)   (ft/s) (ft-lb)    (s)");
    for point in &trajectory {
        println!(
            "{:>6}{:>7}{:>7}{:>7}{:>7}{:>9}{:>8}{:>7}",
            fixed(point.distance.value_in(DistanceUnit::Yard), 0),
            fixed(point.drop.value_in(DistanceUnit::Inch), 1),
            fixed(point.drop_adjustment.value_in(AngularUnit::MOA), 2),
            fixed(point.windage.value_in(DistanceUnit::Inch), 1),
            fixed(point.windage_adjustment.value_in(AngularUnit::MOA), 2),
            fixed(point.velocity.value_in(VelocityUnit::FeetPerSecond), 0),
            fixed(point.energy.value_in(EnergyUnit::FootPound), 0),
            fixed(point.time.value_in(TimeUnit::Second), 3),
        );
    }
    println!();
    // the clicks to dial at 600 yd: against the deviation (the drop is negative: dial up; the
    // windage is positive to the left: dial right)
    let at600 = &trajectory[6];
    println!(
        "At 600 yd dial {} clicks up and {} clicks {}",
        fixed(-at600.drop_adjustment.value_in(AngularUnit::MOA) / 0.25, 0),
        fixed(
            at600.windage_adjustment.value_in(AngularUnit::MOA).abs() / 0.25,
            0
        ),
        if at600.windage_adjustment.value_in(AngularUnit::MOA) < 0.0 {
            "left"
        } else {
            "right"
        }
    );
    println!(
        "Gyroscopic stability at the muzzle: {}",
        fixed(trajectory[0].gyroscopic_stability.unwrap_or(0.0), 2)
    );
    println!("Mach at 1000 yd: {}", fixed(trajectory[10].mach, 2));
    Ok(())
}
