use serde::{Deserialize, Serialize};

/// The style of a line stroke used to draw a reticle element (C# `ReticleLineStyle`).
///
/// Applies to lines, rectangles, circles and paths. JSON: `"solid"`, `"dashed"`, `"dotted"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReticleLineStyle {
    /// A continuous, solid line; the default when no style is specified.
    #[default]
    #[serde(rename = "solid")]
    Solid,
    /// A line drawn as a sequence of dashes.
    #[serde(rename = "dashed")]
    Dashed,
    /// A line drawn as a sequence of dots.
    #[serde(rename = "dotted")]
    Dotted,
}

/// Where the text position is relative to the text (C# `TextAnchor`).
///
/// JSON: `"left"`, `"right"`, `"center"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TextAnchor {
    /// The text position is at the left of the text; the default.
    #[default]
    #[serde(rename = "left")]
    Left,
    /// The text position is at the right of the text.
    #[serde(rename = "right")]
    Right,
    /// The text is centered around the text position.
    #[serde(rename = "center")]
    Center,
}
