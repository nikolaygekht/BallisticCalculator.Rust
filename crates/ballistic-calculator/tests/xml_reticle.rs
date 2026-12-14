//! Reticle files (`.reticle`, BXml): ports of the C# `ReticleSerializerTest`, the four sample
//! files of the C# `data/reticle/` (copied to `tests/data/reticle/`), and the compatibility
//! with the C# `BallisticXmlSerializer` / `BallisticXmlDeserializer` 1.1.13.
//!
//! `tests/data/csharp-written/reticle/` holds files the C# library wrote (a one-off .NET 8
//! console): the four samples read and written back by C# (`bdc`, `chevron`, `mildot`,
//! `segmented`), the C# `MilDotReticle` (`mildot-class`, without the upper BDC points: C#
//! defect #1), and two reticles built in C# to cover what the samples do not (`features`:
//! every element kind and optional attribute, line styles, anchors, an empty path, escaping,
//! `E` notation, no zero point, no BDC points; `features-zero`: no elements, BDC points). Rust
//! reads them and writes them back byte for byte.
//!
//! The C# tests serialize single elements; the BXml form of a single element is not public
//! here, so they go through a reticle holding the element.

use std::path::{Path, PathBuf};

use ballistic_calculator::Error;
use ballistic_calculator::reticle::data::*;
use ballistic_calculator::reticle::mil_dot_reticle;
use ballistic_calculator::xml::{read_reticle, read_reticle_from, write_reticle};
use gehtsoft_measurements::*;

fn data_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data")
        .join(relative)
}

fn read_file(relative: &str) -> ReticleDefinition {
    let path = data_path(relative);
    let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    read_reticle_from(file).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The text of a C#-written file with `\r\n` line ends whatever the checkout did.
fn csharp_text(relative: &str) -> String {
    let path = data_path(relative);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn pos(x: f64, y: f64, unit: AngularUnit) -> ReticlePosition {
    ReticlePosition::from_values(x, y, unit)
}

fn round_trip(reticle: &ReticleDefinition) -> ReticleDefinition {
    read_reticle(&write_reticle(reticle)).unwrap()
}

/// A reticle holding one element (the C# tests serialize the element alone).
fn holding(element: impl Into<ReticleElement>) -> ReticleDefinition {
    let mut reticle = ReticleDefinition::new("holder", pos(10.0, 10.0, AngularUnit::Mil));
    reticle.elements.push(element.into());
    reticle
}

// ------------------------------------------------------------------------------------------
// ReticleSerializerTest

#[test]
fn round_trip_bdc() {
    let bdc = ReticleBulletDropCompensatorPoint::new(
        ReticlePosition::new(AngularUnit::MOA.new(1.0), AngularUnit::MOA.new(2.0)),
        AngularUnit::Mil.new(5.0),
        // C# leaves the text height at its default
        AngularUnit::Radian.new(0.0),
    );
    let mut reticle = ReticleDefinition::new("holder", pos(10.0, 10.0, AngularUnit::Mil));
    reticle.bullet_drop_compensator.push(bdc.clone());
    let bdc2 = &round_trip(&reticle).bullet_drop_compensator[0];
    assert_eq!(bdc2.position.x, bdc.position.x);
    assert_eq!(bdc2.position.y, bdc.position.y);
    assert_eq!(bdc2.text_offset, bdc.text_offset);
    assert_eq!(*bdc2, bdc);
}

#[test]
fn round_trip_path() {
    let path = ReticlePath {
        fill: Some(true),
        color: Some("red".into()),
        line_width: Some(AngularUnit::MOA.new(5.0)),
        elements: vec![
            ReticlePathElement::MoveTo {
                position: pos(10.0, 20.0, AngularUnit::MOA),
            },
            ReticlePathElement::LineTo {
                position: pos(15.0, 25.0, AngularUnit::MOA),
            },
            ReticlePathElement::Arc {
                position: pos(25.0, 35.0, AngularUnit::MOA),
                radius: AngularUnit::MOA.new(5.0),
                clockwise: false,
                major_arc: false,
            },
        ],
        ..ReticlePath::new()
    };
    let reticle = round_trip(&holding(path.clone()));
    let ReticleElement::Path(path2) = &reticle.elements[0] else {
        panic!("not a path: {:?}", reticle.elements[0]);
    };
    assert_eq!(path2.fill, Some(true));
    assert_eq!(path2.color.as_deref(), Some("red"));
    assert_eq!(path2.line_width, Some(AngularUnit::MOA.new(5.0)));
    assert_eq!(path2.elements.len(), 3);
    assert!(matches!(
        path2.elements[0],
        ReticlePathElement::MoveTo { .. }
    ));
    assert_eq!(
        path2.elements[0].position(),
        pos(10.0, 20.0, AngularUnit::MOA)
    );
    assert!(matches!(
        path2.elements[1],
        ReticlePathElement::LineTo { .. }
    ));
    assert_eq!(
        path2.elements[1].position(),
        pos(15.0, 25.0, AngularUnit::MOA)
    );
    let ReticlePathElement::Arc {
        position,
        radius,
        clockwise,
        major_arc,
    } = path2.elements[2]
    else {
        panic!("not an arc: {:?}", path2.elements[2]);
    };
    assert_eq!(position, pos(25.0, 35.0, AngularUnit::MOA));
    assert_eq!(radius, AngularUnit::MOA.new(5.0));
    assert!(!clockwise);
    assert!(!major_arc);
    assert_eq!(*path2, path);
}

#[test]
fn round_trip_line_style() {
    let line = ReticleLine {
        color: Some("gray".into()),
        line_width: Some(AngularUnit::Mil.new(1.5)),
        line_style: Some(ReticleLineStyle::Dashed),
        ..ReticleLine::new(
            pos(1.0, 2.0, AngularUnit::Mil),
            pos(3.0, 4.0, AngularUnit::Mil),
        )
    };
    let reticle = round_trip(&holding(line.clone()));
    let ReticleElement::Line(line2) = &reticle.elements[0] else {
        panic!("not a line");
    };
    assert_eq!(line2.line_style, Some(ReticleLineStyle::Dashed));
    assert_eq!(*line2, line);
}

#[test]
fn round_trip_line_style_defaults_to_none() {
    let line = ReticleLine::new(
        pos(1.0, 2.0, AngularUnit::Mil),
        pos(3.0, 4.0, AngularUnit::Mil),
    );
    let reticle = round_trip(&holding(line));
    let ReticleElement::Line(line2) = &reticle.elements[0] else {
        panic!("not a line");
    };
    assert_eq!(line2.line_style, None);
}

#[test]
fn round_trip_reticle_elements() {
    let mut reticle = ReticleDefinition::new("Test Reticle", pos(150.0, 175.0, AngularUnit::MOA));
    reticle.zero = Some(pos(75.0, 100.0, AngularUnit::MOA));
    reticle
        .bullet_drop_compensator
        .push(ReticleBulletDropCompensatorPoint::new(
            pos(0.0, -5.0, AngularUnit::MOA),
            AngularUnit::MOA.new(2.0),
            AngularUnit::Radian.new(0.0),
        ));
    reticle.elements.push(
        ReticleLine {
            color: Some("gray".into()),
            line_width: Some(AngularUnit::Mil.new(1.5)),
            ..ReticleLine::new(
                pos(1.0, 2.0, AngularUnit::Mil),
                pos(3.0, 4.0, AngularUnit::Mil),
            )
        }
        .into(),
    );
    reticle.elements.push(
        ReticleRectangle {
            color: Some("gray".into()),
            fill: Some(true),
            line_width: Some(AngularUnit::Mil.new(1.5)),
            ..ReticleRectangle::new(
                pos(7.0, 8.0, AngularUnit::Mil),
                pos(0.5, 0.75, AngularUnit::Mil),
            )
        }
        .into(),
    );
    reticle.elements.push(
        ReticleText {
            color: Some("black".into()),
            ..ReticleText::new(
                pos(0.0, -7.0, AngularUnit::MOA),
                AngularUnit::MOA.new(1.0),
                "Text",
            )
        }
        .into(),
    );
    reticle.elements.push(
        ReticleCircle {
            fill: Some(false),
            line_width: Some(AngularUnit::MOA.new(0.25)),
            color: Some("black".into()),
            ..ReticleCircle::new(pos(5.0, 6.0, AngularUnit::MOA), AngularUnit::MOA.new(1.5))
        }
        .into(),
    );

    let reticle2 = round_trip(&reticle);
    assert_eq!(reticle2.name, "Test Reticle");
    assert_eq!(reticle2.size.x, AngularUnit::MOA.new(150.0));
    assert_eq!(reticle2.size.y, AngularUnit::MOA.new(175.0));
    let zero = reticle2.zero.expect("a zero point");
    assert_eq!(zero.x, AngularUnit::MOA.new(75.0));
    assert_eq!(zero.y, AngularUnit::MOA.new(100.0));

    assert_eq!(reticle2.bullet_drop_compensator.len(), 1);
    let bdc = &reticle2.bullet_drop_compensator[0];
    assert_eq!(bdc.position.x, AngularUnit::MOA.new(0.0));
    assert_eq!(bdc.position.y, AngularUnit::MOA.new(-5.0));
    assert_eq!(bdc.text_offset, AngularUnit::MOA.new(2.0));

    assert_eq!(reticle2.elements.len(), 4);
    assert!(matches!(reticle2.elements[0], ReticleElement::Line(_)));
    assert!(matches!(reticle2.elements[1], ReticleElement::Rectangle(_)));
    assert!(matches!(reticle2.elements[2], ReticleElement::Text(_)));
    assert!(matches!(reticle2.elements[3], ReticleElement::Circle(_)));
    assert_eq!(reticle2, reticle);
}

// ------------------------------------------------------------------------------------------
// the sample files

#[test]
fn sample_files_read() {
    let cases = [
        (
            "bdc",
            "BDC Reticle",
            (140.0, 190.0, AngularUnit::MOA),
            (70.0, 77.0),
            29,
            8,
        ),
        (
            "chevron",
            "Chevron Reticle",
            (14.0, 20.0, AngularUnit::Mil),
            (7.0, 7.0),
            11,
            5,
        ),
        (
            "mildot",
            "Mil-Dot Reticle",
            (12.0, 12.0, AngularUnit::MRad),
            (6.0, 6.0),
            23,
            4,
        ),
        (
            "segmented",
            "Segmented Center Reticle",
            (170.0, 170.0, AngularUnit::MOA),
            (85.0, 85.0),
            26,
            5,
        ),
    ];
    for (file, name, (w, h, unit), (zx, zy), elements, bdc) in cases {
        let r = read_file(&format!("reticle/{file}.reticle"));
        assert_eq!(r.name, name, "{file}");
        assert_eq!(r.size, pos(w, h, unit), "{file}");
        assert_eq!(r.zero, Some(pos(zx, zy, unit)), "{file}");
        assert_eq!(r.elements.len(), elements, "{file}");
        assert_eq!(r.bullet_drop_compensator.len(), bdc, "{file}");
    }
}

#[test]
fn sample_chevron_details() {
    let r = read_file("reticle/chevron.reticle");
    // mixed units within one element
    assert_eq!(
        r.elements[0].to_string(),
        "Line(s=(0mil:-4.1moa),e=(0mil:-12.6moa),w=0.4moa,c=red,ls=null)"
    );
    assert_eq!(
        r.elements[8].to_string(),
        "Text(p=(2.5moa:-8.6moa),h=1.4moa,t=4,c=red,a=default)"
    );
    let ReticleElement::Path(path) = &r.elements[10] else {
        panic!("not a path: {}", r.elements[10]);
    };
    assert_eq!(path.fill, Some(true));
    assert_eq!(path.color.as_deref(), Some("red"));
    assert_eq!(path.elements.len(), 6);
    // `-2.0moa` in the file
    assert_eq!(
        path.elements[5].to_string(),
        "L(0moa:-2moa)",
        "{}",
        path.elements[5]
    );
    assert_eq!(
        r.bullet_drop_compensator[4].to_string(),
        "Bdc(p=(0moa:-26.4moa),o=3.5moa,h=1.4moa)"
    );
}

#[test]
fn sample_segmented_details() {
    let r = read_file("reticle/segmented.reticle");
    let ReticleElement::Path(path) = &r.elements[20] else {
        panic!("not a path: {}", r.elements[20]);
    };
    assert_eq!(
        path.to_string(),
        "Path(w=null,c=green,f=true,ls=null,[M(28moa:12.5moa),L(32moa:12.5moa),\
         A((12.5moa:32moa),33.9moa,min,ccw),L(12.5moa:28moa),A((28moa:12.5moa),31.1moa,min,cw)])"
    );
    // `4.0moa` in the file
    assert_eq!(
        r.elements[25].to_string(),
        "Text(p=(3.5moa:-35.2moa),h=4moa,t=6,c=black,a=default)"
    );
}

#[test]
fn sample_bdc_details() {
    let r = read_file("reticle/bdc.reticle");
    assert_eq!(
        r.elements[10].to_string(),
        "Circle(p=(0moa:-25.5moa),r=3.5moa,w=0.25moa,c=black,f=false,ls=null)"
    );
    let ys: Vec<f64> = r
        .bullet_drop_compensator
        .iter()
        .map(|p| p.position.y.value())
        .collect();
    assert_eq!(ys, [-5.75, -8.9, -13.5, -19.0, -25.5, -35.0, -46.5, -59.0]);
}

/// The sample `mildot.reticle` and the C# `MilDotReticle` are the C# Mil-Dot; the Rust one has
/// the same elements and adds the BDC points above the center (C# defect #1 fixed).
#[test]
fn mil_dot_sample_is_the_csharp_mil_dot_without_the_upper_bdc_points() {
    let mut expected = mil_dot_reticle();
    let upper = expected.bullet_drop_compensator.split_off(4);
    assert!(upper.iter().all(|p| p.position.y.value() > 0.0));
    assert!(
        expected
            .bullet_drop_compensator
            .iter()
            .all(|p| p.position.y.value() < 0.0)
    );
    assert_eq!(read_file("reticle/mildot.reticle"), expected);
    assert_eq!(
        read_reticle(&csharp_text("csharp-written/reticle/mildot-class.reticle")).unwrap(),
        expected
    );
    // so the C#-written Mil-Dot is exactly the Rust one without its last four BDC lines
    let full = write_reticle(&mil_dot_reticle());
    let csharp = csharp_text("csharp-written/reticle/mildot-class.reticle");
    assert_eq!(write_reticle(&expected), csharp);
    let extra: Vec<&str> = full
        .lines()
        .filter(|line| !csharp.lines().any(|l| l == *line))
        .collect();
    assert_eq!(
        extra,
        [1, 2, 3, 4].map(|i| format!(
            "    <bdc position-x=\"0mrad\" position-y=\"{i}mrad\" text-offset=\"1mrad\" text-height=\"0.3mrad\" />"
        ))
    );
}

// ------------------------------------------------------------------------------------------
// C# compatibility

/// The raw samples (hand-written: blank lines, `4.0moa`, mixed indentation) written by Rust are
/// exactly what C# writes for them.
#[test]
fn samples_convert_exactly_as_csharp() {
    for name in ["bdc", "chevron", "mildot", "segmented"] {
        let reticle = read_file(&format!("reticle/{name}.reticle"));
        let expected = csharp_text(&format!("csharp-written/reticle/{name}.reticle"));
        assert_eq!(write_reticle(&reticle), expected, "{name}");
        assert_eq!(read_reticle(&expected).unwrap(), reticle, "{name}");
    }
}

/// Every C#-written file reads and writes back byte for byte.
#[test]
fn csharp_files_write_back_identically() {
    let dir = data_path("csharp-written/reticle");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".reticle"))
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "bdc.reticle",
            "chevron.reticle",
            "features-zero.reticle",
            "features.reticle",
            "mildot-class.reticle",
            "mildot.reticle",
            "segmented.reticle"
        ]
    );
    for name in names {
        let text = csharp_text(&format!("csharp-written/reticle/{name}"));
        let reticle = read_reticle(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(write_reticle(&reticle), text, "{name}");
    }
}

/// `features.reticle` reads as C# reads it: the C# `ToString()` of its elements (printed by the
/// .NET console that wrote the file).
#[test]
fn csharp_features_read_as_in_csharp() {
    let r = read_reticle(&csharp_text("csharp-written/reticle/features.reticle")).unwrap();
    assert_eq!(
        r.name,
        "A & B <\"quoted\"> 'apos' \u{dc}n\u{ef}c\u{f6}d\u{e9} \u{2713} \u{1F600} line1\nline2\ttab"
    );
    assert_eq!(r.size.y.value().to_bits(), 1.5e21f64.to_bits());
    assert_eq!(r.zero, None);
    assert_eq!(r.bullet_drop_compensator, []);
    let csharp = [
        "Line(s=(1mil:2mil),e=(-3.25mil:1E-07mil),w=0.30000000000000004mrad,c=dark<red>,ls=Dashed)",
        "Line(s=(0°:0°),e=(1in/100yd:1in/100yd),w=null,c=null,ls=null)",
        "Line(s=(5cm/100m:6cm/100m),e=(7ths:8ths),w=null,c=null,ls=Solid)",
        "Circle(p=(0.5mrad:-0.5mrad),r=2mrad,w=0.01mrad,c=blue,f=false,ls=Dotted)",
        "Circle(p=(1%:1%),r=12345678901.5rad,w=null,c=null,f=null,ls=null)",
        "Rectangle(p=(-1moa:1moa),s=(2moa:2moa),w=0.25moa,c=green,f=true,ls=Solid)",
        "Rectangle(p=(3mil:4mil),s=(0.5mil:0.75mil),w=null,c=null,f=null,ls=null)",
        "Text(p=(1moa:-7moa),h=1moa,t=Text,c=black,a=Center)",
        "Text(p=(2moa:-8moa),h=1.5moa,t=<10> & \"x\"\n\ty,c=null,a=Left)",
        "Text(p=(3moa:-9moa),h=2moa,t=,c=,a=Right)",
        "Text(p=(4moa:-10moa),h=2moa,t=no anchor,c=null,a=default)",
        "Path(w=null,c=null,f=null,ls=null)",
        "Path(w=0.4moa,c=red,f=false,ls=Dashed,[M(28moa:12.5moa),L(32moa:12.5moa),\
         A((12.5moa:32moa),33.9moa,maj,cw),A((28moa:12.5moa),31.1moa,min,ccw)])",
    ];
    let rust: Vec<String> = r.elements.iter().map(ToString::to_string).collect();
    assert_eq!(rust, csharp);

    let r = read_reticle(&csharp_text("csharp-written/reticle/features-zero.reticle")).unwrap();
    assert_eq!(r.name, "");
    assert_eq!(r.zero, Some(pos(5.0, 10.0, AngularUnit::Mil)));
    assert_eq!(r.elements, []);
    let rust: Vec<String> = r
        .bullet_drop_compensator
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        rust,
        [
            "Bdc(p=(0mil:-1mil),o=-0.25mil,h=0.5mil)",
            "Bdc(p=(0.125moa:2moa),o=1mrad,h=0.3mrad)"
        ]
    );
}

// ------------------------------------------------------------------------------------------
// reading details and errors

#[test]
fn reads_with_a_byte_order_mark_and_a_declaration() {
    let text = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- c -->\n\
                <reticle name=\"r\" size-x=\"1mil\" size-y=\"2mil\"><elements/></reticle>\n";
    let r = read_reticle(text).unwrap();
    assert_eq!(r.size, pos(1.0, 2.0, AngularUnit::Mil));
    let r2 = read_reticle_from(text.as_bytes()).unwrap();
    assert_eq!(r2, r);
}

/// C# reads what it can: a root or an element by `data-type`, `<bdc>` children of any name,
/// booleans `== "true"`, enumeration numbers and white space, the C# names only.
#[test]
fn reads_like_the_csharp_deserializer() {
    let r = read_reticle(
        r#"<root data-type="reticle" name="r" size-x="1mil" size-y="1mil" unknown="x">
             <elements>
               <whatever data-type="reticle-circle" center-x="0mil" center-y="0mil" radius="1mil"
                         fill="True" line-style=" 2 " />
               <reticle-text position-x="0mil" position-y="0mil" text-height="1mil" text="t"
                             anchor="2" />
               <reticle-line start-x="0mil" start-y="0mil" end-x="1mil" end-y="1mil"
                             line-style="Dashed"><child /></reticle-line>
               <reticle-path fill="true"><elements>
                 <reticle-path-arc radius="1mil" clockwise="1" major-arc="true"
                                   position-x="1mil" position-y="1mil" />
               </elements></reticle-path>
               text is ignored
             </elements>
             <bdc>
               <point position-x="0mil" position-y="-1mil" text-offset="1mil" text-height="1mil" />
             </bdc>
           </root>"#,
    )
    .unwrap();
    let texts: Vec<String> = r.elements.iter().map(ToString::to_string).collect();
    assert_eq!(
        texts,
        [
            "Circle(p=(0mil:0mil),r=1mil,w=null,c=null,f=false,ls=Dotted)",
            "Text(p=(0mil:0mil),h=1mil,t=t,c=null,a=Center)",
            "Line(s=(0mil:0mil),e=(1mil:1mil),w=null,c=null,ls=Dashed)",
            "Path(w=null,c=null,f=true,ls=null,[A((1mil:1mil),1mil,maj,ccw)])",
        ]
    );
    assert_eq!(r.bullet_drop_compensator.len(), 1);
    assert_eq!(r.zero, None);
}

#[track_caller]
fn read_error(text: &str) -> String {
    match read_reticle(text) {
        Err(Error::InvalidXml(detail)) => detail,
        other => panic!("expected InvalidXml, got {other:?}"),
    }
}

#[test]
fn reading_errors() {
    let ok_head = r#"<reticle name="r" size-x="1mil" size-y="1mil">"#;
    let with_element = |element: &str| format!("{ok_head}<elements>{element}</elements></reticle>");
    let cases: Vec<(String, &str)> = vec![
        ("not xml".into(), ""),
        ("<reticle name=\"r\"".into(), ""),
        ("<a/><b/>".into(), "more than one root element"),
        (
            r#"<ammunition-library-entry name="x"/>"#.into(),
            "`ammunition-library-entry` is not a reticle",
        ),
        (
            r#"<reticle size-x="1mil" size-y="1mil"><elements/></reticle>"#.into(),
            "`reticle` has no `name`",
        ),
        (
            r#"<reticle name="r"><elements/></reticle>"#.into(),
            "`reticle` has no `size`",
        ),
        (
            r#"<reticle name="r" size-x="1mil"><elements/></reticle>"#.into(),
            "`reticle` has no `size-y`",
        ),
        (
            r#"<reticle name="r" size-x="1mil" size-y="1mil" zero-x="1mil"><elements/></reticle>"#
                .into(),
            "`reticle` has no `zero-y`",
        ),
        (
            r#"<reticle name="r" size-x="1mil" size-y="1xx"><elements/></reticle>"#.into(),
            "`size-y`: `1xx` is not a measurement",
        ),
        (
            r#"<reticle name="r" size-x="1mil" size-y="1mil"><bdc/></reticle>"#.into(),
            "`reticle` has no `elements`",
        ),
        (
            with_element("<reticle-ellipse/>"),
            "`reticle-ellipse` is not a reticle element",
        ),
        (
            with_element(r#"<reticle-line start-x="0mil" start-y="0mil" />"#),
            "`reticle-line` has no `end`",
        ),
        (
            with_element(
                r#"<reticle-line start-x="0mil" start-y="0mil" end-x="0mil" end-y="0mil" line-style="dashed" />"#,
            ),
            "`line-style`: `dashed` is not a line style",
        ),
        (
            with_element(
                r#"<reticle-line start-x="0mil" start-y="0mil" end-x="0mil" end-y="0mil" line-style="3" />"#,
            ),
            "`line-style`: `3` is not a line style",
        ),
        (
            with_element(
                r#"<reticle-line start-x="0mil" start-y="0mil" end-x="0mil" end-y="0mil" line-width="" />"#,
            ),
            "`line-width`: `` is not a measurement",
        ),
        (
            with_element(
                r#"<reticle-text position-x="0mil" position-y="0mil" text-height="1mil" />"#,
            ),
            "`reticle-text` has no `text`",
        ),
        (
            with_element(
                r#"<reticle-text position-x="0mil" position-y="0mil" text-height="1mil" text="" anchor="Middle" />"#,
            ),
            "`anchor`: `Middle` is not a text anchor",
        ),
        (
            with_element("<reticle-path/>"),
            "`reticle-path` has no `elements`",
        ),
        (
            with_element("<reticle-path><elements><reticle-path-close/></elements></reticle-path>"),
            "`reticle-path-close` is not a reticle path element",
        ),
        (
            with_element(
                r#"<reticle-path><elements><reticle-path-arc radius="1mil" major-arc="true" position-x="0mil" position-y="0mil"/></elements></reticle-path>"#,
            ),
            "`reticle-path-arc` has no `clockwise`",
        ),
        (
            format!(
                r#"{ok_head}<elements/><bdc><bdc position-x="0mil" position-y="0mil" text-offset="1mil"/></bdc></reticle>"#
            ),
            "`bdc` has no `text-height`",
        ),
    ];
    for (text, expected) in cases {
        let detail = read_error(&text);
        assert!(detail.contains(expected), "{text}: {detail}");
    }
}

#[test]
fn reading_from_invalid_utf8_is_an_error() {
    assert!(matches!(
        read_reticle_from(&b"<reticle name=\"\xff\"/>"[..]),
        Err(Error::InvalidXml(_))
    ));
}

/// Writing escapes like the .NET `XmlTextWriter` and reads back to the same reticle.
#[test]
fn writing_escapes_and_round_trips() {
    let mut reticle =
        ReticleDefinition::new("a&b <c> \"d\"\r\n\te", pos(1.0, 1.0, AngularUnit::Mil));
    reticle.elements.push(
        ReticleText {
            color: Some("x\u{1}y".into()),
            ..ReticleText::new(
                pos(0.0, 0.0, AngularUnit::Mil),
                AngularUnit::Mil.new(1.0),
                "]]>'",
            )
        }
        .into(),
    );
    let text = write_reticle(&reticle);
    assert!(
        text.starts_with(
            "<reticle name=\"a&amp;b &lt;c&gt; &quot;d&quot;&#xD;&#xA;\te\" size-x=\"1mil\" size-y=\"1mil\">\r\n"
        ),
        "{text}"
    );
    assert!(
        text.contains(" text=\"]]&gt;'\" text-color=\"x&#x1;y\" />"),
        "{text}"
    );
    assert_eq!(read_reticle(&text).unwrap(), reticle);
}
