//! Ports `BallisticCalculator.Test/Reticle/ReticleControllerTest.cs` (data and tolerances
//! unchanged; the Moq canvas is a recording canvas whose calls are checked afterwards), plus the
//! deliberate differences from C# (the near bullet drop compensator, the default text color, a
//! reticle without a zero point), the label text, and an end-to-end Mil-Dot SVG.

// the C# `[InlineData]` rows are tuples
#![allow(clippy::type_complexity)]

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use ballistic_calculator::reticle::data::{
    ReticleBulletDropCompensatorPoint, ReticleDefinition, ReticleElement, ReticleLine,
    ReticleLineStyle, ReticlePath, ReticlePathElement, ReticlePosition, ReticleRectangle,
    ReticleText, TextAnchor,
};
use ballistic_calculator::reticle::draw::{
    ReticleCanvas, ReticleCanvasPath, ReticleDrawController, SvgCanvas,
    bullet_drop_compensator_labels,
};
use ballistic_calculator::reticle::mil_dot_reticle;
use ballistic_calculator::*;
use common::Template;
use gehtsoft_measurements::*;

use ballistic_calculator::Error;

// ------------------------------------------------------------------------------------------
// The recording canvas (the C# Moq mocks)

/// A call on the canvas or on one of its paths, in the order made.
#[derive(Clone, Debug, PartialEq)]
enum Call {
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        width: f32,
        color: String,
        style: ReticleLineStyle,
    },
    Circle {
        x: f32,
        y: f32,
        radius: f32,
        width: f32,
        fill: bool,
        color: String,
        style: ReticleLineStyle,
    },
    Rectangle {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        width: f32,
        fill: bool,
        color: String,
        style: ReticleLineStyle,
    },
    Text {
        x: f32,
        y: f32,
        height: f32,
        text: String,
        color: String,
        anchor: TextAnchor,
    },
    CreatePath {
        id: usize,
    },
    MoveTo {
        id: usize,
        x: f32,
        y: f32,
    },
    LineTo {
        id: usize,
        x: f32,
        y: f32,
    },
    Arc {
        id: usize,
        r: f32,
        x: f32,
        y: f32,
        large_arc: bool,
        clockwise: bool,
    },
    Close {
        id: usize,
    },
    Path {
        id: usize,
        width: f32,
        fill: bool,
        color: String,
        style: ReticleLineStyle,
    },
}

type Log = Rc<RefCell<Vec<Call>>>;

/// C# `CreateMockCanvas`: 0…10000 both ways.
struct RecordingCanvas {
    log: Log,
    paths: usize,
}

impl RecordingCanvas {
    fn new() -> Self {
        RecordingCanvas {
            log: Rc::default(),
            paths: 0,
        }
    }

    fn calls(&self) -> Vec<Call> {
        self.log.borrow().clone()
    }

    fn push(&self, call: Call) {
        self.log.borrow_mut().push(call);
    }
}

struct RecordingPath {
    id: usize,
    log: Log,
}

impl ReticleCanvasPath for RecordingPath {
    fn move_to(&mut self, x: f32, y: f32) {
        self.log
            .borrow_mut()
            .push(Call::MoveTo { id: self.id, x, y });
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.log
            .borrow_mut()
            .push(Call::LineTo { id: self.id, x, y });
    }

    fn arc(&mut self, r: f32, x: f32, y: f32, large_arc: bool, clockwise: bool) {
        self.log.borrow_mut().push(Call::Arc {
            id: self.id,
            r,
            x,
            y,
            large_arc,
            clockwise,
        });
    }

    fn close(&mut self) {
        self.log.borrow_mut().push(Call::Close { id: self.id });
    }
}

impl ReticleCanvas for RecordingCanvas {
    type Path = RecordingPath;

    fn top(&self) -> f32 {
        0.0
    }
    fn left(&self) -> f32 {
        0.0
    }
    fn bottom(&self) -> f32 {
        10000.0
    }
    fn right(&self) -> f32 {
        10000.0
    }
    fn width(&self) -> f32 {
        10000.0
    }
    fn height(&self) -> f32 {
        10000.0
    }

    fn clear(&mut self) {
        self.log.borrow_mut().clear();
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
        self.push(Call::Circle {
            x,
            y,
            radius,
            width,
            fill,
            color: color.to_owned(),
            style,
        });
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
        self.push(Call::Line {
            x1,
            y1,
            x2,
            y2,
            width,
            color: color.to_owned(),
            style,
        });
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
        self.push(Call::Rectangle {
            x1,
            y1,
            x2,
            y2,
            width,
            fill,
            color: color.to_owned(),
            style,
        });
    }

    fn text(&mut self, x: f32, y: f32, height: f32, text: &str, color: &str, anchor: TextAnchor) {
        self.push(Call::Text {
            x,
            y,
            height,
            text: text.to_owned(),
            color: color.to_owned(),
            anchor,
        });
    }

    fn create_path(&mut self) -> RecordingPath {
        self.paths += 1;
        self.push(Call::CreatePath { id: self.paths });
        RecordingPath {
            id: self.paths,
            log: Rc::clone(&self.log),
        }
    }

    fn path(
        &mut self,
        path: &RecordingPath,
        width: f32,
        fill: bool,
        color: &str,
        style: ReticleLineStyle,
    ) -> Result<(), Error> {
        self.push(Call::Path {
            id: path.id,
            width,
            fill,
            color: color.to_owned(),
            style,
        });
        Ok(())
    }
}

/// C# `CreateReticle`: `size` × `size` mil, the zero in the center or at `zero_y`.
fn create_reticle(size: f64, zero_y: Option<f64>) -> ReticleDefinition {
    let mut reticle = ReticleDefinition::new("Test", mil(size, size));
    reticle.zero = Some(mil(size / 2.0, zero_y.unwrap_or(size / 2.0)));
    reticle
}

fn mil(x: f64, y: f64) -> ReticlePosition {
    ReticlePosition::from_values(x, y, AngularUnit::Mil)
}

/// C# `Approximately`: `|x1 - x2| < epsilon`.
fn approximately(x1: f32, x2: f32, epsilon: f32) -> bool {
    (x1 - x2).abs() < epsilon
}

#[track_caller]
fn assert_approx(actual: f32, expected: f32, epsilon: f32) {
    assert!(
        approximately(actual, expected, epsilon),
        "expected {expected} ± {epsilon}, got {actual}"
    );
}

/// Draws the reticle on a recording canvas and returns the calls.
fn draw(reticle: &ReticleDefinition) -> Vec<Call> {
    let mut canvas = RecordingCanvas::new();
    ReticleDrawController::new(reticle, &mut canvas)
        .draw_reticle()
        .unwrap();
    canvas.calls()
}

/// The one call of a drawing (C# `Verify` of the single set-up call; here also that nothing
/// else was drawn).
#[track_caller]
fn single(calls: Vec<Call>) -> Call {
    assert_eq!(calls.len(), 1, "{calls:?}");
    calls.into_iter().next().unwrap()
}

// ------------------------------------------------------------------------------------------
// The elements

#[test]
fn reticle_element_line() {
    let rows: [(f64, f64, f64, f64, f64, &str, f32, f32, f32, f32, f32); 2] = [
        (
            -5.0, -5.0, 5.0, 5.0, 0.001, "red", 0.0, 10000.0, 10000.0, 0.0, 1.0,
        ),
        (
            4.0, 4.0, 0.0, 0.0, 1.0, "blue", 9000.0, 1000.0, 5000.0, 5000.0, 1000.0,
        ),
    ];
    for (sx0, sy0, sx1, sy1, sw, color, dx0, dy0, dx1, dy1, dw) in rows {
        check_line(
            None,
            (sx0, sy0, sx1, sy1, sw, color),
            (dx0, dy0, dx1, dy1, dw),
        );
    }
}

#[test]
fn reticle_element_line_zero_off_center() {
    let rows: [(f64, f64, f64, f64, f64, &str, f32, f32, f32, f32, f32); 4] = [
        (
            -5.0, -5.0, 5.0, 5.0, 0.001, "red", 0.0, 9000.0, 10000.0, -1000.0, 1.0,
        ),
        (
            -5.0, -4.0, 5.0, 4.0, 0.001, "red", 0.0, 8000.0, 10000.0, 0.0, 1.0,
        ),
        (
            4.0, 3.0, 0.0, 0.0, 1.0, "blue", 9000.0, 1000.0, 5000.0, 4000.0, 1000.0,
        ),
        (
            -4.0, -3.0, 0.0, 0.0, 1.0, "blue", 1000.0, 7000.0, 5000.0, 4000.0, 1000.0,
        ),
    ];
    for (sx0, sy0, sx1, sy1, sw, color, dx0, dy0, dx1, dy1, dw) in rows {
        check_line(
            Some(4.0),
            (sx0, sy0, sx1, sy1, sw, color),
            (dx0, dy0, dx1, dy1, dw),
        );
    }
}

fn check_line(
    zero_y: Option<f64>,
    (sx0, sy0, sx1, sy1, sw, color): (f64, f64, f64, f64, f64, &str),
    (dx0, dy0, dx1, dy1, dw): (f32, f32, f32, f32, f32),
) {
    let mut reticle = create_reticle(10.0, zero_y);
    reticle.elements.push(
        ReticleLine {
            line_width: Some(AngularUnit::Mil.new(sw)),
            color: Some(color.to_owned()),
            ..ReticleLine::new(mil(sx0, sy0), mil(sx1, sy1))
        }
        .into(),
    );
    let Call::Line {
        x1,
        y1,
        x2,
        y2,
        width,
        color: c,
        ..
    } = single(draw(&reticle))
    else {
        panic!("not a line")
    };
    assert_approx(x1, dx0, 1e-2);
    assert_approx(y1, dy0, 1e-2);
    assert_approx(x2, dx1, 1e-2);
    assert_approx(y2, dy1, 1e-2);
    assert_approx(width, dw, 1e-2);
    assert_eq!(c, color);
}

#[test]
fn reticle_element_rectangle() {
    let rows: [(f64, f64, f64, f64, f64, &str, bool, f32, f32, f32, f32, f32); 2] = [
        (
            -5.0, 0.0, 5.0, 5.0, 0.001, "red", true, 0.0, 5000.0, 5000.0, 10000.0, 1.0,
        ),
        (
            4.0, 4.0, 1.0, 1.0, 1.0, "blue", false, 9000.0, 1000.0, 10000.0, 2000.0, 1000.0,
        ),
    ];
    for (sx0, sy0, sx1, sy1, sw, color, fill, dx0, dy0, dx1, dy1, dw) in rows {
        let mut reticle = create_reticle(10.0, None);
        reticle.elements.push(
            ReticleRectangle {
                line_width: Some(AngularUnit::Mil.new(sw)),
                color: Some(color.to_owned()),
                fill: Some(fill),
                ..ReticleRectangle::new(mil(sx0, sy0), mil(sx1, sy1))
            }
            .into(),
        );
        let Call::Rectangle {
            x1,
            y1,
            x2,
            y2,
            width,
            fill: f,
            color: c,
            ..
        } = single(draw(&reticle))
        else {
            panic!("not a rectangle")
        };
        assert_approx(x1, dx0, 1e-2);
        assert_approx(y1, dy0, 1e-2);
        assert_approx(x2, dx1, 1e-2);
        assert_approx(y2, dy1, 1e-2);
        assert_approx(width, dw, 1e-2);
        assert_eq!(f, fill);
        assert_eq!(c, color);
    }
}

#[test]
fn reticle_element_circle() {
    let rows: [(f64, f64, f64, f64, &str, bool, f32, f32, f32, f32); 3] = [
        (
            0.0, 0.0, 2.0, 0.001, "red", true, 5000.0, 5000.0, 2000.0, 1.0,
        ),
        (
            1.0, 1.0, 2.5, 0.001, "red", true, 6000.0, 4000.0, 2500.0, 1.0,
        ),
        (
            -1.5, -1.5, 0.5, 0.1, "blue", false, 3500.0, 6500.0, 500.0, 100.0,
        ),
    ];
    for (sx0, sy0, sr, sw, color, fill, dx0, dy0, dr, dw) in rows {
        let mut reticle = create_reticle(10.0, None);
        reticle.elements.push(ReticleElement::Circle(
            ballistic_calculator::reticle::data::ReticleCircle {
                line_width: Some(AngularUnit::Mil.new(sw)),
                color: Some(color.to_owned()),
                fill: Some(fill),
                ..ballistic_calculator::reticle::data::ReticleCircle::new(
                    mil(sx0, sy0),
                    AngularUnit::Mil.new(sr),
                )
            },
        ));
        let Call::Circle {
            x,
            y,
            radius,
            width,
            fill: f,
            color: c,
            ..
        } = single(draw(&reticle))
        else {
            panic!("not a circle")
        };
        assert_approx(x, dx0, 1e-2);
        assert_approx(y, dy0, 1e-2);
        assert_approx(radius, dr, 1e-2);
        assert_approx(width, dw, 1e-2);
        assert_eq!(f, fill);
        assert_eq!(c, color);
    }
}

#[test]
fn reticle_element_text() {
    let mut reticle = create_reticle(10.0, None);
    reticle.elements.push(
        ReticleText {
            color: Some("cyan".to_owned()),
            ..ReticleText::new(mil(0.0, 0.0), AngularUnit::Mil.new(0.5), "the text")
        }
        .into(),
    );
    let Call::Text {
        x,
        y,
        height,
        text,
        color,
        anchor,
    } = single(draw(&reticle))
    else {
        panic!("not a text")
    };
    assert_approx(x, 5000.0, 1e-2);
    assert_approx(y, 5000.0, 1e-2);
    assert_approx(height, 500.0, 1e-2);
    assert_eq!(text, "the text");
    assert_eq!(color, "cyan");
    assert_eq!(anchor, TextAnchor::Left);
}

/// The path: created first, then the segments in order, closed (it is filled), drawn last with
/// the same path.
#[test]
fn reticle_element_path() {
    let mut reticle = create_reticle(10.0, None);
    let mut path = ReticlePath {
        color: Some("red".to_owned()),
        fill: Some(true),
        ..ReticlePath::new()
    };
    path.elements.extend([
        ReticlePathElement::MoveTo {
            position: mil(-2.5, 0.0),
        },
        ReticlePathElement::LineTo {
            position: mil(0.0, 1.0),
        },
        ReticlePathElement::LineTo {
            position: mil(2.5, 0.0),
        },
        ReticlePathElement::Arc {
            position: mil(-2.5, 0.0),
            radius: AngularUnit::Mil.new(2.5),
            clockwise: false,
            major_arc: true,
        },
    ]);
    reticle.elements.push(path.into());

    let calls = draw(&reticle);
    assert_eq!(calls.len(), 7, "{calls:?}");
    assert_eq!(
        calls[0],
        Call::CreatePath { id: 1 },
        "creating a path first"
    );
    let Call::MoveTo { id: 1, x, y } = calls[1] else {
        panic!("{:?}", calls[1])
    };
    assert_approx(x, 2500.0, 1e-2);
    assert_approx(y, 5000.0, 1e-2);
    let Call::LineTo { id: 1, x, y } = calls[2] else {
        panic!("{:?}", calls[2])
    };
    assert_approx(x, 5000.0, 1e-2);
    assert_approx(y, 4000.0, 1e-2);
    let Call::LineTo { id: 1, x, y } = calls[3] else {
        panic!("{:?}", calls[3])
    };
    assert_approx(x, 7500.0, 1e-2);
    assert_approx(y, 5000.0, 1e-2);
    let Call::Arc {
        id: 1,
        r,
        x,
        y,
        large_arc,
        clockwise,
    } = calls[4]
    else {
        panic!("{:?}", calls[4])
    };
    assert_approx(r, 2500.0, 1e-2);
    assert_approx(x, 2500.0, 1e-2);
    assert_approx(y, 5000.0, 1e-2);
    assert!(large_arc);
    assert!(!clockwise);
    // C# closes a filled path before drawing it (the mock path ignores `Close`)
    assert_eq!(calls[5], Call::Close { id: 1 });
    let Call::Path {
        id,
        width,
        fill,
        ref color,
        ..
    } = calls[6]
    else {
        panic!("{:?}", calls[6])
    };
    assert_eq!(id, 1, "the path drawn is the path created");
    assert_approx(width, 1.0, 1e-2);
    assert!(fill);
    assert_eq!(color, "red");
}

#[test]
fn path_not_filled_is_not_closed() {
    let mut reticle = create_reticle(10.0, None);
    let mut path = ReticlePath::new();
    path.elements.push(ReticlePathElement::MoveTo {
        position: mil(0.0, 0.0),
    });
    path.elements.push(ReticlePathElement::LineTo {
        position: mil(1.0, 1.0),
    });
    reticle.elements.push(path.into());
    let calls = draw(&reticle);
    assert_eq!(calls.len(), 4, "{calls:?}");
    assert!(!calls.iter().any(|c| matches!(c, Call::Close { .. })));
    assert_eq!(
        calls[3],
        Call::Path {
            id: 1,
            width: 1.0,
            fill: false,
            color: "black".to_owned(),
            style: ReticleLineStyle::Solid
        }
    );
}

/// The defaults of the optional properties: black, solid, not filled, width 1.
#[test]
fn element_defaults() {
    let mut reticle = create_reticle(10.0, None);
    reticle
        .elements
        .push(ReticleLine::new(mil(0.0, 0.0), mil(1.0, 0.0)).into());
    reticle
        .elements
        .push(ReticleRectangle::new(mil(0.0, 0.0), mil(1.0, 1.0)).into());
    let calls = draw(&reticle);
    assert_eq!(
        calls[0],
        Call::Line {
            x1: 5000.0,
            y1: 5000.0,
            x2: 6000.0,
            y2: 5000.0,
            width: 1.0,
            color: "black".to_owned(),
            style: ReticleLineStyle::Solid
        }
    );
    assert_eq!(
        calls[1],
        Call::Rectangle {
            x1: 5000.0,
            y1: 5000.0,
            x2: 6000.0,
            y2: 6000.0,
            width: 1.0,
            fill: false,
            color: "black".to_owned(),
            style: ReticleLineStyle::Solid
        }
    );
}

/// A deliberate difference: a text without a color is black, like the other elements (C# passes
/// `null` to the canvas).
#[test]
fn text_without_color_is_black() {
    let mut reticle = create_reticle(10.0, None);
    reticle.elements.push(
        ReticleText {
            anchor: Some(TextAnchor::Center),
            ..ReticleText::new(mil(1.0, 1.0), AngularUnit::Mil.new(0.5), "x")
        }
        .into(),
    );
    let Call::Text { color, anchor, .. } = single(draw(&reticle)) else {
        panic!("not a text")
    };
    assert_eq!(color, "black");
    assert_eq!(anchor, TextAnchor::Center);
}

/// A deliberate difference: a reticle without a zero point is drawn with the zero in its center
/// (C# throws `NullReferenceException`).
#[test]
fn reticle_without_zero_uses_the_center() {
    let mut reticle = create_reticle(10.0, None);
    reticle.zero = None;
    reticle
        .elements
        .push(ReticleLine::new(mil(-5.0, -5.0), mil(1.0, 2.0)).into());
    let Call::Line { x1, y1, x2, y2, .. } = single(draw(&reticle)) else {
        panic!("not a line")
    };
    assert_eq!((x1, y1, x2, y2), (0.0, 10000.0, 6000.0, 3000.0));
}

// ------------------------------------------------------------------------------------------
// The target

/// A trajectory row with only the fields the controller reads (C# `TrajectoryPoint` with the
/// adjustments of `BallisticMath.CalculateAdjustment`, or given).
fn row(distance: Distance, drop_adjustment: Angle, windage_adjustment: Angle) -> TrajectoryPoint {
    TrajectoryPoint {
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
        drop_adjustment,
        windage_adjustment,
        optimal_game_weight: Measurement::zero(),
        gyroscopic_stability: None,
    }
}

/// C# `BallisticMath.CalculateAdjustment`.
fn adjustment(linear: Distance, distance: Distance) -> Angle {
    if distance.value() > 0.0 {
        Angle::atan(linear / distance)
    } else {
        AngularUnit::Radian.new(0.0)
    }
}

/// The rows of a reference table (C# `TableLoader.Trajectory`).
fn table_trajectory(template: &Template) -> Vec<TrajectoryPoint> {
    template
        .trajectory
        .iter()
        .map(|p| {
            row(
                p.distance,
                adjustment(p.drop, p.distance),
                adjustment(p.windage, p.distance),
            )
        })
        .collect()
}

// How constants calculated (C#):
//     Reticle: 10x10mil
//     Canvas: 10000x1000 pixels
//     Center of Target @ 250ft (see trajectory -> -3.2moa drop (0.95068 mil), 2.6moa windage
//       (0.75828 mil))
//     Map center to target: mil to pixel y: 950 below zero, x: 758 LEFT of zero against
//       zero @ 5000x5000. The windage is positive, which in the trajectory means the
//       bullet went LEFT, so the target sits left of centre - see
//       reticle_draw_shot_windage_goes_to_the_drift_side.
//     Linear size of the target = atan(8 inches / 250 yards) = 0.905414549 mil => 905 pixels
//     c1 = center - size / 2, c2 = center + size / 2
#[test]
fn reticle_draw_shot() {
    let template = Template::load("g1_wind");
    let trajectory = table_trajectory(&template);
    let reticle = create_reticle(10.0, None);
    let mut canvas = RecordingCanvas::new();
    ReticleDrawController::new(&reticle, &mut canvas)
        .draw_target(
            &trajectory,
            DistanceUnit::Inch.new(8.0),
            DistanceUnit::Yard.new(250.0),
            "zecolor",
        )
        .unwrap();
    let Call::Rectangle {
        x1,
        y1,
        x2,
        y2,
        width,
        fill,
        color,
        ..
    } = single(canvas.calls())
    else {
        panic!("not a rectangle")
    };
    assert_approx(x1, 3789.0, 5.0);
    assert_approx(y1, 5497.0, 5.0);
    assert_approx(x2, 4694.0, 5.0);
    assert_approx(y2, 6403.0, 5.0);
    assert_approx(width, 1.0, 0.1);
    assert!(!fill);
    assert_eq!(color, "zecolor");
}

/// The reticle's X grows to the right, while `TrajectoryPoint::windage` is positive to the
/// LEFT. `draw_target` has to negate one to get the other. The drop must NOT be negated,
/// because the reticle's Y and `drop_adjustment` agree that positive is up.
#[test]
fn reticle_draw_shot_windage_goes_to_the_drift_side() {
    let rows = [
        (
            -1.0,
            true,
            "right-drifting bullet (negative windage) draws right of centre",
        ),
        (
            1.0,
            false,
            "left-drifting bullet (positive windage) draws left of centre",
        ),
    ];
    for (windage_mil, expect_right, because) in rows {
        let reticle = create_reticle(10.0, None); // 10x10 mil, zero at 5,5 -> 1000 px per mil
        let distance = DistanceUnit::Yard.new(1000.0);
        let point = row(
            distance,
            AngularUnit::Mil.new(-2.0),
            AngularUnit::Mil.new(windage_mil),
        );
        // FindByDistance needs a point beyond the target distance before it returns anything
        let beyond_distance = DistanceUnit::Yard.new(1100.0);
        let beyond = row(
            beyond_distance,
            adjustment(DistanceUnit::Inch.new(-150.0), beyond_distance),
            adjustment(DistanceUnit::Inch.new(0.0), beyond_distance),
        );

        let mut canvas = RecordingCanvas::new();
        ReticleDrawController::new(&reticle, &mut canvas)
            .draw_target(
                &[point, beyond],
                DistanceUnit::Inch.new(36.0),
                distance,
                "red",
            )
            .unwrap();
        let Call::Rectangle { x1, y1, x2, .. } = single(canvas.calls()) else {
            panic!("not a rectangle")
        };

        let centre_x = (f64::from(x1) + f64::from(x2)) / 2.0;
        if expect_right {
            assert!(centre_x > 5000.0, "{because}: {centre_x}");
        } else {
            assert!(centre_x < 5000.0, "{because}: {centre_x}");
        }
        // the magnitude is the windage, mirrored only in sign
        common::approx(
            (centre_x - 5000.0).abs(),
            1000.0 * windage_mil.abs(),
            5.0,
            "the offset from the axis is the windage itself",
        );
        // and the drop is NOT negated: 2 mil of drop is 2000 px below the 5000 axis
        let centre_y = f64::from(y1) + (f64::from(x2) - f64::from(x1)) / 2.0;
        common::approx(
            centre_y,
            7000.0,
            5.0,
            "DropAdjustment shares its sign convention with the reticle's Y",
        );
    }
}

/// C# `FindByDistance`: nothing is drawn when no row is past the target distance.
#[test]
fn no_target_without_a_row_past_the_distance() {
    let reticle = create_reticle(10.0, None);
    let distance = DistanceUnit::Yard.new(100.0);
    let rows = [row(distance, Measurement::zero(), Measurement::zero())];
    let mut canvas = RecordingCanvas::new();
    let mut controller = ReticleDrawController::new(&reticle, &mut canvas);
    controller
        .draw_target(&rows, DistanceUnit::Inch.new(8.0), distance, "red")
        .unwrap();
    controller
        .draw_target(&[], DistanceUnit::Inch.new(8.0), distance, "red")
        .unwrap();
    assert!(canvas.calls().is_empty());
}

// ------------------------------------------------------------------------------------------
// The bullet drop compensator

fn bdc_point(y: f64, offset: f64) -> ReticleBulletDropCompensatorPoint {
    ReticleBulletDropCompensatorPoint::new(
        mil(0.0, y),
        AngularUnit::Mil.new(offset),
        AngularUnit::Mil.new(0.5),
    )
}

#[test]
fn bdc_long_range() {
    let template = Template::load("g1_nowind");
    let mut reticle = create_reticle(10.0, None);

    // we need detailed trajectory to calculate BDC
    let calculator = TrajectoryCalculator::default();
    let zero = calculator
        .calculate_zero_parameters(
            &template.ammunition,
            Some(&template.atmosphere),
            &template.rifle,
            &template.rifle.zero,
            None,
            &[],
            None,
            None,
        )
        .unwrap();
    let mut shot = ShotParameters::new(DistanceUnit::Yard.new(10.0), DistanceUnit::Yard.new(500.0));
    shot.zero_drop_adjustment = zero.zero_drop_adjustment;
    let trajectory = calculator
        .calculate(
            &template.ammunition,
            &template.rifle,
            Some(&template.atmosphere),
            &shot,
            &template.winds(),
            None,
        )
        .unwrap();

    reticle.bullet_drop_compensator.push(bdc_point(-0.5, 0.0));
    reticle.bullet_drop_compensator.push(bdc_point(-1.0, 1.0));
    reticle.bullet_drop_compensator.push(bdc_point(-2.0, -1.0));

    let mut canvas = RecordingCanvas::new();
    ReticleDrawController::new(&reticle, &mut canvas)
        .draw_bullet_drop_compensator(
            &trajectory,
            template.rifle.zero.distance,
            false,
            DistanceUnit::Yard,
            "black",
        )
        .unwrap();
    let calls = canvas.calls();
    assert_eq!(calls.len(), 3, "{calls:?}");

    // (x, y, distance): x = center + offset; y = the point − text height / 2
    let expected: [(f32, f32, f32); 3] = [
        (5000.0, 5750.0, 195.0), // ~195 yards on the trajectory of the test
        (6000.0, 6250.0, 257.0), // ~257 yards
        (4000.0, 7250.0, 356.0), // ~356 yards
    ];
    for (ex, ey, ed) in expected {
        let found = calls.iter().any(|call| {
            let Call::Text {
                x,
                y,
                height,
                text,
                color,
                anchor,
            } = call
            else {
                return false;
            };
            approximately(*x, ex, 1e-2)
                && approximately(*y, ey, 1e-2)
                && approximately(*height, 500.0, 1e-2)
                && text
                    .parse::<f32>()
                    .is_ok_and(|d| approximately(d, ed, 10.0))
                && color == "black"
                && *anchor == TextAnchor::Left
        });
        assert!(found, "no label ~{ed} yd at ({ex}, {ey}): {calls:?}");
    }
}

/// The label is C# `Math.Round(distance.In(units)).ToString()`: rounded half to even, written
/// as .NET writes the number.
#[test]
fn bdc_label_text() {
    let mut reticle = create_reticle(10.0, None);
    reticle.bullet_drop_compensator.push(bdc_point(-1.0, 0.0));
    let yd = |v: f64| DistanceUnit::Yard.new(v);
    let rows = |far: f64| {
        vec![
            row(yd(100.0), Measurement::zero(), Measurement::zero()),
            row(yd(far), AngularUnit::Mil.new(-2.0), Measurement::zero()),
        ]
    };
    let label = |far: f64, units: DistanceUnit| {
        let labels =
            bullet_drop_compensator_labels(&reticle, &rows(far), yd(100.0), false, units, "c");
        assert_eq!(labels.len(), 1);
        labels[0].text.clone()
    };
    assert_eq!(label(192.5, DistanceUnit::Yard), "192");
    assert_eq!(label(193.5, DistanceUnit::Yard), "194");
    assert_eq!(label(193.4999, DistanceUnit::Yard), "193");
    assert_eq!(label(250.0, DistanceUnit::Meter), "229"); // 228.6 m
    assert_eq!(label(1e17, DistanceUnit::Inch), "3.6E+18");

    // rows at a distance of 0 or less are skipped (C# 1.1.14), so they never cross a point
    let rows = [
        row(yd(-2.0), Measurement::zero(), Measurement::zero()),
        row(yd(-0.3), AngularUnit::Mil.new(-2.0), Measurement::zero()),
        row(yd(0.0), Measurement::zero(), Measurement::zero()),
    ];
    let labels =
        bullet_drop_compensator_labels(&reticle, &rows, yd(-1.0), false, DistanceUnit::Yard, "c");
    assert!(labels.is_empty(), "{labels:?}");
}

/// A point crossed more than once gets one label with every distance, in the trajectory order
/// and without repeats (C# 1.1.14); the labels come in the order of the BDC points.
#[test]
fn bdc_label_joins_the_crossings_of_a_point() {
    let mut reticle = create_reticle(10.0, None);
    reticle.bullet_drop_compensator.push(bdc_point(1.0, 0.0));
    reticle.bullet_drop_compensator.push(bdc_point(-1.0, 0.0));
    let yd = |v: f64| DistanceUnit::Yard.new(v);
    let mil = |v: f64| AngularUnit::Mil.new(v);
    let rows = [
        row(yd(0.0), Measurement::zero(), Measurement::zero()),
        row(yd(10.0), mil(-2.0), Measurement::zero()),
        row(yd(20.0), mil(2.0), Measurement::zero()),
        row(yd(20.4), mil(2.0), Measurement::zero()),
        row(yd(30.0), mil(0.0), Measurement::zero()),
        row(yd(40.0), mil(1.0), Measurement::zero()),
    ];
    let labels =
        bullet_drop_compensator_labels(&reticle, &rows, yd(100.0), true, DistanceUnit::Yard, "c");
    let texts: Vec<&str> = labels.iter().map(|l| l.text.as_str()).collect();
    // +1: crossed at 20 (up), 30 (down), 40 (touched); −1: at 20 only (the muzzle row is
    // skipped, so 0 → 10 is not a pair)
    assert_eq!(texts, ["20/30/40", "20"]);
}

/// The load of C# `CLAUDE/DEFECTS.md` #1: .308 175 gr at 2600 ft/s, 3 in sight height, 300 yd
/// zero, every yard to 1000 yd.
fn long_zero_trajectory() -> (Distance, Vec<TrajectoryPoint>) {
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
    (zero_distance, trajectory)
}

/// The labels per BDC point (by the point's height in mrad), as numbers of yards; a point has
/// one label at most, its distances separated by `/`.
fn labels_by_point(reticle: &ReticleDefinition, labels: &[ReticleText]) -> Vec<(i32, Vec<f64>)> {
    reticle
        .bullet_drop_compensator
        .iter()
        .map(|point| {
            let y = point.position.y.value_in(AngularUnit::MRad);
            let texts: Vec<&ReticleText> = labels
                .iter()
                .filter(|l| {
                    let label_y = (l.position.y + l.text_height / 2.0).value_in(AngularUnit::MRad);
                    (label_y - y).abs() < 1e-9
                })
                .collect();
            assert!(texts.len() <= 1, "{y} mrad: {texts:?}");
            let distances = texts
                .iter()
                .flat_map(|l| l.text.split('/'))
                .map(|d| d.parse::<f64>().unwrap())
                .collect();
            (y.round() as i32, distances)
        })
        .collect()
}

/// The near BDC and the Mil-Dot fixes of C# 1.1.14 (`CLAUDE/DEFECTS.md` #1): a near BDC with a
/// long zero labels the +1 mrad dot with two distances, where the bullet climbs through it and
/// where it comes back down, in one label.
///
/// The muzzle row (adjustment 0 by convention) is skipped, so no point gets a label from the
/// muzzle → first step segment (about 0 → −80 mrad).
#[test]
fn near_bdc_labels_the_upper_mil_dot_points_with_a_long_zero() {
    let (zero, trajectory) = long_zero_trajectory();
    let reticle = mil_dot_reticle();
    let labels = bullet_drop_compensator_labels(
        &reticle,
        &trajectory,
        zero,
        true,
        DistanceUnit::Yard,
        "black",
    );
    let by_point = labels_by_point(&reticle, &labels);
    for (y, distances) in &by_point {
        match y {
            1 => {
                assert_eq!(distances.len(), 2, "+1 mrad: {distances:?}");
                assert!((40.0..=80.0).contains(&distances[0]), "{distances:?}");
                assert!((150.0..=200.0).contains(&distances[1]), "{distances:?}");
            }
            2..=4 => assert!(distances.is_empty(), "{y} mrad: {distances:?}"),
            -4..=-1 => {
                // only the crossing inside the near zero (~12…22 yd)
                assert_eq!(distances.len(), 1, "{y} mrad: {distances:?}");
                assert!(
                    (5.0..=30.0).contains(&distances[0]),
                    "{y} mrad: {distances:?}"
                );
            }
            _ => unreachable!(),
        }
    }
    // the closer to the center, the later the bullet climbs through the point
    let inner: Vec<f64> = by_point
        .iter()
        .filter(|(y, _)| *y < 0)
        .map(|(_, d)| d[0])
        .collect();
    assert!(inner.windows(2).all(|w| w[0] > w[1]), "{inner:?}");

    // drawn: one text per label, at the point + 1 mrad to the right
    let mut canvas = RecordingCanvas::new();
    ReticleDrawController::new(&reticle, &mut canvas)
        .draw_bullet_drop_compensator(&trajectory, zero, true, DistanceUnit::Yard, "black")
        .unwrap();
    let calls = canvas.calls();
    assert_eq!(calls.len(), labels.len());
    assert_eq!(labels.len(), 5); // −1…−4 and +1 (with both distances)
    // 12 mrad on 10000 units, the zero at 6 mrad: x = (0 + 1 + 6) · 10000 / 12
    assert!(
        calls.iter().all(
            |c| matches!(c, Call::Text { x, .. } if approximately(*x, 7.0 * 10000.0 / 12.0, 0.1))
        ),
        "{calls:?}"
    );
}

/// The far BDC is the same with the upper Mil-Dot points as without them (the C# Mil-Dot): the
/// bullet never rises above the crosshair past the zero.
#[test]
fn far_bdc_is_unchanged_by_the_upper_mil_dot_points() {
    let (zero, trajectory) = long_zero_trajectory();
    let reticle = mil_dot_reticle();
    let mut csharp = reticle.clone();
    csharp
        .bullet_drop_compensator
        .retain(|p| p.position.y.value() < 0.0);
    assert_eq!(csharp.bullet_drop_compensator.len(), 4);

    let far = |r: &ReticleDefinition| {
        bullet_drop_compensator_labels(r, &trajectory, zero, false, DistanceUnit::Yard, "black")
    };
    let labels = far(&reticle);
    assert_eq!(labels, far(&csharp));
    let by_point = labels_by_point(&reticle, &labels);
    for (y, distances) in &by_point {
        assert_eq!(distances.len(), usize::from(*y < 0), "{y}: {distances:?}");
    }
    // the deeper the hold, the farther the distance
    let far_distances: Vec<f64> = by_point
        .iter()
        .filter(|(y, _)| *y < 0)
        .map(|(_, d)| d[0])
        .collect();
    assert!(
        far_distances.windows(2).all(|w| w[0] < w[1]),
        "{far_distances:?}"
    );
    assert!(far_distances[0] > 300.0, "{far_distances:?}");
}

/// A far BDC on a trajectory that starts at or past the zero: the first row starts the first
/// pair (C# 1.1.13 labelled nothing there; fixed in 1.1.14).
#[test]
fn far_bdc_of_a_trajectory_starting_past_the_zero() {
    let (zero, trajectory) = long_zero_trajectory();
    let reticle = mil_dot_reticle();
    let start = trajectory.iter().position(|p| p.distance >= zero).unwrap();
    let full =
        bullet_drop_compensator_labels(&reticle, &trajectory, zero, false, DistanceUnit::Yard, "");
    let tail = bullet_drop_compensator_labels(
        &reticle,
        &trajectory[start..],
        zero,
        false,
        DistanceUnit::Yard,
        "",
    );
    assert_eq!(tail.len(), 4);
    assert_eq!(tail, full);
}

/// The trajectory of the C# `MilDotReticleTest`: .308 175 gr, 0.505 G1, 2600 ft/s, 3 in sight
/// height, 300 yd zero.
fn csharp_mil_dot_test_trajectory(
    dimensions: bool,
    step: f64,
    maximum: f64,
) -> (Distance, Vec<TrajectoryPoint>) {
    let weight = WeightUnit::Grain.new(175.0);
    let bc = BallisticCoefficient::new(0.505, DragTableId::G1);
    let velocity = VelocityUnit::FeetPerSecond.new(2600.0);
    let ammunition = if dimensions {
        Ammunition::with_dimensions(
            weight,
            bc,
            velocity,
            DistanceUnit::Inch.new(0.308),
            DistanceUnit::Inch.new(1.24),
        )
    } else {
        Ammunition::new(weight, bc, velocity)
    };
    let mut sight = Sight::new(DistanceUnit::Inch.new(3.0));
    sight.vertical_click = Some(AngularUnit::MRad.new(0.1));
    sight.horizontal_click = Some(AngularUnit::MRad.new(0.1));
    let rifle = Rifle::new(sight, ZeroingParameters::new(DistanceUnit::Yard.new(300.0)));
    let atmosphere = Atmosphere::default();
    let calculator = TrajectoryCalculator::default();
    let zero = calculator
        .calculate_zero_parameters(
            &ammunition,
            Some(&atmosphere),
            &rifle,
            &rifle.zero,
            None,
            &[],
            None,
            None,
        )
        .unwrap();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(step),
        DistanceUnit::Yard.new(maximum),
    );
    shot.apply(&zero);
    let trajectory = calculator
        .calculate(&ammunition, &rifle, Some(&atmosphere), &shot, &[], None)
        .unwrap();
    (rifle.zero.distance, trajectory)
}

/// C# `MilDotReticleTest.NearBdc_LongZero_LabelsUpperDot`: the bullet peaks at ~+1.2 mrad around
/// 100 yd, so the +1 mrad dot is crossed twice before the zero and one label carries both
/// ranges.
#[test]
fn csharp_near_bdc_long_zero_labels_upper_dot() {
    let (zero, trajectory) = csharp_mil_dot_test_trajectory(true, 1.0, 400.0);
    let labels = bullet_drop_compensator_labels(
        &mil_dot_reticle(),
        &trajectory,
        zero,
        true,
        DistanceUnit::Yard,
        "black",
    );
    // a label of the +1 mrad dot is at y = +1 − 0.3 / 2 = 0.85 mrad
    let at = |y: f64| {
        labels
            .iter()
            .filter(move |l| (l.position.y.value_in(AngularUnit::MRad) - y).abs() < 1e-3)
    };
    let upper: Vec<&ReticleText> = at(0.85).collect();
    assert_eq!(upper.len(), 1, "{labels:?}");
    let upper: Vec<f64> = upper[0]
        .text
        .split('/')
        .map(|d| d.parse().unwrap())
        .collect();
    assert_eq!(upper.len(), 2, "{upper:?}: climbing and descending");
    assert!((40.0..=90.0).contains(&upper[0]), "{upper:?}");
    assert!((140.0..=200.0).contains(&upper[1]), "{upper:?}");

    // the lower dots are still labelled, inside the near zero
    let lower = labels.iter().filter(|l| l.position.y.value() < 0.0).count();
    assert_eq!(lower, 4, "{labels:?}");
}

/// C# `MilDotReticleTest.FarBdc_LongZero_NoUpperLabels`: past the zero the bullet only falls,
/// so the upper dots never get a far-BDC label.
#[test]
fn csharp_far_bdc_long_zero_no_upper_labels() {
    let (zero, trajectory) = csharp_mil_dot_test_trajectory(false, 5.0, 1000.0);
    let labels = bullet_drop_compensator_labels(
        &mil_dot_reticle(),
        &trajectory,
        zero,
        false,
        DistanceUnit::Yard,
        "black",
    );
    assert_eq!(labels.len(), 4, "{labels:?}");
    assert!(
        labels.iter().all(|l| l.position.y.value() < 0.0),
        "{labels:?}"
    );
}

// ------------------------------------------------------------------------------------------
// End to end: Mil-Dot + far BDC + target into an SVG document

#[test]
fn mil_dot_svg_with_bdc_and_target_is_well_formed() {
    let (zero, trajectory) = long_zero_trajectory();
    let reticle = mil_dot_reticle();
    let mut canvas = SvgCanvas::new("Mil-Dot", "5in", "5in");
    let mut controller = ReticleDrawController::new(&reticle, &mut canvas);
    controller.draw_reticle().unwrap();
    controller
        .draw_bullet_drop_compensator(&trajectory, zero, false, DistanceUnit::Yard, "blue")
        .unwrap();
    controller
        .draw_bullet_drop_compensator(&trajectory, zero, true, DistanceUnit::Yard, "green")
        .unwrap();
    controller
        .draw_target(
            &trajectory,
            DistanceUnit::Inch.new(18.0),
            DistanceUnit::Yard.new(500.0),
            "red",
        )
        .unwrap();
    let svg = canvas.to_svg();

    let mut reader = quick_xml::Reader::from_str(&svg);
    let mut names: Vec<String> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    let mut depth = 0;
    loop {
        match reader.read_event().unwrap_or_else(|e| panic!("{e}: {svg}")) {
            quick_xml::events::Event::Start(e) => {
                depth += 1;
                names.push(e.name().as_ref().to_owned());
            }
            quick_xml::events::Event::Empty(e) => {
                names.push(e.name().as_ref().to_owned());
            }
            quick_xml::events::Event::End(_) => depth -= 1,
            quick_xml::events::Event::Text(t) => {
                texts.push(quick_xml::escape::unescape(&t).unwrap().into_owned());
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    assert_eq!(depth, 0);
    let count = |name: &str| names.iter().filter(|n| *n == name).count();
    assert_eq!(names[0], "svg");
    assert_eq!(count("svg"), 1);
    assert_eq!(count("title"), 1);
    assert_eq!(count("circle"), 17);
    assert_eq!(count("line"), 6);
    assert_eq!(count("rect"), 1);
    // far: one label per lower point; near: one per lower point and one (two distances) at
    // +1 mrad
    assert_eq!(count("text"), 4 + 4 + 1);
    assert_eq!(svg.matches("fill=\"blue\"").count(), 4);
    assert_eq!(svg.matches("fill=\"green\"").count(), 5);
    assert_eq!(texts.iter().filter(|t| t.contains('/')).count(), 1);
    assert!(svg.contains("stroke=\"red\" stroke-width=\"1\" fill=\"none\""));
    assert!(texts.iter().any(|t| t == "Mil-Dot"));
}
