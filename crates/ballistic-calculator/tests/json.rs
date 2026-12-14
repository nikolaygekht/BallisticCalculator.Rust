//! JSON (serde) of the data model: ports of the C# `AtmosphereTest.SaveAndRestore` and
//! `BallisticCoefficientTest.Serialize`, the shape of every type (camelCase names, `None`
//! omitted), and round trips (JSON → value → JSON is stable, values come back bit for bit),
//! including a whole calculated trajectory (plain numbers too, with `serde_json`'s
//! `float_roundtrip`: see `close`).

use ballistic_calculator::time::{format_timespan, parse_timespan, ticks_to_time, time_to_ticks};
use ballistic_calculator::*;
use gehtsoft_measurements::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Writes `value`, reads it back and writes it again: both texts must be the same.
#[track_caller]
fn round_trip<T: Serialize + DeserializeOwned>(value: &T) -> (String, T) {
    let json = serde_json::to_string(value).unwrap();
    let back: T =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("{json} does not read back: {e}"));
    assert_eq!(serde_json::to_string(&back).unwrap(), json);
    (json, back)
}

/// The same value (bit for bit) and the same unit.
#[track_caller]
fn same<U: Unit>(actual: Measurement<U>, expected: Measurement<U>) {
    assert_eq!(
        (actual.value().to_bits(), actual.unit()),
        (expected.value().to_bits(), expected.unit()),
        "{actual:?} vs {expected:?}"
    );
}

#[track_caller]
fn same_opt<U: Unit>(actual: Option<Measurement<U>>, expected: Option<Measurement<U>>) {
    match (actual, expected) {
        (Some(a), Some(e)) => same(a, e),
        (None, None) => {}
        _ => panic!("{actual:?} vs {expected:?}"),
    }
}

#[track_caller]
fn same_atmosphere(actual: &Atmosphere, expected: &Atmosphere) {
    same(actual.altitude(), expected.altitude());
    same(actual.pressure(), expected.pressure());
    same(actual.temperature(), expected.temperature());
    assert_eq!(actual.humidity().to_bits(), expected.humidity().to_bits());
    same(actual.density(), expected.density());
    same(actual.sound_velocity(), expected.sound_velocity());
    same(actual.density_altitude(), expected.density_altitude());
}

/// C# `AtmosphereTest.SaveAndRestore` (the C# atmosphere is built with the station pressure,
/// `pressureAtSeaLevel: false`).
#[test]
fn atmosphere_save_and_restore() {
    let atmo1 = Atmosphere::new(
        DistanceUnit::Foot.new(1234.0),
        PressureUnit::InchesOfMercury.new(31.02),
        TemperatureUnit::Celsius.new(21.0),
        0.65,
    );
    let (json, atmo2) = round_trip(&atmo1);
    assert_eq!(
        json,
        r#"{"altitude":"1234ft","pressure":"31.02inHg","temperature":"21°C","humidity":0.65}"#
    );
    same_atmosphere(&atmo2, &atmo1);
}

/// The other constructors store their computed station pressure and temperature; reading
/// those back through `Atmosphere::new` gives the same air.
#[test]
fn atmospheres_of_every_constructor_round_trip() {
    for atmosphere in [
        Atmosphere::default(),
        Atmosphere::icao(DistanceUnit::Foot.new(5000.0), 0.3),
        Atmosphere::with_sea_level_pressure(
            DistanceUnit::Meter.new(1500.0),
            PressureUnit::InchesOfMercury.new(29.92),
            TemperatureUnit::Fahrenheit.new(40.0),
            0.5,
        ),
    ] {
        let (_, back) = round_trip(&atmosphere);
        same_atmosphere(&back, &atmosphere);
    }
}

#[test]
fn atmosphere_requires_every_input() {
    for json in [
        r#"{"altitude":"0m","pressure":"1bar","temperature":"15°C"}"#,
        r#"{"altitude":"0m","pressure":"1bar","humidity":0.5}"#,
        r#"{"altitude":"0m","pressure":"1m","temperature":"15°C","humidity":0.5}"#,
        r#""0m""#,
    ] {
        assert!(
            serde_json::from_str::<Atmosphere>(json).is_err(),
            "{json} was accepted"
        );
    }
}

/// C# `BallisticCoefficientTest.Serialize`.
#[test]
fn ballistic_coefficient_serialize() {
    for (value_type, text) in [
        (
            BallisticCoefficientValueType::Coefficient,
            r#""1.2345678G7""#,
        ),
        (
            BallisticCoefficientValueType::FormFactor,
            r#""F1.2345678G7""#,
        ),
    ] {
        let bc1 = BallisticCoefficient::with_type(1.2345678, DragTableId::G7, value_type);
        let (json, bc2) = round_trip(&bc1);
        assert_eq!(json, text);
        assert_eq!(bc2.value_type, value_type);
        assert_eq!(bc2.value.to_bits(), 1.2345678_f64.to_bits());
        assert_eq!(bc2.table, DragTableId::G7);
    }
    let (json, _) = round_trip(&BallisticCoefficient::form_factor(1.0, DragTableId::GC));
    assert_eq!(json, r#""F1GC""#);
    for json in [r#""abc""#, r#""0.5g7""#, "0.5", "null", r#"{"value":0.5}"#] {
        assert!(
            serde_json::from_str::<BallisticCoefficient>(json).is_err(),
            "{json} was accepted"
        );
    }
}

#[test]
fn enums_are_strings() {
    for id in DragTableId::ALL {
        let (json, back) = round_trip(&id);
        assert_eq!(json, format!("\"{}\"", id.name()));
        assert_eq!(back, id);
    }
    assert!(serde_json::from_str::<DragTableId>(r#""g7""#).is_err());
    assert!(serde_json::from_str::<DragTableId>("7").is_err());

    let cases = [
        (TwistDirection::Left, r#""left""#),
        (TwistDirection::Right, r#""right""#),
    ];
    for (value, text) in cases {
        assert_eq!(round_trip(&value), (text.to_owned(), value));
    }
    assert!(serde_json::from_str::<TwistDirection>(r#""Left""#).is_err());

    let cases = [
        (IntegrationMethod::Euler, r#""euler""#),
        (IntegrationMethod::MidpointRK2, r#""midpointRK2""#),
    ];
    for (value, text) in cases {
        assert_eq!(round_trip(&value), (text.to_owned(), value));
    }

    let cases = [
        (
            BallisticCoefficientValueType::Coefficient,
            r#""coefficient""#,
        ),
        (BallisticCoefficientValueType::FormFactor, r#""formFactor""#),
    ];
    for (value, text) in cases {
        assert_eq!(round_trip(&value), (text.to_owned(), value));
    }
}

#[test]
fn drag_table_point() {
    let point = DragTablePoint::new(0.95, 0.4105);
    let (json, back) = round_trip(&point);
    assert_eq!(json, r#"{"mach":0.95,"dragCoefficient":0.4105}"#);
    assert_eq!(back, point);
}

fn ammunition() -> Ammunition {
    Ammunition::with_dimensions(
        WeightUnit::Grain.new(220.0),
        BallisticCoefficient::new(0.325, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
        DistanceUnit::Inch.new(0.308),
        DistanceUnit::Inch.new(1.63),
    )
}

#[track_caller]
fn same_ammunition(actual: &Ammunition, expected: &Ammunition) {
    same(actual.weight, expected.weight);
    assert_eq!(
        actual.ballistic_coefficient.to_string(),
        expected.ballistic_coefficient.to_string()
    );
    same(actual.muzzle_velocity, expected.muzzle_velocity);
    same_opt(actual.bullet_diameter, expected.bullet_diameter);
    same_opt(actual.bullet_length, expected.bullet_length);
}

#[test]
fn ammunition_shape() {
    let full = ammunition();
    let (json, back) = round_trip(&full);
    assert_eq!(
        json,
        r#"{"weight":"220gr","ballisticCoefficient":"0.325G7","muzzleVelocity":"2600ft/s","bulletDiameter":"0.308in","bulletLength":"1.63in"}"#
    );
    same_ammunition(&back, &full);
    assert_eq!(back, full);

    let bare = Ammunition::new(
        WeightUnit::Gram.new(10.0),
        BallisticCoefficient::form_factor(0.95, DragTableId::G1),
        VelocityUnit::MetersPerSecond.new(800.0),
    );
    let (json, back) = round_trip(&bare);
    assert_eq!(
        json,
        r#"{"weight":"10g","ballisticCoefficient":"F0.95G1","muzzleVelocity":"800m/s"}"#
    );
    same_ammunition(&back, &bare);

    // the custom table file name (C# `CustomTableFileName`), last
    let with_table = Ammunition {
        custom_table_file_name: Some("x.drg".to_owned()),
        ..bare.clone()
    };
    let (json, back) = round_trip(&with_table);
    assert_eq!(
        json,
        r#"{"weight":"10g","ballisticCoefficient":"F0.95G1","muzzleVelocity":"800m/s","customTableFileName":"x.drg"}"#
    );
    assert_eq!(back, with_table);

    // null reads as None too; a required property may not be missing
    let back: Ammunition = serde_json::from_str(
        r#"{"weight":"10g","ballisticCoefficient":"F0.95G1","muzzleVelocity":"800m/s","bulletDiameter":null}"#,
    )
    .unwrap();
    same_ammunition(&back, &bare);
    assert!(
        serde_json::from_str::<Ammunition>(r#"{"weight":"10g","muzzleVelocity":"800m/s"}"#)
            .is_err()
    );
    // a measurement of the wrong kind is rejected
    assert!(
        serde_json::from_str::<Ammunition>(
            r#"{"weight":"10m","ballisticCoefficient":"0.5G1","muzzleVelocity":"800m/s"}"#
        )
        .is_err()
    );
}

#[test]
fn ammunition_library_entry_shape() {
    let entry = AmmunitionLibraryEntry {
        ammunition: ammunition(),
        name: "Sierra 220gr HPBT".to_owned(),
        source: Some("box".to_owned()),
        caliber: Some(".308 Winchester".to_owned()),
        ammunition_type: Some("HPBT".to_owned()),
        barrel_length: Some(DistanceUnit::Inch.new(24.0)),
    };
    let (json, back) = round_trip(&entry);
    assert_eq!(
        json,
        r#"{"ammunition":{"weight":"220gr","ballisticCoefficient":"0.325G7","muzzleVelocity":"2600ft/s","bulletDiameter":"0.308in","bulletLength":"1.63in"},"name":"Sierra 220gr HPBT","source":"box","caliber":".308 Winchester","ammunitionType":"HPBT","barrelLength":"24in"}"#
    );
    assert_eq!(back, entry);
    same_opt(back.barrel_length, entry.barrel_length);

    let minimal = AmmunitionLibraryEntry {
        source: None,
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
        ..entry
    };
    let (json, back) = round_trip(&minimal);
    assert!(json.ends_with(r#","name":"Sierra 220gr HPBT"}"#), "{json}");
    assert_eq!(back, minimal);
}

#[test]
fn sight_rifling_wind_shapes() {
    let sight = Sight {
        sight_height: DistanceUnit::Inch.new(1.5),
        vertical_click: Some(AngularUnit::MOA.new(0.25)),
        horizontal_click: Some(AngularUnit::Mil.new(0.1)),
    };
    let (json, back) = round_trip(&sight);
    assert_eq!(
        json,
        r#"{"sightHeight":"1.5in","verticalClick":"0.25moa","horizontalClick":"0.1mil"}"#
    );
    assert_eq!(back, sight);
    let (json, _) = round_trip(&Sight::new(DistanceUnit::Millimeter.new(40.0)));
    assert_eq!(json, r#"{"sightHeight":"40mm"}"#);

    let rifling = Rifling::new(DistanceUnit::Inch.new(10.0), TwistDirection::Left);
    let (json, back) = round_trip(&rifling);
    assert_eq!(json, r#"{"riflingStep":"10in","direction":"left"}"#);
    assert_eq!(back, rifling);

    let wind = Wind::up_to(
        VelocityUnit::MilesPerHour.new(10.0),
        AngularUnit::Degree.new(90.0),
        DistanceUnit::Yard.new(500.0),
    );
    let (json, back) = round_trip(&wind);
    assert_eq!(
        json,
        r#"{"velocity":"10mi/h","direction":"90°","maximumRange":"500yd"}"#
    );
    assert_eq!(back, wind);
    let winds = vec![
        wind.clone(),
        Wind::new(
            VelocityUnit::MetersPerSecond.new(3.0),
            AngularUnit::Degree.new(-90.0),
        ),
    ];
    let (json, back) = round_trip(&winds);
    assert!(
        json.ends_with(r#"{"velocity":"3m/s","direction":"-90°"}]"#),
        "{json}"
    );
    assert_eq!(back, winds);
}

#[test]
fn rifle_shape() {
    let mut zero = ZeroingParameters::new(DistanceUnit::Yard.new(100.0));
    zero.ammunition = Some(ammunition());
    zero.atmosphere = Some(Atmosphere::icao(DistanceUnit::Foot.new(1000.0), 0.5));
    zero.vertical_offset = Some(DistanceUnit::Inch.new(1.0));
    zero.horizontal_offset = Some(DistanceUnit::Inch.new(-0.5));
    let rifle = Rifle::with_rifling(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        zero,
        Rifling::new(DistanceUnit::Inch.new(7.0), TwistDirection::Right),
    );
    let (json, back) = round_trip(&rifle);
    assert!(
        json.starts_with(
            r#"{"sight":{"sightHeight":"1.5in"},"zero":{"distance":"100yd","ammunition":{"weight":"220gr","#
        ),
        "{json}"
    );
    assert!(
        json.contains(r#","atmosphere":{"altitude":"1000ft","pressure":""#),
        "{json}"
    );
    assert!(
        json.ends_with(
            r#","humidity":0.5},"verticalOffset":"1in","horizontalOffset":"-0.5in"},"rifling":{"riflingStep":"7in","direction":"right"}}"#
        ),
        "{json}"
    );
    assert_eq!(back.sight, rifle.sight);
    assert_eq!(back.rifling, rifle.rifling);
    same(back.zero.distance, rifle.zero.distance);
    same_ammunition(
        back.zero.ammunition.as_ref().unwrap(),
        rifle.zero.ammunition.as_ref().unwrap(),
    );
    same_atmosphere(
        back.zero.atmosphere.as_ref().unwrap(),
        rifle.zero.atmosphere.as_ref().unwrap(),
    );
    same_opt(back.zero.vertical_offset, rifle.zero.vertical_offset);
    same_opt(back.zero.horizontal_offset, rifle.zero.horizontal_offset);

    let minimal = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Meter.new(100.0)),
    );
    let (json, back) = round_trip(&minimal);
    assert_eq!(
        json,
        r#"{"sight":{"sightHeight":"1.5in"},"zero":{"distance":"100m"}}"#
    );
    assert!(back.rifling.is_none());
    assert!(back.zero.ammunition.is_none() && back.zero.atmosphere.is_none());
}

#[test]
fn shot_parameters_and_zero_shapes() {
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    let (json, back) = round_trip(&shot);
    assert_eq!(
        json,
        r#"{"step":"100yd","maximumDistance":"1000yd","zeroDropAdjustment":"0rad"}"#
    );
    assert_eq!(back, shot);

    let zero = ZeroCalculatedParameters {
        zero_drop_adjustment: AngularUnit::MOA.new(2.5),
        zero_windage_adjustment: Some(AngularUnit::MOA.new(-0.25)),
    };
    let (json, back) = round_trip(&zero);
    assert_eq!(
        json,
        r#"{"zeroDropAdjustment":"2.5moa","zeroWindageAdjustment":"-0.25moa"}"#
    );
    assert_eq!(back, zero);
    let (json, _) = round_trip(&ZeroCalculatedParameters {
        zero_windage_adjustment: None,
        ..zero
    });
    assert_eq!(json, r#"{"zeroDropAdjustment":"2.5moa"}"#);

    shot.apply(&zero);
    shot.shot_drop_adjustment = Some(AngularUnit::Mil.new(1.0));
    shot.shot_windage_adjustment = Some(AngularUnit::Mil.new(-0.2));
    shot.cant_angle = Some(AngularUnit::Degree.new(5.0));
    shot.shot_angle = Some(AngularUnit::Degree.new(-10.0));
    shot.barrel_azimuth = Some(AngularUnit::Degree.new(270.0));
    shot.latitude = Some(AngularUnit::Degree.new(45.0));
    let (json, back) = round_trip(&shot);
    assert_eq!(
        json,
        r#"{"step":"100yd","maximumDistance":"1000yd","zeroDropAdjustment":"2.5moa","zeroWindageAdjustment":"-0.25moa","shotDropAdjustment":"1mil","shotWindageAdjustment":"-0.2mil","cantAngle":"5°","shotAngle":"-10°","barrelAzimuth":"270°","latitude":"45°"}"#
    );
    assert_eq!(back, shot);
}

/// The `lib.rs` example: a .300 Win Mag-like load to 1000 yd with a 10 mph crosswind.
fn trajectory() -> Vec<TrajectoryPoint> {
    let ammunition = ammunition();
    let rifle = Rifle::with_rifling(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
        Rifling::new(DistanceUnit::Inch.new(7.0), TwistDirection::Right),
    );
    let atmosphere = Atmosphere::default();
    let calculator = TrajectoryCalculator::default();
    let mut shot =
        ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(1000.0));
    let zero = calculator
        .calculate_zero_parameters(
            &ammunition,
            Some(&atmosphere),
            &rifle,
            &rifle.zero,
            None,
            &[],
            None,
            None,
        )
        .unwrap();
    shot.apply(&zero);
    let wind = [Wind::new(
        VelocityUnit::MilesPerHour.new(10.0),
        AngularUnit::Degree.new(90.0),
    )];
    calculator
        .calculate(&ammunition, &rifle, Some(&atmosphere), &shot, &wind, None)
        .unwrap()
}

/// Plain JSON numbers (`mach`, `gyroscopicStability`) come back bit for bit: the tests use
/// `serde_json` with its `float_roundtrip` feature (the default parser of `serde_json` is not
/// correctly rounded and may be one ulp off — a note for callers reading this JSON with it).
#[track_caller]
fn close(actual: f64, expected: f64) {
    assert_eq!(
        actual.to_bits(),
        expected.to_bits(),
        "{actual:e} vs {expected:e}"
    );
}

#[track_caller]
fn same_point(actual: &TrajectoryPoint, expected: &TrajectoryPoint) {
    same(actual.time, expected.time);
    same(actual.distance, expected.distance);
    same(actual.distance_flat, expected.distance_flat);
    same(actual.velocity, expected.velocity);
    close(actual.mach, expected.mach);
    same(actual.drop, expected.drop);
    same(actual.drop_flat, expected.drop_flat);
    same(actual.windage, expected.windage);
    same(actual.energy, expected.energy);
    same(
        actual.line_of_sight_elevation,
        expected.line_of_sight_elevation,
    );
    same(
        actual.line_of_departure_elevation,
        expected.line_of_departure_elevation,
    );
    same(actual.drop_adjustment, expected.drop_adjustment);
    same(actual.windage_adjustment, expected.windage_adjustment);
    same(actual.optimal_game_weight, expected.optimal_game_weight);
    match (actual.gyroscopic_stability, expected.gyroscopic_stability) {
        (Some(a), Some(e)) => close(a, e),
        (a, e) => assert_eq!(a, e),
    }
}

#[test]
fn a_trajectory_round_trips() {
    let points = trajectory();
    assert_eq!(points.len(), 21);
    let json = serde_json::to_string(&points).unwrap();
    let back: Vec<TrajectoryPoint> = serde_json::from_str(&json).unwrap();
    assert_eq!(back.len(), points.len());
    for (actual, expected) in back.iter().zip(&points) {
        same_point(actual, expected);
    }
    // the writer is exact: the plain numbers it writes, read by the correctly rounded std
    // parser, are the original values bit for bit (the tolerance is serde_json's reader only)
    for point in &points {
        for x in [Some(point.mach), point.gyroscopic_stability]
            .into_iter()
            .flatten()
        {
            let text = serde_json::to_string(&x).unwrap();
            assert_eq!(
                text.parse::<f64>().unwrap().to_bits(),
                x.to_bits(),
                "{text}"
            );
        }
    }
    // the second generation is read back as (nearly) the same values
    let json2 = serde_json::to_string(&back).unwrap();
    let back2: Vec<TrajectoryPoint> = serde_json::from_str(&json2).unwrap();
    for (actual, expected) in back2.iter().zip(&back) {
        same_point(actual, expected);
    }

    // the muzzle row: zero time, no fraction
    assert!(
        json.starts_with(r#"[{"time":"00:00:00","distance":"0m","#),
        "{json}"
    );
    let row = serde_json::to_string(&points[10]).unwrap();
    println!("{row}");
    let mut position = 0;
    for key in [
        "time",
        "distance",
        "distanceFlat",
        "velocity",
        "mach",
        "drop",
        "dropFlat",
        "windage",
        "energy",
        "lineOfSightElevation",
        "lineOfDepartureElevation",
        "dropAdjustment",
        "windageAdjustment",
        "optimalGameWeight",
        "gyroscopicStability",
    ] {
        let found = row[position..]
            .find(&format!("\"{key}\":"))
            .unwrap_or_else(|| panic!("{key} is missing or out of order in {row}"));
        position += found + 1;
    }
    // the time is "00:00:00.fffffff", the whole ticks of the calculation
    let value: serde_json::Value = serde_json::from_str(&row).unwrap();
    let time = value["time"].as_str().unwrap();
    assert!(time.starts_with("00:00:00.") && time.len() == 16, "{time}");
    assert_eq!(
        ticks_to_time(parse_timespan(time).unwrap())
            .value()
            .to_bits(),
        points[10].time.value_in(TimeUnit::Second).to_bits()
    );

    // without the rifling there is no gyroscopic stability, and the property is omitted
    let mut point = points[10].clone();
    point.gyroscopic_stability = None;
    let row = serde_json::to_string(&point).unwrap();
    assert!(row.ends_with(r#"lb"}"#), "{row}");
}

#[test]
fn trajectory_time_forms() {
    let point = trajectory()[4].clone();
    let mut value = serde_json::to_value(&point).unwrap();

    // a number of milliseconds (the C# BXml form), converted as .NET TimeSpan.FromMilliseconds
    value["time"] = serde_json::json!(1234.56789);
    let back: TrajectoryPoint = serde_json::from_value(value.clone()).unwrap();
    same(back.time, TimeUnit::Second.new(12_345_678.0 / 1e7));
    value["time"] = serde_json::json!(1500);
    let back: TrajectoryPoint = serde_json::from_value(value.clone()).unwrap();
    same(back.time, TimeUnit::Second.new(1.5));
    assert_eq!(
        serde_json::to_value(&back).unwrap()["time"],
        "00:00:01.5000000"
    );

    // fewer fraction digits and a day
    value["time"] = serde_json::json!("1.00:00:00.25");
    let back: TrajectoryPoint = serde_json::from_value(value.clone()).unwrap();
    same(back.time, TimeUnit::Second.new(86_400.25));

    for bad in [
        serde_json::json!("00:00:00.12345678"),
        serde_json::json!("1:00"),
        serde_json::json!(null),
        serde_json::json!(true),
        serde_json::json!(1e300),
    ] {
        value["time"] = bad.clone();
        assert!(
            serde_json::from_value::<TrajectoryPoint>(value.clone()).is_err(),
            "{bad} was accepted"
        );
    }

    // a time that is not a TimeSpan cannot be written
    let mut point = point;
    point.time = TimeUnit::Second.new(f64::NAN);
    assert!(serde_json::to_string(&point).is_err());
    // a time in another unit is written in whole ticks
    point.time = TimeUnit::Millisecond.new(2.5);
    assert_eq!(
        serde_json::to_value(&point).unwrap()["time"],
        "00:00:00.0025000"
    );
}

/// Every time step value of the .NET probe (`TimeSpan.FromSeconds(x).TotalSeconds`) survives
/// the text form bit for bit.
#[test]
fn golden_timespans_survive_the_text() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/data/golden/timespan.tsv"
    );
    let text = std::fs::read_to_string(path).expect("golden file");
    let bits = |hex: &str| f64::from_bits(u64::from_str_radix(hex, 16).expect("hex"));
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let fields: Vec<&str> = line.split('\t').collect();
        let seconds = bits(fields[2]);
        let time = TimeUnit::Second.new(seconds);
        let ticks = time_to_ticks(time).expect("in range");
        let text = format_timespan(ticks);
        let back = ticks_to_time(parse_timespan(&text).expect(&text));
        assert_eq!(
            back.value().to_bits(),
            seconds.to_bits(),
            "{seconds:e} → {text}"
        );
        count += 1;
    }
    assert!(count > 4000, "{count} values");
}
