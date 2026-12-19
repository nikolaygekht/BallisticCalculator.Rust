//! The SVG renderer writes exactly what the C# `SvgCanvas` writes.
//!
//! `tests/data/csharp-written/svg/` holds documents written by the C# library 1.1.13 (its
//! `SvgCanvas` is unchanged in 1.1.14) through a one-off .NET 8 console calling
//! `SvgCanvasFactory.Create`, the `IReticleCanvas` methods and `SvgCanvasFactory.ToSvg`, saved
//! as UTF-8 without BOM. Each test here replays the same calls
//! and compares byte for byte. `.gitattributes` keeps the folder verbatim (`-text`):
//! `whitespace.svg` has bare CR and CRLF inside the text.
//!
//! Not in the folder, because the Rust output deliberately differs (see `src/reticle/draw/svg.rs`
//! and the tests at the end of this file): characters XML 1.0 does not allow (C# writes
//! `&#x1;`, `&#x0;`, `&#xFFFE;`, …; Rust writes U+FFFD), and values out of the `i32` range or
//! `NaN` (C# on .NET 8 writes `-2147483648` for all of them, .NET 10 saturates as Rust does).

use ballistic_calculator::reticle::data::{ReticleLineStyle, TextAnchor};
use ballistic_calculator::reticle::draw::{ReticleCanvas, ReticleCanvasPath, SvgCanvas};

use ReticleLineStyle::{Dashed, Dotted, Solid};

fn csharp_svg(name: &str) -> String {
    let path = format!(
        "{}/../../tests/data/csharp-written/svg/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[track_caller]
fn assert_same(name: &str, canvas: &SvgCanvas) {
    let expected = csharp_svg(name);
    let actual = canvas.to_svg();
    assert_eq!(actual, expected, "{name}");
}

#[test]
fn empty_canvas_without_title() {
    assert_same("empty.svg", &SvgCanvas::new("", "2in", "2in"));
}

#[test]
fn title_and_sizes_with_special_characters() {
    let canvas = SvgCanvas::with_view_box(
        "A <b> & \"c\" 'd' > \u{e9} \u{65e5}\u{672c} \u{1F600}",
        "5in&\"<>'",
        "10cm",
        3000,
        0.75,
    );
    assert_same("title.svg", &canvas);
}

#[test]
fn geometry() {
    // printed by the C# console
    let canvas = SvgCanvas::with_view_box("g", "1in", "1in", 3000, 0.75);
    assert_eq!(
        (canvas.top(), canvas.left(), canvas.bottom(), canvas.right()),
        (0.0, 0.0, 2249.0, 2999.0)
    );
    assert_eq!((canvas.width(), canvas.height()), (3000.0, 2250.0));
    let canvas = SvgCanvas::with_view_box("g", "1in", "1in", 1001, 0.3333);
    assert_eq!(
        (canvas.top(), canvas.left(), canvas.bottom(), canvas.right()),
        (0.0, 0.0, 332.0, 1000.0)
    );
    assert_eq!((canvas.width(), canvas.height()), (1001.0, 333.0));
}

#[test]
fn every_primitive() {
    let mut c = SvgCanvas::new("primitives", "2in", "2in");
    // lines
    c.line(1.0, 2.0, 3.0, 4.0, 5.0, "black", Solid);
    c.line(-1.5, -0.2, 2.9999, 1e-3, 0.3, "red", Solid);
    c.line(10.5, 20.5, 30.5, 40.5, 2.7, "#00ff00", Dashed);
    c.line(10.0, 20.0, 30.0, 40.0, 0.2, "blue", Dashed);
    c.line(10.0, 20.0, 30.0, 40.0, 5.0, "blue", Dotted);
    c.line(10.0, 20.0, 30.0, 40.0, 0.4, "blue", Dotted);
    c.line(-0.0001, -1.0, -2.5, -3.5, 1.9, "rgb(1,2,3)", Dotted);
    // circles
    c.circle(1.0, 2.0, 3.0, 4.0, true, "red", Solid);
    c.circle(1.0, 2.0, 3.0, 4.0, false, "red", Solid);
    c.circle(1.0, 2.0, 3.0, 4.0, true, "red", Dashed);
    c.circle(5000.7, -12.3, 0.2, 0.5, false, "green", Dashed);
    c.circle(5000.7, -12.3, 0.49, 0.5, true, "green", Dotted);
    c.circle(7.5, 8.5, 0.5, 2.5, false, "green", Dotted);
    // rectangles
    c.rectangle(10.0, 20.0, 60.0, 90.0, 4.0, true, "green", Solid);
    c.rectangle(10.0, 20.0, 60.0, 90.0, 0.0, false, "green", Solid);
    c.rectangle(1.0, 2.0, 3.0, 4.0, 5.0, false, "red", Dashed);
    c.rectangle(60.5, 90.25, 10.1, 20.9, 0.5, true, "navy", Dotted);
    c.rectangle(-10.5, -20.5, 10.5, 20.5, 3.3, false, "navy", Dotted);
    // texts
    c.text(1.0, 2.0, 3.0, "text", "blue", TextAnchor::Left);
    c.text(1.9, -2.1, 300.5, "left", "blue", TextAnchor::Left);
    c.text(5000.0, 5000.0, 200.0, "center", "black", TextAnchor::Center);
    c.text(9999.9, 0.1, 0.9, "right", "black", TextAnchor::Right);
    c.text(
        100.0,
        200.0,
        50.0,
        "<b> & \"q\" 'a' > \u{e9} \u{65e5}\u{672c} \u{1F600} ]]>",
        "red&<\"'>",
        TextAnchor::Center,
    );
    c.text(100.0, 200.0, 50.0, "", "black", TextAnchor::Left);
    c.text(
        100.0,
        200.0,
        50.0,
        " leading and trailing  ",
        "black",
        TextAnchor::Left,
    );
    // paths
    let mut p = c.create_path();
    p.move_to(2500.0, 5000.0);
    p.line_to(5000.0, 4000.0);
    p.line_to(7500.0, 5000.0);
    p.arc(2500.0, 2500.0, 5000.0, true, false);
    p.close();
    c.path(&p, 0.0, true, "red", Solid).unwrap();

    let mut p = c.create_path();
    p.move_to(-1.5, 2.5);
    p.arc(10.9, 20.1, -30.7, false, true);
    p.arc(10.9, 1.0, 1.0, true, true);
    p.arc(10.9, 2.0, 2.0, false, false);
    p.line_to(0.999, -0.001);
    c.path(&p, 3.6, false, "black", Dashed).unwrap();

    let mut p = c.create_path();
    p.arc(5.0, 6.0, 7.0, false, true);
    p.move_to(1.0, 1.0);
    c.path(&p, 0.3, false, "black", Dotted).unwrap();

    let p = c.create_path();
    c.path(&p, 1.0, false, "black", Solid).unwrap();

    let mut p = c.create_path();
    p.close();
    c.path(&p, 2.0, true, "black", Dashed).unwrap();

    let mut p = c.create_path();
    p.move_to(0.0, 0.0);
    p.line_to(10.0, 0.0);
    p.line_to(10.0, 10.0);
    p.close();
    c.path(&p, 2.0, false, "gray", Solid).unwrap();

    assert_same("primitives.svg", &c);
}

#[test]
fn clear_then_draw_again() {
    let mut c = SvgCanvas::with_view_box("cleared", "2in", "1in", 2000, 0.5);
    c.line(1.0, 2.0, 3.0, 4.0, 5.0, "black", Solid);
    c.text(1.0, 2.0, 3.0, "gone", "black", TextAnchor::Left);
    c.clear();
    c.circle(10.0, 10.0, 5.0, 1.0, false, "black", Solid);
    assert_same("clear.svg", &c);
}

#[test]
fn elements_without_title() {
    let mut c = SvgCanvas::new("", "2in", "2in");
    c.line(1.0, 2.0, 3.0, 4.0, 5.0, "black", Solid);
    assert_same("no-title.svg", &c);
}

#[test]
fn whitespace_in_text_and_attributes() {
    let mut c = SvgCanvas::new("t\ta\nb\rc\r\nd", "2in", "2in");
    c.text(
        1.0,
        2.0,
        3.0,
        "t\ta\nb\rc\r\nd",
        "x\ty\nz\rw",
        TextAnchor::Left,
    );
    assert_same("whitespace.svg", &c);
}

// ---- deliberate differences from C#

const HEADER: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"2in\" \
                      height=\"2in\" viewBox=\"0 0 10000 10000\">";

/// C#: `a&#x1;b&#x1F;c`, `x&#x1;y`, `a&#xFFFE;b&#xFFFF;c…`, `a&#x0;b` — not well-formed XML 1.0.
/// Rust writes U+FFFD instead; U+007F, U+0085 and U+2028 are allowed and written as they are,
/// as C# does.
#[test]
fn characters_not_allowed_in_xml_become_replacement_characters() {
    let mut c = SvgCanvas::new("", "2in", "2in");
    c.text(1.0, 2.0, 3.0, "a\u{1}b\u{1f}c", "x\u{1}y", TextAnchor::Left);
    c.text(
        1.0,
        2.0,
        3.0,
        "a\u{fffe}b\u{ffff}c\u{7f}\u{85}\u{2028}\u{0}",
        "black",
        TextAnchor::Left,
    );
    assert_eq!(
        c.to_svg(),
        format!(
            "{HEADER}<text x=\"1\" y=\"2\" font-family=\"Verdana\" font-size=\"3\" \
             fill=\"x\u{fffd}y\" text-anchor=\"start\">a\u{fffd}b\u{fffd}c</text>\
             <text x=\"1\" y=\"2\" font-family=\"Verdana\" font-size=\"3\" fill=\"black\" \
             text-anchor=\"start\">a\u{fffd}b\u{fffd}c\u{7f}\u{85}\u{2028}\u{fffd}</text></svg>"
        )
    );
}

/// C# .NET 8: every value is `-2147483648`; .NET 10 (and Rust): saturated, `NaN` is `0`.
#[test]
fn values_out_of_the_integer_range_saturate() {
    let mut c = SvgCanvas::new("", "2in", "2in");
    c.line(
        3e9,
        -3e9,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        "black",
        Solid,
    );
    assert_eq!(
        c.to_svg(),
        format!(
            "{HEADER}<line x1=\"2147483647\" y1=\"-2147483648\" x2=\"0\" y2=\"2147483647\" \
             stroke=\"black\" stroke-width=\"1\" /></svg>"
        )
    );
}
