//! Ammunition files: reads a legacy `.ammo` and a current `.ammox` file of the C# application,
//! looks the caliber and the bullet type up in the standard dictionaries, saves an entry as
//! `.ammox`, and calculates with the ammunition read from the files.
//!
//! `cargo run -p ballistic-calculator --example ammunition [output folder]`
//!
//! The same sample exists in JavaScript (`examples/js/node/ammunition.mjs`) and in C
//! (`examples/c/ammunition.c`); all three print the same text and write the same file.

use ballistic_calculator::dictionary::{
    AmmunitionCaliberDictionary, AmmunitionCaliberType, AmmunitionTypeDictionary,
};
use ballistic_calculator::{
    AmmunitionLibraryEntry, Rifle, ShotParameters, Sight, TrajectoryCalculator, ZeroingParameters,
    xml,
};
use gehtsoft_measurements::DistanceUnit;

mod common;
use common::{data, fixed, or_dash, output_dir};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn print_entry(file: &str, entry: &AmmunitionLibraryEntry) {
    let a = &entry.ammunition;
    println!("{file}:");
    println!("  name:            {}", entry.name);
    println!("  source:          {}", or_dash(entry.source.as_deref()));
    println!("  caliber:         {}", or_dash(entry.caliber.as_deref()));
    println!(
        "  bullet type:     {}",
        or_dash(entry.ammunition_type.as_deref())
    );
    println!(
        "  barrel length:   {}",
        entry
            .barrel_length
            .map_or("-".to_owned(), |b| b.to_string())
    );
    println!("  bullet weight:   {}", a.weight);
    println!("  BC:              {}", a.ballistic_coefficient);
    println!("  muzzle velocity: {}", a.muzzle_velocity);
    println!(
        "  bullet diameter: {}",
        a.bullet_diameter.map_or("-".to_owned(), |d| d.to_string())
    );
    println!(
        "  bullet length:   {}",
        a.bullet_length.map_or("-".to_owned(), |l| l.to_string())
    );
}

/// Prints a caliber of the dictionary found by its name or one of its alternative names.
fn print_caliber(name: &str) -> bool {
    match AmmunitionCaliberDictionary::standard().find(|c| c.is(name)) {
        Some(c) => {
            println!(
                "  caliber {name}: {} {}, bullet diameter {} in, also known as: {}",
                caliber_type(c.type_of_ammunition),
                c.name,
                fixed(c.bullet_diameter.value_in(DistanceUnit::Inch), 3),
                if c.alternative_names.is_empty() {
                    "-".to_owned()
                } else {
                    c.alternative_names.join(", ")
                }
            );
            true
        }
        None => false,
    }
}

/// Prints what the dictionaries know about the caliber and the bullet type of an entry: the
/// caliber by its name, or else the calibers with the same bullet diameter.
fn print_dictionary_data(entry: &AmmunitionLibraryEntry) {
    if let Some(name) = entry.caliber.as_deref()
        && !print_caliber(name)
    {
        println!("  caliber {name}: not in the dictionary");
    }
    if let Some(diameter) = entry.ammunition.bullet_diameter {
        let inches = diameter.value_in(DistanceUnit::Inch);
        let same: Vec<&str> = AmmunitionCaliberDictionary::standard()
            .iter()
            .filter(|c| c.type_of_ammunition == AmmunitionCaliberType::Rifle)
            .filter(|c| (c.bullet_diameter.value_in(DistanceUnit::Inch) - inches).abs() < 0.001)
            .map(|c| c.name.as_str())
            .collect();
        println!(
            "  rifle calibers with a {} in bullet: {} ({}, ...)",
            fixed(inches, 3),
            same.len(),
            same.iter().take(4).copied().collect::<Vec<_>>().join(", ")
        );
    }
    if let Some(abbreviation) = entry.ammunition_type.as_deref() {
        match AmmunitionTypeDictionary::standard()
            .iter()
            .find(|t| t.abbreviation == abbreviation)
        {
            Some(t) => println!("  bullet type {}: {}", t.abbreviation, t.name),
            None => println!("  bullet type {abbreviation}: not in the dictionary"),
        }
    }
}

fn caliber_type(t: AmmunitionCaliberType) -> &'static str {
    match t {
        AmmunitionCaliberType::Pistol => "pistol",
        AmmunitionCaliberType::Rifle => "rifle",
        AmmunitionCaliberType::Shotgun => "shotgun",
        AmmunitionCaliberType::Cannon => "cannon",
    }
}

fn main() -> Result<()> {
    let out = output_dir();

    // 1. the legacy <ammo-info-ex> form (read only)
    let legacy = xml::read_ammunition(&std::fs::read_to_string(data("308-amax-168gr.ammo"))?)?;
    print_entry("308-amax-168gr.ammo", &legacy);
    print_dictionary_data(&legacy);

    // 2. saved in the current <ammunition-library-entry> form, as the C# application writes it
    let text = xml::write_ammunition(&legacy);
    std::fs::write(out.join("308-amax-168gr.ammox"), &text)?;
    let back = xml::read_ammunition(&text)?;
    println!(
        "  saved as 308-amax-168gr.ammox ({} bytes), read back and written again: {}",
        text.len(),
        if xml::write_ammunition(&back) == text {
            "identical"
        } else {
            "DIFFERENT"
        }
    );
    println!();

    // 3. the current form
    let gp11 = xml::read_ammunition(&std::fs::read_to_string(data("gp11.ammox"))?)?;
    print_entry("gp11.ammox", &gp11);
    print_dictionary_data(&gp11);
    println!();

    // 4. the dictionaries
    let calibers = AmmunitionCaliberDictionary::standard();
    let count = |t| {
        calibers
            .iter()
            .filter(|c| c.type_of_ammunition == t)
            .count()
    };
    println!(
        "Dictionaries: {} calibers ({} rifle, {} pistol, {} shotgun, {} cannon), {} bullet types",
        calibers.len(),
        count(AmmunitionCaliberType::Rifle),
        count(AmmunitionCaliberType::Pistol),
        count(AmmunitionCaliberType::Shotgun),
        count(AmmunitionCaliberType::Cannon),
        AmmunitionTypeDictionary::standard().len()
    );
    print_caliber("7.62x51mm NATO");
    println!();

    // 5. the ammunition of an entry goes straight into the calculation
    let rifle = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    );
    let calculator = TrajectoryCalculator::default();
    let mut drops = Vec::new();
    for entry in [&legacy, &gp11] {
        let zero = calculator.calculate_zero_parameters(
            &entry.ammunition,
            None,
            &rifle,
            &rifle.zero,
            None,
            &[],
            None,
            None,
        )?;
        let mut shot =
            ShotParameters::new(DistanceUnit::Yard.new(100.0), DistanceUnit::Yard.new(600.0));
        shot.apply(&zero);
        drops.push(calculator.calculate(&entry.ammunition, &rifle, None, &shot, &[], None)?);
    }
    println!("Drop (in), zero 100 yd, sight height 1.5 in, standard atmosphere:");
    println!(" Range  .308 A-Max    GP11");
    for (a, b) in drops[0].iter().zip(&drops[1]) {
        println!(
            "{:>6}{:>12}{:>8}",
            fixed(a.distance.value_in(DistanceUnit::Yard), 0),
            fixed(a.drop.value_in(DistanceUnit::Inch), 1),
            fixed(b.drop.value_in(DistanceUnit::Inch), 1)
        );
    }
    Ok(())
}
