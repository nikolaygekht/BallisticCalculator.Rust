//! The errors of the facade: a stable machine-readable `code` plus a message.
//!
//! The pure layer (conversions, calculations) returns [`FacadeError`], which is plain Rust and
//! testable natively; only the `#[wasm_bindgen]` shell turns it into a thrown JS `Error` with a
//! `code` property ([`FacadeError::into_js`]).

#[cfg(feature = "js")]
use wasm_bindgen::JsValue;

/// The argument is not an object of the declared shape (a missing property, a wrong type, a
/// bad enum value).
pub const INVALID_INPUT: &str = "INVALID_INPUT";
/// A measurement string cannot be parsed as a measurement of the required kind.
pub const INVALID_MEASUREMENT: &str = "INVALID_MEASUREMENT";
/// A unit name is not a unit of the required kind.
pub const UNKNOWN_UNIT: &str = "UNKNOWN_UNIT";
/// A result could not be converted to a JS value (a bug, not an input problem).
pub const INTERNAL: &str = "INTERNAL";

/// An error of the facade, thrown in JS as an `Error` with `code` and `message`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacadeError {
    /// The stable code, e.g. `INVALID_MEASUREMENT` (see the module constants and
    /// [`engine_code`]).
    pub code: &'static str,
    /// The human-readable message.
    pub message: String,
}

impl FacadeError {
    /// An error with a code and a message.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        FacadeError {
            code,
            message: message.into(),
        }
    }

    /// `INVALID_INPUT` with the message.
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::new(INVALID_INPUT, message)
    }

    /// The error of a measurements operation, the message prefixed with the field it concerns
    /// (e.g. `rifle.zero.distance`).
    pub fn measurement(error: gehtsoft_measurements::Error, field: &str) -> Self {
        use gehtsoft_measurements::Error;
        let code = match &error {
            Error::InvalidMeasurement(_) => INVALID_MEASUREMENT,
            Error::UnknownUnit(_) => UNKNOWN_UNIT,
            Error::InvalidFormat(_) => "INVALID_FORMAT",
            _ => "ERROR",
        };
        Self::new(code, format!("{field}: {error}"))
    }

    /// An engine error, the message prefixed with the field it concerns.
    pub fn engine_at(error: ballistic_calculator::Error, field: &str) -> Self {
        Self::new(engine_code(&error), format!("{field}: {error}"))
    }

    /// The thrown JS value: an `Error` with the message and a `code` property.
    #[cfg(feature = "js")]
    pub fn into_js(self) -> JsValue {
        let error = js_sys::Error::new(&self.message);
        // setting a property on a fresh Error object cannot fail
        let _ = js_sys::Reflect::set(
            &error,
            &JsValue::from_str("code"),
            &JsValue::from_str(self.code),
        );
        error.into()
    }
}

impl From<ballistic_calculator::Error> for FacadeError {
    fn from(error: ballistic_calculator::Error) -> Self {
        Self::new(engine_code(&error), error.to_string())
    }
}

#[cfg(feature = "js")]
impl From<FacadeError> for JsValue {
    fn from(error: FacadeError) -> Self {
        error.into_js()
    }
}

/// The stable code of an engine error: one per `ballistic_calculator::Error` variant.
pub fn engine_code(error: &ballistic_calculator::Error) -> &'static str {
    use ballistic_calculator::Error;
    match error {
        Error::InvalidBallisticCoefficient(_) => "INVALID_BALLISTIC_COEFFICIENT",
        Error::UnknownDragTable(_) => "UNKNOWN_DRAG_TABLE",
        Error::CustomDragTableRequired => "CUSTOM_DRAG_TABLE_REQUIRED",
        Error::InvalidDragTable(_) => "INVALID_DRAG_TABLE",
        Error::InvalidDrgFile(_) => "INVALID_DRG_FILE",
        Error::InvalidArgument(_) => "INVALID_ARGUMENT",
        Error::UnusableBallisticCoefficient => "UNUSABLE_BALLISTIC_COEFFICIENT",
        Error::TrajectoryCannotBeCalculated(_) => "TRAJECTORY_CANNOT_BE_CALCULATED",
        Error::ZeroRangeCannotBeReached(_) => "ZERO_RANGE_CANNOT_BE_REACHED",
        Error::NoSolution(_) => "NO_SOLUTION",
        Error::InvalidXml(_) => "INVALID_XML",
        Error::InvalidData(_) => "INVALID_DATA",
        Error::UnknownTurretMark(_) => "UNKNOWN_TURRET_MARK",
        Error::InvalidTurretScale(_) => "INVALID_TURRET_SCALE",
        // the enum is non-exhaustive: a variant added later gets a code here
        _ => "ERROR",
    }
}

/// The error of a failed `to_rust()` of an argument: `INVALID_INPUT`.
pub fn from_serde(error: impl std::fmt::Display) -> FacadeError {
    FacadeError::invalid_input(error.to_string())
}

/// The error of a failed `into_ts()` of a result: `INTERNAL`.
#[cfg(feature = "js")]
pub fn internal(error: impl std::fmt::Display) -> JsValue {
    FacadeError::new(INTERNAL, error.to_string()).into_js()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ballistic_calculator::Error;

    #[test]
    fn every_engine_variant_has_its_own_code() {
        let errors = [
            Error::InvalidBallisticCoefficient("x".into()),
            Error::UnknownDragTable("x".into()),
            Error::CustomDragTableRequired,
            Error::InvalidDragTable("x"),
            Error::InvalidDrgFile("x".into()),
            Error::InvalidArgument("x"),
            Error::UnusableBallisticCoefficient,
            Error::TrajectoryCannotBeCalculated("x"),
            Error::ZeroRangeCannotBeReached("x"),
            Error::NoSolution("x"),
            Error::InvalidXml("x".into()),
            Error::InvalidData("x".into()),
            Error::UnknownTurretMark("x".into()),
            Error::InvalidTurretScale("x".into()),
        ];
        let mut codes: Vec<&str> = errors.iter().map(engine_code).collect();
        assert!(codes.iter().all(|c| *c != "ERROR"));
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), errors.len());
    }

    #[test]
    fn measurement_errors_name_the_field() {
        let e = FacadeError::measurement(
            gehtsoft_measurements::Error::InvalidMeasurement("1xx".into()),
            "rifle.zero.distance",
        );
        assert_eq!(e.code, INVALID_MEASUREMENT);
        assert!(e.message.starts_with("rifle.zero.distance: "));
        assert!(e.message.contains("1xx"));
    }
}
