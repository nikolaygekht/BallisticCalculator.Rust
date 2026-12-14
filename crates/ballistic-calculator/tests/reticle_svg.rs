//! Ports `BallisticCalculator.Test/Reticle/SvgControllerTest.cs`.
//!
//! The C# tests parse the document and check the attributes of one element; here the element is
//! compared as written (attribute order included), which also checks that it is a child of
//! `<svg>` (C# `xe.Parent.Name == svg`).
//!
//! Not ported, because the check is done by the compiler: `Factory_ToSvg_RejectsForeignCanvas`
//! (`to_svg` is a method of `SvgCanvas`, there is no foreign canvas to pass) and the C#
//! `SvgCanvas.Path` rejection of a path "not created by SvgCanvas.CreatePath" (the path argument
//! is the canvas' associated `Path` type). `SvgCanvasFactory.Create` is `SvgCanvas::new`.

use ballistic_calculator::Error;
use ballistic_calculator::reticle::data::{ReticleLineStyle, TextAnchor};
use ballistic_calculator::reticle::draw::{ReticleCanvas, ReticleCanvasPath, SvgCanvas, SvgPath};

const PREFIX: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"2in\" \
                      height=\"2in\" viewBox=\"0 0 10000 10000\"><title>test</title>";

fn canvas() -> SvgCanvas {
    SvgCanvas::new("test", "2in", "2in")
}

/// The children of `<svg>` after the title.
fn body(canvas: &SvgCanvas) -> String {
    let svg = canvas.to_svg();
    let rest = svg
        .strip_prefix(PREFIX)
        .unwrap_or_else(|| panic!("unexpected prefix: {svg}"));
    rest.strip_suffix("</svg>")
        .unwrap_or_else(|| panic!("unexpected end: {svg}"))
        .to_owned()
}

#[test]
fn prefix() {
    let canvas = canvas();
    assert_eq!(canvas.to_svg(), format!("{PREFIX}</svg>"));
}

#[test]
fn line() {
    let mut canvas = canvas();
    canvas.line(1.0, 2.0, 3.0, 4.0, 5.0, "black", ReticleLineStyle::Solid);
    assert_eq!(
        body(&canvas),
        "<line x1=\"1\" y1=\"2\" x2=\"3\" y2=\"4\" stroke=\"black\" stroke-width=\"5\" />"
    );
}

#[test]
fn line_solid_has_no_dash_array() {
    let mut canvas = canvas();
    canvas.line(1.0, 2.0, 3.0, 4.0, 5.0, "black", ReticleLineStyle::Solid);
    let body = body(&canvas);
    assert!(!body.contains("stroke-dasharray"), "{body}");
    assert!(!body.contains("stroke-linecap"), "{body}");
}

#[test]
fn line_dashed_has_dash_array() {
    let mut canvas = canvas();
    canvas.line(1.0, 2.0, 3.0, 4.0, 5.0, "black", ReticleLineStyle::Dashed);
    assert_eq!(
        body(&canvas),
        "<line x1=\"1\" y1=\"2\" x2=\"3\" y2=\"4\" stroke=\"black\" stroke-width=\"5\" \
         stroke-dasharray=\"20 15\" />"
    );
}

#[test]
fn line_dotted_has_dash_array_and_round_cap() {
    let mut canvas = canvas();
    canvas.line(1.0, 2.0, 3.0, 4.0, 5.0, "black", ReticleLineStyle::Dotted);
    assert_eq!(
        body(&canvas),
        "<line x1=\"1\" y1=\"2\" x2=\"3\" y2=\"4\" stroke=\"black\" stroke-width=\"5\" \
         stroke-dasharray=\"5 10\" stroke-linecap=\"round\" />"
    );
}

#[test]
fn circle_filled_ignores_line_style() {
    let mut canvas = canvas();
    canvas.circle(1.0, 2.0, 3.0, 4.0, true, "red", ReticleLineStyle::Dashed);
    let body = body(&canvas);
    assert!(body.starts_with("<circle "), "{body}");
    assert!(!body.contains("stroke-dasharray"), "{body}");
}

#[test]
fn rectangle_dashed_has_dash_array() {
    let mut canvas = canvas();
    canvas.rectangle(
        1.0,
        2.0,
        3.0,
        4.0,
        5.0,
        false,
        "red",
        ReticleLineStyle::Dashed,
    );
    assert_eq!(
        body(&canvas),
        "<rect x=\"1\" y=\"2\" width=\"2\" height=\"2\" stroke=\"red\" stroke-width=\"5\" \
         fill=\"none\" stroke-dasharray=\"20 15\" />"
    );
}

#[test]
fn text() {
    let mut canvas = canvas();
    // the C# overload without an anchor
    canvas.text(1.0, 2.0, 3.0, "text", "blue", TextAnchor::Left);
    assert_eq!(
        body(&canvas),
        "<text x=\"1\" y=\"2\" font-family=\"Verdana\" font-size=\"3\" fill=\"blue\" \
         text-anchor=\"start\">text</text>"
    );
}

#[test]
fn circle_filled() {
    let mut canvas = canvas();
    canvas.circle(1.0, 2.0, 3.0, 4.0, true, "red", ReticleLineStyle::Solid);
    assert_eq!(
        body(&canvas),
        "<circle cx=\"1\" cy=\"2\" r=\"3\" stroke=\"red\" stroke-width=\"4\" fill=\"red\" />"
    );
}

#[test]
fn circle_not_filled() {
    let mut canvas = canvas();
    canvas.circle(1.0, 2.0, 3.0, 4.0, false, "red", ReticleLineStyle::Solid);
    assert_eq!(
        body(&canvas),
        "<circle cx=\"1\" cy=\"2\" r=\"3\" stroke=\"red\" stroke-width=\"4\" fill=\"none\" />"
    );
}

#[test]
fn rectangle_filled() {
    let mut canvas = canvas();
    canvas.rectangle(
        10.0,
        20.0,
        60.0,
        90.0,
        4.0,
        true,
        "green",
        ReticleLineStyle::Solid,
    );
    assert_eq!(
        body(&canvas),
        "<rect x=\"10\" y=\"20\" width=\"50\" height=\"70\" stroke=\"green\" \
         stroke-width=\"4\" fill=\"green\" />"
    );
}

#[test]
fn rectangle_not_filled_forces_minimum_stroke_width() {
    let mut canvas = canvas();
    canvas.rectangle(
        10.0,
        20.0,
        60.0,
        90.0,
        0.0,
        false,
        "green",
        ReticleLineStyle::Solid,
    );
    assert_eq!(
        body(&canvas),
        "<rect x=\"10\" y=\"20\" width=\"50\" height=\"70\" stroke=\"green\" \
         stroke-width=\"1\" fill=\"none\" />"
    );
}

#[test]
fn factory_create_and_to_svg() {
    let canvas = SvgCanvas::new("factory", "3in", "3in");
    assert_eq!(
        canvas.to_svg(),
        "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"3in\" \
         height=\"3in\" viewBox=\"0 0 10000 10000\"><title>factory</title></svg>"
    );
}

#[test]
fn path_fill_not_closed_throws() {
    let mut canvas = canvas();
    let mut path = canvas.create_path();
    path.move_to(0.0, 0.0);
    path.line_to(100.0, 100.0);
    // no close() -> filling an open path is invalid
    assert!(matches!(
        canvas.path(&path, 1.0, true, "red", ReticleLineStyle::Solid),
        Err(Error::InvalidArgument(_))
    ));
    // and nothing is drawn
    assert_eq!(body(&canvas), "");
}

#[test]
fn path() {
    let mut canvas = canvas();
    let mut path = canvas.create_path();
    path.move_to(2500.0, 5000.0);
    path.line_to(5000.0, 4000.0);
    path.line_to(7500.0, 5000.0);
    path.arc(2500.0, 2500.0, 5000.0, true, false);
    path.close();
    canvas
        .path(&path, 0.0, true, "red", ReticleLineStyle::Solid)
        .unwrap();
    assert_eq!(
        body(&canvas),
        "<path d=\"M2500,5000 L5000,4000 L7500,5000A2500,2500 0 1,0 2500,5000 z\" \
         fill=\"red\" stroke=\"none\" />"
    );
}

// ---- beyond the C# tests

/// The canvas is usable through the trait, also as a trait object.
#[test]
fn draw_through_the_trait() {
    fn draw(canvas: &mut dyn ReticleCanvas<Path = SvgPath>) -> Result<(), Error> {
        let mut path = canvas.create_path();
        path.move_to(canvas.left(), canvas.top());
        path.line_to(canvas.right(), canvas.bottom());
        canvas.path(&path, 2.0, false, "black", ReticleLineStyle::Dotted)
    }
    let mut canvas = canvas();
    draw(&mut canvas).unwrap();
    assert_eq!(
        body(&canvas),
        "<path d=\"M0,0 L9999,9999\" fill=\"none\" stroke=\"black\" stroke-width=\"2\" \
         stroke-dasharray=\"2 4\" stroke-linecap=\"round\" />"
    );
}

#[test]
fn path_state() {
    let mut path = SvgPath::new();
    assert!(!path.is_closed());
    assert_eq!(path.svg_path(), "");
    path.move_to(1.5, -1.5);
    path.close();
    assert!(path.is_closed());
    assert_eq!(path.svg_path(), "M1,-2 z");
}

#[test]
fn canvas_properties() {
    let canvas = SvgCanvas::with_view_box("t", "4cm", "3cm", 4000, 0.75);
    assert_eq!(canvas.title(), "t");
    assert_eq!(canvas.svg_width(), "4cm");
    assert_eq!(canvas.svg_height(), "3cm");
    assert_eq!(canvas.view_box_width(), 4000);
    assert_eq!(canvas.view_box_height(), 3000);
    let canvas = SvgCanvas::new("t", "4cm", "3cm");
    assert_eq!(
        (canvas.view_box_width(), canvas.view_box_height()),
        (10000, 10000)
    );
}
