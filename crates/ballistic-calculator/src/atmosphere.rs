//! The atmosphere (C# `Data/Atmosphere.cs`): humid-air density, the speed of sound, the
//! barometric pressure at altitude and the density altitude.

use gehtsoft_measurements::{
    Density, DensityUnit, Distance, DistanceUnit, Measurement, Pressure, PressureUnit, Temperature,
    TemperatureUnit, Velocity, VelocityUnit,
};
use serde::{Deserialize, Serialize};

/// The air the projectile flies through. Immutable; the derived values (density, speed of sound,
/// density altitude) are computed on construction.
///
/// ```
/// use ballistic_calculator::Atmosphere;
/// use gehtsoft_measurements::{DensityUnit, DistanceUnit};
///
/// let air = Atmosphere::icao(DistanceUnit::Foot.new(5000.0), 0.0);
/// assert!((air.density_altitude().value_in(DistanceUnit::Foot) - 5000.0).abs() < 0.01);
/// ```
///
/// JSON: only the inputs are written, `{"altitude":"1234ft","pressure":"31.02inHg",
/// "temperature":"21°C","humidity":0.65}` (the pressure is the station pressure); reading builds
/// the atmosphere with [`Atmosphere::new`], so the derived values are recomputed.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "AtmosphereJson", into = "AtmosphereJson")]
pub struct Atmosphere {
    altitude: Distance,
    pressure: Pressure,
    temperature: Temperature,
    humidity: f64,
    sound_velocity: Velocity,
    density: Density,
    density_altitude: Distance,
}

/// The JSON form of [`Atmosphere`]: its inputs.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AtmosphereJson {
    altitude: Distance,
    pressure: Pressure,
    temperature: Temperature,
    humidity: f64,
}

impl From<AtmosphereJson> for Atmosphere {
    fn from(json: AtmosphereJson) -> Self {
        Atmosphere::new(
            json.altitude,
            json.pressure,
            json.temperature,
            json.humidity,
        )
    }
}

impl From<Atmosphere> for AtmosphereJson {
    fn from(atmosphere: Atmosphere) -> Self {
        AtmosphereJson {
            altitude: atmosphere.altitude,
            pressure: atmosphere.pressure,
            temperature: atmosphere.temperature,
            humidity: atmosphere.humidity,
        }
    }
}

/// The reference air density of the drag tables, 0.076474 lb/ft³ (C# `StandardDensity`). Not the
/// ICAO sea level density: see [`Atmosphere::density_altitude`].
pub const STANDARD_DENSITY: Density = Measurement::new(0.076474, DensityUnit::PoundsPerCubicFoot);

// https://www.omnicalculator.com/physics/air-density
// http://www.emd.dk/files/windpro/WindPRO_AirDensity.pdf
/// The base value of the saturated vapour pressure.
const ES0: f64 = 6.1078;
// Herman Wobus polynomial coefficients for the saturated vapour pressure
const SVP_C0: f64 = 0.99999683;
const SVP_C1: f64 = -0.90826951e-2;
const SVP_C2: f64 = 0.78736169e-4;
const SVP_C3: f64 = -0.61117958e-6;
const SVP_C4: f64 = 0.43884187e-8;
const SVP_C5: f64 = -0.29883885e-10;
const SVP_C6: f64 = 0.21874425e-12;
const DRY_AIR_K: f64 = 287.058;
const VAPOR_K: f64 = 461.495;

// https://www.mide.com/air-pressure-at-altitude-calculator
const TEMPERATURE_LAPSE: f64 = -0.0065;
const GAS_CONSTANT: f64 = 8.31432;
const G_CONSTANT: f64 = 9.80665;
const AIR_MOLAR_MASS: f64 = 0.0289644;

/// The sea level temperature of the standard atmosphere, the base `icao` starts from.
const STANDARD_SEA_LEVEL_TEMPERATURE: f64 = 288.15;

/// The 100% saturated vapour pressure at `t` °C (hPa).
fn saturated_vapour_pressure(t: f64) -> f64 {
    let pt = SVP_C0
        + t * (SVP_C1 + t * (SVP_C2 + t * (SVP_C3 + t * (SVP_C4 + t * (SVP_C5 + t * SVP_C6)))));
    ES0 / pt.powf(8.0)
}

/// The air density (kg/m³) at `temperature` K, `pressure` Pa and relative `humidity` (0…1).
fn calculate_density(temperature: f64, pressure: f64, humidity: f64) -> f64 {
    let t = temperature - 273.15;
    let tk = temperature;

    let vapor_saturation = saturated_vapour_pressure(t) * 100.0;
    let actual_vapour_pressure = vapor_saturation * humidity;
    let dry_pressure = pressure - actual_vapour_pressure;

    dry_pressure / (DRY_AIR_K * tk) + actual_vapour_pressure / (VAPOR_K * tk)
}

/// The speed of sound (m/s) at `temperature` K.
// https://www.grc.nasa.gov/www/BGH/isentrop.html
fn calculate_sound_velocity(temperature: f64) -> f64 {
    331.3 * (temperature / 273.15).sqrt()
}

/// The pressure at `altitude` m, from `base_pressure` (any unit; the result is in the same) and
/// `base_temperature` K at `base_altitude` m — the barometric formula.
fn calculate_pressure(
    base_pressure: f64,
    base_temperature: f64,
    base_altitude: f64,
    altitude: f64,
) -> f64 {
    const EXPONENT: f64 = -G_CONSTANT * AIR_MOLAR_MASS / (GAS_CONSTANT * TEMPERATURE_LAPSE);
    base_pressure
        * (1.0 + TEMPERATURE_LAPSE / base_temperature * (altitude - base_altitude)).powf(EXPONENT)
}

/// The temperature (K) at `altitude` m, from `base_temperature` K at `base_altitude` m.
fn calculate_temperature(base_temperature: f64, base_altitude: f64, altitude: f64) -> f64 {
    base_temperature + TEMPERATURE_LAPSE * (altitude - base_altitude)
}

/// The altitude (m) of the standard atmosphere with the given `density` (kg/m³); negative for air
/// denser than the standard sea level air.
// https://en.wikipedia.org/wiki/Density_altitude
fn calculate_density_altitude(density: f64) -> f64 {
    // In the standard atmosphere the density follows the barometric law one power of the
    // temperature lower than the pressure (density = pressure / temperature):
    //   density(h) = density(0) * (1 + LAPSE * h / T0) ^ exponent
    // so inverting it turns a density ratio into an altitude.
    const EXPONENT: f64 = -G_CONSTANT * AIR_MOLAR_MASS / (GAS_CONSTANT * TEMPERATURE_LAPSE) - 1.0;
    // deliberately NOT STANDARD_DENSITY: that is the drag normalization constant inherited with
    // the engine, and it differs from this model's own sea level density by a hair (~1.9 ft of
    // density altitude); the inverse is exact only against the forward model's constants
    let standard_sea_level_density = calculate_density(
        STANDARD_SEA_LEVEL_TEMPERATURE,
        Measurement::<PressureUnit>::convert(
            29.92,
            PressureUnit::InchesOfMercury,
            PressureUnit::Pascal,
        ),
        0.0,
    );
    let ratio = density / standard_sea_level_density;
    STANDARD_SEA_LEVEL_TEMPERATURE / TEMPERATURE_LAPSE * (ratio.powf(1.0 / EXPONENT) - 1.0)
}

impl Default for Atmosphere {
    /// Sea level, 29.95 inHg (not 29.92), 15 °C, 78 % relative humidity (C# `new Atmosphere()`).
    fn default() -> Self {
        Atmosphere::new(
            DistanceUnit::Meter.new(0.0),
            PressureUnit::InchesOfMercury.new(29.95),
            TemperatureUnit::Celsius.new(15.0),
            0.78,
        )
    }
}

impl Atmosphere {
    /// An atmosphere with the **station** pressure (the pressure measured at `altitude`).
    /// `humidity` is the relative humidity as a fraction 0…1, **not** percent.
    pub fn new(
        altitude: Distance,
        pressure: Pressure,
        temperature: Temperature,
        humidity: f64,
    ) -> Self {
        Self::build(altitude, pressure, false, temperature, humidity)
    }

    /// An atmosphere with the pressure **reduced to sea level** (as weather reports give it); the
    /// station pressure at `altitude` is derived by the barometric formula when `altitude` is
    /// above zero. `humidity` is a fraction 0…1.
    pub fn with_sea_level_pressure(
        altitude: Distance,
        sea_level_pressure: Pressure,
        temperature: Temperature,
        humidity: f64,
    ) -> Self {
        Self::build(altitude, sea_level_pressure, true, temperature, humidity)
    }

    /// The ICAO standard atmosphere at `altitude` (29.92 inHg and 59 °F at sea level, lapse
    /// 6.5 K/km); `humidity` is a fraction 0…1 (C# `CreateICAOAtmosphere`).
    pub fn icao(altitude: Distance, humidity: f64) -> Self {
        let altitude_m = altitude.value_in(DistanceUnit::Meter);
        let pressure = Measurement::<PressureUnit>::convert(
            29.92,
            PressureUnit::InchesOfMercury,
            PressureUnit::Pascal,
        );
        let temperature = Measurement::<TemperatureUnit>::convert(
            59.0,
            TemperatureUnit::Fahrenheit,
            TemperatureUnit::Kelvin,
        );
        // the base altitude of the standard atmosphere is the sea level
        Self::build(
            altitude,
            PressureUnit::Pascal.new(calculate_pressure(pressure, temperature, 0.0, altitude_m)),
            false,
            TemperatureUnit::Kelvin.new(calculate_temperature(temperature, 0.0, altitude_m)),
            humidity,
        )
    }

    /// C# `Atmosphere(altitude, pressure, pressureAtSeaLevel, temperature, humidity)`.
    fn build(
        altitude: Distance,
        pressure: Pressure,
        pressure_at_sea_level: bool,
        temperature: Temperature,
        humidity: f64,
    ) -> Self {
        let pressure = if !pressure_at_sea_level || altitude.value() <= 0.0 {
            pressure
        } else {
            PressureUnit::Bar.new(calculate_pressure(
                pressure.value_in(PressureUnit::Bar),
                temperature.value_in(TemperatureUnit::Kelvin),
                0.0,
                altitude.value_in(DistanceUnit::Meter),
            ))
        };

        // the resolved (station) pressure, not the argument: that is what at_altitude uses too
        let density = calculate_density(
            temperature.value_in(TemperatureUnit::Kelvin),
            pressure.value_in(PressureUnit::Pascal),
            humidity,
        );
        Atmosphere {
            altitude,
            pressure,
            temperature,
            humidity,
            density: DensityUnit::KilogramPerCubicMeter.new(density),
            sound_velocity: VelocityUnit::MetersPerSecond.new(calculate_sound_velocity(
                temperature.value_in(TemperatureUnit::Kelvin),
            )),
            density_altitude: DistanceUnit::Meter.new(calculate_density_altitude(density)),
        }
    }

    /// The altitude above sea level.
    pub fn altitude(&self) -> Distance {
        self.altitude
    }

    /// The station pressure (at [`altitude`](Self::altitude)).
    pub fn pressure(&self) -> Pressure {
        self.pressure
    }

    /// The temperature.
    pub fn temperature(&self) -> Temperature {
        self.temperature
    }

    /// The relative humidity, a fraction 0…1.
    pub fn humidity(&self) -> f64 {
        self.humidity
    }

    /// The speed of sound (Mach 1) in this air.
    pub fn sound_velocity(&self) -> Velocity {
        self.sound_velocity
    }

    /// The air density (humid air).
    pub fn density(&self) -> Density {
        self.density
    }

    /// The altitude of the standard atmosphere with the same air density — one number that
    /// summarizes the air's effect on the drag; negative in air denser than standard sea level
    /// air. Its baseline is the ICAO sea level density (29.92 inHg, 288.15 K), not
    /// [`STANDARD_DENSITY`]; the two differ by ~0.005 % (~1.9 ft), on purpose.
    pub fn density_altitude(&self) -> Distance {
        self.density_altitude
    }

    /// The density factor (density relative to [`STANDARD_DENSITY`]) and the speed of sound at
    /// another `altitude`, following the lapse rate and the barometric formula from this
    /// atmosphere (C# `AtAltitude`, used along the trajectory).
    pub fn at_altitude(&self, altitude: Distance) -> (f64, Velocity) {
        let a = altitude.value_in(DistanceUnit::Meter);
        let t = calculate_temperature(
            self.temperature.value_in(TemperatureUnit::Kelvin),
            self.altitude.value_in(DistanceUnit::Meter),
            a,
        );
        let p = calculate_pressure(
            self.pressure.value_in(PressureUnit::Pascal),
            self.temperature.value_in(TemperatureUnit::Kelvin),
            self.altitude.value_in(DistanceUnit::Meter),
            a,
        );
        let d = calculate_density(t, p, self.humidity);
        let density_factor = d / STANDARD_DENSITY.value_in(DensityUnit::KilogramPerCubicMeter);
        (
            density_factor,
            VelocityUnit::MetersPerSecond.new(calculate_sound_velocity(t)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_own_altitude_matches_the_atmosphere() {
        let air = Atmosphere::default();
        let (factor, mach) = air.at_altitude(air.altitude());
        let density = air.density().value_in(DensityUnit::KilogramPerCubicMeter);
        let standard = STANDARD_DENSITY.value_in(DensityUnit::KilogramPerCubicMeter);
        assert!((factor - density / standard).abs() < 1e-12);
        assert_eq!(mach.value(), air.sound_velocity().value());
        // thinner and colder higher up
        let (high, high_mach) = air.at_altitude(DistanceUnit::Meter.new(1000.0));
        assert!(high < factor && high_mach.value() < mach.value());
    }
}
