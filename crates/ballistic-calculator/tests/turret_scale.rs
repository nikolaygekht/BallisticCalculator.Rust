//! Port of the C# `TurretScaleTest` (1.1.14): custom turret scales, labeled marks with angles,
//! combined with the regular clicks. The scales are kept in the reticle definition, see
//! `tests/reticle_zeroing.rs` for their files. The angles are synthetic (not a real PSO-1
//! table); they only need to be uneven.

use ballistic_calculator::Error;
use ballistic_calculator::*;
use gehtsoft_measurements::*;

/// Marks measured from the mechanical origin of the turret, as a manufacturer's table would
/// give them; the weapon is zeroed with the turret on "3".
fn create_scale() -> TurretScale {
    TurretScale::new(
        Some("Range drum".into()),
        Some("3".into()),
        [("1", 0.0), ("2", 0.9), ("3", 2.0), ("4", 3.4), ("5", 5.1)]
            .into_iter()
            .map(|(name, angle)| TurretMark::new(name, AngularUnit::MRad.new(angle)))
            .collect(),
    )
}

const CLICK: Option<Angle> = Some(Measurement::new(0.1, AngularUnit::MRad));

fn mrad(value: f64) -> Angle {
    AngularUnit::MRad.new(value)
}

fn approximately(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} is not {expected} ± {tolerance}"
    );
}

#[test]
fn mark_adjustment_is_relative_to_zero_mark() {
    let scale = create_scale();
    let adjustment = |name| {
        scale
            .mark_adjustment(scale.find(name).unwrap())
            .unwrap()
            .value_in(AngularUnit::MRad)
    };
    approximately(adjustment("3"), 0.0, 1e-12);
    approximately(adjustment("5"), 3.1, 1e-12);
    approximately(adjustment("1"), -2.0, 1e-12);
}

#[test]
fn mark_adjustment_no_zero_mark_angles_as_is() {
    let mut scale = create_scale();
    scale.zero_mark = None;
    let adjustment = scale.mark_adjustment(scale.find("4").unwrap()).unwrap();
    approximately(adjustment.value_in(AngularUnit::MRad), 3.4, 1e-12);
}

#[test]
fn to_adjustment_mark_plus_clicks() {
    let scale = create_scale();
    let adjustment = |name, clicks, click| {
        scale
            .to_adjustment_by_name(name, clicks, click)
            .unwrap()
            .value_in(AngularUnit::MRad)
    };
    approximately(adjustment("4", 3, CLICK), 1.7, 1e-12);
    approximately(adjustment("4", -2, CLICK), 1.2, 1e-12);
    approximately(adjustment("4", 0, None), 1.4, 1e-12);
    // the click may be in another unit than the marks
    let moa = scale
        .to_adjustment_by_name("3", 1, Some(AngularUnit::MOA.new(1.0)))
        .unwrap();
    approximately(moa.value_in(AngularUnit::MOA), 1.0, 1e-9);
    // the result is in the unit of the mark
    assert_eq!(moa.unit(), AngularUnit::MRad);
}

#[test]
fn to_adjustment_clicks_without_click_value_is_an_error() {
    let scale = create_scale();
    assert!(matches!(
        scale.to_adjustment_by_name("4", 1, None),
        Err(Error::InvalidArgument(_))
    ));
}

#[test]
fn to_adjustment_unknown_mark_is_an_error() {
    let scale = create_scale();
    let error = scale.to_adjustment_by_name("11", 0, None).unwrap_err();
    assert_eq!(error, Error::UnknownTurretMark("11".into()));
    assert_eq!(error.to_string(), "the scale has no mark '11'");
}

#[test]
fn to_setting_nearest_mark_plus_clicks() {
    let scale = create_scale();

    // 1.6 mrad: "4" (1.4) is nearest, +2 clicks
    let setting = scale.to_setting(mrad(1.6), CLICK).unwrap();
    assert_eq!(setting.mark.name, "4");
    assert_eq!(setting.clicks, 2);
    approximately(setting.adjustment.value_in(AngularUnit::MRad), 1.6, 1e-9);
    approximately(setting.remainder.value_in(AngularUnit::MRad), 0.0, 1e-9);

    // 2.8 mrad: "5" (3.1) is nearer than "4" (1.4), so the clicks go negative
    let setting = scale.to_setting(mrad(2.8), CLICK).unwrap();
    assert_eq!(setting.mark.name, "5");
    assert_eq!(setting.clicks, -3);

    // the exact mark needs no clicks
    let setting = scale.to_setting(mrad(0.0), CLICK).unwrap();
    assert_eq!(setting.mark.name, "3");
    assert_eq!(setting.clicks, 0);
}

#[test]
fn to_setting_rounds_to_whole_clicks() {
    let scale = create_scale();
    let setting = scale.to_setting(mrad(1.63), CLICK).unwrap();
    assert_eq!(setting.mark.name, "4");
    assert_eq!(setting.clicks, 2);
    approximately(setting.remainder.value_in(AngularUnit::MRad), 0.03, 1e-9);
}

#[test]
fn to_setting_keeps_requested_unit() {
    let scale = create_scale();
    let setting = scale.to_setting(AngularUnit::MOA.new(5.5), CLICK).unwrap(); // ~1.6 mrad
    assert_eq!(setting.mark.name, "4");
    assert_eq!(setting.adjustment.unit(), AngularUnit::MOA);
    assert_eq!(setting.remainder.unit(), AngularUnit::MOA);
    approximately(
        setting.adjustment.value_in(AngularUnit::MOA)
            + setting.remainder.value_in(AngularUnit::MOA),
        5.5,
        1e-9,
    );
}

#[test]
fn to_setting_no_click_value_only_mark() {
    let scale = create_scale();
    let setting = scale.to_setting(mrad(1.6), None).unwrap();
    assert_eq!(setting.mark.name, "4");
    assert_eq!(setting.clicks, 0);
    approximately(setting.adjustment.value_in(AngularUnit::MRad), 1.4, 1e-9);
    approximately(setting.remainder.value_in(AngularUnit::MRad), 0.2, 1e-9);
}

#[test]
fn to_setting_round_trips_with_to_adjustment() {
    let scale = create_scale();
    let mut a = -2.5;
    while a <= 3.5 {
        let setting = scale.to_setting(mrad(a), CLICK).unwrap();
        let adjustment = scale
            .to_adjustment(&setting.mark, setting.clicks, CLICK)
            .unwrap();
        approximately(
            adjustment.value_in(AngularUnit::MRad),
            setting.adjustment.value_in(AngularUnit::MRad),
            1e-9,
        );
        assert!(setting.remainder.value_in(AngularUnit::MRad).abs() <= 0.05 + 1e-9);
        a += 0.05;
    }
}

#[test]
fn empty_scale_is_an_error() {
    assert!(matches!(
        TurretScale::default().to_setting(mrad(1.0), None),
        Err(Error::InvalidTurretScale(_))
    ));
}

#[test]
fn missing_zero_mark_is_an_error() {
    let mut scale = create_scale();
    scale.zero_mark = Some("7".into());
    assert!(matches!(
        scale.to_adjustment_by_name("4", 0, None),
        Err(Error::InvalidTurretScale(_))
    ));
    let error = scale.to_setting(mrad(1.0), None).unwrap_err();
    assert_eq!(
        error.to_string(),
        "invalid turret scale: the zero mark '7' is not found in the scale"
    );
}

#[test]
fn clone_is_equal() {
    let scale = create_scale();
    assert_eq!(scale.clone(), scale);
}

/// The JSON shape: `name` and `zeroMark` left out when `None`, `marks` optional when reading.
#[test]
fn json_round_trip() {
    let scale = create_scale();
    let json = serde_json::to_string(&scale).unwrap();
    assert_eq!(
        json,
        r#"{"name":"Range drum","zeroMark":"3","marks":[{"name":"1","angle":"0mrad"},{"name":"2","angle":"0.9mrad"},{"name":"3","angle":"2mrad"},{"name":"4","angle":"3.4mrad"},{"name":"5","angle":"5.1mrad"}]}"#
    );
    assert_eq!(serde_json::from_str::<TurretScale>(&json).unwrap(), scale);
    assert_eq!(
        serde_json::from_str::<TurretScale>("{}").unwrap(),
        TurretScale::default()
    );
    let setting = scale.to_setting(mrad(1.6), CLICK).unwrap();
    let json = serde_json::to_string(&setting).unwrap();
    assert!(
        json.starts_with(r#"{"mark":{"name":"4","angle":"3.4mrad"},"clicks":2,"adjustment":"#),
        "{json}"
    );
    assert_eq!(
        serde_json::from_str::<TurretSetting>(&json).unwrap(),
        setting
    );
}

/// C# 1.1.13 could not read a `Sight`, hence a `Rifle`, from JSON (C# `CLAUDE/DEFECTS.md` #2);
/// the Rust JSON never had the problem.
#[test]
fn rifle_json_round_trip() {
    let mut sight = Sight::new(DistanceUnit::Centimeter.new(5.5));
    sight.vertical_click = Some(mrad(0.1));
    sight.horizontal_click = Some(mrad(0.05));
    let rifle = Rifle::with_rifling(
        sight,
        ZeroingParameters::new(DistanceUnit::Meter.new(100.0)),
        Rifling::new(DistanceUnit::Millimeter.new(240.0), TwistDirection::Right),
    );
    let rifle2: Rifle = serde_json::from_str(&serde_json::to_string(&rifle).unwrap()).unwrap();
    assert_eq!(rifle2.sight, rifle.sight);
    assert_eq!(rifle2.zero.distance, rifle.zero.distance);
    assert_eq!(rifle2.rifling, rifle.rifling);
}

#[test]
fn sight_json_round_trip() {
    let mut plain = Sight::new(DistanceUnit::Inch.new(1.5));
    plain.vertical_click = Some(AngularUnit::MOA.new(0.25));
    plain.horizontal_click = Some(AngularUnit::MOA.new(0.25));
    let plain2: Sight = serde_json::from_str(&serde_json::to_string(&plain).unwrap()).unwrap();
    assert_eq!(plain2.sight_height, DistanceUnit::Inch.new(1.5));
    assert_eq!(plain2.vertical_click, Some(AngularUnit::MOA.new(0.25)));
    assert_eq!(plain2.horizontal_click, Some(AngularUnit::MOA.new(0.25)));

    let no_clicks = Sight::new(DistanceUnit::Inch.new(1.5));
    let no_clicks: Sight =
        serde_json::from_str(&serde_json::to_string(&no_clicks).unwrap()).unwrap();
    assert_eq!(no_clicks.vertical_click, None);
    assert_eq!(no_clicks.horizontal_click, None);
}
