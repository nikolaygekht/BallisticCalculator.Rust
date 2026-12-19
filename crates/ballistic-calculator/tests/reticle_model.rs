//! The reticle model: ports of the C# `BallisticCalculator.Test/Reticle/` tests `ElementFormatter`,
//! `Equality`, `Clone` and `CollectionAndClone`, the Mil-Dot reticle (with the fix of C#
//! `CLAUDE/DEFECTS.md` #1), and JSON.
//!
//! Not portable: the C# reference-identity checks (`NotBeSameAs` / `BeSameAs`: Rust values are
//! not shared, so a clone is checked to be equal and independent instead), and
//! `CollectionAndClone.Insert_OutOfRange_Throws` (the collections are `Vec`s; `Vec::insert`
//! out of range is a standard-library panic, not library behaviour).

use ballistic_calculator::reticle::data::*;
use ballistic_calculator::reticle::mil_dot_reticle;
use ballistic_calculator::*;
use gehtsoft_measurements::*;

fn pos(x: f64, y: f64, unit: AngularUnit) -> ReticlePosition {
    ReticlePosition::from_values(x, y, unit)
}

// ------------------------------------------------------------------------------------------
// ElementFormatter

#[test]
fn formatter_circle1() {
    let circle = ReticleCircle {
        line_width: Some(AngularUnit::Mil.new(0.01)),
        fill: Some(true),
        color: Some("black".into()),
        ..ReticleCircle::new(
            pos(1.2345, 6.789, AngularUnit::Mil),
            AngularUnit::Mil.new(1.234),
        )
    };
    assert_eq!(
        circle.to_string(),
        "Circle(p=(1.2345mil:6.789mil),r=1.234mil,w=0.01mil,c=black,f=true,ls=null)"
    );
}

#[test]
fn formatter_circle2() {
    let circle = ReticleCircle::new(
        pos(1.2345, 6.789, AngularUnit::MOA),
        AngularUnit::MOA.new(1.234),
    );
    assert_eq!(
        circle.to_string(),
        "Circle(p=(1.2345moa:6.789moa),r=1.234moa,w=null,c=null,f=null,ls=null)"
    );
}

fn formatter_line() -> ReticleLine {
    ReticleLine {
        line_width: Some(AngularUnit::Mil.new(0.01)),
        color: Some("black".into()),
        ..ReticleLine::new(
            pos(1.2345, 6.789, AngularUnit::Mil),
            pos(5.4321, 9.876, AngularUnit::Mil),
        )
    }
}

#[test]
fn formatter_line1() {
    assert_eq!(
        formatter_line().to_string(),
        "Line(s=(1.2345mil:6.789mil),e=(5.4321mil:9.876mil),w=0.01mil,c=black,ls=null)"
    );
}

#[test]
fn formatter_line_with_line_style() {
    let line = ReticleLine {
        line_style: Some(ReticleLineStyle::Dashed),
        ..formatter_line()
    };
    assert_eq!(
        line.to_string(),
        "Line(s=(1.2345mil:6.789mil),e=(5.4321mil:9.876mil),w=0.01mil,c=black,ls=Dashed)"
    );
}

#[test]
fn formatter_rectangle1() {
    let rectangle = ReticleRectangle {
        line_width: Some(AngularUnit::Mil.new(0.01)),
        color: Some("black".into()),
        fill: Some(false),
        ..ReticleRectangle::new(
            pos(1.2345, 6.789, AngularUnit::Mil),
            pos(5.4321, 9.876, AngularUnit::Mil),
        )
    };
    assert_eq!(
        rectangle.to_string(),
        "Rectangle(p=(1.2345mil:6.789mil),s=(5.4321mil:9.876mil),w=0.01mil,c=black,f=false,ls=null)"
    );
}

#[test]
fn formatter_text1() {
    let text = ReticleText {
        color: Some("black".into()),
        ..ReticleText::new(
            pos(1.2345, 6.789, AngularUnit::Mil),
            AngularUnit::Mil.new(1.0),
            "123",
        )
    };
    assert_eq!(
        text.to_string(),
        "Text(p=(1.2345mil:6.789mil),h=1mil,t=123,c=black,a=default)"
    );
}

#[test]
fn formatter_rectangle_null_optionals() {
    let rectangle = ReticleRectangle::new(
        pos(1.2345, 6.789, AngularUnit::Mil),
        pos(5.4321, 9.876, AngularUnit::Mil),
    );
    assert_eq!(
        rectangle.to_string(),
        "Rectangle(p=(1.2345mil:6.789mil),s=(5.4321mil:9.876mil),w=null,c=null,f=null,ls=null)"
    );
}

#[test]
fn formatter_line_null_optionals() {
    let line = ReticleLine::new(
        pos(1.2345, 6.789, AngularUnit::Mil),
        pos(5.4321, 9.876, AngularUnit::Mil),
    );
    assert_eq!(
        line.to_string(),
        "Line(s=(1.2345mil:6.789mil),e=(5.4321mil:9.876mil),w=null,c=null,ls=null)"
    );
}

#[test]
fn formatter_text_null_color_with_anchor() {
    let text = ReticleText {
        anchor: Some(TextAnchor::Right),
        ..ReticleText::new(
            pos(1.2345, 6.789, AngularUnit::Mil),
            AngularUnit::Mil.new(1.0),
            "123",
        )
    };
    assert_eq!(
        text.to_string(),
        "Text(p=(1.2345mil:6.789mil),h=1mil,t=123,c=null,a=Right)"
    );
}

#[test]
fn formatter_move() {
    let m = ReticlePathElement::MoveTo {
        position: pos(1.2345, 6.789, AngularUnit::Mil),
    };
    assert_eq!(m.to_string(), "M(1.2345mil:6.789mil)");
}

#[test]
fn formatter_line_to() {
    let m = ReticlePathElement::LineTo {
        position: pos(1.2345, 6.789, AngularUnit::Mil),
    };
    assert_eq!(m.to_string(), "L(1.2345mil:6.789mil)");
}

#[test]
fn formatter_arc1() {
    let m = ReticlePathElement::Arc {
        position: pos(1.2345, 6.789, AngularUnit::Mil),
        radius: AngularUnit::Mil.new(3.21),
        major_arc: true,
        clockwise: true,
    };
    assert_eq!(m.to_string(), "A((1.2345mil:6.789mil),3.21mil,maj,cw)");
}

#[test]
fn formatter_arc2() {
    let m = ReticlePathElement::Arc {
        position: pos(1.2345, 6.789, AngularUnit::Mil),
        radius: AngularUnit::Mil.new(3.21),
        major_arc: false,
        clockwise: false,
    };
    assert_eq!(m.to_string(), "A((1.2345mil:6.789mil),3.21mil,min,ccw)");
}

#[test]
fn formatter_path1() {
    let p = ReticlePath {
        line_width: Some(AngularUnit::Mil.new(10.0)),
        color: Some("red".into()),
        fill: Some(true),
        elements: vec![
            ReticlePathElement::MoveTo {
                position: pos(1.23, 5.54, AngularUnit::MOA),
            },
            ReticlePathElement::LineTo {
                position: pos(7.8, 8.9, AngularUnit::MOA),
            },
        ],
        ..ReticlePath::new()
    };
    assert_eq!(
        p.to_string(),
        "Path(w=10mil,c=red,f=true,ls=null,[M(1.23moa:5.54moa),L(7.8moa:8.9moa)])"
    );
    // through the element enum too
    assert_eq!(ReticleElement::from(p.clone()).to_string(), p.to_string());
}

#[test]
fn formatter_path2() {
    assert_eq!(
        ReticlePath::new().to_string(),
        "Path(w=null,c=null,f=null,ls=null)"
    );
}

#[test]
fn formatter_bdc1() {
    let pt = ReticleBulletDropCompensatorPoint::new(
        pos(0.0, -5.0, AngularUnit::Mil),
        AngularUnit::Mil.new(1.0),
        AngularUnit::Mil.new(0.5),
    );
    assert_eq!(pt.to_string(), "Bdc(p=(0mil:-5mil),o=1mil,h=0.5mil)");
}

#[test]
fn formatter_bdc2() {
    let pt = ReticleBulletDropCompensatorPoint::new(
        pos(0.0, -5.0, AngularUnit::Mil),
        AngularUnit::Mil.new(-0.25),
        AngularUnit::Mil.new(0.5),
    );
    assert_eq!(pt.to_string(), "Bdc(p=(0mil:-5mil),o=-0.25mil,h=0.5mil)");
}

// ------------------------------------------------------------------------------------------
// Equality (the C# theories; each row is checked both ways)

#[track_caller]
fn check_equality<T: PartialEq + std::fmt::Debug>(e1: &T, e2: &T, equals: bool) {
    assert_eq!(e1 == e2, equals, "{e1:?} vs {e2:?}");
    assert_eq!(e2 == e1, equals, "{e2:?} vs {e1:?}");
}

#[test]
fn equality_path_element_move_to_and_line_to() {
    use AngularUnit::Mil;
    let rows = [
        ((1.0, 2.0, Mil), (1.0, 2.0, Mil), true),
        ((1.33333, 2.66666, Mil), (1.33333, 2.66666, Mil), true),
        ((1.0, 2.0, Mil), (2.0, 1.0, Mil), false),
    ];
    for ((x1, y1, u1), (x2, y2, u2), equals) in rows {
        let move1 = ReticlePathElement::MoveTo {
            position: pos(x1, y1, u1),
        };
        let move2 = ReticlePathElement::MoveTo {
            position: pos(x2, y2, u2),
        };
        check_equality(&move1, &move2, equals);
        let line1 = ReticlePathElement::LineTo {
            position: pos(x1, y1, u1),
        };
        let line2 = ReticlePathElement::LineTo {
            position: pos(x2, y2, u2),
        };
        check_equality(&line1, &line2, equals);
        // a move-to is never equal to a line-to (C#: different types)
        check_equality(&move1, &line1, false);
    }
}

#[test]
fn equality_path_element_arc() {
    use AngularUnit::{MOA, Mil};
    let rows = [
        (
            (1.0, 2.0, Mil, true, true),
            (1.0, 2.0, Mil, true, true),
            true,
        ),
        (
            (2.0, 2.0, Mil, true, true),
            (1.0, 2.0, Mil, true, true),
            false,
        ),
        (
            (1.0, 2.0, MOA, true, true),
            (1.0, 2.0, Mil, true, true),
            false,
        ),
        (
            (1.0, 3.0, Mil, true, true),
            (1.0, 2.0, Mil, true, true),
            false,
        ),
        (
            (1.0, 2.0, Mil, false, true),
            (1.0, 2.0, Mil, true, true),
            false,
        ),
        (
            (1.0, 2.0, Mil, true, false),
            (1.0, 2.0, Mil, true, true),
            false,
        ),
    ];
    // the C# test leaves the radius at its default, the same for both
    let arc = |(x, y, unit, major_arc, clockwise): (f64, f64, AngularUnit, bool, bool)| {
        ReticlePathElement::Arc {
            position: pos(x, y, unit),
            radius: AngularUnit::Radian.new(0.0),
            major_arc,
            clockwise,
        }
    };
    for (a, b, equals) in rows {
        check_equality(&arc(a), &arc(b), equals);
    }
}

type CircleRow = (
    f64,
    f64,
    f64,
    Option<f64>,
    AngularUnit,
    Option<&'static str>,
    Option<bool>,
);

#[test]
fn equality_circle() {
    use AngularUnit::{MOA, Mil};
    let base: CircleRow = (1.0, 2.0, 3.0, Some(4.0), Mil, Some("color"), Some(true));
    let rows: [(CircleRow, bool); 10] = [
        (base, true),
        (
            (0.0, 2.0, 3.0, Some(4.0), Mil, Some("color"), Some(true)),
            false,
        ),
        (
            (1.0, 0.0, 3.0, Some(4.0), Mil, Some("color"), Some(true)),
            false,
        ),
        (
            (1.0, 2.0, 0.0, Some(4.0), Mil, Some("color"), Some(true)),
            false,
        ),
        (
            (1.0, 2.0, 3.0, Some(0.0), Mil, Some("color"), Some(true)),
            false,
        ),
        (
            (1.0, 2.0, 3.0, Some(4.0), MOA, Some("color"), Some(true)),
            false,
        ),
        (
            (1.0, 2.0, 3.0, Some(4.0), Mil, Some("color1"), Some(true)),
            false,
        ),
        (
            (1.0, 2.0, 3.0, Some(4.0), Mil, Some("color"), Some(false)),
            false,
        ),
        ((1.0, 2.0, 3.0, Some(4.0), Mil, Some("color"), None), false),
        ((1.0, 2.0, 3.0, None, Mil, Some("color"), Some(true)), false),
    ];
    let circle = |(x, y, r, lw, u, color, fill): CircleRow| ReticleCircle {
        line_width: lw.map(|v| u.new(v)),
        color: color.map(str::to_owned),
        fill,
        ..ReticleCircle::new(pos(x, y, u), u.new(r))
    };
    for (row, equals) in rows {
        check_equality(&circle(base), &circle(row), equals);
        // and as elements
        check_equality(
            &ReticleElement::from(circle(base)),
            &ReticleElement::from(circle(row)),
            equals,
        );
    }
}

#[test]
fn equality_text() {
    use AngularUnit::{MOA, Mil};
    type Row = (f64, f64, f64, AngularUnit, &'static str, &'static str);
    let base: Row = (1.0, 2.0, 3.0, Mil, "color", "text");
    let rows: [(Row, bool); 7] = [
        (base, true),
        ((4.0, 2.0, 3.0, Mil, "color", "text"), false),
        ((1.0, 4.0, 3.0, Mil, "color", "text"), false),
        ((1.0, 2.0, 4.0, Mil, "color", "text"), false),
        ((1.0, 2.0, 3.0, MOA, "color", "text"), false),
        ((1.0, 2.0, 3.0, Mil, "color1", "text"), false),
        ((1.0, 2.0, 3.0, Mil, "color", "text1"), false),
    ];
    let text = |(x, y, h, u, color, text): Row| ReticleText {
        color: Some(color.to_owned()),
        ..ReticleText::new(pos(x, y, u), u.new(h), text)
    };
    for (row, equals) in rows {
        check_equality(&text(base), &text(row), equals);
    }
}

/// Not in C#: the anchor takes part in the equality here (C# `ReticleText.Equals` ignores it).
#[test]
fn equality_text_compares_the_anchor() {
    let t1 = ReticleText::new(
        pos(1.0, 2.0, AngularUnit::Mil),
        AngularUnit::Mil.new(1.0),
        "x",
    );
    let t2 = ReticleText {
        anchor: Some(TextAnchor::Center),
        ..t1.clone()
    };
    check_equality(&t1, &t2, false);
}

type ShapeRow = (
    f64,
    f64,
    f64,
    f64,
    Option<f64>,
    AngularUnit,
    Option<&'static str>,
    Option<bool>,
);

/// The rows of the C# `Line`, `Rectangle` and `Path` theories (the line has no fill: its rows
/// keep `fill` at `Some(true)`). The second element's line width is in the first element's
/// unit, as in C#.
fn shape_rows() -> Vec<(ShapeRow, ShapeRow, bool)> {
    use AngularUnit::{MOA, Mil};
    let base: ShapeRow = (
        1.0,
        2.0,
        3.0,
        4.0,
        Some(5.0),
        Mil,
        Some("color"),
        Some(true),
    );
    vec![
        (base, base, true),
        (
            base,
            (
                6.0,
                2.0,
                3.0,
                4.0,
                Some(5.0),
                Mil,
                Some("color"),
                Some(true),
            ),
            false,
        ),
        (
            base,
            (
                1.0,
                6.0,
                3.0,
                4.0,
                Some(5.0),
                Mil,
                Some("color"),
                Some(true),
            ),
            false,
        ),
        (
            base,
            (
                1.0,
                2.0,
                6.0,
                4.0,
                Some(5.0),
                Mil,
                Some("color"),
                Some(true),
            ),
            false,
        ),
        (
            base,
            (
                1.0,
                2.0,
                3.0,
                6.0,
                Some(5.0),
                Mil,
                Some("color"),
                Some(true),
            ),
            false,
        ),
        (
            base,
            (
                1.0,
                2.0,
                3.0,
                4.0,
                Some(6.0),
                Mil,
                Some("color"),
                Some(true),
            ),
            false,
        ),
        (
            base,
            (1.0, 2.0, 3.0, 4.0, None, Mil, Some("color"), Some(true)),
            false,
        ),
        (
            base,
            (
                1.0,
                2.0,
                3.0,
                4.0,
                Some(5.0),
                MOA,
                Some("color"),
                Some(true),
            ),
            false,
        ),
        (
            base,
            (
                1.0,
                2.0,
                3.0,
                4.0,
                Some(5.0),
                Mil,
                Some("color1"),
                Some(true),
            ),
            false,
        ),
    ]
}

/// The rows only the rectangle and the path have (a missing color, the fill).
fn fill_rows() -> Vec<(ShapeRow, ShapeRow, bool)> {
    use AngularUnit::Mil;
    let base: ShapeRow = (
        1.0,
        2.0,
        3.0,
        4.0,
        Some(5.0),
        Mil,
        Some("color"),
        Some(true),
    );
    vec![
        (
            base,
            (1.0, 2.0, 3.0, 4.0, Some(5.0), Mil, None, Some(true)),
            false,
        ),
        (
            base,
            (
                1.0,
                2.0,
                3.0,
                4.0,
                Some(5.0),
                Mil,
                Some("color"),
                Some(false),
            ),
            false,
        ),
        (
            base,
            (1.0, 2.0, 3.0, 4.0, Some(5.0), Mil, Some("color"), None),
            false,
        ),
    ]
}

#[test]
fn equality_line() {
    // C#: the line rows with a line width of `null` are on the second element only
    let line = |(x1, y1, x2, y2, lw, u, color, _): ShapeRow, lw_unit: AngularUnit| ReticleLine {
        line_width: lw.map(|v| lw_unit.new(v)),
        color: color.map(str::to_owned),
        ..ReticleLine::new(pos(x1, y1, u), pos(x2, y2, u))
    };
    let rows = shape_rows();
    assert_eq!(rows.len(), 9);
    for (a, b, equals) in rows {
        check_equality(&line(a, a.5), &line(b, a.5), equals);
    }
}

#[test]
fn equality_rectangle() {
    let rectangle =
        |(x1, y1, x2, y2, lw, u, color, fill): ShapeRow, lw_unit: AngularUnit| ReticleRectangle {
            line_width: lw.map(|v| lw_unit.new(v)),
            color: color.map(str::to_owned),
            fill,
            ..ReticleRectangle::new(pos(x1, y1, u), pos(x2, y2, u))
        };
    let mut rows = shape_rows();
    // C#: the `null` line width row has it on the first element
    rows[6] = (rows[6].1, rows[6].0, false);
    rows.extend(fill_rows());
    assert_eq!(rows.len(), 12);
    for (a, b, equals) in rows {
        check_equality(&rectangle(a, a.5), &rectangle(b, a.5), equals);
    }
}

#[test]
fn equality_path() {
    let path = |(x1, y1, x2, y2, lw, u, color, fill): ShapeRow, lw_unit: AngularUnit| ReticlePath {
        line_width: lw.map(|v| lw_unit.new(v)),
        color: color.map(str::to_owned),
        fill,
        elements: vec![
            ReticlePathElement::MoveTo {
                position: pos(x1, y1, u),
            },
            ReticlePathElement::LineTo {
                position: pos(x2, y2, u),
            },
        ],
        ..ReticlePath::new()
    };
    let mut rows = shape_rows();
    rows[6] = (rows[6].1, rows[6].0, false);
    rows.extend(fill_rows());
    assert_eq!(rows.len(), 12);
    for (a, b, equals) in rows {
        check_equality(&path(a, a.5), &path(b, a.5), equals);
    }
}

/// Measurements compare in the base unit with the C# tolerance (C# `Measurement` equality).
#[test]
fn equality_compares_measurements_across_units() {
    let a = ReticlePosition::new(AngularUnit::MRad.new(1.0), AngularUnit::MOA.new(60.0));
    let b = ReticlePosition::new(AngularUnit::Radian.new(0.001), AngularUnit::Degree.new(1.0));
    assert_eq!(a, b);
    assert_ne!(
        a,
        ReticlePosition::new(a.x, AngularUnit::Degree.new(1.0000001))
    );
}

// ------------------------------------------------------------------------------------------
// Clone and CollectionAndClone

#[test]
fn clone_mil_dot() {
    let r1 = mil_dot_reticle();
    let mut r2 = r1.clone();
    assert_eq!(r2, r1);
    assert_eq!(r2.name, r1.name);
    assert_eq!(r2.size, r1.size);
    assert_eq!(r2.zero, r1.zero);
    assert_eq!(r2.elements.len(), r1.elements.len());
    for (e2, e1) in r2.elements.iter().zip(&r1.elements) {
        assert_eq!(e2, e1);
    }
    assert_eq!(r2.bullet_drop_compensator, r1.bullet_drop_compensator);

    // the copy is independent
    r2.size.x = AngularUnit::MRad.new(20.0);
    if let ReticleElement::Circle(c) = &mut r2.elements[0] {
        c.center.x = AngularUnit::MRad.new(1.0);
    }
    r2.bullet_drop_compensator[0].position.y = AngularUnit::MRad.new(-7.0);
    assert_ne!(r2, r1);
    assert_eq!(r1, mil_dot_reticle());
}

#[test]
fn clone_path() {
    let p1 = ReticlePath {
        color: Some("color".into()),
        line_width: Some(AngularUnit::Mil.new(0.5)),
        fill: Some(true),
        elements: vec![
            ReticlePathElement::MoveTo {
                position: pos(1.0, 2.0, AngularUnit::Mil),
            },
            ReticlePathElement::LineTo {
                position: pos(3.0, 4.0, AngularUnit::Mil),
            },
            ReticlePathElement::Arc {
                position: pos(5.0, 6.0, AngularUnit::Mil),
                clockwise: true,
                major_arc: true,
                radius: AngularUnit::Mil.new(0.25),
            },
        ],
        ..ReticlePath::new()
    };
    let mut p2 = p1.clone();
    assert_eq!(p2, p1);
    if let ReticlePathElement::Arc { position, .. } = &mut p2.elements[2] {
        position.x = AngularUnit::Mil.new(7.0);
    }
    assert_ne!(p2, p1);
    assert_eq!(p1.elements[2].position(), pos(5.0, 6.0, AngularUnit::Mil));
}

#[test]
fn rectangle_clone_is_deep_copy() {
    let r1 = ReticleRectangle {
        line_width: Some(AngularUnit::Mil.new(0.1)),
        color: Some("green".into()),
        fill: Some(true),
        ..ReticleRectangle::new(
            pos(1.0, 2.0, AngularUnit::Mil),
            pos(3.0, 4.0, AngularUnit::Mil),
        )
    };
    let mut r2 = r1.clone();
    assert_eq!(r2, r1);
    r2.top_left.y = AngularUnit::Mil.new(9.0);
    r2.size.x = AngularUnit::Mil.new(9.0);
    assert_eq!(r1.top_left, pos(1.0, 2.0, AngularUnit::Mil));
    assert_eq!(r1.size, pos(3.0, 4.0, AngularUnit::Mil));
}

#[test]
fn text_clone_is_deep_copy() {
    let t1 = ReticleText {
        color: Some("red".into()),
        anchor: Some(TextAnchor::Center),
        ..ReticleText::new(
            pos(1.0, 2.0, AngularUnit::Mil),
            AngularUnit::Mil.new(1.0),
            "abc",
        )
    };
    let mut t2 = t1.clone();
    assert_eq!(t2, t1);
    assert_eq!(t2.anchor, Some(TextAnchor::Center));
    t2.position.x = AngularUnit::Mil.new(9.0);
    assert_eq!(t1.position, pos(1.0, 2.0, AngularUnit::Mil));
}

#[test]
fn line_clone_is_deep_copy() {
    let l1 = ReticleLine {
        line_width: Some(AngularUnit::Mil.new(0.2)),
        color: Some("blue".into()),
        line_style: Some(ReticleLineStyle::Dotted),
        ..ReticleLine::new(
            pos(1.0, 2.0, AngularUnit::Mil),
            pos(3.0, 4.0, AngularUnit::Mil),
        )
    };
    let mut l2 = l1.clone();
    assert_eq!(l2, l1);
    assert_eq!(l2.line_style, Some(ReticleLineStyle::Dotted));
    l2.start.x = AngularUnit::Mil.new(9.0);
    l2.end.x = AngularUnit::Mil.new(9.0);
    assert_eq!(l1.start, pos(1.0, 2.0, AngularUnit::Mil));
    assert_eq!(l1.end, pos(3.0, 4.0, AngularUnit::Mil));
}

#[test]
fn line_different_line_style_not_equal() {
    let l1 = ReticleLine {
        line_style: Some(ReticleLineStyle::Dashed),
        ..ReticleLine::new(
            pos(1.0, 2.0, AngularUnit::Mil),
            pos(3.0, 4.0, AngularUnit::Mil),
        )
    };
    let l2 = ReticleLine {
        line_style: Some(ReticleLineStyle::Dotted),
        ..l1.clone()
    };
    assert_ne!(l2, l1);
}

fn bdc_at(y: f64) -> ReticleBulletDropCompensatorPoint {
    ReticleBulletDropCompensatorPoint::new(
        pos(0.0, y, AngularUnit::Mil),
        AngularUnit::Mil.new(0.0),
        AngularUnit::Mil.new(0.0),
    )
}

#[test]
fn bullet_drop_compensator_sort_orders_by_descending_y() {
    let mut reticle = ReticleDefinition::new("r", pos(10.0, 10.0, AngularUnit::Mil));
    reticle.bullet_drop_compensator = vec![bdc_at(-3.0), bdc_at(-1.0), bdc_at(-2.0)];
    reticle.sort_bullet_drop_compensator();
    let ys: Vec<_> = reticle
        .bullet_drop_compensator
        .iter()
        .map(|p| p.position.y)
        .collect();
    assert_eq!(
        ys,
        [-1.0, -2.0, -3.0].map(|y| AngularUnit::Mil.new(y)).to_vec()
    );

    // mixed units, and the fixed Mil-Dot: highest first
    reticle
        .bullet_drop_compensator
        .push(ReticleBulletDropCompensatorPoint::new(
            ReticlePosition::new(AngularUnit::Mil.new(0.0), AngularUnit::MOA.new(1.0)),
            AngularUnit::Mil.new(0.0),
            AngularUnit::Mil.new(0.0),
        ));
    reticle.sort_bullet_drop_compensator();
    assert_eq!(
        reticle.bullet_drop_compensator[0].position.y,
        AngularUnit::MOA.new(1.0)
    );
    let mut mil_dot = mil_dot_reticle();
    mil_dot.sort_bullet_drop_compensator();
    let ys: Vec<_> = mil_dot
        .bullet_drop_compensator
        .iter()
        .map(|p| p.position.y.value())
        .collect();
    assert_eq!(ys, [4.0, 3.0, 2.0, 1.0, -1.0, -2.0, -3.0, -4.0]);
}

#[test]
fn bullet_drop_compensator_collection_clone_is_deep_copy() {
    let c1 = vec![ReticleBulletDropCompensatorPoint::new(
        pos(0.0, -5.0, AngularUnit::Mil),
        AngularUnit::Mil.new(1.0),
        AngularUnit::Mil.new(0.5),
    )];
    let mut c2 = c1.clone();
    assert_eq!(c2.len(), 1);
    assert_eq!(c2[0], c1[0]);
    c2[0].text_offset = AngularUnit::Mil.new(2.0);
    assert_eq!(c1[0].text_offset, AngularUnit::Mil.new(1.0));
}

fn move_to(v: f64) -> ReticlePathElement {
    ReticlePathElement::MoveTo {
        position: pos(v, v, AngularUnit::Mil),
    }
}

fn line_to(v: f64) -> ReticlePathElement {
    ReticlePathElement::LineTo {
        position: pos(v, v, AngularUnit::Mil),
    }
}

#[test]
fn path_elements_collection_swap_exchanges_elements() {
    let mut collection = vec![move_to(1.0), line_to(2.0)];
    collection.swap(0, 1);
    assert_eq!(collection, [line_to(2.0), move_to(1.0)]);
}

#[test]
fn elements_collection_insert_places_element_at_index() {
    let line = |v: f64| -> ReticleElement {
        ReticleLine::new(pos(v, v, AngularUnit::Mil), pos(0.0, 0.0, AngularUnit::Mil)).into()
    };
    let mut collection = vec![line(1.0), line(3.0)];
    collection.insert(1, line(2.0));
    assert_eq!(collection, [line(1.0), line(2.0), line(3.0)]);
}

#[test]
fn path_elements_collection_insert_places_element_at_index() {
    let mut collection = vec![move_to(1.0), line_to(3.0)];
    collection.insert(1, line_to(2.0));
    assert_eq!(collection, [move_to(1.0), line_to(2.0), line_to(3.0)]);
}

#[test]
fn insert_at_count_appends_element() {
    let mut collection = vec![move_to(1.0)];
    collection.insert(collection.len(), line_to(2.0));
    assert_eq!(collection[1], line_to(2.0));
}

#[test]
fn path_elements_collection_clone_is_deep_copy() {
    let c1 = vec![move_to(1.0), line_to(2.0)];
    let mut c2 = c1.clone();
    assert_eq!(c2, c1);
    c2[0] = move_to(5.0);
    assert_eq!(c1[0], move_to(1.0));
}

// ------------------------------------------------------------------------------------------
// Mil-Dot

fn mrad(x: f64, y: f64) -> ReticlePosition {
    pos(x, y, AngularUnit::MRad)
}

#[test]
fn mil_dot_definition() {
    let r = mil_dot_reticle();
    assert_eq!(r.name, "Mil-Dot Reticle");
    assert_eq!(r.size, mrad(12.0, 12.0));
    assert_eq!(r.zero, Some(mrad(6.0, 6.0)));
    // circle + 2 crosshairs + 4 posts + 16 dots, as in C#
    assert_eq!(r.elements.len(), 23);
    assert_eq!(
        r.elements[0].to_string(),
        "Circle(p=(0mrad:0mrad),r=6mrad,w=0.01mrad,c=black,f=null,ls=null)"
    );
    assert_eq!(
        r.elements[1].to_string(),
        "Line(s=(-5mrad:0mrad),e=(5mrad:0mrad),w=0.01mrad,c=black,ls=null)"
    );
    assert_eq!(
        r.elements[6].to_string(),
        "Line(s=(0mrad:5mrad),e=(0mrad:6mrad),w=0.2mrad,c=black,ls=null)"
    );
    assert_eq!(
        r.elements[7].to_string(),
        "Circle(p=(-4mrad:0mrad),r=0.1mrad,w=0.01mrad,c=black,f=true,ls=null)"
    );
    assert_eq!(
        r.elements[22].to_string(),
        "Circle(p=(0mrad:4mrad),r=0.1mrad,w=0.01mrad,c=black,f=true,ls=null)"
    );
    // every value is a whole or a decimal number of mrad, never `-0`
    for e in &r.elements {
        assert!(!e.to_string().contains("-0mrad"), "{e}");
    }
}

/// C# `CLAUDE/DEFECTS.md` #1 fixed: BDC points below **and above** the center.
#[test]
fn mil_dot_bdc_points_below_and_above_the_center() {
    let r = mil_dot_reticle();
    let points: Vec<String> = r
        .bullet_drop_compensator
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        points,
        [
            "Bdc(p=(0mrad:-1mrad),o=1mrad,h=0.3mrad)",
            "Bdc(p=(0mrad:-2mrad),o=1mrad,h=0.3mrad)",
            "Bdc(p=(0mrad:-3mrad),o=1mrad,h=0.3mrad)",
            "Bdc(p=(0mrad:-4mrad),o=1mrad,h=0.3mrad)",
            "Bdc(p=(0mrad:1mrad),o=1mrad,h=0.3mrad)",
            "Bdc(p=(0mrad:2mrad),o=1mrad,h=0.3mrad)",
            "Bdc(p=(0mrad:3mrad),o=1mrad,h=0.3mrad)",
            "Bdc(p=(0mrad:4mrad),o=1mrad,h=0.3mrad)",
        ]
    );
    // each BDC point sits on a dot of the vertical axis
    for point in &r.bullet_drop_compensator {
        assert!(
            r.elements.iter().any(|e| matches!(e,
                ReticleElement::Circle(c) if c.center == point.position && c.fill == Some(true))),
            "{point}"
        );
    }
}

/// The distances (yd) at which a trajectory crosses the BDC point, near (before the zero) or far
/// (from the zero on): the crossing test of the C# `ReticleDrawController.BdcPointReached`
/// between consecutive rows, labelled with the later row. Independent of the draw controller
/// (`reticle::draw::bullet_drop_compensator_labels`, tested in `tests/reticle_controller.rs`):
/// this helper pairs rows of the same side of the zero only, so it has no muzzle-row pair in
/// near mode and no last-row-before-the-zero pair in far mode.
fn bdc_crossings(
    trajectory: &[TrajectoryPoint],
    zero: Distance,
    near: bool,
    point: &ReticleBulletDropCompensatorPoint,
) -> Vec<f64> {
    let y = point.position.y;
    let mut result = Vec::new();
    for pair in trajectory.windows(2) {
        let (previous, current) = (&pair[0], &pair[1]);
        if near != (current.distance < zero) {
            continue;
        }
        let reached = (previous.drop_adjustment >= y && current.drop_adjustment <= y)
            || (previous.drop_adjustment <= y && current.drop_adjustment >= y);
        if reached {
            result.push(current.distance.value_in(DistanceUnit::Yard).round());
        }
    }
    result
}

/// The case of C# `CLAUDE/DEFECTS.md` #1: a .308 175 gr at 2600 ft/s, 3 in sight height, 300 yd
/// zero rises above +1 mrad between the near and the far zero, so a near BDC labels the +1 mrad
/// dot twice; the C# 1.1.13 Mil-Dot (points below the center only) labelled nothing above the
/// crosshair. A far BDC is the same with and without the upper points.
#[test]
fn mil_dot_near_bdc_labels_the_upper_dots_with_a_long_zero() {
    let ammunition = Ammunition::new(
        WeightUnit::Grain.new(175.0),
        BallisticCoefficient::new(0.243, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
    );
    let zero_distance = DistanceUnit::Yard.new(300.0);
    let rifle = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(3.0)),
        ZeroingParameters::new(zero_distance),
    );
    let calculator = TrajectoryCalculator::default();
    let zero = calculator
        .calculate_zero_parameters(
            &ammunition,
            None,
            &rifle,
            &rifle.zero,
            None,
            &[],
            None,
            None,
        )
        .unwrap();
    let mut shot = ShotParameters::new(DistanceUnit::Yard.new(1.0), DistanceUnit::Yard.new(1000.0));
    shot.apply(&zero);
    let trajectory = calculator
        .calculate(&ammunition, &rifle, None, &shot, &[], None)
        .unwrap();

    let at_100 = &trajectory[100];
    assert_eq!(at_100.distance.value_in(DistanceUnit::Yard).round(), 100.0);
    let hold = at_100.drop_adjustment.value_in(AngularUnit::MRad);
    assert!(hold > 1.0 && hold < 1.4, "{hold}");

    let reticle = mil_dot_reticle();
    let up1 = reticle
        .bullet_drop_compensator
        .iter()
        .find(|p| p.position.y == AngularUnit::MRad.new(1.0))
        .expect("a BDC point at +1 mrad");
    let near = bdc_crossings(&trajectory, zero_distance, true, up1);
    assert_eq!(near.len(), 2, "{near:?}");
    assert!((40.0..=80.0).contains(&near[0]), "{near:?}");
    assert!((150.0..=200.0).contains(&near[1]), "{near:?}");

    // the upper points are never reached past the zero: the far BDC is unchanged
    for point in &reticle.bullet_drop_compensator {
        let far = bdc_crossings(&trajectory, zero_distance, false, point);
        if point.position.y.value() > 0.0 {
            assert!(far.is_empty(), "{point}: {far:?}");
        } else {
            assert_eq!(far.len(), 1, "{point}: {far:?}");
        }
    }
}

// ------------------------------------------------------------------------------------------
// JSON

/// Every element kind, every optional field, through JSON and back (bit-exact values).
#[test]
fn json_round_trip_of_every_kind() {
    let mut reticle = mil_dot_reticle();
    reticle.elements.push(
        ReticleRectangle {
            fill: Some(false),
            line_width: Some(AngularUnit::MOA.new(0.1 + 0.2)),
            color: Some("red".into()),
            line_style: Some(ReticleLineStyle::Dotted),
            ..ReticleRectangle::new(
                pos(-1.0, 1.0, AngularUnit::MOA),
                pos(2.0, 2.0, AngularUnit::MOA),
            )
        }
        .into(),
    );
    reticle.elements.push(
        ReticleText {
            anchor: Some(TextAnchor::Center),
            color: Some("blue".into()),
            ..ReticleText::new(
                pos(1.0, -7.0, AngularUnit::MOA),
                AngularUnit::MOA.new(1e-7),
                "a \"b\"",
            )
        }
        .into(),
    );
    reticle.elements.push(
        ReticleLine {
            line_style: Some(ReticleLineStyle::Dashed),
            ..ReticleLine::new(
                pos(0.0, 0.0, AngularUnit::Degree),
                pos(1.0, 1.0, AngularUnit::Mil),
            )
        }
        .into(),
    );
    reticle.elements.push(ReticlePath::new().into());
    reticle.elements.push(
        ReticlePath {
            fill: Some(true),
            line_style: Some(ReticleLineStyle::Solid),
            elements: vec![
                move_to(1.0),
                line_to(2.0),
                ReticlePathElement::Arc {
                    position: pos(3.0, 4.0, AngularUnit::Mil),
                    radius: AngularUnit::Mil.new(2.5),
                    clockwise: true,
                    major_arc: false,
                },
            ],
            ..ReticlePath::new()
        }
        .into(),
    );
    let json = serde_json::to_string(&reticle).unwrap();
    let back: ReticleDefinition = serde_json::from_str(&json).unwrap();
    assert_eq!(back, reticle);
    // bit-exact: the text forms are identical
    assert_eq!(serde_json::to_string(&back).unwrap(), json);
    for (a, b) in back.elements.iter().zip(&reticle.elements) {
        assert_eq!(a.to_string(), b.to_string());
    }

    // without a zero point
    reticle.zero = None;
    let json = serde_json::to_string(&reticle).unwrap();
    assert!(!json.contains("\"zero\""));
    assert_eq!(
        serde_json::from_str::<ReticleDefinition>(&json).unwrap(),
        reticle
    );
}

/// The JSON shape: camelCase, `type` tags, measurements as strings, `None` left out; the
/// `{"value":"…"}` measurement form of C# `System.Text.Json` is read too.
#[test]
fn json_shape() {
    let element: ReticleElement = ReticleLine {
        line_width: Some(AngularUnit::Mil.new(0.5)),
        line_style: Some(ReticleLineStyle::Dashed),
        ..ReticleLine::new(
            pos(1.0, 2.0, AngularUnit::Mil),
            pos(3.0, 4.0, AngularUnit::Mil),
        )
    }
    .into();
    assert_eq!(
        serde_json::to_string(&element).unwrap(),
        r#"{"type":"line","start":{"x":"1mil","y":"2mil"},"end":{"x":"3mil","y":"4mil"},"lineWidth":"0.5mil","lineStyle":"dashed"}"#
    );
    let arc = ReticlePathElement::Arc {
        position: pos(1.0, 2.0, AngularUnit::MOA),
        radius: AngularUnit::MOA.new(3.0),
        clockwise: false,
        major_arc: true,
    };
    assert_eq!(
        serde_json::to_string(&arc).unwrap(),
        r#"{"type":"arc","position":{"x":"1moa","y":"2moa"},"radius":"3moa","clockwise":false,"majorArc":true}"#
    );
    let mut reticle = ReticleDefinition::new("R", pos(10.0, 10.0, AngularUnit::Mil));
    reticle.bullet_drop_compensator.push(bdc_at(-1.0));
    reticle.elements.push(
        ReticleText {
            anchor: Some(TextAnchor::Right),
            ..ReticleText::new(
                pos(1.0, 2.0, AngularUnit::Mil),
                AngularUnit::Mil.new(1.0),
                "t",
            )
        }
        .into(),
    );
    reticle.elements.push(
        ReticleCircle {
            fill: Some(true),
            ..ReticleCircle::new(pos(0.0, 0.0, AngularUnit::Mil), AngularUnit::Mil.new(1.0))
        }
        .into(),
    );
    reticle.elements.push(
        ReticlePath {
            color: Some("red".into()),
            elements: vec![move_to(1.0)],
            ..ReticlePath::new()
        }
        .into(),
    );
    reticle.elements.push(
        ReticleRectangle::new(
            pos(0.0, 0.0, AngularUnit::Mil),
            pos(1.0, 1.0, AngularUnit::Mil),
        )
        .into(),
    );
    assert_eq!(
        serde_json::to_string(&reticle).unwrap(),
        concat!(
            r#"{"name":"R","size":{"x":"10mil","y":"10mil"},"elements":["#,
            r#"{"type":"text","position":{"x":"1mil","y":"2mil"},"textHeight":"1mil","text":"t","anchor":"right"},"#,
            r#"{"type":"circle","center":{"x":"0mil","y":"0mil"},"radius":"1mil","fill":true},"#,
            r#"{"type":"path","color":"red","elements":[{"type":"moveTo","position":{"x":"1mil","y":"1mil"}}]},"#,
            r#"{"type":"rectangle","topLeft":{"x":"0mil","y":"0mil"},"size":{"x":"1mil","y":"1mil"}}],"#,
            r#""bulletDropCompensator":[{"position":{"x":"0mil","y":"-1mil"},"textOffset":"0mil","textHeight":"0mil"}]}"#
        )
    );

    // reading: the C# `{"value":…}` measurement form inside tagged elements, omitted lists
    let read: ReticleDefinition = serde_json::from_str(
        r#"{"name":"R","size":{"x":{"value":"10mil"},"y":"10mil"},
            "zero":{"x":"5mil","y":{"value":"5mil"}},
            "elements":[{"type":"path","elements":[{"type":"lineTo","position":{"x":{"value":"1mil"},"y":"1mil"}}]}]}"#,
    )
    .unwrap();
    assert_eq!(read.size, pos(10.0, 10.0, AngularUnit::Mil));
    assert_eq!(read.zero, Some(pos(5.0, 5.0, AngularUnit::Mil)));
    assert_eq!(read.bullet_drop_compensator, []);
    assert_eq!(
        read.elements,
        [ReticleElement::Path(ReticlePath {
            elements: vec![line_to(1.0)],
            ..ReticlePath::new()
        })]
    );

    // a path step is not a reticle element, an unknown tag is an error
    for bad in [
        r#"{"type":"lineTo","position":{"x":"1mil","y":"1mil"}}"#,
        r#"{"type":"ellipse"}"#,
        r#"{"start":{"x":"1mil","y":"1mil"},"end":{"x":"1mil","y":"1mil"}}"#,
    ] {
        assert!(
            serde_json::from_str::<ReticleElement>(bad).is_err(),
            "{bad}"
        );
    }
}
