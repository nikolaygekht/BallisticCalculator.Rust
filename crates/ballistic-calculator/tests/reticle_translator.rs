//! Ports `BallisticCalculator.Test/Reticle/DrawCoordinateTransformerTest.cs` (data and
//! tolerance unchanged), plus the angular overloads.

use ballistic_calculator::reticle::draw::CoordinateTranslator;
use gehtsoft_measurements::AngularUnit;

#[track_caller]
fn approx(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1e-5,
        "expected {expected}, got {actual}"
    );
}

// d(0,0)          s(0)
//   +------------------------------+ sy(2.5)
//   |              |               |
//   |--------------+---------------| sy(0) dy(5)
//   |              |               |
//   +------------------------------+ sy(-2.5), sx(2.5)
//                                  d(10,10)
#[test]
fn xy_translation() {
    let cases: [(f32, f32, f32, f32); 5] = [
        (0.0, 0.0, 5.0, 5.0),
        (-2.5, 2.5, 0.0, 0.0),
        (2.5, -2.5, 10.0, 10.0),
        (0.0, -2.5, 5.0, 10.0),
        (1.0, 1.0, 7.0, 3.0),
    ];
    let translator = CoordinateTranslator::new(5.0, 5.0, 2.5, 2.5, 10.0, 10.0);
    for (sx, sy, dx, dy) in cases {
        let (x, y) = translator.transform(sx, sy);
        approx(x, dx);
        approx(y, dy);
    }
}

// d(0,0)          s(0)
//   +------------------------------+ sy(1.5)
//   |--------------+---------------| sy(0) dy(3)
//   |              |               |
//   +------------------------------+ sy(-3.5), sx(2.5)
//                                    d(10,10)
#[test]
fn xy_translation_off_center() {
    let cases: [(f32, f32, f32, f32); 2] = [(-2.5, 1.5, 0.0, 0.0), (2.5, -3.5, 10.0, 10.0)];
    let translator = CoordinateTranslator::new(5.0, 5.0, 2.5, 1.5, 10.0, 10.0);
    for (sx, sy, dx, dy) in cases {
        let (x, y) = translator.transform(sx, sy);
        approx(x, dx);
        approx(y, dy);
    }
}

#[test]
fn angular_values_are_taken_in_mils() {
    let mil = |v: f64| AngularUnit::Mil.new(v);
    let translator =
        CoordinateTranslator::from_angular(mil(5.0), mil(5.0), mil(2.5), mil(1.5), 10.0, 10.0);
    assert_eq!(
        translator,
        CoordinateTranslator::new(5.0, 5.0, 2.5, 1.5, 10.0, 10.0)
    );
    let (x, y) = translator.transform_angular(mil(2.5), mil(-3.5));
    approx(x, 10.0);
    approx(y, 10.0);
    // 1 mil = 3.375 MOA (360·60 / 6400)
    let (x, y) = translator.transform_angular(AngularUnit::MOA.new(3.375), mil(0.0));
    approx(x, 7.0);
    approx(y, 3.0);

    approx(translator.transform_length(0.5), 1.0);
    approx(translator.transform_length_angular(Some(mil(0.25))), 0.5);
    // an unspecified width
    assert_eq!(translator.transform_length_angular(None), 1.0);
}
