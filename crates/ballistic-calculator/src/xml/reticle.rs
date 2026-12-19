//! Reticle files (`.reticle`): the BXml form of C# `ReticleDefinition`.

use gehtsoft_measurements::{Measurement, Unit};

use super::{
    AMMUNITION_ELEMENT, DATA_TYPE, Element, invalid, missing, optional_measurement, parse_document,
    read_bxml_ammunition, read_text, required_measurement, write_ammunition_attributes,
    write_attribute,
};
use crate::reticle::data::{
    ReticleBulletDropCompensatorPoint, ReticleCircle, ReticleDefinition, ReticleElement,
    ReticleLine, ReticleLineStyle, ReticlePath, ReticlePathElement, ReticlePosition,
    ReticleRectangle, ReticleText, TextAnchor,
};
use crate::{Error, Rifling, TurretMark, TurretScale, TwistDirection};

/// The root element (C# `[BXmlElement]` of `ReticleDefinition`).
const RETICLE: &str = "reticle";
const ELEMENTS: &str = "elements";
const BDC: &str = "bdc";
const LINE: &str = "reticle-line";
const CIRCLE: &str = "reticle-circle";
const RECTANGLE: &str = "reticle-rectangle";
const TEXT: &str = "reticle-text";
const PATH: &str = "reticle-path";
const MOVE_TO: &str = "reticle-path-move-to";
const LINE_TO: &str = "reticle-path-line-to";
const ARC: &str = "reticle-path-arc";
const RIFLING: &str = "rifling";
const VERTICAL_SCALE: &str = "vertical-scale";
const HORIZONTAL_SCALE: &str = "horizontal-scale";
/// The type name of a turret scale (written as the `data-type` of the scale elements).
const TURRET_SCALE: &str = "turret-scale";
const MARKS: &str = "marks";
const TURRET_MARK: &str = "turret-mark";

/// Reads a reticle from the text of a `.reticle` file (the C# `BallisticXmlDeserializer`
/// reading a `ReticleDefinition`). A leading byte order mark is ignored.
///
/// The format (BXml; attributes in the order C# writes them, `[…]` optional):
///
/// ```text
/// <reticle name size-x size-y [zero-x zero-y] [description] [sight-height] [zero-distance]
///          [vertical-offset] [vertical-click] [horizontal-click]>
///   [<ammunition bullet-weight ballistic-coefficient muzzle-velocity [bullet-diameter]
///                [bullet-length] [custom-table] />]
///   [<rifling rifling-step direction />]
///   [<vertical-scale data-type="turret-scale" [name] [zero-mark]>
///      <marks> <turret-mark name angle /> … </marks>
///    </vertical-scale>]
///   [<horizontal-scale data-type="turret-scale" …> … </horizontal-scale>]
///   <elements>
///     <reticle-line start-x start-y end-x end-y [line-width] [line-color] [line-style] />
///     <reticle-circle center-x center-y radius [fill] [line-width] [color] [line-style] />
///     <reticle-rectangle position-x position-y size-x size-y [fill] [line-width] [color]
///                        [line-style] />
///     <reticle-text position-x position-y text-height text [anchor] [text-color] />
///     <reticle-path [fill] [line-width] [color] [line-style]>
///       <elements>
///         <reticle-path-move-to position-x position-y />
///         <reticle-path-line-to position-x position-y />
///         <reticle-path-arc radius clockwise major-arc position-x position-y />
///       </elements>
///     </reticle-path>
///   </elements>
///   [<bdc> <bdc position-x position-y text-offset text-height /> … </bdc>]
/// </reticle>
/// ```
///
/// Measurements are in their text form (`"17.2moa"`, `"0.01mrad"`). A position is flattened
/// into `<name>-x` / `<name>-y`: it is present when either is there, and then both must be
/// (C# takes it as present when any attribute starts with `<name>-`, so C# 1.1.14 cannot read
/// back a reticle without a zero point that has a `zero-distance`; this reads it). Booleans are `true` exactly when the text is `true` (anything else is
/// `false`, as in C#). Line styles and anchors are the C# names (`Solid`, `Dashed`, `Dotted`;
/// `Left`, `Right`, `Center`) or their numbers, as is the twist direction (`Left`, `Right`).
/// `<elements>` is required (in a path too), `<bdc>` is optional, `<marks>` is required in a
/// scale. The zeroing data, the click values and the scales are C# 1.1.14; an older C# reads
/// such a file and ignores them. The kind of an element is its name or its `data-type` attribute; every
/// child of `<bdc>` is read as a BDC point whatever its name. Unknown attributes are ignored;
/// an attribute that is present must parse, even an optional one.
///
/// Any problem is [`Error::InvalidXml`] with a description.
///
/// ```
/// use ballistic_calculator::reticle::data::ReticleElement;
/// use ballistic_calculator::xml;
///
/// let reticle = xml::read_reticle(
///     r#"<reticle name="Cross" size-x="10mil" size-y="10mil">
///          <elements>
///            <reticle-line start-x="-5mil" start-y="0mil" end-x="5mil" end-y="0mil" />
///          </elements>
///        </reticle>"#,
/// )
/// .unwrap();
/// assert_eq!(reticle.name, "Cross");
/// assert_eq!(reticle.zero, None);
/// assert!(matches!(reticle.elements[0], ReticleElement::Line(_)));
/// ```
pub fn read_reticle(text: &str) -> Result<ReticleDefinition, Error> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let root = parse_document(text)?;
    let type_name = type_name(&root);
    if type_name != RETICLE {
        return Err(invalid(format!("`{type_name}` is not a reticle")));
    }
    read_definition(&root)
}

/// Reads a reticle file from a reader: UTF-8, with or without a byte order mark (the encoding
/// named in an XML declaration is not looked at). See [`read_reticle`].
pub fn read_reticle_from(reader: impl std::io::Read) -> Result<ReticleDefinition, Error> {
    read_reticle(&read_text(reader)?)
}

/// Writes a reticle in the BXml form, exactly as the C# `BallisticXmlSerializer.SerializeToStream`
/// does: no XML declaration, no byte order mark, two-space indentation, `\r\n` line ends and
/// no line end after the root; attributes and child elements in the C# property order, `None`
/// values left out; `<elements>` and `<bdc>` are always written (`<bdc />` when there are no
/// BDC points). The
/// text is to be saved as UTF-8. See [`read_reticle`] for the format.
///
/// Measurements are written in their full-precision text form (C# `Text`), booleans as
/// `true`/`false`, line styles and anchors as their C# names. Attribute values are escaped like
/// the .NET `XmlTextWriter` does (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&#xA;` for a line break).
///
/// ```
/// use ballistic_calculator::reticle::data::{ReticleDefinition, ReticlePosition};
/// use ballistic_calculator::xml;
/// use gehtsoft_measurements::AngularUnit;
///
/// let reticle = ReticleDefinition::new("Empty", ReticlePosition::from_values(10.0, 5.0, AngularUnit::Mil));
/// assert_eq!(
///     xml::write_reticle(&reticle),
///     "<reticle name=\"Empty\" size-x=\"10mil\" size-y=\"5mil\">\r\n  <elements />\r\n  <bdc />\r\n</reticle>"
/// );
/// ```
pub fn write_reticle(reticle: &ReticleDefinition) -> String {
    let mut w = Writer {
        out: String::with_capacity(256 + 128 * reticle.elements.len()),
    };
    w.open(0, RETICLE);
    w.attribute("name", &reticle.name);
    w.position("size", &reticle.size);
    if let Some(zero) = &reticle.zero {
        w.position("zero", zero);
    }
    w.optional_text("description", reticle.description.as_deref());
    w.optional_measurement("sight-height", reticle.sight_height);
    w.optional_measurement("zero-distance", reticle.zero_distance);
    w.optional_measurement("vertical-offset", reticle.vertical_offset);
    w.optional_measurement("vertical-click", reticle.vertical_click);
    w.optional_measurement("horizontal-click", reticle.horizontal_click);
    w.begin_children();
    if let Some(ammunition) = &reticle.ammunition {
        w.open(1, AMMUNITION_ELEMENT);
        write_ammunition_attributes(&mut w.out, ammunition);
        w.end_empty();
    }
    if let Some(rifling) = &reticle.rifling {
        w.open(1, RIFLING);
        w.measurement("rifling-step", rifling.rifling_step);
        w.attribute("direction", twist_direction_name(rifling.direction));
        w.end_empty();
    }
    if let Some(scale) = &reticle.vertical_scale {
        w.scale(1, VERTICAL_SCALE, scale);
    }
    if let Some(scale) = &reticle.horizontal_scale {
        w.scale(1, HORIZONTAL_SCALE, scale);
    }
    w.collection(1, ELEMENTS, &reticle.elements, Writer::element);
    w.collection(1, BDC, &reticle.bullet_drop_compensator, Writer::bdc);
    w.end(0, RETICLE);
    w.out
}

// ---------------------------------------------------------------------------------------------
// reading

/// The type name of an element: its `data-type` attribute, or its name.
fn type_name(element: &Element) -> &str {
    element.attribute(DATA_TYPE).unwrap_or(&element.name)
}

fn required_text<'a>(element: &'a Element, attribute: &str) -> Result<&'a str, Error> {
    element
        .attribute(attribute)
        .ok_or_else(|| missing(&element.name, attribute))
}

fn optional_text(element: &Element, attribute: &str) -> Option<String> {
    element.attribute(attribute).map(str::to_owned)
}

/// C# reads a boolean as `text == "true"`.
fn optional_bool(element: &Element, attribute: &str) -> Option<bool> {
    element.attribute(attribute).map(|text| text == "true")
}

fn required_bool(element: &Element, attribute: &str) -> Result<bool, Error> {
    optional_bool(element, attribute).ok_or_else(|| missing(&element.name, attribute))
}

/// .NET `Enum.Parse`: the case-sensitive name or the numeric value, white space around it
/// ignored. (A comma-separated list of names and a number outside the enumeration, which .NET
/// accepts, are errors here.)
fn parse_enum<T: Copy>(text: &str, all: &[T], name: fn(T) -> &'static str) -> Option<T> {
    let text = text.trim();
    if let Some(value) = all.iter().copied().find(|v| name(*v) == text) {
        return Some(value);
    }
    let digits = text.strip_prefix('+').unwrap_or(text);
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let index: usize = digits.parse().ok()?;
    all.get(index).copied()
}

fn optional_line_style(
    element: &Element,
    attribute: &str,
) -> Result<Option<ReticleLineStyle>, Error> {
    element
        .attribute(attribute)
        .map(|text| {
            parse_enum(text, &ReticleLineStyle::ALL, ReticleLineStyle::csharp_name)
                .ok_or_else(|| invalid(format!("`{attribute}`: `{text}` is not a line style")))
        })
        .transpose()
}

fn optional_anchor(element: &Element, attribute: &str) -> Result<Option<TextAnchor>, Error> {
    element
        .attribute(attribute)
        .map(|text| {
            parse_enum(text, &TextAnchor::ALL, TextAnchor::csharp_name)
                .ok_or_else(|| invalid(format!("`{attribute}`: `{text}` is not a text anchor")))
        })
        .transpose()
}

/// A flattened position (C# `ChildElement = true, FlattenChild = true`): present when
/// `<prefix>-x` or `<prefix>-y` is there; then both are required.
///
/// C# takes the position as present when any attribute starts with `<prefix>-`, so since
/// 1.1.14 it cannot read a reticle without a zero point that has a `zero-distance` (it looks
/// for `zero-x`); this reads it (a deliberate difference).
fn optional_position(element: &Element, prefix: &str) -> Result<Option<ReticlePosition>, Error> {
    let (x, y) = (format!("{prefix}-x"), format!("{prefix}-y"));
    if element.attribute(&x).is_none() && element.attribute(&y).is_none() {
        return Ok(None);
    }
    let x = required_measurement(element, &x)?;
    let y = required_measurement(element, &y)?;
    Ok(Some(ReticlePosition::new(x, y)))
}

fn required_position(element: &Element, prefix: &str) -> Result<ReticlePosition, Error> {
    optional_position(element, prefix)?.ok_or_else(|| missing(&element.name, prefix))
}

/// The children of a collection element (C# `Collection = true`), `None` when there is none.
fn collection<'a>(element: &'a Element, name: &str) -> Option<&'a [Element]> {
    element.child(name).map(|c| c.children.as_slice())
}

fn required_collection<'a>(element: &'a Element, name: &str) -> Result<&'a [Element], Error> {
    collection(element, name).ok_or_else(|| invalid(format!("`{}` has no `{name}`", element.name)))
}

/// C# `Deserialize` of `ReticleDefinition` (the properties in declaration order).
fn read_definition(root: &Element) -> Result<ReticleDefinition, Error> {
    let name = required_text(root, "name")?.to_owned();
    let size = required_position(root, "size")?;
    let zero = optional_position(root, "zero")?;
    let description = optional_text(root, "description");
    let sight_height = optional_measurement(root, "sight-height")?;
    let zero_distance = optional_measurement(root, "zero-distance")?;
    let vertical_offset = optional_measurement(root, "vertical-offset")?;
    let ammunition = root
        .child(AMMUNITION_ELEMENT)
        .map(read_bxml_ammunition)
        .transpose()?;
    let rifling = root.child(RIFLING).map(read_rifling).transpose()?;
    let vertical_click = optional_measurement(root, "vertical-click")?;
    let horizontal_click = optional_measurement(root, "horizontal-click")?;
    let vertical_scale = root.child(VERTICAL_SCALE).map(read_scale).transpose()?;
    let horizontal_scale = root.child(HORIZONTAL_SCALE).map(read_scale).transpose()?;
    let elements = required_collection(root, ELEMENTS)?
        .iter()
        .map(read_element)
        .collect::<Result<_, _>>()?;
    let bullet_drop_compensator = collection(root, BDC)
        .unwrap_or_default()
        .iter()
        .map(read_bdc)
        .collect::<Result<_, _>>()?;
    Ok(ReticleDefinition {
        name,
        size,
        zero,
        description,
        sight_height,
        zero_distance,
        vertical_offset,
        ammunition,
        rifling,
        vertical_click,
        horizontal_click,
        vertical_scale,
        horizontal_scale,
        elements,
        bullet_drop_compensator,
    })
}

/// The C# name of a twist direction.
fn twist_direction_name(direction: TwistDirection) -> &'static str {
    match direction {
        TwistDirection::Left => "Left",
        TwistDirection::Right => "Right",
    }
}

/// C# `Deserialize` of `Rifling` (`<rifling rifling-step direction />`; the element name is
/// not checked).
fn read_rifling(element: &Element) -> Result<Rifling, Error> {
    let rifling_step = required_measurement(element, "rifling-step")?;
    let text = required_text(element, "direction")?;
    let direction = parse_enum(
        text,
        &[TwistDirection::Left, TwistDirection::Right],
        twist_direction_name,
    )
    .ok_or_else(|| invalid(format!("`direction`: `{text}` is not a twist direction")))?;
    Ok(Rifling::new(rifling_step, direction))
}

/// C# `Deserialize` of `TurretScale` (the element name and its `data-type` are not checked).
fn read_scale(element: &Element) -> Result<TurretScale, Error> {
    let name = optional_text(element, "name");
    let zero_mark = optional_text(element, "zero-mark");
    let marks = required_collection(element, MARKS)?
        .iter()
        .map(|mark| {
            Ok(TurretMark {
                name: required_text(mark, "name")?.to_owned(),
                angle: required_measurement(mark, "angle")?,
            })
        })
        .collect::<Result<_, Error>>()?;
    Ok(TurretScale::new(name, zero_mark, marks))
}

/// C# `[BXmlSelect]` of `ReticleElement`: the kind from the type name.
fn read_element(element: &Element) -> Result<ReticleElement, Error> {
    Ok(match type_name(element) {
        LINE => ReticleElement::Line(ReticleLine {
            start: required_position(element, "start")?,
            end: required_position(element, "end")?,
            line_width: optional_measurement(element, "line-width")?,
            color: optional_text(element, "line-color"),
            line_style: optional_line_style(element, "line-style")?,
        }),
        CIRCLE => ReticleElement::Circle(ReticleCircle {
            center: required_position(element, "center")?,
            radius: required_measurement(element, "radius")?,
            fill: optional_bool(element, "fill"),
            line_width: optional_measurement(element, "line-width")?,
            color: optional_text(element, "color"),
            line_style: optional_line_style(element, "line-style")?,
        }),
        RECTANGLE => ReticleElement::Rectangle(ReticleRectangle {
            top_left: required_position(element, "position")?,
            size: required_position(element, "size")?,
            fill: optional_bool(element, "fill"),
            line_width: optional_measurement(element, "line-width")?,
            color: optional_text(element, "color"),
            line_style: optional_line_style(element, "line-style")?,
        }),
        TEXT => ReticleElement::Text(ReticleText {
            position: required_position(element, "position")?,
            text_height: required_measurement(element, "text-height")?,
            text: required_text(element, "text")?.to_owned(),
            anchor: optional_anchor(element, "anchor")?,
            color: optional_text(element, "text-color"),
        }),
        PATH => ReticleElement::Path(ReticlePath {
            fill: optional_bool(element, "fill"),
            line_width: optional_measurement(element, "line-width")?,
            color: optional_text(element, "color"),
            line_style: optional_line_style(element, "line-style")?,
            elements: required_collection(element, ELEMENTS)?
                .iter()
                .map(read_path_element)
                .collect::<Result<_, _>>()?,
        }),
        other => return Err(invalid(format!("`{other}` is not a reticle element"))),
    })
}

/// C# `[BXmlSelect]` of `ReticlePathElement`. The arc reads its own properties first, then the
/// position of the base class (the C# reflection order).
fn read_path_element(element: &Element) -> Result<ReticlePathElement, Error> {
    Ok(match type_name(element) {
        MOVE_TO => ReticlePathElement::MoveTo {
            position: required_position(element, "position")?,
        },
        LINE_TO => ReticlePathElement::LineTo {
            position: required_position(element, "position")?,
        },
        ARC => {
            let radius = required_measurement(element, "radius")?;
            let clockwise = required_bool(element, "clockwise")?;
            let major_arc = required_bool(element, "major-arc")?;
            ReticlePathElement::Arc {
                position: required_position(element, "position")?,
                radius,
                clockwise,
                major_arc,
            }
        }
        other => return Err(invalid(format!("`{other}` is not a reticle path element"))),
    })
}

/// C# `Deserialize` of `ReticleBulletDropCompensatorPoint` (the element name is not checked).
fn read_bdc(element: &Element) -> Result<ReticleBulletDropCompensatorPoint, Error> {
    Ok(ReticleBulletDropCompensatorPoint {
        position: required_position(element, "position")?,
        text_offset: required_measurement(element, "text-offset")?,
        text_height: required_measurement(element, "text-height")?,
    })
}

// ---------------------------------------------------------------------------------------------
// writing

/// The .NET `XmlTextWriter` indented output: a child element on its own line, two spaces per
/// level, `\r\n`, an element without children closed with ` />`.
struct Writer {
    out: String,
}

impl Writer {
    /// `<name` on a new line at the depth (the root on the first line).
    fn open(&mut self, depth: usize, name: &str) {
        if depth > 0 {
            self.new_line(depth);
        }
        self.out.push('<');
        self.out.push_str(name);
    }

    fn new_line(&mut self, depth: usize) {
        self.out.push_str("\r\n");
        for _ in 0..depth {
            self.out.push_str("  ");
        }
    }

    fn attribute(&mut self, name: &str, value: &str) {
        write_attribute(&mut self.out, name, value);
    }

    fn measurement<U: Unit>(&mut self, name: &str, value: Measurement<U>) {
        self.attribute(name, &value.to_string());
    }

    fn optional_measurement<U: Unit>(&mut self, name: &str, value: Option<Measurement<U>>) {
        if let Some(value) = value {
            self.measurement(name, value);
        }
    }

    fn bool(&mut self, name: &str, value: bool) {
        self.attribute(name, if value { "true" } else { "false" });
    }

    fn optional_bool(&mut self, name: &str, value: Option<bool>) {
        if let Some(value) = value {
            self.bool(name, value);
        }
    }

    fn optional_text(&mut self, name: &str, value: Option<&str>) {
        if let Some(value) = value {
            self.attribute(name, value);
        }
    }

    fn optional_line_style(&mut self, value: Option<ReticleLineStyle>) {
        if let Some(value) = value {
            self.attribute("line-style", value.csharp_name());
        }
    }

    /// A flattened position: `<prefix>-x`, `<prefix>-y`.
    fn position(&mut self, prefix: &str, position: &ReticlePosition) {
        self.measurement(&format!("{prefix}-x"), position.x);
        self.measurement(&format!("{prefix}-y"), position.y);
    }

    /// Ends the start tag of an element without children.
    fn end_empty(&mut self) {
        self.out.push_str(" />");
    }

    /// Ends the start tag of an element with children.
    fn begin_children(&mut self) {
        self.out.push('>');
    }

    /// The end tag of an element with children.
    fn end(&mut self, depth: usize, name: &str) {
        self.new_line(depth);
        self.out.push_str("</");
        self.out.push_str(name);
        self.out.push('>');
    }

    /// A collection element with its items (C# `Collection = true`; written even when empty).
    fn collection<T>(
        &mut self,
        depth: usize,
        name: &str,
        items: &[T],
        mut write_item: impl FnMut(&mut Self, usize, &T),
    ) {
        self.open(depth, name);
        if items.is_empty() {
            self.end_empty();
            return;
        }
        self.begin_children();
        for item in items {
            write_item(self, depth + 1, item);
        }
        self.end(depth, name);
    }

    fn element(&mut self, depth: usize, element: &ReticleElement) {
        match element {
            ReticleElement::Line(line) => {
                self.open(depth, LINE);
                self.position("start", &line.start);
                self.position("end", &line.end);
                self.optional_measurement("line-width", line.line_width);
                self.optional_text("line-color", line.color.as_deref());
                self.optional_line_style(line.line_style);
                self.end_empty();
            }
            ReticleElement::Circle(circle) => {
                self.open(depth, CIRCLE);
                self.position("center", &circle.center);
                self.measurement("radius", circle.radius);
                self.optional_bool("fill", circle.fill);
                self.optional_measurement("line-width", circle.line_width);
                self.optional_text("color", circle.color.as_deref());
                self.optional_line_style(circle.line_style);
                self.end_empty();
            }
            ReticleElement::Rectangle(rectangle) => {
                self.open(depth, RECTANGLE);
                self.position("position", &rectangle.top_left);
                self.position("size", &rectangle.size);
                self.optional_bool("fill", rectangle.fill);
                self.optional_measurement("line-width", rectangle.line_width);
                self.optional_text("color", rectangle.color.as_deref());
                self.optional_line_style(rectangle.line_style);
                self.end_empty();
            }
            ReticleElement::Text(text) => {
                self.open(depth, TEXT);
                self.position("position", &text.position);
                self.measurement("text-height", text.text_height);
                self.attribute("text", &text.text);
                if let Some(anchor) = text.anchor {
                    self.attribute("anchor", anchor.csharp_name());
                }
                self.optional_text("text-color", text.color.as_deref());
                self.end_empty();
            }
            ReticleElement::Path(path) => {
                self.open(depth, PATH);
                self.optional_bool("fill", path.fill);
                self.optional_measurement("line-width", path.line_width);
                self.optional_text("color", path.color.as_deref());
                self.optional_line_style(path.line_style);
                self.begin_children();
                self.collection(depth + 1, ELEMENTS, &path.elements, Writer::path_element);
                self.end(depth, PATH);
            }
        }
    }

    fn path_element(&mut self, depth: usize, element: &ReticlePathElement) {
        match element {
            ReticlePathElement::MoveTo { position } => {
                self.open(depth, MOVE_TO);
                self.position("position", position);
            }
            ReticlePathElement::LineTo { position } => {
                self.open(depth, LINE_TO);
                self.position("position", position);
            }
            ReticlePathElement::Arc {
                position,
                radius,
                clockwise,
                major_arc,
            } => {
                // the C# reflection order: the arc's own properties, then the base class's
                self.open(depth, ARC);
                self.measurement("radius", *radius);
                self.bool("clockwise", *clockwise);
                self.bool("major-arc", *major_arc);
                self.position("position", position);
            }
        }
        self.end_empty();
    }

    /// A turret scale under the element name of its property, with its type as `data-type`
    /// (C# writes it when the names differ).
    fn scale(&mut self, depth: usize, name: &str, scale: &TurretScale) {
        self.open(depth, name);
        self.attribute(DATA_TYPE, TURRET_SCALE);
        self.optional_text("name", scale.name.as_deref());
        self.optional_text("zero-mark", scale.zero_mark.as_deref());
        self.begin_children();
        self.collection(depth + 1, MARKS, &scale.marks, |w, depth, mark| {
            w.open(depth, TURRET_MARK);
            w.attribute("name", &mark.name);
            w.measurement("angle", mark.angle);
            w.end_empty();
        });
        self.end(depth, name);
    }

    fn bdc(&mut self, depth: usize, point: &ReticleBulletDropCompensatorPoint) {
        self.open(depth, BDC);
        self.position("position", &point.position);
        self.measurement("text-offset", point.text_offset);
        self.measurement("text-height", point.text_height);
        self.end_empty();
    }
}
