//! [`BcStatus`]: the result of every C function.

use std::ffi::CStr;

/// The result of a C function: `BC_STATUS_OK` (0), or the error code. The codes are those of
/// the JS facade (`Error.code`); `bc_status_code` gives the code as text (`"INVALID_INPUT"`).
/// The numbers are stable: new codes are added, existing ones never change.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BcStatus {
    /// Success.
    Ok = 0,
    /// An argument is not of the declared shape: a null pointer, text that is not UTF-8, JSON
    /// that is not valid or not the expected object (a missing property, a wrong type, a bad
    /// enum value).
    InvalidInput = 1,
    /// A measurement string cannot be parsed as a measurement of the required kind.
    InvalidMeasurement = 2,
    /// A unit name is not a unit of the required kind.
    UnknownUnit = 3,
    /// A format specification is not valid.
    InvalidFormat = 4,
    /// A ballistic coefficient string is not valid.
    InvalidBallisticCoefficient = 5,
    /// The drag table name is unknown.
    UnknownDragTable = 6,
    /// A `GC` ballistic coefficient needs a custom drag table, and none was given.
    CustomDragTableRequired = 7,
    /// A drag table is not valid (fewer than 2 points, Mach not strictly ascending).
    InvalidDragTable = 8,
    /// The text of a `.drg` file cannot be read.
    InvalidDrgFile = 9,
    /// An argument is unusable (e.g. a form factor without the bullet diameter, a non-positive
    /// output step).
    InvalidArgument = 10,
    /// The ballistic coefficient is not a positive finite number.
    UnusableBallisticCoefficient = 11,
    /// The parameters cannot be integrated (a step does not move the projectile downrange, or
    /// its velocity is no longer finite).
    TrajectoryCannotBeCalculated = 12,
    /// The rifle cannot be zeroed at the zero distance.
    ZeroRangeCannotBeReached = 13,
    /// The input is valid but has no answer (e.g. a trajectory that never enters or never
    /// leaves the point-blank corridor).
    NoSolution = 14,
    /// The text of an XML file (ammunition, reticle) cannot be read.
    InvalidXml = 15,
    /// A data text (the built-in caliber list) has an invalid line.
    InvalidData = 16,
    /// A turret scale has no mark with the name asked for.
    UnknownTurretMark = 17,
    /// A turret scale cannot answer: it has no marks, or its zero mark is not one of its
    /// marks.
    InvalidTurretScale = 18,
    /// Another error (a code of a later version of the engine).
    Error = 98,
    /// A bug in the library: a result could not be produced (a panic is caught and reported
    /// as this code).
    Internal = 99,
}

/// Every status, in the order of the numbers (not an associated constant: cbindgen would put it
/// into the header).
const ALL: [BcStatus; 21] = [
    BcStatus::Ok,
    BcStatus::InvalidInput,
    BcStatus::InvalidMeasurement,
    BcStatus::UnknownUnit,
    BcStatus::InvalidFormat,
    BcStatus::InvalidBallisticCoefficient,
    BcStatus::UnknownDragTable,
    BcStatus::CustomDragTableRequired,
    BcStatus::InvalidDragTable,
    BcStatus::InvalidDrgFile,
    BcStatus::InvalidArgument,
    BcStatus::UnusableBallisticCoefficient,
    BcStatus::TrajectoryCannotBeCalculated,
    BcStatus::ZeroRangeCannotBeReached,
    BcStatus::NoSolution,
    BcStatus::InvalidXml,
    BcStatus::InvalidData,
    BcStatus::UnknownTurretMark,
    BcStatus::InvalidTurretScale,
    BcStatus::Error,
    BcStatus::Internal,
];

impl BcStatus {
    /// The code as text: `"OK"`, or the `code` of the JS facade's errors.
    pub fn code(self) -> &'static CStr {
        match self {
            BcStatus::Ok => c"OK",
            BcStatus::InvalidInput => c"INVALID_INPUT",
            BcStatus::InvalidMeasurement => c"INVALID_MEASUREMENT",
            BcStatus::UnknownUnit => c"UNKNOWN_UNIT",
            BcStatus::InvalidFormat => c"INVALID_FORMAT",
            BcStatus::InvalidBallisticCoefficient => c"INVALID_BALLISTIC_COEFFICIENT",
            BcStatus::UnknownDragTable => c"UNKNOWN_DRAG_TABLE",
            BcStatus::CustomDragTableRequired => c"CUSTOM_DRAG_TABLE_REQUIRED",
            BcStatus::InvalidDragTable => c"INVALID_DRAG_TABLE",
            BcStatus::InvalidDrgFile => c"INVALID_DRG_FILE",
            BcStatus::InvalidArgument => c"INVALID_ARGUMENT",
            BcStatus::UnusableBallisticCoefficient => c"UNUSABLE_BALLISTIC_COEFFICIENT",
            BcStatus::TrajectoryCannotBeCalculated => c"TRAJECTORY_CANNOT_BE_CALCULATED",
            BcStatus::ZeroRangeCannotBeReached => c"ZERO_RANGE_CANNOT_BE_REACHED",
            BcStatus::NoSolution => c"NO_SOLUTION",
            BcStatus::InvalidXml => c"INVALID_XML",
            BcStatus::InvalidData => c"INVALID_DATA",
            BcStatus::UnknownTurretMark => c"UNKNOWN_TURRET_MARK",
            BcStatus::InvalidTurretScale => c"INVALID_TURRET_SCALE",
            BcStatus::Error => c"ERROR",
            BcStatus::Internal => c"INTERNAL",
        }
    }

    /// The status of a facade error code; an unknown code is [`BcStatus::Error`].
    pub fn from_code(code: &str) -> BcStatus {
        ALL.into_iter()
            .find(|s| *s != BcStatus::Ok && s.code().to_bytes() == code.as_bytes())
            .unwrap_or(BcStatus::Error)
    }

    /// The status of a number; `None` for a number that is not a status.
    pub fn from_number(number: i32) -> Option<BcStatus> {
        ALL.into_iter().find(|s| *s as i32 == number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ballistic_calculator_wasm::error::{self, engine_code};

    /// Every code the JS facade produces has its own status.
    #[test]
    fn every_facade_code_has_a_status() {
        use ballistic_calculator::Error;
        let engine = [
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
        let codes = engine.iter().map(engine_code).chain([
            error::INVALID_INPUT,
            error::INVALID_MEASUREMENT,
            error::UNKNOWN_UNIT,
            error::INTERNAL,
            "INVALID_FORMAT",
            "ERROR",
        ]);
        for code in codes {
            let status = BcStatus::from_code(code);
            assert_eq!(status.code().to_str().unwrap(), code);
            assert!(status != BcStatus::Error || code == "ERROR", "{code}");
        }
    }

    #[test]
    fn numbers_round_trip() {
        for status in ALL {
            assert_eq!(BcStatus::from_number(status as i32), Some(status));
        }
        assert_eq!(BcStatus::from_number(19), None);
        assert_eq!(
            BcStatus::from_code("OK"),
            BcStatus::Error,
            "OK is not an error code"
        );
    }
}
