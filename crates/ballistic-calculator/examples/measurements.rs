//! Measurements: values that keep their unit (`gehtsoft-measurements`, the units library of
//! the engine) — create, convert, compute, compare, read and write the text form; and the JSON
//! of the data model (serde), where a measurement is its text form.
//!
//! `cargo run -p ballistic-calculator --example measurements`
//!
//! In JavaScript and C a measurement is a string such as `"100yd"`, converted by
//! `convertMeasurement` / `measurementValue` (`examples/js/node/measurements.mjs`,
//! `examples/c/measurements.c`).

use gehtsoft_measurements::{
    Angle, AngularUnit, Distance, DistanceUnit, EnergyUnit, Format, Measurement, PressureUnit,
    TemperatureUnit, Velocity, VelocityUnit, WeightUnit,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. a measurement is a value and its unit; it stays in that unit until converted
    let range = DistanceUnit::Yard.new(600.0);
    println!("range: {range}, {} m", range.value_in(DistanceUnit::Meter));
    println!("in meters: {}", range.to(DistanceUnit::Meter));

    // 2. arithmetic and comparison work across units of one kind
    let total: Distance = range + DistanceUnit::Meter.new(100.0);
    println!("600yd + 100m = {}", total.format(Format::Fixed(2)));
    println!(
        "1yd == 36in: {}",
        DistanceUnit::Yard.new(1.0) == DistanceUnit::Inch.new(36.0)
    );
    println!(
        "1 MOA < 1 mrad: {}",
        AngularUnit::MOA.new(1.0) < AngularUnit::MRad.new(1.0)
    );

    // 3. the angular units of the shooter: MOA, mrad, NATO mil, inches per 100 yards
    let click: Angle = AngularUnit::MOA.new(0.25);
    for unit in [
        AngularUnit::MRad,
        AngularUnit::Mil,
        AngularUnit::InchesPer100Yards,
    ] {
        println!("0.25 MOA = {}", click.to(unit).format(Format::Fixed(4)));
    }
    // the size an angle covers at a distance: tan(angle) · distance
    let at600 = DistanceUnit::Inch.new(click.tan() * range.value_in(DistanceUnit::Inch));
    println!("one click at 600 yd: {}", at600.format(Format::Fixed(3)));

    // 4. other kinds the calculator uses
    let velocity: Velocity = VelocityUnit::FeetPerSecond.new(2600.0);
    println!(
        "{velocity} = {}",
        velocity
            .to(VelocityUnit::MetersPerSecond)
            .format(Format::Fixed(1))
    );
    println!(
        "{} = {}",
        TemperatureUnit::Fahrenheit.new(68.0),
        TemperatureUnit::Fahrenheit
            .new(68.0)
            .to(TemperatureUnit::Celsius)
    );
    println!(
        "29.92inHg = {}",
        PressureUnit::InchesOfMercury
            .new(29.92)
            .to(PressureUnit::Hectopascal)
            .format(Format::Fixed(2))
    );
    println!(
        "175gr = {}",
        WeightUnit::Grain
            .new(175.0)
            .to(WeightUnit::Gram)
            .format(Format::Fixed(3))
    );
    println!(
        "2626ft·lb = {}",
        EnergyUnit::FootPound
            .new(2626.0)
            .to(EnergyUnit::Joule)
            .format(Format::Fixed(0))
    );

    // 5. the text form: parse and format (the form the JS and C APIs use)
    let parsed: Distance = "1,000.5yd".parse()?;
    println!("parsed {parsed:?} → {parsed}");
    println!(
        "ND (default accuracy): {}",
        parsed.format(Format::DefaultAccuracy)
    );
    println!("N2 (grouped): {}", parsed.format(Format::Number(2)));
    let angle = Measurement::<AngularUnit>::parse("1.5mrad")?;
    println!("1.5mrad is {} MOA", angle.value_in(AngularUnit::MOA));

    // 6. unit names, and errors
    let names: Vec<&str> = Measurement::<DistanceUnit>::unit_names()
        .map(|(_, n)| n)
        .take(8)
        .collect();
    println!("some distance units: {}", names.join(" "));
    match "100xyz".parse::<Distance>() {
        Ok(_) => unreachable!(),
        Err(e) => println!("error: {e}"),
    }
    match Measurement::<DistanceUnit>::parse_unit_name("kg") {
        Ok(_) => unreachable!(),
        Err(e) => println!("error: {e}"),
    }

    // 7. JSON (serde): the data model serializes with camelCase names and measurements as their
    //    text, the same JSON the JS and C APIs take
    let ammunition = ballistic_calculator::Ammunition::new(
        WeightUnit::Grain.new(175.0),
        "0.243G7".parse()?,
        VelocityUnit::FeetPerSecond.new(2600.0),
    );
    println!("JSON: {}", serde_json::to_string(&ammunition)?);
    let back: ballistic_calculator::Ammunition = serde_json::from_str(
        r#"{"weight":"11.34g","ballisticCoefficient":"0.243G7","muzzleVelocity":"792.5m/s"}"#,
    )?;
    println!(
        "from JSON: {} {} {}",
        back.weight, back.ballistic_coefficient, back.muzzle_velocity
    );
    Ok(())
}
