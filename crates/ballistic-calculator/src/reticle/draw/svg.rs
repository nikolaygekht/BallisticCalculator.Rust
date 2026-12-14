//! The SVG renderer (C# `SvgCanvas`, `SvgCanvasFactory`, `SvgPath`).
//!
//! The document is the C# `XmlDocument.DocumentElement.OuterXml`, byte for byte (checked against
//! files the C# library wrote, `tests/reticle_svg_csharp_compat.rs`): no XML declaration, the
//! attributes in the C# order, empty elements as `<line ... />`, `<text>` always with an end tag,
//! numbers as integers rounded down. Escaping as the .NET `XmlTextWriter`: `&`, `<`, `>` in text;
//! `&`, `<`, `>`, `"`, LF (`&#xA;`) and CR (`&#xD;`) in attribute values.
//!
//! Differences from C# (both only for input C# cannot render sensibly):
//! - a character XML 1.0 does not allow (U+0000…U+001F except tab, LF and CR; U+FFFE; U+FFFF)
//!   is written as U+FFFD; C# writes a character reference such as `&#x1;`, which makes the
//!   document not well-formed (browsers refuse to show it);
//! - a coordinate out of the `i32` range or not a number is written saturated (`NaN` as `0`),
//!   as .NET 9+ converts; under .NET 8 (the C# target) every such value is `-2147483648`.

use super::canvas::{ReticleCanvas, ReticleCanvasPath};
use crate::Error;
use crate::reticle::data::{ReticleLineStyle, TextAnchor};
use std::fmt::Write as _;

/// The SVG namespace, the `xmlns` of the root element.
pub const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";

/// The default width of the view box, in drawing coordinates (C# `viewBoxWidth = 10000`).
pub const DEFAULT_VIEW_BOX_WIDTH: i32 = 10000;

/// A canvas that renders into an SVG document (C# `SvgCanvas`, created in C# through
/// `SvgCanvasFactory.Create`; `SvgCanvasFactory.ToSvg` is [`to_svg`](Self::to_svg)).
///
/// The drawing coordinates are the view box: `0…view_box_width` × `0…view_box_height`, `y`
/// down. Coordinates and sizes are written rounded down to integers.
///
/// ```
/// use ballistic_calculator::reticle::data::{ReticleLineStyle, TextAnchor};
/// use ballistic_calculator::reticle::draw::{ReticleCanvas, SvgCanvas};
///
/// let mut canvas = SvgCanvas::new("reticle", "2in", "2in");
/// canvas.line(0.0, 5000.0, 9999.0, 5000.0, 10.0, "black", ReticleLineStyle::Solid);
/// canvas.text(5100.0, 4900.0, 200.0, "1", "black", TextAnchor::Left);
/// assert_eq!(
///     canvas.to_svg(),
///     "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"2in\" height=\"2in\" \
///      viewBox=\"0 0 10000 10000\"><title>reticle</title>\
///      <line x1=\"0\" y1=\"5000\" x2=\"9999\" y2=\"5000\" stroke=\"black\" stroke-width=\"10\" />\
///      <text x=\"5100\" y=\"4900\" font-family=\"Verdana\" font-size=\"200\" fill=\"black\" \
///      text-anchor=\"start\">1</text></svg>"
/// );
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SvgCanvas {
    title: String,
    svg_width: String,
    svg_height: String,
    view_box_width: i32,
    view_box_height: i32,
    /// The serialized child elements after the title.
    body: String,
}

impl SvgCanvas {
    /// Creates a canvas with the default view box, [`DEFAULT_VIEW_BOX_WIDTH`] square.
    ///
    /// `title` is the `<title>` of the document (none when empty); `width` and `height` are the
    /// size of the image in HTML/CSS units (e.g. `"5in"`).
    pub fn new(title: &str, width: &str, height: &str) -> Self {
        Self::with_view_box(title, width, height, DEFAULT_VIEW_BOX_WIDTH, 1.0)
    }

    /// Creates a canvas with a view box `view_box_width` wide and
    /// `floor(y_to_x_ratio · view_box_width)` high (C# `SvgCanvas(title, width, height,
    /// viewBoxWidth, YtoXratio)`).
    pub fn with_view_box(
        title: &str,
        width: &str,
        height: &str,
        view_box_width: i32,
        y_to_x_ratio: f64,
    ) -> Self {
        SvgCanvas {
            title: title.to_owned(),
            svg_width: width.to_owned(),
            svg_height: height.to_owned(),
            view_box_width,
            view_box_height: (y_to_x_ratio * f64::from(view_box_width)).floor() as i32,
            body: String::new(),
        }
    }

    /// The title of the document (C# `Title`).
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The width of the image in HTML/CSS units (C# `SvgWidth`).
    pub fn svg_width(&self) -> &str {
        &self.svg_width
    }

    /// The height of the image in HTML/CSS units (C# `SvgHeight`).
    pub fn svg_height(&self) -> &str {
        &self.svg_height
    }

    /// The width of the view box in drawing coordinates (C# `ViewBoxWidth`).
    pub fn view_box_width(&self) -> i32 {
        self.view_box_width
    }

    /// The height of the view box in drawing coordinates (C# `ViewBoxHeight`).
    pub fn view_box_height(&self) -> i32 {
        self.view_box_height
    }

    /// The SVG document (C# `ToSvg`, `SvgCanvasFactory.ToSvg`).
    pub fn to_svg(&self) -> String {
        let mut out = String::with_capacity(160 + self.title.len() + self.body.len());
        out.push_str("<svg");
        push_attribute(&mut out, "xmlns", SVG_NAMESPACE);
        push_attribute(&mut out, "version", "1.1");
        push_attribute(&mut out, "width", &self.svg_width);
        push_attribute(&mut out, "height", &self.svg_height);
        let view_box = format!("0 0 {} {}", self.view_box_width, self.view_box_height);
        push_attribute(&mut out, "viewBox", &view_box);
        if self.title.is_empty() && self.body.is_empty() {
            out.push_str(" />");
            return out;
        }
        out.push('>');
        if !self.title.is_empty() {
            out.push_str("<title>");
            push_escaped(&mut out, &self.title, false);
            out.push_str("</title>");
        }
        out.push_str(&self.body);
        out.push_str("</svg>");
        out
    }

    /// Applies the stroke style (the dash pattern) scaled to the stroke width (C#
    /// `ApplyLineStyle`).
    fn push_line_style(&mut self, style: ReticleLineStyle, width: f32) {
        if style == ReticleLineStyle::Solid {
            return;
        }
        let w = if width < 1.0 { 1.0 } else { width };
        let dotted = style == ReticleLineStyle::Dotted;
        let mut dash = floor(if dotted { w } else { w * 4.0 });
        let mut gap = floor(if dotted { w * 2.0 } else { w * 3.0 });
        if dash < 1 {
            dash = 1;
        }
        if gap < 1 {
            gap = 1;
        }
        push_attribute(&mut self.body, "stroke-dasharray", &format!("{dash} {gap}"));
        if dotted {
            push_attribute(&mut self.body, "stroke-linecap", "round");
        }
    }

    fn push_number(&mut self, name: &str, value: f32) {
        let _ = write!(self.body, " {name}=\"{}\"", floor(value));
    }

    fn push_text_attribute(&mut self, name: &str, value: &str) {
        push_attribute(&mut self.body, name, value);
    }

    fn start(&mut self, element: &str) {
        self.body.push('<');
        self.body.push_str(element);
    }

    fn end_empty(&mut self) {
        self.body.push_str(" />");
    }
}

impl ReticleCanvas for SvgCanvas {
    type Path = SvgPath;

    fn top(&self) -> f32 {
        0.0
    }

    fn left(&self) -> f32 {
        0.0
    }

    fn bottom(&self) -> f32 {
        self.view_box_height.wrapping_sub(1) as f32
    }

    fn right(&self) -> f32 {
        self.view_box_width.wrapping_sub(1) as f32
    }

    fn width(&self) -> f32 {
        self.view_box_width as f32
    }

    fn height(&self) -> f32 {
        self.view_box_height as f32
    }

    fn clear(&mut self) {
        self.body.clear();
    }

    fn circle(
        &mut self,
        x: f32,
        y: f32,
        radius: f32,
        width: f32,
        fill: bool,
        color: &str,
        style: ReticleLineStyle,
    ) {
        let stroke_width = if width < 1.0 && !fill { 1.0 } else { width };
        self.start("circle");
        self.push_number("cx", x);
        self.push_number("cy", y);
        self.push_number("r", if radius < 0.5 { 1.0 } else { radius });
        self.push_text_attribute("stroke", color);
        self.push_number("stroke-width", stroke_width);
        self.push_text_attribute("fill", if fill { color } else { "none" });
        if !fill {
            self.push_line_style(style, stroke_width);
        }
        self.end_empty();
    }

    fn line(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        width: f32,
        color: &str,
        style: ReticleLineStyle,
    ) {
        let stroke_width = if width < 1.0 { 1.0 } else { width };
        self.start("line");
        self.push_number("x1", x1);
        self.push_number("y1", y1);
        self.push_number("x2", x2);
        self.push_number("y2", y2);
        self.push_text_attribute("stroke", color);
        self.push_number("stroke-width", stroke_width);
        self.push_line_style(style, stroke_width);
        self.end_empty();
    }

    fn rectangle(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        width: f32,
        fill: bool,
        color: &str,
        style: ReticleLineStyle,
    ) {
        let stroke_width = if width < 1.0 && !fill { 1.0 } else { width };
        self.start("rect");
        self.push_number("x", x1);
        self.push_number("y", y1);
        self.push_number("width", x2 - x1);
        self.push_number("height", y2 - y1);
        self.push_text_attribute("stroke", color);
        self.push_number("stroke-width", stroke_width);
        self.push_text_attribute("fill", if fill { color } else { "none" });
        if !fill {
            self.push_line_style(style, stroke_width);
        }
        self.end_empty();
    }

    fn text(&mut self, x: f32, y: f32, height: f32, text: &str, color: &str, anchor: TextAnchor) {
        self.start("text");
        self.push_number("x", x);
        self.push_number("y", y);
        self.push_text_attribute("font-family", "Verdana");
        self.push_number("font-size", height);
        self.push_text_attribute("fill", color);
        self.push_text_attribute(
            "text-anchor",
            match anchor {
                TextAnchor::Left => "start",
                TextAnchor::Center => "middle",
                TextAnchor::Right => "end",
            },
        );
        // the element has a (possibly empty) text node, so it is never written as `<text />`
        self.body.push('>');
        push_escaped(&mut self.body, text, false);
        self.body.push_str("</text>");
    }

    fn create_path(&mut self) -> SvgPath {
        SvgPath::new()
    }

    fn path(
        &mut self,
        path: &SvgPath,
        width: f32,
        fill: bool,
        color: &str,
        style: ReticleLineStyle,
    ) -> Result<(), Error> {
        if fill && !path.is_closed() {
            return Err(Error::InvalidArgument(
                "a path cannot be filled if it is not closed",
            ));
        }
        self.start("path");
        self.push_text_attribute("d", path.svg_path());
        self.push_text_attribute("fill", if fill { color } else { "none" });
        self.push_text_attribute("stroke", if fill { "none" } else { color });
        if !fill {
            self.push_number("stroke-width", width);
            self.push_line_style(style, width);
        }
        self.end_empty();
        Ok(())
    }
}

/// A path of an [`SvgCanvas`]: the SVG path data (the `d` attribute) being built (C#
/// `SvgPath`, internal there).
///
/// Coordinates are written rounded down to integers; segments are separated by a space, except
/// that an arc is appended without one (as C# does: `L7500,5000A2500,2500 0 1,0 2500,5000`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SvgPath {
    path: String,
    closed: bool,
}

impl SvgPath {
    /// Creates an empty path.
    pub fn new() -> Self {
        Self::default()
    }

    /// The SVG path data (C# `GetSvgPath`).
    pub fn svg_path(&self) -> &str {
        &self.path
    }

    /// Whether [`close`](ReticleCanvasPath::close) has been called (C# `Closed`).
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    fn separate(&mut self) {
        if !self.path.is_empty() {
            self.path.push(' ');
        }
    }
}

impl ReticleCanvasPath for SvgPath {
    fn move_to(&mut self, x: f32, y: f32) {
        self.separate();
        let _ = write!(self.path, "M{},{}", floor(x), floor(y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.separate();
        let _ = write!(self.path, "L{},{}", floor(x), floor(y));
    }

    fn arc(&mut self, r: f32, x: f32, y: f32, large_arc: bool, clockwise: bool) {
        let r = floor(r);
        let _ = write!(
            self.path,
            "A{r},{r} 0 {},{} {},{}",
            u8::from(large_arc),
            u8::from(clockwise),
            floor(x),
            floor(y)
        );
    }

    fn close(&mut self) {
        self.closed = true;
        self.separate();
        self.path.push('z');
    }
}

/// C# `(int)Math.Floor((double)value)`; out of range saturates and `NaN` is `0` (the .NET 9+
/// conversion; .NET 8 gives `int.MinValue`).
fn floor(value: f32) -> i32 {
    f64::from(value).floor() as i32
}

/// Appends ` name="value"` with the value escaped.
fn push_attribute(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    push_escaped(out, value, true);
    out.push('"');
}

/// Escapes as the .NET `XmlTextWriter` does, except that a character XML 1.0 does not allow is
/// written as U+FFFD (C# writes a character reference, which is not well-formed).
fn push_escaped(out: &mut String, text: &str, attribute: bool) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            '\n' if attribute => out.push_str("&#xA;"),
            '\r' if attribute => out.push_str("&#xD;"),
            '\t' | '\n' | '\r' => out.push(c),
            '\u{0}'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}' => out.push('\u{FFFD}'),
            _ => out.push(c),
        }
    }
}
