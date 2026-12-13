//! Port of the C# `AtmosphereTest` (the JSON round trip comes with serde in phase 5).

use ballistic_calculator::Atmosphere;
use gehtsoft_measurements::{
    DensityUnit, DistanceUnit, Measurement, PressureUnit, TemperatureUnit, VelocityUnit,
};

#[track_caller]
fn approx(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} ± {tolerance}, got {actual}"
    );
}

/// C# `new Atmosphere(0 ft, pressure, true, temperature, humidity)`.
fn at_sea_level(
    temperature: f64,
    temperature_unit: TemperatureUnit,
    pressure: f64,
    pressure_unit: PressureUnit,
    humidity: f64,
) -> Atmosphere {
    Atmosphere::with_sea_level_pressure(
        DistanceUnit::Foot.new(0.0),
        pressure_unit.new(pressure),
        temperature_unit.new(temperature),
        humidity,
    )
}

#[test]
fn density() {
    use PressureUnit::InchesOfMercury as InHg;
    use TemperatureUnit::Fahrenheit as F;
    for (t, p, h, expected) in [
        (59.0, 29.95, 0.0, 1.2261),
        (59.0, 29.95, 0.78, 1.2201),
        (75.0, 31.07, 0.78, 1.2237),
        (10.0, 28.0, 0.3, 1.2656),
    ] {
        let air = at_sea_level(t, F, p, InHg, h);
        approx(
            air.density().value_in(DensityUnit::KilogramPerCubicMeter),
            expected,
            1e-4,
        );
    }
}

#[test]
fn sound_velocity() {
    let cases = [
        (
            32.0,
            TemperatureUnit::Fahrenheit,
            1086.0,
            VelocityUnit::FeetPerSecond,
        ),
        (
            59.0,
            TemperatureUnit::Fahrenheit,
            1225.0,
            VelocityUnit::KilometersPerHour,
        ),
        (
            0.0,
            TemperatureUnit::Celsius,
            331.0,
            VelocityUnit::MetersPerSecond,
        ),
    ];
    for (t, t_unit, expected, unit) in cases {
        let air = at_sea_level(t, t_unit, 29.95, PressureUnit::InchesOfMercury, 0.0);
        approx(air.sound_velocity().value_in(unit), expected, 1.0);
    }
}

#[test]
fn shift_pressure() {
    for (t, p, altitude, expected) in [
        (15.0, 101325.0, 1000.0, 89874.57),
        (25.0, 101325.0, 200.0, 99024.40),
    ] {
        let air = Atmosphere::with_sea_level_pressure(
            DistanceUnit::Meter.new(altitude),
            PressureUnit::Pascal.new(p),
            TemperatureUnit::Celsius.new(t),
            0.0,
        );
        approx(air.pressure().value_in(PressureUnit::Pascal), expected, 0.1);
    }
}

#[test]
fn icao() {
    let air = Atmosphere::icao(DistanceUnit::Meter.new(1000.0), 0.0);
    approx(air.pressure().value_in(PressureUnit::Pascal), 89870.0, 1.0);
    approx(
        air.temperature().value_in(TemperatureUnit::Celsius),
        8.5,
        0.1,
    );
}

/// In the standard atmosphere the density altitude is the true altitude.
#[test]
fn density_altitude_of_standard_atmosphere_is_its_own_altitude() {
    for feet in [0.0, 1000.0, 5000.0, 10000.0] {
        let air = Atmosphere::icao(DistanceUnit::Foot.new(feet), 0.0);
        approx(
            air.density_altitude().value_in(DistanceUnit::Foot),
            feet,
            0.01,
        );
    }
}

/// Published tables put a hot (30 °C) dry sea level day at about 1725 ft of density altitude.
#[test]
fn density_altitude_matches_a_published_value() {
    let air = Atmosphere::new(
        Measurement::zero(),
        PressureUnit::InchesOfMercury.new(29.92),
        TemperatureUnit::Celsius.new(30.0),
        0.0,
    );
    approx(
        air.density_altitude().value_in(DistanceUnit::Foot),
        1725.0,
        40.0,
    );
}

#[test]
fn density_altitude_is_negative_in_dense_air() {
    let air = Atmosphere::new(
        Measurement::zero(),
        PressureUnit::InchesOfMercury.new(31.0),
        TemperatureUnit::Fahrenheit.new(0.0),
        0.0,
    );
    assert!(air.density_altitude().value() < 0.0);
}

/// Heat and humidity both thin the air (water vapour is lighter than air).
#[test]
fn density_altitude_rises_with_heat_and_humidity() {
    let altitude = DistanceUnit::Foot.new(5000.0);
    let standard = Atmosphere::icao(altitude, 0.0);
    let hot = Atmosphere::new(
        altitude,
        standard.pressure(),
        TemperatureUnit::Fahrenheit.new(90.0),
        0.0,
    );
    let hot_and_humid = Atmosphere::new(
        altitude,
        standard.pressure(),
        TemperatureUnit::Fahrenheit.new(90.0),
        0.9,
    );
    let ft = |a: &Atmosphere| a.density_altitude().value_in(DistanceUnit::Foot);
    approx(ft(&standard), 5000.0, 0.01);
    assert!(ft(&hot) > ft(&standard));
    assert!(ft(&hot_and_humid) > ft(&hot));
}

/// The density belongs to the station pressure: supplying the sea level pressure must give the
/// same density as supplying the resolved station pressure directly.
#[test]
fn density_uses_the_station_pressure_not_the_sea_level_one() {
    let altitude = DistanceUnit::Foot.new(5000.0);
    let temperature = TemperatureUnit::Fahrenheit.new(41.0);
    let sea_level = PressureUnit::InchesOfMercury.new(29.92);
    let from_sea_level = Atmosphere::with_sea_level_pressure(altitude, sea_level, temperature, 0.5);
    let from_station = Atmosphere::new(altitude, from_sea_level.pressure(), temperature, 0.5);

    assert!(
        from_sea_level
            .pressure()
            .value_in(PressureUnit::InchesOfMercury)
            < sea_level.value_in(PressureUnit::InchesOfMercury)
    );
    approx(
        from_sea_level
            .density()
            .value_in(DensityUnit::KilogramPerCubicMeter),
        from_station
            .density()
            .value_in(DensityUnit::KilogramPerCubicMeter),
        1e-9,
    );
    approx(
        from_sea_level
            .density_altitude()
            .value_in(DistanceUnit::Foot),
        from_station.density_altitude().value_in(DistanceUnit::Foot),
        1e-6,
    );
}

#[test]
fn default_atmosphere() {
    let air = Atmosphere::default();
    assert_eq!(air.pressure(), PressureUnit::InchesOfMercury.new(29.95));
    assert_eq!(air.temperature(), TemperatureUnit::Celsius.new(15.0));
    assert_eq!(air.humidity(), 0.78);
    assert_eq!(air.altitude().value(), 0.0);
}
