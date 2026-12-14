//! Port of the C# `DrgDragTableTest` and of the `.drg` tests of `DragTableTest` (`Drg`,
//! `DrgFromFile_ExposesAllMetadata`, `DrgConstructor_CarriesMetadata`,
//! `DrgConstructor_GuardsPoints`): reading and writing `.drg` files and the public constructor.
//!
//! `save_writes_exactly_as_csharp` is not a C# test: it compares the writer with `.drg` files the
//! C# `Save` wrote (`tests/data/csharp-written/drg/`, made by a one-off .NET 8 console).

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// C# `DrgDragTable.Open(MemoryStream)` over an ASCII text.
fn open_text(content: &str) -> Result<DrgDragTable, ballistic_calculator::Error> {
    DrgDragTable::read(content.as_bytes())
}

#[test]
fn open_header_with_too_few_fields_throws() {
    let error = open_text("CFM,name,0.01\n0.3 1.0\n").unwrap_err();
    assert!(
        matches!(error, ballistic_calculator::Error::InvalidDrgFile(_)),
        "{error:?}"
    );
}

#[test]
fn open_header_with_unknown_tag_throws() {
    let error = open_text("XYZ,name,0.01,0.007,0,0\n0.3 1.0\n").unwrap_err();
    assert!(
        matches!(error, ballistic_calculator::Error::InvalidDrgFile(_)),
        "{error:?}"
    );
}

#[test]
fn open_header_only_no_points_throws() {
    let error = open_text("CFM,name,0.01,0.007,0,0\n").unwrap_err();
    assert!(
        matches!(error, ballistic_calculator::Error::InvalidDrgFile(_)),
        "{error:?}"
    );
}

#[test]
fn open_brl_header_succeeds() {
    let table = open_text("BRL,name,0.0109,0.00782,0,0\n0.20 0.5\n0.30 1.5\n0.25 3.0\n").unwrap();
    assert_eq!(table.table.len(), 3);
    assert_eq!(table.ammunition.name, "name");
}

/// C# `DragTableTest.Drg`.
#[test]
fn drg() {
    let table = reference_drg("drg.txt");
    let ammo = &table.ammunition.ammunition;

    assert_eq!(table.ammunition.name, ".30 Lapua AP492 10.7g");
    approx(ammo.weight.value_in(WeightUnit::Gram), 10.7, 1e-7, "weight");
    approx(
        ammo.bullet_diameter
            .expect("diameter")
            .value_in(DistanceUnit::Millimeter),
        7.83,
        1e-7,
        "diameter",
    );
    approx(
        ammo.bullet_length
            .expect("length")
            .value_in(DistanceUnit::Millimeter),
        29.0,
        1e-7,
        "length",
    );
    assert_eq!(table.ammunition.source.as_deref(), Some("Radar Data"));

    assert_eq!(ammo.ballistic_coefficient.value, 1.0);
    assert_eq!(ammo.ballistic_coefficient.table, DragTableId::GC);
    assert_eq!(
        ammo.ballistic_coefficient.value_type,
        BallisticCoefficientValueType::FormFactor
    );
    approx(
        ammo.ballistic_coefficient_value().unwrap(),
        0.2482,
        5e-5,
        "bc",
    );

    let nodes = table.table.nodes();
    assert_eq!(table.table.len(), 32);
    assert_eq!(nodes[0].drag_coefficient(), 0.180);
    assert_eq!(nodes[0].mach(), 0.0);

    assert_eq!(nodes[3].drag_coefficient(), 0.152);
    assert_eq!(nodes[3].mach(), 0.5);

    assert_eq!(nodes[31].drag_coefficient(), 0.210);
    assert_eq!(nodes[31].mach(), 5.0);
}

/// C# `DragTableTest.DrgFromFile_ExposesAllMetadata`: every header field of a drg file must be
/// reachable after it is read from a file on disk.
#[test]
fn drg_from_file_exposes_all_metadata() {
    let file_name = std::env::temp_dir().join(format!(
        "bc-drg-from-file-{}-{}.drg",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::copy(reference_path("drg.txt"), &file_name).unwrap();

    let result = std::fs::File::open(&file_name)
        .map_err(|e| e.to_string())
        .and_then(|file| DrgDragTable::read(file).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&file_name);
    let table = result.unwrap();
    let ammo = &table.ammunition.ammunition;

    assert_eq!(table.table.id(), DragTableId::GC);
    assert_eq!(table.ammunition.name, ".30 Lapua AP492 10.7g");
    assert_eq!(table.ammunition.source.as_deref(), Some("Radar Data"));
    approx(ammo.weight.value_in(WeightUnit::Gram), 10.7, 1e-7, "weight");
    approx(
        ammo.bullet_diameter
            .expect("diameter")
            .value_in(DistanceUnit::Millimeter),
        7.83,
        1e-7,
        "diameter",
    );
    approx(
        ammo.bullet_length
            .expect("length")
            .value_in(DistanceUnit::Millimeter),
        29.0,
        1e-7,
        "length",
    );
    assert_eq!(table.table.len(), 32);
}

/// C# `DragTableTest.DrgConstructor_CarriesMetadata`.
#[test]
fn drg_constructor_carries_metadata() {
    let points = [
        DragTablePoint::new(0.0, 0.14),
        DragTablePoint::new(1.0, 0.30),
        DragTablePoint::new(5.0, 0.25),
    ];

    let table = DrgDragTable::new(
        &points,
        "hand-made",
        WeightUnit::Grain.new(168.0),
        DistanceUnit::Inch.new(0.308),
        Some(DistanceUnit::Inch.new(1.226)),
        Some("measured"),
        None,
    )
    .unwrap();
    let ammo = &table.ammunition.ammunition;

    assert_eq!(table.table.id(), DragTableId::GC);
    assert_eq!(table.table.len(), 3);
    assert_eq!(table.ammunition.name, "hand-made");
    assert_eq!(table.ammunition.source.as_deref(), Some("measured"));
    approx(
        ammo.weight.value_in(WeightUnit::Grain),
        168.0,
        1e-7,
        "weight",
    );
    approx(
        ammo.bullet_diameter
            .expect("diameter")
            .value_in(DistanceUnit::Inch),
        0.308,
        1e-7,
        "diameter",
    );
    approx(
        ammo.bullet_length
            .expect("length")
            .value_in(DistanceUnit::Inch),
        1.226,
        1e-7,
        "length",
    );
    assert_eq!(
        ammo.ballistic_coefficient.value_type,
        BallisticCoefficientValueType::FormFactor
    );
    assert_eq!(ammo.ballistic_coefficient.table, DragTableId::GC);

    // the optional metadata defaults the same way a file without those fields loads
    let bare = DrgDragTable::new(
        &points,
        "bare",
        WeightUnit::Grain.new(168.0),
        DistanceUnit::Inch.new(0.308),
        None,
        None,
        None,
    )
    .unwrap();
    assert!(bare.ammunition.ammunition.bullet_length.is_none());
    assert_eq!(bare.ammunition.source.as_deref(), Some("drg file"));
    approx(
        bare.ammunition
            .ammunition
            .muzzle_velocity
            .value_in(VelocityUnit::MetersPerSecond),
        500.0,
        1e-7,
        "muzzle velocity",
    );
}

/// C# `DragTableTest.DrgConstructor_GuardsPoints`. The C# `null` points (a slice cannot be
/// null) become an empty slice here.
#[test]
fn drg_constructor_guards_points() {
    let weight = WeightUnit::Grain.new(168.0);
    let diameter = DistanceUnit::Inch.new(0.308);
    let new = |points: &[DragTablePoint]| {
        DrgDragTable::new(points, "x", weight, diameter, None, None, None)
    };

    for (points, what) in [
        (&[][..], "no points"),
        (&[DragTablePoint::new(0.0, 0.14)][..], "a single point"),
        (
            &[
                DragTablePoint::new(1.0, 0.14),
                DragTablePoint::new(0.0, 0.30),
            ][..],
            "descending Mach",
        ),
    ] {
        let error = new(points).unwrap_err();
        assert!(
            matches!(error, ballistic_calculator::Error::InvalidDragTable(_)),
            "{what}: {error:?}"
        );
    }
}

fn sample_entry() -> AmmunitionLibraryEntry {
    AmmunitionLibraryEntry {
        name: "file-bullet".to_owned(),
        source: Some("unit-test".to_owned()),
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
        ammunition: Ammunition {
            bullet_diameter: Some(DistanceUnit::Inch.new(0.308)),
            ..Ammunition::new(
                WeightUnit::Grain.new(168.0),
                BallisticCoefficient::new(1.0, DragTableId::GC),
                VelocityUnit::FeetPerSecond.new(2700.0),
            )
        },
    }
}

/// C# `DrgDragTableTest.SaveToFile_ThenOpenFromFile_RoundTrips`.
#[test]
fn save_to_file_then_open_from_file_round_trips() {
    let knots = [
        BcAtMach::new(0.0, 0.30),
        BcAtMach::new(1.0, 0.28),
        BcAtMach::new(3.0, 0.33),
    ];
    let table = DrgDragTable::from_bc_curve(sample_entry(), DragTableId::G1, &knots).unwrap();

    let path = std::env::temp_dir().join(format!(
        "bc-drg-save-{}-{}.drg",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let result = std::fs::File::create(&path)
        .and_then(|file| table.write(file))
        .map_err(|e| e.to_string())
        .and_then(|()| std::fs::File::open(&path).map_err(|e| e.to_string()))
        .and_then(|file| DrgDragTable::read(file).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&path);
    let reopened = result.unwrap();

    assert_eq!(reopened.table.len(), table.table.len());
    for (r, t) in reopened.table.nodes().iter().zip(table.table.nodes()) {
        approx(r.mach(), t.mach(), 1e-9, "mach");
        approx(r.drag_coefficient(), t.drag_coefficient(), 1e-9, "cd");
    }
    assert_eq!(reopened.ammunition.name, "file-bullet");
}

/// The C#-written file with `\r\n` line ends, whatever the checkout did to them
/// (`.gitattributes` keeps `tests/data/csharp-written/` verbatim, `-text`).
fn csharp_drg(name: &str) -> String {
    let path = format!(
        "{}/../../tests/data/csharp-written/drg/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// `to_drg_text`/`write` produce exactly what the C# `Save` writes: the reference files read and
/// saved again, a table built from a BC curve, and the ASCII replacement of non-ASCII text.
#[test]
fn save_writes_exactly_as_csharp() {
    for (reference, written) in [
        ("drg.txt", "drg.drg"),
        ("drg2.txt", "drg2.drg"),
        ("sierra_168_brl.drg", "sierra_168_brl.drg"),
    ] {
        assert_eq!(
            reference_drg(reference).to_drg_text(),
            csharp_drg(written),
            "{reference}"
        );
    }

    let entry = AmmunitionLibraryEntry {
        name: "test-bullet".to_owned(),
        ammunition: Ammunition::with_dimensions(
            WeightUnit::Grain.new(168.0),
            BallisticCoefficient::new(1.0, DragTableId::GC),
            VelocityUnit::FeetPerSecond.new(2700.0),
            DistanceUnit::Inch.new(0.308),
            DistanceUnit::Inch.new(1.215),
        ),
        ..sample_entry()
    };
    let built = DrgDragTable::from_bc_curve(
        entry,
        DragTableId::G7,
        &[
            BcAtMach::new(0.8, 0.21),
            BcAtMach::new(1.6, 0.23),
            BcAtMach::new(3.0, 0.25),
        ],
    )
    .unwrap();
    assert_eq!(built.to_drg_text(), csharp_drg("factory.drg"));

    // the name is not trimmed, the source is; commas become spaces; non-ASCII becomes `?`
    // per UTF-16 code unit
    let unicode = DrgDragTable::new(
        &[
            DragTablePoint::new(0.0, 0.14),
            DragTablePoint::new(1.0, 0.3),
        ],
        "\u{dc}n\u{ef}\u{1F600},x",
        WeightUnit::Gram.new(10.7),
        DistanceUnit::Millimeter.new(7.83),
        None,
        Some(" a,b\u{a0} "),
        None,
    )
    .unwrap();
    let mut bytes = Vec::new();
    unicode.write(&mut bytes).unwrap();
    assert_eq!(String::from_utf8(bytes).unwrap(), csharp_drg("unicode.drg"));
    assert!(
        unicode
            .to_drg_text()
            .starts_with("CFM,\u{dc}n\u{ef}\u{1F600} x,")
    );
}
