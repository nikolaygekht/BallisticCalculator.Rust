//! The reticle → canvas coordinate translator (C# `CoordinateTranslator`).

use gehtsoft_measurements::{AngularUnit, Measurement};

/// Translates reticle coordinates (angular, `y` up, origin at the reticle zero) into canvas
/// coordinates (`y` down, origin at the top-left corner) (C# `CoordinateTranslator`, internal
/// there).
///
/// The arithmetic is in `f32`, as in C#; angular values are taken in mils.
///
/// ```
/// use ballistic_calculator::reticle::draw::CoordinateTranslator;
///
/// // a 5 × 5 reticle with the zero in its center, drawn on a 10 × 10 canvas
/// let translator = CoordinateTranslator::new(5.0, 5.0, 2.5, 2.5, 10.0, 10.0);
/// assert_eq!(translator.transform(0.0, 0.0), (5.0, 5.0));
/// assert_eq!(translator.transform(-2.5, 2.5), (0.0, 0.0));
/// assert_eq!(translator.transform_length(1.0), 2.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoordinateTranslator {
    scale_x: f32,
    scale_y: f32,
    zero_x: f32,
    zero_y: f32,
}

impl CoordinateTranslator {
    /// Creates a translator from the source size and zero (the offset of the zero from the
    /// top-left corner of the source) and the destination size.
    pub fn new(
        source_width: f32,
        source_height: f32,
        source_zero_x: f32,
        source_zero_y: f32,
        destination_width: f32,
        destination_height: f32,
    ) -> Self {
        CoordinateTranslator {
            scale_x: destination_width / source_width,
            scale_y: destination_height / source_height,
            zero_x: source_zero_x,
            zero_y: source_zero_y,
        }
    }

    /// [`new`](Self::new) with an angular source size and zero (the reticle `size` and `zero`),
    /// converted to mils.
    pub fn from_angular(
        source_width: Measurement<AngularUnit>,
        source_height: Measurement<AngularUnit>,
        source_zero_x: Measurement<AngularUnit>,
        source_zero_y: Measurement<AngularUnit>,
        destination_width: f32,
        destination_height: f32,
    ) -> Self {
        Self::new(
            mil(source_width),
            mil(source_height),
            mil(source_zero_x),
            mil(source_zero_y),
            destination_width,
            destination_height,
        )
    }

    /// Translates a source point into destination coordinates `(x, y)` (C# `Transform`).
    pub fn transform(&self, sx: f32, sy: f32) -> (f32, f32) {
        let x = (sx + self.zero_x) * self.scale_x;
        let y = (self.zero_y - sy) * self.scale_y;
        (x, y)
    }

    /// [`transform`](Self::transform) of an angular point, converted to mils.
    pub fn transform_angular(
        &self,
        sx: Measurement<AngularUnit>,
        sy: Measurement<AngularUnit>,
    ) -> (f32, f32) {
        self.transform(mil(sx), mil(sy))
    }

    /// Translates a length (a line width, a radius, a text height) using the horizontal scale
    /// (C# `TransformL`).
    pub fn transform_length(&self, x: f32) -> f32 {
        x * self.scale_x
    }

    /// [`transform_length`](Self::transform_length) of an optional angular length, converted to
    /// mils; `None` (an unspecified line width) is `1` (C# `TransformL(Measurement?)`).
    pub fn transform_length_angular(&self, x: Option<Measurement<AngularUnit>>) -> f32 {
        match x {
            None => 1.0,
            Some(x) => self.transform_length(mil(x)),
        }
    }
}

/// C# `(float)x.In(AngularUnit.Mil)`.
fn mil(x: Measurement<AngularUnit>) -> f32 {
    x.value_in(AngularUnit::Mil) as f32
}
