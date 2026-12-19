//! Measurement strings: parsing the inputs (with the field name in the error), formatting the
//! outputs, and the kind-agnostic helpers `convertMeasurement` / `measurementValue`.

use gehtsoft_measurements::{
    AccelerationUnit, AngularUnit, AreaDensityUnit, AreaUnit, DensityUnit, DistanceUnit,
    EnergyUnit, ForceUnit, GasConsumptionUnit, Measurement, MomentumUnit, PowerUnit, PressureUnit,
    RotationalSpeedUnit, SolidAngularUnit, TemperatureUnit, TimeUnit, TorqueUnit, Unit,
    VelocityUnit, VolumeUnit, WeightUnit,
};
#[cfg(feature = "js")]
use wasm_bindgen::prelude::*;

use crate::error::{FacadeError, INVALID_MEASUREMENT, UNKNOWN_UNIT};

/// Parses a measurement of kind `U`; the error names `field`.
pub fn parse<U: Unit>(text: &str, field: &str) -> Result<Measurement<U>, FacadeError> {
    Measurement::<U>::parse(text).map_err(|e| FacadeError::measurement(e, field))
}

/// Parses an optional measurement of kind `U`; the error names `field`.
pub fn parse_opt<U: Unit>(
    text: Option<&str>,
    field: &str,
) -> Result<Option<Measurement<U>>, FacadeError> {
    text.map(|t| parse(t, field)).transpose()
}

/// Parses an optional unit name of kind `U`; the error names `field`.
pub fn unit_opt<U: Unit>(name: Option<&str>, field: &str) -> Result<Option<U>, FacadeError> {
    name.map(|n| {
        Measurement::<U>::parse_unit_name(n).map_err(|e| FacadeError::measurement(e, field))
    })
    .transpose()
}

/// The text form of a measurement (full precision), converted to `unit` when given.
pub fn text<U: Unit>(measurement: Measurement<U>, unit: Option<U>) -> String {
    match unit {
        Some(unit) => measurement.to(unit).to_string(),
        None => measurement.to_string(),
    }
}

/// The text form of an optional measurement, converted to `unit` when given.
pub fn text_opt<U: Unit>(measurement: Option<Measurement<U>>, unit: Option<U>) -> Option<String> {
    measurement.map(|m| text(m, unit))
}

/// What [`try_kind`] found for one unit kind.
enum KindMatch {
    /// The value is not a measurement of this kind.
    NotThisKind,
    /// The value is of this kind, the unit is not.
    UnitNotOfKind,
    /// Converted: the text form and the value.
    Converted(String, f64),
}

/// Tries to read `value` as a measurement of kind `U` and convert it to `unit`.
fn try_kind<U: Unit>(value: &str, unit: &str) -> KindMatch {
    let Ok(measurement) = Measurement::<U>::parse(value) else {
        return KindMatch::NotThisKind;
    };
    match Measurement::<U>::parse_unit_name(unit) {
        Ok(unit) => {
            let converted = measurement.to(unit);
            KindMatch::Converted(converted.to_string(), converted.value())
        }
        Err(_) => KindMatch::UnitNotOfKind,
    }
}

/// Converts a measurement of any kind to `unit`: the first kind (in the order of
/// [`KIND_ORDER`]) that reads `value` and has a unit named `unit` wins — unit names repeat
/// across kinds (`N` is a weight and a force, …).
pub fn convert_any(value: &str, unit: &str) -> Result<(String, f64), FacadeError> {
    let attempts = [
        try_kind::<DistanceUnit>,
        try_kind::<VelocityUnit>,
        try_kind::<AngularUnit>,
        try_kind::<WeightUnit>,
        try_kind::<EnergyUnit>,
        try_kind::<PressureUnit>,
        try_kind::<TemperatureUnit>,
        try_kind::<TimeUnit>,
        try_kind::<DensityUnit>,
        try_kind::<AccelerationUnit>,
        try_kind::<AreaUnit>,
        try_kind::<ForceUnit>,
        try_kind::<GasConsumptionUnit>,
        try_kind::<PowerUnit>,
        try_kind::<RotationalSpeedUnit>,
        try_kind::<SolidAngularUnit>,
        try_kind::<TorqueUnit>,
        try_kind::<VolumeUnit>,
        try_kind::<AreaDensityUnit>,
        try_kind::<MomentumUnit>,
    ];
    let mut known_kind = false;
    for attempt in attempts {
        match attempt(value, unit) {
            KindMatch::Converted(text, number) => return Ok((text, number)),
            KindMatch::UnitNotOfKind => known_kind = true,
            KindMatch::NotThisKind => {}
        }
    }
    Err(if known_kind {
        FacadeError::new(
            UNKNOWN_UNIT,
            format!("`{unit}` is not a unit of the kind of `{value}`"),
        )
    } else {
        FacadeError::new(
            INVALID_MEASUREMENT,
            format!("`{value}` is not a valid measurement"),
        )
    })
}

/// The order in which `convertMeasurement` / `measurementValue` try the unit kinds.
pub const KIND_ORDER: [&str; 20] = [
    "Distance",
    "Velocity",
    "Angle",
    "Weight",
    "Energy",
    "Pressure",
    "Temperature",
    "Time",
    "Density",
    "Acceleration",
    "Area",
    "Force",
    "GasConsumption",
    "Power",
    "RotationalSpeed",
    "SolidAngle",
    "Torque",
    "Volume",
    "AreaDensity",
    "Momentum",
];

/// Converts a measurement string to another unit of the same kind:
/// `convertMeasurement("100yd", "m")` → `"91.44m"`. Works for every kind of measurement;
/// since some unit names belong to several kinds (`N`, …) the kinds are tried in a fixed order
/// (distance, velocity, angle, weight, energy, pressure, temperature, time, density,
/// acceleration, area, force, gas consumption, power, rotational speed, solid angle, torque,
/// volume) and the first one that reads the value and has the unit wins.
///
/// The result has full precision: it reads back as exactly the same value.
///
/// Throws `INVALID_INPUT` (an argument is not a string), `INVALID_MEASUREMENT` (the value is
/// not a measurement) or `UNKNOWN_UNIT` (the unit is not of the value's kind).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = convertMeasurement, unchecked_return_type = "MeasurementString")]
pub fn convert_measurement(
    #[wasm_bindgen(unchecked_param_type = "MeasurementString")] value: JsValue,
    #[wasm_bindgen(unchecked_param_type = "UnitName")] unit: JsValue,
) -> Result<String, JsValue> {
    let value = string_argument(&value, "value")?;
    let unit = string_argument(&unit, "unit")?;
    Ok(convert_any(&value, &unit)?.0)
}

/// A string argument; anything else is `INVALID_INPUT`. (A `&str` parameter would leave a
/// non-string to the generated glue, which throws a bare `TypeError` or, for a number, reads
/// out of bounds.)
#[cfg(feature = "js")]
pub fn string_argument(value: &JsValue, name: &str) -> Result<String, FacadeError> {
    value
        .as_string()
        .ok_or_else(|| FacadeError::invalid_input(format!("{name}: a string is expected")))
}

/// The numeric value of a measurement string in a unit of its kind:
/// `measurementValue("100yd", "m")` → `91.44`. The kinds are tried as in `convertMeasurement`.
///
/// Throws `INVALID_INPUT` (an argument is not a string), `INVALID_MEASUREMENT` (the value is
/// not a measurement) or `UNKNOWN_UNIT` (the unit is not of the value's kind).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = measurementValue)]
pub fn measurement_value(
    #[wasm_bindgen(unchecked_param_type = "MeasurementString")] value: JsValue,
    #[wasm_bindgen(unchecked_param_type = "UnitName")] unit: JsValue,
) -> Result<f64, JsValue> {
    let value = string_argument(&value, "value")?;
    let unit = string_argument(&unit, "unit")?;
    Ok(convert_any(&value, &unit)?.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::INVALID_MEASUREMENT;

    #[test]
    fn converts_any_kind() {
        assert_eq!(
            convert_any("100yd", "m").unwrap(),
            ("91.44m".to_owned(), 91.44)
        );
        assert_eq!(convert_any("1mi", "ft").unwrap().0, "5280ft");
        assert_eq!(convert_any("36in", "yd").unwrap().0, "1yd");
        // a unit name of two kinds: the target unit picks the kind
        assert_eq!(convert_any("7000gr", "lb").unwrap().1, 1.0);
        assert!(convert_any("1N", "dyn").unwrap().1 > 99_999.0);
        assert_eq!(convert_any("2s", "ms").unwrap().0, "2000ms");
    }

    #[test]
    fn conversion_errors() {
        assert_eq!(
            convert_any("100xyz", "m").unwrap_err().code,
            INVALID_MEASUREMENT
        );
        assert_eq!(convert_any("100yd", "kg").unwrap_err().code, UNKNOWN_UNIT);
        assert_eq!(
            convert_any("100yd", "furlongs").unwrap_err().code,
            UNKNOWN_UNIT
        );
    }

    #[test]
    fn kind_order_names_every_generated_kind() {
        let generated = include_str!(concat!(env!("OUT_DIR"), "/measurements.d.ts"));
        let kinds: Vec<&str> = generated
            .lines()
            .filter_map(|l| l.strip_prefix("export type "))
            .filter_map(|l| l.split_once("String = ").map(|(k, _)| k))
            .collect();
        assert_eq!(kinds.len(), KIND_ORDER.len());
        for kind in kinds {
            assert!(KIND_ORDER.contains(&kind), "{kind}");
        }
    }
}
