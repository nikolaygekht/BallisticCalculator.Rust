//! Custom drag tables: reads a `.drg` file (radar-measured drag of the Sierra 168 gr
//! MatchKing) and calculates with it, compares it with the published G7 coefficient, builds a
//! table from Doppler radar velocity readings, saves it as `.drg` and reads it back.
//!
//! `cargo run -p ballistic-calculator --example drag_table [output folder]`
//!
//! The same sample exists in JavaScript (`examples/js/node/drag_table.mjs`) and in C
//! (`examples/c/drag_table.c`); all three print the same text and write the same file.

use ballistic_calculator::tools::radar_drag_table_factory::{self, RadarReading};
use ballistic_calculator::{
    Ammunition, BallisticCoefficient, DragTable, DragTableId, DrgDragTable, Rifle, ShotParameters,
    Sight, TrajectoryCalculator, TrajectoryPoint, ZeroingParameters,
};
use gehtsoft_measurements::{DistanceUnit, VelocityUnit, WeightUnit};

mod common;
use common::{data, fixed, or_dash, output_dir};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Zeroes the rifle at 100 yd and calculates every 100 yd to 1000 yd.
fn trajectory(
    ammunition: &Ammunition,
    drag_table: Option<&DragTable>,
) -> Result<Vec<TrajectoryPoint>> {
    let rifle = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    );
    let calculator = TrajectoryCalculator::default();
    let zero = calculator.calculate_zero_parameters(
        ammunition,
        None,
        &rifle,
        &rifle.zero,
        None,
        &[],
        drag_table,
        None,
    )?;
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    shot.apply(&zero);
    Ok(calculator.calculate(ammunition, &rifle, None, &shot, &[], drag_table)?)
}

fn print_table(file: &str, drg: &DrgDragTable) {
    let entry = &drg.ammunition;
    let a = &entry.ammunition;
    let nodes = drg.table.nodes();
    println!("{file}:");
    println!("  name:   {}", entry.name);
    println!("  source: {}", or_dash(entry.source.as_deref()));
    let inches = |d: Option<gehtsoft_measurements::Distance>| {
        d.map_or("-".to_owned(), |d| {
            format!("{} in", fixed(d.value_in(DistanceUnit::Inch), 3))
        })
    };
    println!(
        "  bullet: {} gr, diameter {}, length {}",
        fixed(a.weight.value_in(WeightUnit::Grain), 1),
        inches(a.bullet_diameter),
        inches(a.bullet_length)
    );
    let (first, last) = (nodes[0], nodes[nodes.len() - 1]);
    println!(
        "  {} points: Mach {} Cd {} ... Mach {} Cd {}",
        nodes.len(),
        fixed(first.mach(), 2),
        fixed(first.drag_coefficient(), 4),
        fixed(last.mach(), 2),
        fixed(last.drag_coefficient(), 4)
    );
}

fn main() -> Result<()> {
    let out = output_dir();

    // 1. a radar-measured drag table from a .drg file
    let drg = DrgDragTable::parse(&std::fs::read_to_string(data("sierra-168gr-smk.drg"))?)?;
    print_table("sierra-168gr-smk.drg", &drg);

    // the file has no muzzle velocity (500 m/s is a placeholder): set the real one; the
    // coefficient is the form factor 1 of the custom table ("1F GC" — the table is the bullet)
    let mut custom = drg.ammunition.ammunition.clone();
    custom.muzzle_velocity = VelocityUnit::FeetPerSecond.new(2650.0);
    println!("  ballistic coefficient: {}", custom.ballistic_coefficient);
    let with_table = trajectory(&custom, Some(&drg.table))?;

    // the same bullet with Sierra's published G7 coefficient
    let mut g7 = custom.clone();
    g7.ballistic_coefficient = BallisticCoefficient::new(0.218, DragTableId::G7);
    let with_g7 = trajectory(&g7, None)?;
    println!();
    println!("2650 ft/s, zero 100 yd:   radar table    0.218 G7");
    println!(" Range  Drop (in)  Velocity  Drop (in)  Velocity");
    for (t, g) in with_table.iter().zip(&with_g7) {
        println!(
            "{:>6}{:>11}{:>10}{:>11}{:>10}",
            fixed(t.distance.value_in(DistanceUnit::Yard), 0),
            fixed(t.drop.value_in(DistanceUnit::Inch), 1),
            fixed(t.velocity.value_in(VelocityUnit::FeetPerSecond), 0),
            fixed(g.drop.value_in(DistanceUnit::Inch), 1),
            fixed(g.velocity.value_in(VelocityUnit::FeetPerSecond), 0),
        );
    }
    println!();

    // 2. a drag table from Doppler radar readings: the velocity at a few distances
    let readings: Vec<RadarReading> = [
        (0.0, 808.0),
        (100.0, 766.0),
        (200.0, 725.5),
        (300.0, 686.0),
        (400.0, 648.0),
        (500.0, 611.0),
        (600.0, 575.5),
    ]
    .iter()
    .map(|&(d, v)| {
        RadarReading::new(
            DistanceUnit::Meter.new(d),
            VelocityUnit::MetersPerSecond.new(v),
        )
    })
    .collect();
    let radar = radar_drag_table_factory::create(
        &readings,
        WeightUnit::Grain.new(175.0),
        DistanceUnit::Inch.new(0.308),
        None,
        Some("175gr SMK radar sample"),
        Some(DistanceUnit::Inch.new(1.24)),
        Some("sample Doppler readings"),
    )?;
    // saved as a .drg file and read back
    let text = radar.to_drg_text();
    std::fs::write(out.join("radar-175gr.drg"), &text)?;
    let back = DrgDragTable::parse(&text)?;
    print_table(&format!("radar-175gr.drg ({} bytes)", text.len()), &back);
    let mut ammunition = back.ammunition.ammunition.clone();
    ammunition.muzzle_velocity = VelocityUnit::MetersPerSecond.new(808.0);
    let radar_trajectory = trajectory(&ammunition, Some(&back.table))?;
    let at500 = &radar_trajectory[5];
    println!(
        "  808 m/s, zero 100 yd: at 500 yd drop {} in, velocity {} ft/s",
        fixed(at500.drop.value_in(DistanceUnit::Inch), 1),
        fixed(at500.velocity.value_in(VelocityUnit::FeetPerSecond), 0)
    );
    Ok(())
}
