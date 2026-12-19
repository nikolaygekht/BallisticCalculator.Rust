//! Port of the C# `ReticleZeroingDataTest` (1.1.14): the optional description, zeroing data
//! and turret data of a reticle (sight height, zero distance, vertical offset, ammunition,
//! rifling, click values, custom turret scales). Each of them may be absent, and absent stays
//! `None`. The XML goes through the `.reticle` text (the C# test looks at the `XmlElement`);
//! the files C# 1.1.14 wrote are in `tests/data/csharp-written/reticle/zeroing*.reticle`.

use std::path::Path;

use ballistic_calculator::reticle::data::*;
use ballistic_calculator::xml::{read_reticle, write_reticle};
use ballistic_calculator::*;
use gehtsoft_measurements::*;

fn create_reticle() -> ReticleDefinition {
    let mut reticle = ReticleDefinition::new(
        "Test Reticle",
        ReticlePosition::from_values(10.0, 10.0, AngularUnit::MRad),
    );
    reticle.zero = Some(ReticlePosition::from_values(5.0, 5.0, AngularUnit::MRad));
    reticle
}

/// Synthetic, uneven angles from the mechanical origin of the turret; zeroed on "3".
fn create_scale() -> TurretScale {
    TurretScale::new(
        Some("Range drum".into()),
        Some("3".into()),
        [("1", 0.0), ("2", 0.9), ("3", 2.0), ("4", 3.4)]
            .into_iter()
            .map(|(name, angle)| TurretMark::new(name, AngularUnit::MRad.new(angle)))
            .collect(),
    )
}

fn create_zeroed_reticle() -> ReticleDefinition {
    let mut reticle = create_reticle();
    reticle.description = Some("PSO-1 style rangefinding grid".into());
    reticle.sight_height = Some(DistanceUnit::Centimeter.new(5.5));
    reticle.zero_distance = Some(DistanceUnit::Meter.new(100.0));
    reticle.vertical_offset = Some(DistanceUnit::Centimeter.new(10.0));
    reticle.ammunition = Some(Ammunition::with_dimensions(
        WeightUnit::Gram.new(9.8),
        BallisticCoefficient::new(0.187, DragTableId::G7),
        VelocityUnit::MetersPerSecond.new(830.0),
        DistanceUnit::Millimeter.new(7.92),
        DistanceUnit::Millimeter.new(35.3),
    ));
    reticle.rifling = Some(Rifling::new(
        DistanceUnit::Millimeter.new(240.0),
        TwistDirection::Right,
    ));
    reticle.vertical_click = Some(AngularUnit::MRad.new(0.1));
    reticle.horizontal_click = Some(AngularUnit::MRad.new(0.05));
    reticle.vertical_scale = Some(create_scale());
    reticle.horizontal_scale = Some(TurretScale::new(
        None,
        None,
        vec![TurretMark::new("L1", AngularUnit::MRad.new(1.0))],
    ));
    reticle
}

fn should_have_no_zeroing_data(reticle: &ReticleDefinition) {
    assert_eq!(reticle.description, None);
    assert_eq!(reticle.sight_height, None);
    assert_eq!(reticle.zero_distance, None);
    assert_eq!(reticle.vertical_offset, None);
    assert_eq!(reticle.ammunition, None);
    assert_eq!(reticle.rifling, None);
    assert_eq!(reticle.vertical_click, None);
    assert_eq!(reticle.horizontal_click, None);
    assert_eq!(reticle.vertical_scale, None);
    assert_eq!(reticle.horizontal_scale, None);
}

/// The attribute names on the root's start tag and the names of the root's child elements.
fn root_attributes(xml: &str) -> &str {
    &xml[..xml.find('>').unwrap()]
}

fn csharp_text(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data/csharp-written/reticle")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

#[test]
fn new_reticle_has_no_zeroing_data() {
    should_have_no_zeroing_data(&create_reticle());
}

#[test]
fn round_trip_all_set() {
    let xml = write_reticle(&create_zeroed_reticle());
    let root = root_attributes(&xml);
    assert!(root.contains(" description=\"PSO-1 style rangefinding grid\""));
    for attribute in [
        "sight-height",
        "zero-distance",
        "vertical-offset",
        "vertical-click",
        "horizontal-click",
    ] {
        assert!(
            root.contains(&format!(" {attribute}=\"")),
            "{attribute}: {root}"
        );
    }
    for element in [
        "ammunition",
        "rifling",
        "vertical-scale",
        "horizontal-scale",
    ] {
        assert!(
            xml.contains(&format!("\r\n  <{element} ")),
            "{element}: {xml}"
        );
    }

    let reticle = read_reticle(&xml).unwrap();
    assert_eq!(
        reticle.description.as_deref(),
        Some("PSO-1 style rangefinding grid")
    );
    assert_eq!(
        reticle.sight_height,
        Some(DistanceUnit::Centimeter.new(5.5))
    );
    assert_eq!(reticle.zero_distance, Some(DistanceUnit::Meter.new(100.0)));
    assert_eq!(
        reticle.vertical_offset,
        Some(DistanceUnit::Centimeter.new(10.0))
    );

    let ammunition = reticle.ammunition.as_ref().unwrap();
    assert_eq!(ammunition.weight, WeightUnit::Gram.new(9.8));
    assert_eq!(ammunition.ballistic_coefficient.value, 0.187);
    assert_eq!(ammunition.ballistic_coefficient.table, DragTableId::G7);
    assert_eq!(
        ammunition.muzzle_velocity,
        VelocityUnit::MetersPerSecond.new(830.0)
    );
    assert_eq!(
        ammunition.bullet_diameter,
        Some(DistanceUnit::Millimeter.new(7.92))
    );
    assert_eq!(
        ammunition.bullet_length,
        Some(DistanceUnit::Millimeter.new(35.3))
    );

    let rifling = reticle.rifling.as_ref().unwrap();
    assert_eq!(rifling.rifling_step, DistanceUnit::Millimeter.new(240.0));
    assert_eq!(rifling.direction, TwistDirection::Right);

    assert_eq!(reticle.vertical_click, Some(AngularUnit::MRad.new(0.1)));
    assert_eq!(reticle.horizontal_click, Some(AngularUnit::MRad.new(0.05)));
    assert_eq!(reticle.vertical_scale, Some(create_scale()));
    let horizontal = reticle.horizontal_scale.as_ref().unwrap();
    assert_eq!(horizontal.name, None);
    assert_eq!(horizontal.zero_mark, None);
    assert_eq!(horizontal.marks.len(), 1);
    assert_eq!(horizontal.marks[0].name, "L1");
    assert_eq!(horizontal.marks[0].angle, AngularUnit::MRad.new(1.0));

    assert_eq!(reticle, create_zeroed_reticle());
}

#[test]
fn round_trip_none_set_stays_none_and_writes_nothing() {
    let xml = write_reticle(&create_reticle());
    let root = root_attributes(&xml);
    for attribute in [
        "description",
        "sight-height",
        "zero-distance",
        "vertical-offset",
        "vertical-click",
        "horizontal-click",
    ] {
        assert!(
            !root.contains(&format!(" {attribute}=")),
            "{attribute}: {root}"
        );
    }
    for element in [
        "ammunition",
        "rifling",
        "vertical-scale",
        "horizontal-scale",
    ] {
        assert!(!xml.contains(&format!("<{element}")), "{element}: {xml}");
    }
    should_have_no_zeroing_data(&read_reticle(&xml).unwrap());
}

/// The form documented in the C# reticle-designer skill (`references/file-format.md`): the
/// scale without `data-type`, everything on one line.
#[test]
fn read_hand_written_file() {
    let text = concat!(
        "<reticle name=\"T\" size-x=\"12mrad\" size-y=\"12mrad\" zero-x=\"6mrad\" zero-y=\"6mrad\" ",
        "         description=\"d\" sight-height=\"5.5cm\" zero-distance=\"100m\" vertical-offset=\"-2in\"",
        "         vertical-click=\"0.1mrad\" horizontal-click=\"0.25moa\">",
        "  <ammunition bullet-weight=\"9.8g\" ballistic-coefficient=\"0.187G7\" muzzle-velocity=\"830m/s\" ",
        "              bullet-diameter=\"7.92mm\" bullet-length=\"35.3mm\" />",
        "  <rifling rifling-step=\"240mm\" direction=\"Right\" />",
        "  <vertical-scale name=\"PSO\" zero-mark=\"1\">",
        "    <marks>",
        "      <turret-mark name=\"1\" angle=\"0mrad\" />",
        "      <turret-mark name=\"2\" angle=\"1.2mrad\" />",
        "    </marks>",
        "  </vertical-scale>",
        "  <elements />",
        "</reticle>",
    );
    let reticle = read_reticle(text).unwrap();

    assert_eq!(reticle.description.as_deref(), Some("d"));
    assert_eq!(
        reticle.sight_height,
        Some(DistanceUnit::Centimeter.new(5.5))
    );
    assert_eq!(reticle.zero_distance, Some(DistanceUnit::Meter.new(100.0)));
    assert_eq!(reticle.vertical_offset, Some(DistanceUnit::Inch.new(-2.0)));
    let ammunition = reticle.ammunition.as_ref().unwrap();
    assert_eq!(ammunition.weight, WeightUnit::Gram.new(9.8));
    assert_eq!(
        ammunition.ballistic_coefficient,
        BallisticCoefficient::new(0.187, DragTableId::G7)
    );
    assert_eq!(
        ammunition.muzzle_velocity,
        VelocityUnit::MetersPerSecond.new(830.0)
    );
    assert_eq!(
        ammunition.bullet_diameter,
        Some(DistanceUnit::Millimeter.new(7.92))
    );
    assert_eq!(
        ammunition.bullet_length,
        Some(DistanceUnit::Millimeter.new(35.3))
    );
    let rifling = reticle.rifling.as_ref().unwrap();
    assert_eq!(rifling.rifling_step, DistanceUnit::Millimeter.new(240.0));
    assert_eq!(rifling.direction, TwistDirection::Right);
    assert_eq!(reticle.vertical_click, Some(AngularUnit::MRad.new(0.1)));
    assert_eq!(reticle.horizontal_click, Some(AngularUnit::MOA.new(0.25)));
    let scale = reticle.vertical_scale.as_ref().unwrap();
    assert_eq!(scale.name.as_deref(), Some("PSO"));
    assert_eq!(scale.zero_mark.as_deref(), Some("1"));
    assert_eq!(scale.marks.len(), 2);
    assert_eq!(
        scale.to_adjustment_by_name("2", 0, None).unwrap(),
        AngularUnit::MRad.new(1.2)
    );
    assert_eq!(reticle.horizontal_scale, None);

    // C# 1.1.14 reads it the same: what it writes back is what Rust writes
    assert_eq!(
        write_reticle(&reticle),
        csharp_text("zeroing-handwritten.reticle")
    );
}

#[test]
fn round_trip_partially_set() {
    let mut original = create_reticle();
    original.zero_distance = Some(DistanceUnit::Yard.new(300.0));
    original.rifling = Some(Rifling::new(
        DistanceUnit::Inch.new(10.0),
        TwistDirection::Left,
    ));
    original.vertical_click = Some(AngularUnit::MOA.new(0.25));

    let reticle = read_reticle(&write_reticle(&original)).unwrap();
    assert_eq!(reticle.zero_distance, Some(DistanceUnit::Yard.new(300.0)));
    let rifling = reticle.rifling.as_ref().unwrap();
    assert_eq!(rifling.rifling_step, DistanceUnit::Inch.new(10.0));
    assert_eq!(rifling.direction, TwistDirection::Left);
    assert_eq!(reticle.description, None);
    assert_eq!(reticle.sight_height, None);
    assert_eq!(reticle.ammunition, None);
    assert_eq!(reticle.vertical_offset, None);
    assert_eq!(reticle.vertical_click, Some(AngularUnit::MOA.new(0.25)));
    assert_eq!(reticle.horizontal_click, None);
    assert_eq!(reticle.vertical_scale, None);
    assert_eq!(reticle.horizontal_scale, None);
}

/// C# `Clone_CopiesZeroingDataDeeply`: a Rust clone is a deep copy by construction.
#[test]
fn clone_copies_zeroing_data() {
    let mut original = create_zeroed_reticle();
    original.ammunition.as_mut().unwrap().custom_table_file_name = Some("custom.drg".into());
    let copy = original.clone();
    assert_eq!(copy, original);
    should_have_no_zeroing_data(&create_reticle().clone());
}

// ------------------------------------------------------------------------------------------
// the files C# 1.1.14 wrote

/// `zeroing.reticle`: every new property (C# `CreateZeroedReticle` with a vertical offset of
/// −10 cm, a custom table, a description that needs escaping, one line, one BDC point).
#[test]
fn csharp_zeroing_file() {
    let mut expected = create_zeroed_reticle();
    expected.name = "Zeroed".into();
    expected.description = Some("PSO-1 style <grid> & \"marks\"\nsecond line".into());
    expected.vertical_offset = Some(DistanceUnit::Centimeter.new(-10.0));
    expected.ammunition.as_mut().unwrap().custom_table_file_name = Some("custom.drg".into());
    expected.elements.push(
        ReticleLine::new(
            ReticlePosition::from_values(-5.0, 0.0, AngularUnit::MRad),
            ReticlePosition::from_values(5.0, 0.0, AngularUnit::MRad),
        )
        .into(),
    );
    expected
        .bullet_drop_compensator
        .push(ReticleBulletDropCompensatorPoint::new(
            ReticlePosition::from_values(0.0, -1.0, AngularUnit::MRad),
            AngularUnit::MRad.new(1.0),
            AngularUnit::MRad.new(0.3),
        ));

    let csharp = csharp_text("zeroing.reticle");
    assert_eq!(write_reticle(&expected), csharp);
    assert_eq!(read_reticle(&csharp).unwrap(), expected);
}

/// `zeroing-partial.reticle`: an ammunition without the optional dimensions, a scale without
/// marks (`<marks />`), no zero point.
///
/// C# 1.1.14 writes this file but cannot read it back: it takes any attribute starting with
/// `zero-` (here `zero-distance`) for the flattened zero point and then misses `zero-x`. Rust
/// reads it (a deliberate difference).
#[test]
fn csharp_zeroing_partial_file() {
    let mut expected = ReticleDefinition::new(
        "Partial",
        ReticlePosition::from_values(10.0, 10.0, AngularUnit::MOA),
    );
    expected.zero_distance = Some(DistanceUnit::Yard.new(300.0));
    expected.rifling = Some(Rifling::new(
        DistanceUnit::Inch.new(10.0),
        TwistDirection::Left,
    ));
    expected.vertical_click = Some(AngularUnit::MOA.new(0.25));
    expected.ammunition = Some(Ammunition::new(
        WeightUnit::Grain.new(168.0),
        BallisticCoefficient::new(0.462, DragTableId::G1),
        VelocityUnit::FeetPerSecond.new(2650.0),
    ));
    expected.horizontal_scale = Some(TurretScale::new(Some("empty".into()), None, Vec::new()));

    let csharp = csharp_text("zeroing-partial.reticle");
    assert_eq!(write_reticle(&expected), csharp);
    assert_eq!(read_reticle(&csharp).unwrap(), expected);
}

/// The JSON shape: the new fields between `zero` and `elements`, left out when `None`.
#[test]
fn json_round_trip() {
    let reticle = create_zeroed_reticle();
    let json = serde_json::to_string(&reticle).unwrap();
    let keys: Vec<String> =
        serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&json)
            .unwrap()
            .keys()
            .cloned()
            .collect();
    let mut expected = vec![
        "name",
        "size",
        "zero",
        "description",
        "sightHeight",
        "zeroDistance",
        "verticalOffset",
        "ammunition",
        "rifling",
        "verticalClick",
        "horizontalClick",
        "verticalScale",
        "horizontalScale",
        "elements",
        "bulletDropCompensator",
    ];
    expected.sort_unstable();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, expected);
    assert_eq!(
        serde_json::from_str::<ReticleDefinition>(&json).unwrap(),
        reticle
    );

    let plain = serde_json::to_string(&create_reticle()).unwrap();
    assert_eq!(
        plain,
        r#"{"name":"Test Reticle","size":{"x":"10mrad","y":"10mrad"},"zero":{"x":"5mrad","y":"5mrad"},"elements":[],"bulletDropCompensator":[]}"#
    );
}

/// A scale without `<marks>` is an error (C#: the property is not optional), as are a mark
/// without a name or an angle and an unknown twist direction.
#[test]
fn reading_errors() {
    let read = |inner: &str| {
        read_reticle(&format!(
            "<reticle name=\"r\" size-x=\"1mil\" size-y=\"1mil\">{inner}<elements /></reticle>"
        ))
    };
    assert!(read("<vertical-scale />").is_err());
    assert!(
        read("<vertical-scale><marks><turret-mark angle=\"1mil\" /></marks></vertical-scale>")
            .is_err()
    );
    assert!(
        read("<vertical-scale><marks><turret-mark name=\"1\" /></marks></vertical-scale>").is_err()
    );
    assert!(read("<rifling rifling-step=\"10in\" direction=\"Up\" />").is_err());
    assert!(read("<rifling direction=\"Left\" />").is_err());
    assert!(read("<ammunition bullet-weight=\"1gr\" />").is_err());
    // the direction is an enumeration: its number is read too
    let r = read("<rifling rifling-step=\"10in\" direction=\"0\" />").unwrap();
    assert_eq!(r.rifling.unwrap().direction, TwistDirection::Left);
}
