use std::fmt;

use gehtsoft_measurements::Angle;
use serde::{Deserialize, Serialize};

use super::element::{OrNull, line_style_text};
use super::{ReticleLineStyle, ReticlePosition};

/// A step of a [`ReticlePath`] (C# `ReticlePathElement` and its subclasses `MoveTo`, `LineTo`,
/// `Arc`).
///
/// JSON: the fields with a `type` tag — `{"type":"moveTo","position":{…}}`,
/// `{"type":"lineTo","position":{…}}`,
/// `{"type":"arc","position":{…},"radius":"1mil","clockwise":true,"majorArc":false}`.
///
/// [`Display`](fmt::Display) is the C# `ToString()`: `M(1mil:2mil)`, `L(1mil:2mil)`,
/// `A((1mil:2mil),3mil,maj,cw)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ReticlePathElement {
    /// Moves the pen to the position without drawing (C# `ReticlePathElementMoveTo`).
    MoveTo {
        /// The new position of the pen.
        position: ReticlePosition,
    },
    /// Draws a straight line to the position (C# `ReticlePathElementLineTo`).
    LineTo {
        /// The end of the line.
        position: ReticlePosition,
    },
    /// Draws a circular arc to the position (C# `ReticlePathElementArc`), like the SVG `A`
    /// command.
    Arc {
        /// The end of the arc.
        position: ReticlePosition,
        /// The radius of the arc.
        radius: Angle,
        /// Whether the arc goes clockwise (C# `ClockwiseDirection`; `clockwise` in the files).
        clockwise: bool,
        /// Whether the larger of the two possible arcs is drawn (`major-arc` in the files).
        major_arc: bool,
    },
}

impl ReticlePathElement {
    /// The end position of the step (C# `Position`, common to all the kinds).
    pub fn position(&self) -> ReticlePosition {
        match self {
            ReticlePathElement::MoveTo { position }
            | ReticlePathElement::LineTo { position }
            | ReticlePathElement::Arc { position, .. } => *position,
        }
    }
}

impl fmt::Display for ReticlePathElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReticlePathElement::MoveTo { position } => write!(f, "M{position}"),
            ReticlePathElement::LineTo { position } => write!(f, "L{position}"),
            ReticlePathElement::Arc {
                position,
                radius,
                clockwise,
                major_arc,
            } => write!(
                f,
                "A({position},{radius},{},{})",
                if *major_arc { "maj" } else { "min" },
                if *clockwise { "cw" } else { "ccw" }
            ),
        }
    }
}

/// A path: a figure made of lines and arcs (C# `ReticlePath`).
///
/// [`Display`](fmt::Display): `Path(w=10mil,c=red,f=true,ls=null,[M(1moa:2moa),L(3moa:4moa)])`
/// (the step list only when there are steps).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticlePath {
    /// Whether the path is closed and filled; `None` is not filled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
    /// The line width; `None` is the thinnest line the canvas can draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<Angle>,
    /// The line (and fill) color, an HTML color name; `None` is black.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The stroke style; `None` is solid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<ReticleLineStyle>,
    /// The steps of the path, in drawing order.
    #[serde(default)]
    pub elements: Vec<ReticlePathElement>,
}

impl ReticlePath {
    /// An empty path with the default fill, width, color and style.
    pub fn new() -> Self {
        ReticlePath::default()
    }
}

impl fmt::Display for ReticlePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Path(w={},c={},f={},ls={}",
            OrNull(&self.line_width),
            OrNull(&self.color),
            OrNull(&self.fill),
            line_style_text(self.line_style)
        )?;
        if !self.elements.is_empty() {
            f.write_str(",[")?;
            for (i, element) in self.elements.iter().enumerate() {
                if i > 0 {
                    f.write_str(",")?;
                }
                write!(f, "{element}")?;
            }
            f.write_str("]")?;
        }
        f.write_str(")")
    }
}
