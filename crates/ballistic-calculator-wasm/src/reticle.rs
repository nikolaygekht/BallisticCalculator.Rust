//! Reticles: `readReticle`, `writeReticle`, `milDotReticle`, `drawReticleSvg`; custom turret
//! scales: `turretAdjustment`, `turretSetting`.
//!
//! The JS shape of a reticle is the engine's serde shape (camelCase, every angle a measurement
//! string, the elements tagged `{"type": "line" | "circle" | "rectangle" | "text" | "path"}`,
//! the path steps `{"type": "moveTo" | "lineTo" | "arc"}`), declared here again with `Tsify` so
//! that the TypeScript types are generated and a bad measurement is reported with its property
//! path (`elements[3].start.x: …`). A unit test checks that both shapes are the same JSON.

use ballistic_calculator as bc;
use ballistic_calculator::reticle::data as rd;
use ballistic_calculator::reticle::draw::{ReticleDrawController, SvgCanvas};
use gehtsoft_measurements::{AngularUnit, DistanceUnit, Measurement};
use serde::{Deserialize, Serialize};
#[cfg(feature = "js")]
use tsify::{Ts, Tsify};
#[cfg(feature = "js")]
use wasm_bindgen::prelude::*;

use crate::error::FacadeError;
#[cfg(feature = "js")]
use crate::error::{from_serde, internal};
use crate::input::{AmmunitionInput, RiflingInput};
#[cfg(feature = "js")]
use crate::measurement::string_argument;
use crate::measurement::{parse, parse_opt};

/// `path.name`, or `name` when `path` is empty.
fn field(path: &str, name: &str) -> String {
    if path.is_empty() {
        name.to_owned()
    } else {
        format!("{path}.{name}")
    }
}

// ---------------------------------------------------------------------------------------------
// The reticle model

/// A point (or a size) of a reticle in angles (engine `ReticlePosition`): `x` grows to the
/// right of the zero point, `y` upwards.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub struct ReticlePosition {
    /// The horizontal coordinate.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub x: String,
    /// The vertical coordinate.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub y: String,
}

impl ReticlePosition {
    fn to_engine(&self, path: &str) -> Result<rd::ReticlePosition, FacadeError> {
        Ok(rd::ReticlePosition::new(
            parse(&self.x, &field(path, "x"))?,
            parse(&self.y, &field(path, "y"))?,
        ))
    }

    fn from_engine(position: &rd::ReticlePosition) -> Self {
        ReticlePosition {
            x: position.x.to_string(),
            y: position.y.to_string(),
        }
    }
}

/// The stroke style of an element; omitted = `"solid"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub enum ReticleLineStyle {
    /// A continuous line.
    #[serde(rename = "solid")]
    Solid,
    /// Dashes.
    #[serde(rename = "dashed")]
    Dashed,
    /// Dots.
    #[serde(rename = "dotted")]
    Dotted,
}

impl ReticleLineStyle {
    fn to_engine(self) -> rd::ReticleLineStyle {
        match self {
            ReticleLineStyle::Solid => rd::ReticleLineStyle::Solid,
            ReticleLineStyle::Dashed => rd::ReticleLineStyle::Dashed,
            ReticleLineStyle::Dotted => rd::ReticleLineStyle::Dotted,
        }
    }

    fn from_engine(style: rd::ReticleLineStyle) -> Self {
        match style {
            rd::ReticleLineStyle::Solid => ReticleLineStyle::Solid,
            rd::ReticleLineStyle::Dashed => ReticleLineStyle::Dashed,
            rd::ReticleLineStyle::Dotted => ReticleLineStyle::Dotted,
        }
    }
}

/// Where the position of a text is relative to the text; omitted = `"left"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub enum TextAnchor {
    /// The position is the left end of the text.
    #[serde(rename = "left")]
    Left,
    /// The position is the right end of the text.
    #[serde(rename = "right")]
    Right,
    /// The text is centered on the position.
    #[serde(rename = "center")]
    Center,
}

impl TextAnchor {
    fn to_engine(self) -> rd::TextAnchor {
        match self {
            TextAnchor::Left => rd::TextAnchor::Left,
            TextAnchor::Right => rd::TextAnchor::Right,
            TextAnchor::Center => rd::TextAnchor::Center,
        }
    }

    fn from_engine(anchor: rd::TextAnchor) -> Self {
        match anchor {
            rd::TextAnchor::Left => TextAnchor::Left,
            rd::TextAnchor::Right => TextAnchor::Right,
            rd::TextAnchor::Center => TextAnchor::Center,
        }
    }
}

/// A straight line.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReticleLine {
    /// The start.
    pub start: ReticlePosition,
    /// The end.
    pub end: ReticlePosition,
    /// The line width; omitted = the thinnest line.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<String>,
    /// The color (an SVG/HTML color); omitted = black.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The stroke style; omitted = solid.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<ReticleLineStyle>,
}

/// A circle.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReticleCircle {
    /// The center.
    pub center: ReticlePosition,
    /// The radius.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub radius: String,
    /// Whether the circle is filled; omitted = not filled.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
    /// The line width; omitted = the thinnest line.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<String>,
    /// The line and fill color; omitted = black.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The stroke style; omitted = solid.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<ReticleLineStyle>,
}

/// A rectangle.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReticleRectangle {
    /// The top-left corner.
    pub top_left: ReticlePosition,
    /// The width (`x`) and the height (`y`).
    pub size: ReticlePosition,
    /// Whether the rectangle is filled; omitted = not filled.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
    /// The line width; omitted = the thinnest line.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<String>,
    /// The line and fill color; omitted = black.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The stroke style; omitted = solid.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<ReticleLineStyle>,
}

/// A text label.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReticleText {
    /// The position: where `anchor` says horizontally, the bottom of the text vertically.
    pub position: ReticlePosition,
    /// The height of the text.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub text_height: String,
    /// The text.
    pub text: String,
    /// The anchor; omitted = left.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<TextAnchor>,
    /// The color; omitted = black.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// A step of a path.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(tag = "type")]
pub enum ReticlePathElement {
    /// Moves the pen to `position` without drawing.
    #[serde(rename = "moveTo")]
    MoveTo {
        /// The new position of the pen.
        position: ReticlePosition,
    },
    /// A straight line to `position`.
    #[serde(rename = "lineTo")]
    LineTo {
        /// The end of the line.
        position: ReticlePosition,
    },
    /// A circular arc to `position` (as the SVG `A` command).
    #[serde(rename = "arc")]
    Arc {
        /// The end of the arc.
        position: ReticlePosition,
        /// The radius.
        #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
        radius: String,
        /// Whether the arc goes clockwise.
        clockwise: bool,
        /// Whether the larger of the two possible arcs is drawn.
        #[serde(rename = "majorArc")]
        major_arc: bool,
    },
}

/// A figure made of lines and arcs.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReticlePath {
    /// Whether the path is closed and filled; omitted = not filled.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
    /// The line width; omitted = the thinnest line.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<String>,
    /// The line and fill color; omitted = black.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The stroke style; omitted = solid.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<ReticleLineStyle>,
    /// The steps, in drawing order (may be omitted in an input).
    #[serde(default)]
    pub elements: Vec<ReticlePathElement>,
}

/// An element of a reticle, tagged by `type`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(tag = "type")]
pub enum ReticleElement {
    /// A line.
    #[serde(rename = "line")]
    Line(ReticleLine),
    /// A circle.
    #[serde(rename = "circle")]
    Circle(ReticleCircle),
    /// A rectangle.
    #[serde(rename = "rectangle")]
    Rectangle(ReticleRectangle),
    /// A text.
    #[serde(rename = "text")]
    Text(ReticleText),
    /// A path.
    #[serde(rename = "path")]
    Path(ReticlePath),
}

/// A bullet drop compensator point: a mark labelled with the distance at which the trajectory
/// crosses it (see `drawReticleSvg`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReticleBulletDropCompensatorPoint {
    /// The position of the mark.
    pub position: ReticlePosition,
    /// The horizontal offset of the label from the mark (positive = to the right).
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub text_offset: String,
    /// The height of the label.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub text_height: String,
}

/// A mark of a custom turret scale (engine `TurretMark`): the label printed on the turret and
/// its adjustment angle.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub struct TurretMark {
    /// The label as printed on the turret, e.g. `"3"`.
    pub name: String,
    /// The adjustment angle, measured from the same origin for all the marks of a scale.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub angle: String,
}

/// A custom turret scale (engine `TurretScale`): labeled marks with their angles, used together
/// with the regular clicks. Adjustments are relative to the zeroing setting, the mark
/// `zeroMark`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TurretScale {
    /// The name of the scale.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The name of the mark the turret is set to when the weapon is zeroed; omitted = the
    /// angles of the marks are the adjustments as they are.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_mark: Option<String>,
    /// The marks (may be omitted in an input; always present in a result).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default)]
    pub marks: Vec<TurretMark>,
}

impl TurretScale {
    /// The engine scale; errors name `path.marks[i].angle`.
    pub fn to_engine(&self, path: &str) -> Result<bc::TurretScale, FacadeError> {
        Ok(bc::TurretScale::new(
            self.name.clone(),
            self.zero_mark.clone(),
            self.marks
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    Ok(bc::TurretMark::new(
                        m.name.clone(),
                        parse(&m.angle, &format!("{path}.marks[{i}].angle"))?,
                    ))
                })
                .collect::<Result<_, FacadeError>>()?,
        ))
    }

    /// The JS form of an engine scale.
    pub fn from_engine(scale: &bc::TurretScale) -> Self {
        TurretScale {
            name: scale.name.clone(),
            zero_mark: scale.zero_mark.clone(),
            marks: scale.marks.iter().map(TurretMark::from_engine).collect(),
        }
    }
}

impl TurretMark {
    /// The JS form of an engine mark.
    pub fn from_engine(mark: &bc::TurretMark) -> Self {
        TurretMark {
            name: mark.name.clone(),
            angle: mark.angle.to_string(),
        }
    }
}

/// A reticle (engine `ReticleDefinition`): elements in angles relative to the zero point, `x`
/// to the right, `y` upwards; optionally the scope's data (the setup it is zeroed for, its
/// click values, custom turret scales), all of them omitted when not set.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReticleDefinition {
    /// The name.
    pub name: String,
    /// The size: the width (`x`) and the height (`y`) of the field the reticle covers.
    pub size: ReticlePosition,
    /// The zero point, measured from the top-left corner (`x` to the right, `y` downwards);
    /// omitted = the center.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero: Option<ReticlePosition>,
    /// The description.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The sight height the reticle is zeroed with (informational, as the zero distance, the
    /// ammunition and the rifling: the setup the reticle, e.g. its BDC, is made for).
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sight_height: Option<String>,
    /// The distance the reticle is zeroed at.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_distance: Option<String>,
    /// The vertical offset of the zero impact from the aim point (+ up).
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_offset: Option<String>,
    /// The ammunition the reticle is zeroed with.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ammunition: Option<AmmunitionInput>,
    /// The rifling of the barrel the reticle is zeroed with.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rifling: Option<RiflingInput>,
    /// The vertical click value of the scope's turret; used instead of the sight's while the
    /// reticle is selected, and the click value of `verticalScale`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_click: Option<String>,
    /// The horizontal click value of the scope's turret.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_click: Option<String>,
    /// The custom scale of the vertical turret.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_scale: Option<TurretScale>,
    /// The custom scale of the horizontal turret.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_scale: Option<TurretScale>,
    /// The elements, in drawing order (may be omitted in an input, as in the engine's JSON).
    #[serde(default)]
    pub elements: Vec<ReticleElement>,
    /// The bullet drop compensator points (may be omitted in an input; always present in a
    /// result).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default)]
    pub bullet_drop_compensator: Vec<ReticleBulletDropCompensatorPoint>,
}

fn style_to_engine(style: Option<ReticleLineStyle>) -> Option<rd::ReticleLineStyle> {
    style.map(ReticleLineStyle::to_engine)
}

fn style_from_engine(style: Option<rd::ReticleLineStyle>) -> Option<ReticleLineStyle> {
    style.map(ReticleLineStyle::from_engine)
}

impl ReticlePathElement {
    fn to_engine(&self, path: &str) -> Result<rd::ReticlePathElement, FacadeError> {
        Ok(match self {
            ReticlePathElement::MoveTo { position } => rd::ReticlePathElement::MoveTo {
                position: position.to_engine(&field(path, "position"))?,
            },
            ReticlePathElement::LineTo { position } => rd::ReticlePathElement::LineTo {
                position: position.to_engine(&field(path, "position"))?,
            },
            ReticlePathElement::Arc {
                position,
                radius,
                clockwise,
                major_arc,
            } => rd::ReticlePathElement::Arc {
                position: position.to_engine(&field(path, "position"))?,
                radius: parse(radius, &field(path, "radius"))?,
                clockwise: *clockwise,
                major_arc: *major_arc,
            },
        })
    }

    fn from_engine(element: &rd::ReticlePathElement) -> Self {
        match element {
            rd::ReticlePathElement::MoveTo { position } => ReticlePathElement::MoveTo {
                position: ReticlePosition::from_engine(position),
            },
            rd::ReticlePathElement::LineTo { position } => ReticlePathElement::LineTo {
                position: ReticlePosition::from_engine(position),
            },
            rd::ReticlePathElement::Arc {
                position,
                radius,
                clockwise,
                major_arc,
            } => ReticlePathElement::Arc {
                position: ReticlePosition::from_engine(position),
                radius: radius.to_string(),
                clockwise: *clockwise,
                major_arc: *major_arc,
            },
        }
    }
}

impl ReticleElement {
    fn to_engine(&self, path: &str) -> Result<rd::ReticleElement, FacadeError> {
        let f = |name: &str| field(path, name);
        Ok(match self {
            ReticleElement::Line(e) => rd::ReticleElement::Line(rd::ReticleLine {
                start: e.start.to_engine(&f("start"))?,
                end: e.end.to_engine(&f("end"))?,
                line_width: parse_opt(e.line_width.as_deref(), &f("lineWidth"))?,
                color: e.color.clone(),
                line_style: style_to_engine(e.line_style),
            }),
            ReticleElement::Circle(e) => rd::ReticleElement::Circle(rd::ReticleCircle {
                center: e.center.to_engine(&f("center"))?,
                radius: parse(&e.radius, &f("radius"))?,
                fill: e.fill,
                line_width: parse_opt(e.line_width.as_deref(), &f("lineWidth"))?,
                color: e.color.clone(),
                line_style: style_to_engine(e.line_style),
            }),
            ReticleElement::Rectangle(e) => rd::ReticleElement::Rectangle(rd::ReticleRectangle {
                top_left: e.top_left.to_engine(&f("topLeft"))?,
                size: e.size.to_engine(&f("size"))?,
                fill: e.fill,
                line_width: parse_opt(e.line_width.as_deref(), &f("lineWidth"))?,
                color: e.color.clone(),
                line_style: style_to_engine(e.line_style),
            }),
            ReticleElement::Text(e) => rd::ReticleElement::Text(rd::ReticleText {
                position: e.position.to_engine(&f("position"))?,
                text_height: parse(&e.text_height, &f("textHeight"))?,
                text: e.text.clone(),
                anchor: e.anchor.map(TextAnchor::to_engine),
                color: e.color.clone(),
            }),
            ReticleElement::Path(e) => rd::ReticleElement::Path(rd::ReticlePath {
                fill: e.fill,
                line_width: parse_opt(e.line_width.as_deref(), &f("lineWidth"))?,
                color: e.color.clone(),
                line_style: style_to_engine(e.line_style),
                elements: e
                    .elements
                    .iter()
                    .enumerate()
                    .map(|(i, step)| step.to_engine(&format!("{path}.elements[{i}]")))
                    .collect::<Result<_, _>>()?,
            }),
        })
    }

    fn from_engine(element: &rd::ReticleElement) -> Self {
        match element {
            rd::ReticleElement::Line(e) => ReticleElement::Line(ReticleLine {
                start: ReticlePosition::from_engine(&e.start),
                end: ReticlePosition::from_engine(&e.end),
                line_width: e.line_width.map(|w| w.to_string()),
                color: e.color.clone(),
                line_style: style_from_engine(e.line_style),
            }),
            rd::ReticleElement::Circle(e) => ReticleElement::Circle(ReticleCircle {
                center: ReticlePosition::from_engine(&e.center),
                radius: e.radius.to_string(),
                fill: e.fill,
                line_width: e.line_width.map(|w| w.to_string()),
                color: e.color.clone(),
                line_style: style_from_engine(e.line_style),
            }),
            rd::ReticleElement::Rectangle(e) => ReticleElement::Rectangle(ReticleRectangle {
                top_left: ReticlePosition::from_engine(&e.top_left),
                size: ReticlePosition::from_engine(&e.size),
                fill: e.fill,
                line_width: e.line_width.map(|w| w.to_string()),
                color: e.color.clone(),
                line_style: style_from_engine(e.line_style),
            }),
            rd::ReticleElement::Text(e) => ReticleElement::Text(ReticleText {
                position: ReticlePosition::from_engine(&e.position),
                text_height: e.text_height.to_string(),
                text: e.text.clone(),
                anchor: e.anchor.map(TextAnchor::from_engine),
                color: e.color.clone(),
            }),
            rd::ReticleElement::Path(e) => ReticleElement::Path(ReticlePath {
                fill: e.fill,
                line_width: e.line_width.map(|w| w.to_string()),
                color: e.color.clone(),
                line_style: style_from_engine(e.line_style),
                elements: e
                    .elements
                    .iter()
                    .map(ReticlePathElement::from_engine)
                    .collect(),
            }),
        }
    }
}

impl ReticleDefinition {
    /// The engine reticle; errors name the property path (e.g. `elements[3].start.x`).
    pub fn to_engine(&self) -> Result<rd::ReticleDefinition, FacadeError> {
        Ok(rd::ReticleDefinition {
            name: self.name.clone(),
            size: self.size.to_engine("size")?,
            zero: self
                .zero
                .as_ref()
                .map(|z| z.to_engine("zero"))
                .transpose()?,
            description: self.description.clone(),
            sight_height: parse_opt(self.sight_height.as_deref(), "sightHeight")?,
            zero_distance: parse_opt(self.zero_distance.as_deref(), "zeroDistance")?,
            vertical_offset: parse_opt(self.vertical_offset.as_deref(), "verticalOffset")?,
            ammunition: self
                .ammunition
                .as_ref()
                .map(|a| a.to_engine("ammunition"))
                .transpose()?,
            rifling: self
                .rifling
                .as_ref()
                .map(|r| r.to_engine("rifling"))
                .transpose()?,
            vertical_click: parse_opt(self.vertical_click.as_deref(), "verticalClick")?,
            horizontal_click: parse_opt(self.horizontal_click.as_deref(), "horizontalClick")?,
            vertical_scale: self
                .vertical_scale
                .as_ref()
                .map(|s| s.to_engine("verticalScale"))
                .transpose()?,
            horizontal_scale: self
                .horizontal_scale
                .as_ref()
                .map(|s| s.to_engine("horizontalScale"))
                .transpose()?,
            elements: self
                .elements
                .iter()
                .enumerate()
                .map(|(i, e)| e.to_engine(&format!("elements[{i}]")))
                .collect::<Result<_, _>>()?,
            bullet_drop_compensator: self
                .bullet_drop_compensator
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let path = format!("bulletDropCompensator[{i}]");
                    Ok(rd::ReticleBulletDropCompensatorPoint::new(
                        p.position.to_engine(&field(&path, "position"))?,
                        parse(&p.text_offset, &field(&path, "textOffset"))?,
                        parse(&p.text_height, &field(&path, "textHeight"))?,
                    ))
                })
                .collect::<Result<_, FacadeError>>()?,
        })
    }

    /// The JS form of an engine reticle (full-precision measurement strings).
    pub fn from_engine(reticle: &rd::ReticleDefinition) -> Self {
        ReticleDefinition {
            name: reticle.name.clone(),
            size: ReticlePosition::from_engine(&reticle.size),
            zero: reticle.zero.as_ref().map(ReticlePosition::from_engine),
            description: reticle.description.clone(),
            sight_height: reticle.sight_height.map(|v| v.to_string()),
            zero_distance: reticle.zero_distance.map(|v| v.to_string()),
            vertical_offset: reticle.vertical_offset.map(|v| v.to_string()),
            ammunition: reticle
                .ammunition
                .as_ref()
                .map(AmmunitionInput::from_engine),
            rifling: reticle.rifling.as_ref().map(RiflingInput::from_engine),
            vertical_click: reticle.vertical_click.map(|v| v.to_string()),
            horizontal_click: reticle.horizontal_click.map(|v| v.to_string()),
            vertical_scale: reticle
                .vertical_scale
                .as_ref()
                .map(TurretScale::from_engine),
            horizontal_scale: reticle
                .horizontal_scale
                .as_ref()
                .map(TurretScale::from_engine),
            elements: reticle
                .elements
                .iter()
                .map(ReticleElement::from_engine)
                .collect(),
            bullet_drop_compensator: reticle
                .bullet_drop_compensator
                .iter()
                .map(|p| ReticleBulletDropCompensatorPoint {
                    position: ReticlePosition::from_engine(&p.position),
                    text_offset: p.text_offset.to_string(),
                    text_height: p.text_height.to_string(),
                })
                .collect(),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// readReticle, writeReticle, milDotReticle

/// The pure part of `readReticle`.
pub fn read(text: &str) -> Result<ReticleDefinition, FacadeError> {
    Ok(ReticleDefinition::from_engine(&bc::xml::read_reticle(
        text,
    )?))
}

/// The pure part of `writeReticle`.
pub fn write(reticle: &ReticleDefinition) -> Result<String, FacadeError> {
    Ok(bc::xml::write_reticle(&reticle.to_engine()?))
}

/// Reads the text of a `.reticle` file of the C# application (the BXml `<reticle>` XML). A
/// byte order mark is ignored.
///
/// Throws an `Error` with the `code` `INVALID_XML` (not well-formed, not a reticle, a required
/// attribute missing, a value that cannot be read), or `INVALID_INPUT` when `text` is not a
/// string.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = readReticle)]
pub fn read_reticle(
    #[wasm_bindgen(unchecked_param_type = "string")] text: JsValue,
) -> Result<Ts<ReticleDefinition>, JsValue> {
    let text = string_argument(&text, "text")?;
    read(&text)?.into_ts().map_err(internal)
}

/// Writes a reticle as the C# application writes a `.reticle` file (BXml, `\r\n` line ends, no
/// XML declaration): save the text as UTF-8.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT` (the message names
/// the property, e.g. `elements[3].start.x`).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = writeReticle)]
pub fn write_reticle(reticle: Ts<ReticleDefinition>) -> Result<String, JsValue> {
    let reticle = reticle.to_rust().map_err(from_serde)?;
    Ok(write(&reticle)?)
}

/// The pure part of `milDotReticle`.
pub fn mil_dot() -> ReticleDefinition {
    ReticleDefinition::from_engine(&bc::reticle::mil_dot_reticle())
}

/// The Mil-Dot reticle: 12 × 12 mrad, the zero in the center, dots every mrad from −4 to +4 on
/// both axes, and 8 bullet drop compensator points on the vertical dots (−1…−4 and +1…+4 mrad).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = milDotReticle)]
pub fn mil_dot_reticle() -> Result<Ts<ReticleDefinition>, JsValue> {
    mil_dot().into_ts().map_err(internal)
}

// ---------------------------------------------------------------------------------------------
// turretAdjustment, turretSetting

/// The input of `turretAdjustment`: a setting of a custom turret (a mark plus clicks).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TurretAdjustmentInput {
    /// The scale (e.g. a reticle's `verticalScale`).
    pub scale: TurretScale,
    /// The name of the mark the turret is set to.
    pub mark: String,
    /// The clicks added to the mark (negative: taken off); default 0.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clicks: Option<i32>,
    /// The value of one click (e.g. the reticle's `verticalClick`, else the sight's); needed
    /// when `clicks` is not 0.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub click_value: Option<String>,
}

/// The result of `turretAdjustment`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub struct TurretAdjustmentResult {
    /// The adjustment relative to the zeroing setting, in the unit of the mark's angle.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub adjustment: String,
}

/// The input of `turretSetting`: an adjustment to dial on a custom turret.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TurretSettingInput {
    /// The scale (e.g. a reticle's `verticalScale`).
    pub scale: TurretScale,
    /// The adjustment relative to the zeroing setting, e.g. a trajectory row's
    /// `dropAdjustment` with the sign inverted.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub adjustment: String,
    /// The value of one click; omitted: only the nearest mark is chosen.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub click_value: Option<String>,
}

/// The result of `turretSetting` (engine `TurretSetting`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub struct TurretSetting {
    /// The mark to set the turret to.
    pub mark: TurretMark,
    /// The clicks to add to the mark (negative: take off); 0 without a click value.
    pub clicks: i32,
    /// The adjustment the setting gives, in the unit of the requested adjustment.
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub adjustment: String,
    /// The part of the requested adjustment the setting cannot give (requested − actual).
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub remainder: String,
}

/// The pure part of `turretAdjustment`.
pub fn turret_adjustment_of(
    input: &TurretAdjustmentInput,
) -> Result<TurretAdjustmentResult, FacadeError> {
    let scale = input.scale.to_engine("scale")?;
    let click_value = parse_opt(input.click_value.as_deref(), "clickValue")?;
    let adjustment =
        scale.to_adjustment_by_name(&input.mark, input.clicks.unwrap_or(0), click_value)?;
    Ok(TurretAdjustmentResult {
        adjustment: adjustment.to_string(),
    })
}

/// The pure part of `turretSetting`.
pub fn turret_setting_of(input: &TurretSettingInput) -> Result<TurretSetting, FacadeError> {
    let scale = input.scale.to_engine("scale")?;
    let adjustment = parse(&input.adjustment, "adjustment")?;
    let click_value = parse_opt(input.click_value.as_deref(), "clickValue")?;
    let setting = scale.to_setting(adjustment, click_value)?;
    Ok(TurretSetting {
        mark: TurretMark::from_engine(&setting.mark),
        clicks: setting.clicks,
        adjustment: setting.adjustment.to_string(),
        remainder: setting.remainder.to_string(),
    })
}

/// The adjustment of a custom turret setting (engine `TurretScale::to_adjustment_by_name`): the
/// mark's angle minus the zero mark's, plus `clicks` × `clickValue`, in the unit of the mark's
/// angle. The result goes into `shot.shotDropAdjustment` / `shotWindageAdjustment`.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `UNKNOWN_TURRET_MARK` (no mark `mark`), `INVALID_TURRET_SCALE` (the zero mark is not a mark
/// of the scale), `INVALID_ARGUMENT` (clicks without a click value).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = turretAdjustment)]
pub fn turret_adjustment(
    input: Ts<TurretAdjustmentInput>,
) -> Result<Ts<TurretAdjustmentResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    turret_adjustment_of(&input)?.into_ts().map_err(internal)
}

/// The setting of a custom turret for an adjustment (engine `TurretScale::to_setting`): the
/// nearest mark plus the clicks, rounded to whole clicks (half away from zero), that cover the
/// rest; without `clickValue` only the mark, the rest in `remainder`.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `INVALID_TURRET_SCALE` (no marks, or the zero mark is not a mark of the scale).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = turretSetting)]
pub fn turret_setting(input: Ts<TurretSettingInput>) -> Result<Ts<TurretSetting>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    turret_setting_of(&input)?.into_ts().map_err(internal)
}

// ---------------------------------------------------------------------------------------------
// drawReticleSvg

/// The default color of the bullet drop compensator labels.
pub const DEFAULT_BDC_COLOR: &str = "black";
/// The default color of a target.
pub const DEFAULT_TARGET_COLOR: &str = "red";

/// The default width of a target's outline is the reticle's width divided by this.
pub const TARGET_LINE_WIDTH_DIVISOR: f64 = 500.0;

/// The part of a trajectory row the reticle overlays read.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticleTrajectoryPoint {
    /// The distance.
    pub distance: String,
    /// The angular drop correction.
    pub drop_adjustment: String,
    /// The angular windage correction (+ left).
    pub windage_adjustment: String,
}

/// The bullet drop compensator labels of `drawReticleSvg`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct BdcOverlay {
    /// The trajectory from `calculateTrajectory` (as returned; any output units), calculated
    /// with the zero of the sight, with a step of 25 yd or less.
    #[cfg_attr(
        feature = "js",
        tsify(
            type = "Pick<TrajectoryPoint, \"distance\" | \"dropAdjustment\" | \"windageAdjustment\">[]"
        )
    )]
    pub trajectory: Vec<ReticleTrajectoryPoint>,
    /// The zero distance of the sight.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub zero: String,
    /// `true`: label the crossings before the zero (a near BDC); `false`: at and past it (a far
    /// BDC).
    pub near: bool,
    /// The unit of the label distances, e.g. `"yd"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceUnitName"))]
    pub units: String,
    /// The color of the labels; default `"black"`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// A target of `drawReticleSvg`: a square drawn where the trajectory hits at `distance`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TargetOverlay {
    /// The trajectory from `calculateTrajectory`; it must extend past `distance`.
    #[cfg_attr(
        feature = "js",
        tsify(
            type = "Pick<TrajectoryPoint, \"distance\" | \"dropAdjustment\" | \"windageAdjustment\">[]"
        )
    )]
    pub trajectory: Vec<ReticleTrajectoryPoint>,
    /// The size of a side of the target.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub size: String,
    /// The distance to the target.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub distance: String,
    /// The color of the target; default `"red"`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The width of the target's outline; default 1/500 of the reticle's width (the C# library
    /// uses one canvas unit, too thin to see).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<String>,
}

/// The options of `drawReticleSvg`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DrawReticleSvgOptions {
    /// The `<title>` of the document; omitted or empty = none.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The width of the image in CSS units, e.g. `"5in"`, `"400px"`, `"100%"`.
    pub width: String,
    /// The height of the image in CSS units.
    pub height: String,
    /// The width of the view box (the drawing coordinates); a positive integer, default 10000.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_box_width: Option<i32>,
    /// The height of the view box relative to its width; default 1 (the reticle is stretched
    /// to the view box).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y_to_x_ratio: Option<f64>,
    /// Bullet drop compensator labels, drawn after the reticle.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bdc: Option<BdcOverlay>,
    /// Targets, drawn last, in order.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TargetOverlay>>,
}

/// The engine rows of an overlay trajectory (the fields the controller does not read are 0).
fn trajectory_rows(
    trajectory: &[ReticleTrajectoryPoint],
    path: &str,
) -> Result<Vec<bc::TrajectoryPoint>, FacadeError> {
    trajectory
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let f = |name: &str| format!("{path}[{i}].{name}");
            let distance = parse(&p.distance, &f("distance"))?;
            Ok(bc::TrajectoryPoint {
                time: Measurement::zero(),
                distance,
                distance_flat: distance,
                velocity: Measurement::zero(),
                mach: 0.0,
                drop: Measurement::zero(),
                drop_flat: Measurement::zero(),
                windage: Measurement::zero(),
                energy: Measurement::zero(),
                line_of_sight_elevation: Measurement::zero(),
                line_of_departure_elevation: Measurement::zero(),
                drop_adjustment: parse(&p.drop_adjustment, &f("dropAdjustment"))?,
                windage_adjustment: parse(&p.windage_adjustment, &f("windageAdjustment"))?,
                optimal_game_weight: Measurement::zero(),
                gyroscopic_stability: None,
            })
        })
        .collect()
}

fn invalid_argument(message: String) -> FacadeError {
    FacadeError::new("INVALID_ARGUMENT", message)
}

/// The pure part of `drawReticleSvg`.
pub fn draw_svg(
    reticle: &ReticleDefinition,
    options: &DrawReticleSvgOptions,
) -> Result<String, FacadeError> {
    let reticle = reticle.to_engine()?;
    let view_box_width = options
        .view_box_width
        .unwrap_or(bc::reticle::draw::DEFAULT_VIEW_BOX_WIDTH);
    if view_box_width <= 0 {
        return Err(invalid_argument(format!(
            "viewBoxWidth: must be positive, got {view_box_width}"
        )));
    }
    let ratio = options.y_to_x_ratio.unwrap_or(1.0);
    let view_box_height = ratio * f64::from(view_box_width);
    if !(view_box_height >= 1.0 && view_box_height <= f64::from(i32::MAX)) {
        return Err(invalid_argument(format!(
            "yToXRatio: the view box height must be from 1 to {}, got {ratio} · {view_box_width}",
            i32::MAX
        )));
    }

    // parse everything before drawing
    let bdc = options
        .bdc
        .as_ref()
        .map(|b| -> Result<_, FacadeError> {
            Ok((
                trajectory_rows(&b.trajectory, "bdc.trajectory")?,
                parse::<DistanceUnit>(&b.zero, "bdc.zero")?,
                b.near,
                Measurement::<DistanceUnit>::parse_unit_name(&b.units)
                    .map_err(|e| FacadeError::measurement(e, "bdc.units"))?,
                b.color.as_deref().unwrap_or(DEFAULT_BDC_COLOR),
            ))
        })
        .transpose()?;
    let targets = options
        .targets
        .iter()
        .flatten()
        .enumerate()
        .map(|(i, t)| -> Result<_, FacadeError> {
            let path = format!("targets[{i}]");
            Ok((
                trajectory_rows(&t.trajectory, &field(&path, "trajectory"))?,
                parse::<DistanceUnit>(&t.size, &field(&path, "size"))?,
                parse::<DistanceUnit>(&t.distance, &field(&path, "distance"))?,
                match &t.line_width {
                    Some(text) => parse::<AngularUnit>(text, &field(&path, "lineWidth"))?,
                    None => reticle.size.x / TARGET_LINE_WIDTH_DIVISOR,
                },
                t.color.as_deref().unwrap_or(DEFAULT_TARGET_COLOR),
            ))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut canvas = SvgCanvas::with_view_box(
        options.title.as_deref().unwrap_or(""),
        &options.width,
        &options.height,
        view_box_width,
        ratio,
    );
    let mut controller = ReticleDrawController::new(&reticle, &mut canvas);
    controller.draw_reticle()?;
    if let Some((trajectory, zero, near, units, color)) = &bdc {
        controller.draw_bullet_drop_compensator(trajectory, *zero, *near, *units, color)?;
    }
    for (trajectory, size, distance, line_width, color) in &targets {
        controller.draw_target_with_line_width(
            trajectory,
            *size,
            *distance,
            Some(*line_width),
            color,
        )?;
    }
    Ok(canvas.to_svg())
}

/// Draws a reticle as an SVG document (the text of an `.svg` file, or the markup to put into
/// an HTML page), optionally with bullet drop compensator labels and targets.
///
/// The reticle fills the view box (`viewBoxWidth` × `viewBoxWidth · yToXRatio` drawing units,
/// `0 0` at the top-left; coordinates are written as integers), shown `width` × `height` big.
/// Draw order: the reticle, then the BDC labels, then the targets.
///
/// - `bdc`: labels each bullet drop compensator point of the reticle with the distance (in
///   `units`, rounded) of the first trajectory row after the trajectory crosses the point's
///   height; `near: false` looks at the rows from `zero` on, `near: true` at the rows before
///   `zero` (where the bullet is still rising to the line of sight). A point crossed more than
///   once gets one label with the distances separated by `/` (`"65/163"`: an upper dot of a
///   near BDC with a long zero, passed while the bullet climbs and while it falls). Rows at a
///   distance of 0 or less (the muzzle row) are skipped. Use a step of 25 yd or less.
/// - `targets`: a square `size` wide (its angular size at `distance`), centered where the
///   trajectory is at `distance` (the last row not past it; nothing is drawn when no row is
///   past it), not filled.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `UNKNOWN_UNIT`
/// (`bdc.units`), `INVALID_ARGUMENT` (a view box that is not at least 1 × 1).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = drawReticleSvg)]
pub fn draw_reticle_svg(
    reticle: Ts<ReticleDefinition>,
    options: Ts<DrawReticleSvgOptions>,
) -> Result<String, JsValue> {
    let reticle = reticle.to_rust().map_err(from_serde)?;
    let options = options.to_rust().map_err(from_serde)?;
    Ok(draw_svg(&reticle, &options)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::OutputUnits;
    use crate::trajectory::tests::{ammunition, rifle, shot};
    use crate::trajectory::{TrajectoryInput, ZeroInput, trajectory, zero};

    const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/reticle/");

    /// A reticle with every element kind and every optional property.
    fn every_kind() -> rd::ReticleDefinition {
        use gehtsoft_measurements::AngularUnit;
        let mut reticle = bc::reticle::mil_dot_reticle();
        let p = |x: f64, y: f64| rd::ReticlePosition::from_values(x, y, AngularUnit::MOA);
        reticle.elements.push(
            rd::ReticleText {
                anchor: Some(rd::TextAnchor::Center),
                color: Some("navy".into()),
                ..rd::ReticleText::new(p(1.0, 2.0), AngularUnit::MOA.new(0.5), "<5 & \"x\">")
            }
            .into(),
        );
        reticle.elements.push(
            rd::ReticleRectangle {
                fill: Some(false),
                line_width: Some(AngularUnit::Mil.new(0.05)),
                color: Some("red".into()),
                line_style: Some(rd::ReticleLineStyle::Dashed),
                ..rd::ReticleRectangle::new(p(-1.0, 1.0), p(2.0, 2.0))
            }
            .into(),
        );
        reticle.elements.push(
            rd::ReticleLine {
                line_style: Some(rd::ReticleLineStyle::Dotted),
                ..rd::ReticleLine::new(p(0.0, 0.0), p(1.0, 1.0))
            }
            .into(),
        );
        let mut path = rd::ReticlePath {
            fill: Some(true),
            line_width: Some(AngularUnit::MRad.new(0.1)),
            color: Some("green".into()),
            line_style: Some(rd::ReticleLineStyle::Solid),
            elements: Vec::new(),
        };
        path.elements.push(rd::ReticlePathElement::MoveTo {
            position: p(0.0, 0.0),
        });
        path.elements.push(rd::ReticlePathElement::LineTo {
            position: p(1.0, 0.0),
        });
        path.elements.push(rd::ReticlePathElement::Arc {
            position: p(0.0, 0.0),
            radius: AngularUnit::MOA.new(0.5),
            clockwise: true,
            major_arc: false,
        });
        reticle.elements.push(path.into());
        reticle.zero = Some(p(6.0, 5.5));
        // the zeroing and turret data
        reticle.description = Some("a \"test\" <reticle>".into());
        reticle.sight_height = Some(DistanceUnit::Centimeter.new(5.5));
        reticle.zero_distance = Some(DistanceUnit::Meter.new(100.0));
        reticle.vertical_offset = Some(DistanceUnit::Inch.new(-2.0));
        reticle.ammunition = Some(bc::Ammunition {
            custom_table_file_name: Some("custom.drg".into()),
            ..bc::Ammunition::with_dimensions(
                gehtsoft_measurements::WeightUnit::Gram.new(9.8),
                bc::BallisticCoefficient::new(0.187, bc::DragTableId::G7),
                gehtsoft_measurements::VelocityUnit::MetersPerSecond.new(830.0),
                DistanceUnit::Millimeter.new(7.92),
                DistanceUnit::Millimeter.new(35.3),
            )
        });
        reticle.rifling = Some(bc::Rifling::new(
            DistanceUnit::Millimeter.new(240.0),
            bc::TwistDirection::Left,
        ));
        reticle.vertical_click = Some(AngularUnit::MRad.new(0.1));
        reticle.horizontal_click = Some(AngularUnit::MOA.new(0.25));
        reticle.vertical_scale = Some(bc::TurretScale::new(
            Some("drum".into()),
            Some("3".into()),
            vec![
                bc::TurretMark::new("1", AngularUnit::MRad.new(0.0)),
                bc::TurretMark::new("3", AngularUnit::MRad.new(2.0)),
            ],
        ));
        reticle.horizontal_scale = Some(bc::TurretScale::default());
        reticle
    }

    fn scale() -> TurretScale {
        TurretScale::from_engine(&bc::TurretScale::new(
            Some("drum".into()),
            Some("3".into()),
            [("1", 0.0), ("2", 0.9), ("3", 2.0), ("4", 3.4), ("5", 5.1)]
                .into_iter()
                .map(|(n, a)| bc::TurretMark::new(n, AngularUnit::MRad.new(a)))
                .collect(),
        ))
    }

    #[test]
    fn turret_functions() {
        let input = |mark: &str, clicks, click: Option<&str>| TurretAdjustmentInput {
            scale: scale(),
            mark: mark.into(),
            clicks,
            click_value: click.map(Into::into),
        };
        let adjustment = turret_adjustment_of(&input("4", Some(3), Some("0.1mrad"))).unwrap();
        let value: Measurement<AngularUnit> = adjustment.adjustment.parse().unwrap();
        assert!((value.value_in(AngularUnit::MRad) - 1.7).abs() < 1e-12);
        assert_eq!(
            turret_adjustment_of(&input("4", None, None))
                .unwrap()
                .adjustment,
            "1.4mrad"
        );
        let code = |r: Result<TurretAdjustmentResult, FacadeError>| r.unwrap_err().code;
        assert_eq!(
            code(turret_adjustment_of(&input("9", None, None))),
            "UNKNOWN_TURRET_MARK"
        );
        assert_eq!(
            code(turret_adjustment_of(&input("4", Some(1), None))),
            "INVALID_ARGUMENT"
        );
        let error = turret_adjustment_of(&input("4", Some(1), Some("x"))).unwrap_err();
        assert_eq!(error.code, crate::error::INVALID_MEASUREMENT);
        assert!(error.message.starts_with("clickValue: "));
        let mut bad = input("4", None, None);
        bad.scale.zero_mark = Some("7".into());
        assert_eq!(code(turret_adjustment_of(&bad)), "INVALID_TURRET_SCALE");
        bad.scale.marks[1].angle = "1xx".into();
        let error = turret_adjustment_of(&bad).unwrap_err();
        assert!(
            error.message.starts_with("scale.marks[1].angle: "),
            "{error:?}"
        );

        let setting = |adjustment: &str, click: Option<&str>| {
            turret_setting_of(&TurretSettingInput {
                scale: scale(),
                adjustment: adjustment.into(),
                click_value: click.map(Into::into),
            })
        };
        let s = setting("2.8mrad", Some("0.1mrad")).unwrap();
        assert_eq!((s.mark.name.as_str(), s.clicks), ("5", -3));
        assert_eq!(s.mark.angle, "5.1mrad");
        let s = setting("5.5moa", Some("0.1mrad")).unwrap();
        assert_eq!(s.mark.name, "4");
        assert!(s.adjustment.ends_with("moa") && s.remainder.ends_with("moa"));
        let s = setting("1.6mrad", None).unwrap();
        assert_eq!(s.clicks, 0);
        assert_eq!(
            turret_setting_of(&TurretSettingInput {
                scale: TurretScale {
                    name: None,
                    zero_mark: None,
                    marks: Vec::new()
                },
                adjustment: "1mrad".into(),
                click_value: None,
            })
            .unwrap_err()
            .code,
            "INVALID_TURRET_SCALE"
        );
        // the JSON of a setting
        let json = serde_json::to_string(&setting("1.6mrad", Some("0.1mrad")).unwrap()).unwrap();
        assert!(
            json.starts_with(r#"{"mark":{"name":"4","angle":"3.4mrad"},"clicks":2,"adjustment":"#),
            "{json}"
        );
    }

    /// The facade shape is the engine's serde shape, both ways.
    #[test]
    fn json_shape_is_the_engine_shape() {
        for engine in [every_kind(), bc::reticle::mil_dot_reticle()] {
            let facade = ReticleDefinition::from_engine(&engine);
            let engine_json = serde_json::to_value(&engine).unwrap();
            assert_eq!(serde_json::to_value(&facade).unwrap(), engine_json);
            let back: ReticleDefinition = serde_json::from_value(engine_json.clone()).unwrap();
            assert_eq!(back, facade);
            assert_eq!(back.to_engine().unwrap(), engine);
            let engine_back: rd::ReticleDefinition =
                serde_json::from_value(serde_json::to_value(&facade).unwrap()).unwrap();
            assert_eq!(engine_back, engine);
        }
        // the engine reads a reticle and a path without `elements`, and so does the facade
        let minimal = serde_json::json!({
            "name": "x",
            "size": { "x": "1mil", "y": "1mil" },
            "elements": [{ "type": "path" }]
        });
        let facade: ReticleDefinition = serde_json::from_value(minimal.clone()).unwrap();
        let engine: rd::ReticleDefinition = serde_json::from_value(minimal).unwrap();
        assert_eq!(facade.to_engine().unwrap(), engine);
        let empty: ReticleDefinition = serde_json::from_value(
            serde_json::json!({ "name": "x", "size": { "x": "1mil", "y": "1mil" } }),
        )
        .unwrap();
        assert!(empty.elements.is_empty() && empty.bullet_drop_compensator.is_empty());

        let json = serde_json::to_string(&ReticleDefinition::from_engine(&every_kind())).unwrap();
        for tag in [
            "\"type\":\"line\"",
            "\"type\":\"circle\"",
            "\"type\":\"rectangle\"",
            "\"type\":\"text\"",
            "\"type\":\"path\"",
            "\"type\":\"moveTo\"",
            "\"type\":\"lineTo\"",
            "\"type\":\"arc\"",
            "\"majorArc\":false",
            "\"lineStyle\":\"dashed\"",
            "\"anchor\":\"center\"",
            "\"bulletDropCompensator\":[",
            "\"topLeft\":{",
        ] {
            assert!(json.contains(tag), "{tag}: {json}");
        }
    }

    #[test]
    fn read_write_round_trip() {
        for name in ["mildot", "bdc", "chevron", "segmented"] {
            let text = std::fs::read_to_string(format!("{DATA}{name}.reticle")).unwrap();
            let reticle = read(&text).unwrap();
            let written = write(&reticle).unwrap();
            assert_eq!(read(&written).unwrap(), reticle, "{name}");
        }
        assert_eq!(read("<x").unwrap_err().code, "INVALID_XML");
        assert!(
            read("<rifle />")
                .unwrap_err()
                .message
                .starts_with("invalid XML: ")
        );
    }

    #[test]
    fn measurement_errors_name_the_property() {
        let mut reticle = ReticleDefinition::from_engine(&every_kind());
        let ReticleElement::Path(path) = reticle.elements.last_mut().unwrap() else {
            panic!()
        };
        let ReticlePathElement::Arc { radius, .. } = &mut path.elements[2] else {
            panic!()
        };
        *radius = "1parsec".into();
        let e = write(&reticle).unwrap_err();
        assert_eq!(e.code, "INVALID_MEASUREMENT");
        let index = reticle.elements.len() - 1;
        assert!(
            e.message
                .starts_with(&format!("elements[{index}].elements[2].radius: ")),
            "{}",
            e.message
        );
        let mut reticle = ReticleDefinition::from_engine(&every_kind());
        reticle.bullet_drop_compensator[3].text_height = "1yd".into();
        let e = write(&reticle).unwrap_err();
        assert!(
            e.message
                .starts_with("bulletDropCompensator[3].textHeight: "),
            "{}",
            e.message
        );
    }

    /// A trajectory of the facade (strings in the given output units), every 10 yd to 1000 yd,
    /// with a long zero.
    fn rows(distance_unit: Option<&str>, angle_unit: Option<&str>) -> Vec<ReticleTrajectoryPoint> {
        let mut rifle = rifle();
        rifle.zero.distance = "300yd".into();
        rifle.sight.sight_height = "3in".into();
        let z = zero(&ZeroInput {
            ammunition: ammunition(),
            rifle: rifle.clone(),
            atmosphere: None,
            shot: None,
            wind: None,
            drag_table: None,
            accuracy: None,
            options: None,
        })
        .unwrap();
        let mut shot = shot(&z);
        shot.step = "10yd".into();
        shot.maximum_distance = "1000yd".into();
        let options = crate::input::CalculatorOptions {
            integrator: None,
            maximum_calculation_step_size: None,
            output_units: Some(OutputUnits {
                distance: distance_unit.map(Into::into),
                angle: angle_unit.map(Into::into),
                ..OutputUnits::default()
            }),
        };
        trajectory(&TrajectoryInput {
            ammunition: ammunition(),
            rifle,
            atmosphere: None,
            shot,
            wind: None,
            drag_table: None,
            options: Some(options),
        })
        .unwrap()
        .into_iter()
        .map(|p| ReticleTrajectoryPoint {
            distance: p.distance,
            drop_adjustment: p.drop_adjustment,
            windage_adjustment: p.windage_adjustment,
        })
        .collect()
    }

    fn options() -> DrawReticleSvgOptions {
        DrawReticleSvgOptions {
            title: Some("Mil-Dot".into()),
            width: "5in".into(),
            height: "5in".into(),
            view_box_width: None,
            y_to_x_ratio: None,
            bdc: None,
            targets: None,
        }
    }

    #[test]
    fn svg_with_bdc_and_targets() {
        let mil_dot = ReticleDefinition::from_engine(&bc::reticle::mil_dot_reticle());
        let plain = draw_svg(&mil_dot, &options()).unwrap();
        assert!(plain.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"5in\" height=\"5in\" viewBox=\"0 0 10000 10000\"><title>Mil-Dot</title>"));
        assert!(!plain.contains("<text"));
        assert!(!plain.contains("<rect"));

        let mut labels = Vec::new();
        for units in [(None, None), (Some("yd"), Some("moa"))] {
            let trajectory = rows(units.0, units.1);
            let mut o = options();
            o.bdc = Some(BdcOverlay {
                trajectory: trajectory.clone(),
                zero: "300yd".into(),
                near: false,
                units: "yd".into(),
                color: None,
            });
            o.targets = Some(vec![TargetOverlay {
                trajectory,
                size: "18in".into(),
                distance: "500yd".into(),
                color: Some("blue".into()),
                line_width: None,
            }]);
            let svg = draw_svg(&mil_dot, &o).unwrap();
            assert_eq!(svg.matches("<text ").count(), 4, "{svg}");
            assert_eq!(svg.matches("<rect ").count(), 1, "{svg}");
            assert!(svg.contains("stroke=\"blue\""));
            // the target is drawn last
            assert!(svg.rfind("<rect ").unwrap() > svg.rfind("<text ").unwrap());
            labels.push(svg);
        }
        // the units of the trajectory strings do not matter
        assert_eq!(labels[0], labels[1]);

        let mut o = options();
        o.bdc = Some(BdcOverlay {
            trajectory: rows(None, None),
            zero: "300yd".into(),
            near: true,
            units: "m".into(),
            color: Some("green".into()),
        });
        let svg = draw_svg(&mil_dot, &o).unwrap();
        assert!(svg.matches("fill=\"green\"").count() >= 2, "{svg}");
    }

    #[test]
    fn svg_errors() {
        let mil_dot = ReticleDefinition::from_engine(&bc::reticle::mil_dot_reticle());
        let mut o = options();
        o.view_box_width = Some(0);
        assert_eq!(draw_svg(&mil_dot, &o).unwrap_err().code, "INVALID_ARGUMENT");
        let mut o = options();
        o.y_to_x_ratio = Some(f64::NAN);
        assert_eq!(draw_svg(&mil_dot, &o).unwrap_err().code, "INVALID_ARGUMENT");
        let mut o = options();
        o.view_box_width = Some(400);
        o.y_to_x_ratio = Some(0.5);
        assert!(
            draw_svg(&mil_dot, &o)
                .unwrap()
                .contains("viewBox=\"0 0 400 200\"")
        );

        let mut o = options();
        o.bdc = Some(BdcOverlay {
            trajectory: rows(None, None),
            zero: "300yd".into(),
            near: false,
            units: "mph".into(),
            color: None,
        });
        let e = draw_svg(&mil_dot, &o).unwrap_err();
        assert_eq!(e.code, "UNKNOWN_UNIT");
        assert!(e.message.starts_with("bdc.units: "), "{}", e.message);

        let mut o = options();
        let mut trajectory = rows(None, None);
        trajectory[2].drop_adjustment = "1yd".into();
        o.targets = Some(vec![TargetOverlay {
            trajectory,
            size: "1ft".into(),
            distance: "100yd".into(),
            color: None,
            line_width: None,
        }]);
        let e = draw_svg(&mil_dot, &o).unwrap_err();
        assert_eq!(e.code, "INVALID_MEASUREMENT");
        assert!(
            e.message
                .starts_with("targets[0].trajectory[2].dropAdjustment: "),
            "{}",
            e.message
        );
    }
}
