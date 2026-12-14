use std::fmt;

use gehtsoft_measurements::Angle;
use serde::{Deserialize, Serialize};

use super::{ReticleLineStyle, ReticlePath, ReticlePosition, TextAnchor};

impl ReticleLineStyle {
    /// The C# enumeration name (`Solid`, `Dashed`, `Dotted`), used by the `.reticle` files and
    /// by the [`Display`](fmt::Display) of the elements.
    pub(crate) const fn csharp_name(self) -> &'static str {
        match self {
            ReticleLineStyle::Solid => "Solid",
            ReticleLineStyle::Dashed => "Dashed",
            ReticleLineStyle::Dotted => "Dotted",
        }
    }

    /// The values in the C# declaration order (their C# numeric values are the indices).
    pub(crate) const ALL: [ReticleLineStyle; 3] = [
        ReticleLineStyle::Solid,
        ReticleLineStyle::Dashed,
        ReticleLineStyle::Dotted,
    ];
}

impl TextAnchor {
    /// The C# enumeration name (`Left`, `Right`, `Center`), used by the `.reticle` files and by
    /// the [`Display`](fmt::Display) of [`ReticleText`].
    pub(crate) const fn csharp_name(self) -> &'static str {
        match self {
            TextAnchor::Left => "Left",
            TextAnchor::Right => "Right",
            TextAnchor::Center => "Center",
        }
    }

    /// The values in the C# declaration order (their C# numeric values are the indices).
    pub(crate) const ALL: [TextAnchor; 3] =
        [TextAnchor::Left, TextAnchor::Right, TextAnchor::Center];
}

/// The C# text of an optional value in `ToString()`: the value or `null`.
pub(super) struct OrNull<'a, T>(pub(super) &'a Option<T>);

impl<T: fmt::Display> fmt::Display for OrNull<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(value) => fmt::Display::fmt(value, f),
            None => f.write_str("null"),
        }
    }
}

/// The C# text of an optional line style: its C# name or `null`.
pub(super) fn line_style_text(style: Option<ReticleLineStyle>) -> &'static str {
    style.map_or("null", ReticleLineStyle::csharp_name)
}

/// A straight line (C# `ReticleLine`).
///
/// [`Display`](fmt::Display): `Line(s=(1mil:2mil),e=(3mil:4mil),w=0.01mil,c=black,ls=null)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticleLine {
    /// The start of the line.
    pub start: ReticlePosition,
    /// The end of the line.
    pub end: ReticlePosition,
    /// The line width; `None` is the thinnest line the canvas can draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<Angle>,
    /// The line color, an HTML color name; `None` is black. (`line-color` in the files.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The stroke style; `None` is solid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<ReticleLineStyle>,
}

impl ReticleLine {
    /// A line with the default width, color and style.
    pub fn new(start: ReticlePosition, end: ReticlePosition) -> Self {
        ReticleLine {
            start,
            end,
            line_width: None,
            color: None,
            line_style: None,
        }
    }
}

impl fmt::Display for ReticleLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Line(s={},e={},w={},c={},ls={})",
            self.start,
            self.end,
            OrNull(&self.line_width),
            OrNull(&self.color),
            line_style_text(self.line_style)
        )
    }
}

/// A circle (C# `ReticleCircle`).
///
/// [`Display`](fmt::Display):
/// `Circle(p=(1mil:2mil),r=1mil,w=0.01mil,c=black,f=true,ls=null)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticleCircle {
    /// The center of the circle.
    pub center: ReticlePosition,
    /// The radius of the circle.
    pub radius: Angle,
    /// Whether the circle is filled; `None` is not filled.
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
}

impl ReticleCircle {
    /// A circle with the default fill, width, color and style.
    pub fn new(center: ReticlePosition, radius: Angle) -> Self {
        ReticleCircle {
            center,
            radius,
            fill: None,
            line_width: None,
            color: None,
            line_style: None,
        }
    }
}

impl fmt::Display for ReticleCircle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Circle(p={},r={},w={},c={},f={},ls={})",
            self.center,
            self.radius,
            OrNull(&self.line_width),
            OrNull(&self.color),
            OrNull(&self.fill),
            line_style_text(self.line_style)
        )
    }
}

/// A rectangle (C# `ReticleRectangle`).
///
/// [`Display`](fmt::Display):
/// `Rectangle(p=(1mil:2mil),s=(3mil:4mil),w=0.01mil,c=black,f=false,ls=null)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticleRectangle {
    /// The top-left corner (C# `TopLeft`; `position` in the files).
    pub top_left: ReticlePosition,
    /// The width (`x`) and the height (`y`).
    pub size: ReticlePosition,
    /// Whether the rectangle is filled; `None` is not filled.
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
}

impl ReticleRectangle {
    /// A rectangle with the default fill, width, color and style.
    pub fn new(top_left: ReticlePosition, size: ReticlePosition) -> Self {
        ReticleRectangle {
            top_left,
            size,
            fill: None,
            line_width: None,
            color: None,
            line_style: None,
        }
    }
}

impl fmt::Display for ReticleRectangle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Rectangle(p={},s={},w={},c={},f={},ls={})",
            self.top_left,
            self.size,
            OrNull(&self.line_width),
            OrNull(&self.color),
            OrNull(&self.fill),
            line_style_text(self.line_style)
        )
    }
}

/// A text label (C# `ReticleText`).
///
/// [`Display`](fmt::Display): `Text(p=(1mil:2mil),h=1mil,t=123,c=black,a=default)`.
///
/// Equality compares the anchor too; the C# `Equals` ignores it (its hash code does not), which
/// is not kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticleText {
    /// The position of the text; which point of the text it is depends on the anchor, and
    /// vertically it is the bottom of the text.
    pub position: ReticlePosition,
    /// The height of the text.
    pub text_height: Angle,
    /// The text.
    pub text: String,
    /// Where the position is relative to the text; `None` is the left side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<TextAnchor>,
    /// The text color, an HTML color name; `None` is black. (`text-color` in the files.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

impl ReticleText {
    /// A text with the default anchor and color.
    pub fn new(position: ReticlePosition, text_height: Angle, text: impl Into<String>) -> Self {
        ReticleText {
            position,
            text_height,
            text: text.into(),
            anchor: None,
            color: None,
        }
    }
}

impl fmt::Display for ReticleText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Text(p={},h={},t={},c={},a={})",
            self.position,
            self.text_height,
            self.text,
            OrNull(&self.color),
            self.anchor.map_or("default", TextAnchor::csharp_name)
        )
    }
}

/// An element of a reticle (C# `ReticleElement` and its subclasses).
///
/// JSON: the element's fields with a `type` tag, e.g.
/// `{"type":"line","start":{"x":"1mil","y":"2mil"},"end":{"x":"3mil","y":"4mil"}}`; the tags are
/// `line`, `circle`, `rectangle`, `text` and `path`.
///
/// [`Display`](fmt::Display) is the C# `ToString()` of the element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ReticleElement {
    /// A line.
    Line(ReticleLine),
    /// A circle.
    Circle(ReticleCircle),
    /// A rectangle.
    Rectangle(ReticleRectangle),
    /// A text.
    Text(ReticleText),
    /// A path.
    Path(ReticlePath),
}

impl fmt::Display for ReticleElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReticleElement::Line(e) => fmt::Display::fmt(e, f),
            ReticleElement::Circle(e) => fmt::Display::fmt(e, f),
            ReticleElement::Rectangle(e) => fmt::Display::fmt(e, f),
            ReticleElement::Text(e) => fmt::Display::fmt(e, f),
            ReticleElement::Path(e) => fmt::Display::fmt(e, f),
        }
    }
}

impl From<ReticleLine> for ReticleElement {
    fn from(value: ReticleLine) -> Self {
        ReticleElement::Line(value)
    }
}

impl From<ReticleCircle> for ReticleElement {
    fn from(value: ReticleCircle) -> Self {
        ReticleElement::Circle(value)
    }
}

impl From<ReticleRectangle> for ReticleElement {
    fn from(value: ReticleRectangle) -> Self {
        ReticleElement::Rectangle(value)
    }
}

impl From<ReticleText> for ReticleElement {
    fn from(value: ReticleText) -> Self {
        ReticleElement::Text(value)
    }
}

impl From<ReticlePath> for ReticleElement {
    fn from(value: ReticlePath) -> Self {
        ReticleElement::Path(value)
    }
}
