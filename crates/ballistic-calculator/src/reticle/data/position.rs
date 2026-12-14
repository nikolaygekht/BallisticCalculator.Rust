use std::fmt;

use gehtsoft_measurements::{Angle, AngularUnit, Measurement};
use serde::{Deserialize, Serialize};

/// A point (or a size) of a reticle in angular coordinates (C# `ReticlePosition`).
///
/// X grows to the right of the zero point, Y grows upwards. JSON: `{"x":"1mil","y":"-2mil"}`.
///
/// Equality is the measurement equality (in the base unit, within the C# tolerance), so
/// `(1mrad:0mrad)` equals `(0.001rad:0rad)`. [`Display`](fmt::Display) is the C# `ToString()`:
/// `(1.2345mil:6.789mil)`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReticlePosition {
    /// The horizontal coordinate; positive is to the right of the zero point.
    pub x: Angle,
    /// The vertical coordinate; positive is above the zero point.
    pub y: Angle,
}

impl ReticlePosition {
    /// A position from two measurements.
    pub const fn new(x: Angle, y: Angle) -> Self {
        ReticlePosition { x, y }
    }

    /// A position from two values in one unit (the C# `ReticlePosition(x, y, unit)`).
    pub const fn from_values(x: f64, y: f64, unit: AngularUnit) -> Self {
        ReticlePosition {
            x: Measurement::new(x, unit),
            y: Measurement::new(y, unit),
        }
    }
}

impl fmt::Display for ReticlePosition {
    /// `(x:y)`, the measurements in their full-precision text form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}:{})", self.x, self.y)
    }
}
