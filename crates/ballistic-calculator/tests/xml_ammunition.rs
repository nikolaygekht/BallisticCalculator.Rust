//! Ammunition XML (`ballistic_calculator::xml`): ports of the C# `LegacyDeserializerTest`,
//! the ammunition parts of `CalculatorSerializerTest` (`ReadLegacy_*`, `Roundtrip_Ammunition1`,
//! `Roundtrip_Ammunition2`, `Roundtrip_AmmuntionLibraryEntry`; `SerializerRoundtrip` is the C#
//! helper they use) and `AmmunitionLibraryEntryTest`, plus every real legacy `.ammo` file
//! (`tests/data/legacy-ammo/`, copied from the C# `data/legacy-ammo/`) and the rules of the
//! readers that the C# tests do not cover.
//!
//! Not ported:
//! - `LegacyDeserializerTest.ReadLegacy_NullElement_Throws` (a `&str` cannot be null) and
//!   `Deserialize_UnmatchedElementType_ThrowsWithElementPath` (the generic deserializer with a
//!   reticle type list; the reader here is specific to ammunition — the nearest case,
//!   an unknown root element, is `unknown_root_element_is_an_error`).
//! - `CalculatorSerializerTest.Roundtrip_TrajectoryPoint*`, `Roundtrip_Atmosphere`,
//!   `Roundtrip_ZeroParam_*`, `Roundtrip_Rifle`, `Roundtrip_ShotParameters_*`,
//!   `Roundtrip_ZeroCalculatedParameters*`, `Roundtrip_Wind*`: only ammunition files are
//!   in scope.
//! - `Roundtrip_Ammunition1`/`2` serialize a bare C# `Ammunition`; the files hold library
//!   entries, so the ammunition is wrapped into an entry here.
//!
//! The comparison with files written by the C# serializer is in `xml_csharp_compat.rs`.

use std::path::{Path, PathBuf};

use ballistic_calculator::xml::{read_ammunition, read_ammunition_from, write_ammunition};
use ballistic_calculator::*;
use gehtsoft_measurements::*;

/// `tests/data/<relative>` of the workspace.
fn data_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data")
        .join(relative)
}

/// All files with the extension under `dir`, sorted.
fn files_with_extension(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut result = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == extension) {
                result.push(path);
            }
        }
    }
    result.sort();
    result
}

fn is_invalid(result: Result<AmmunitionLibraryEntry, ballistic_calculator::Error>) -> bool {
    matches!(result, Err(ballistic_calculator::Error::InvalidXml(_)))
}

/// The measurement has exactly this value and unit (`==` on measurements is tolerance-based).
#[track_caller]
fn exactly<U: Unit + std::fmt::Debug>(actual: Option<Measurement<U>>, value: f64, unit: U) {
    let actual = actual.expect("a value");
    assert_eq!(actual.unit(), unit);
    assert_eq!(actual.value().to_bits(), value.to_bits(), "{actual:?}");
}

const VALID_LEGACY: &str = "<ammo-info-ex table=\"G1\" bc=\"0.297\" bullet-weight=\"7.70000g\" muzzle-velocity=\"730.00000m/s\" name=\"7N23\" />";

/// C# `LegacyDeserializerTest.AssertValid`.
fn assert_valid(entry: &AmmunitionLibraryEntry) {
    assert_eq!(entry.name, "7N23");
    assert_eq!(
        entry.ammunition.ballistic_coefficient,
        BallisticCoefficient::new(0.297, DragTableId::G1)
    );
    assert_eq!(entry.ammunition.weight, WeightUnit::Gram.new(7.7));
    assert_eq!(
        entry.ammunition.muzzle_velocity,
        VelocityUnit::MetersPerSecond.new(730.0)
    );
}

/// C# `LegacyDeserializerTest.ReadLegacy_FromStream`.
#[test]
fn read_legacy_from_stream() {
    assert_valid(&read_ammunition_from(VALID_LEGACY.as_bytes()).unwrap());
}

/// C# `LegacyDeserializerTest.ReadLegacy_FromFile`.
#[test]
fn read_legacy_from_file() {
    let path = std::env::temp_dir().join(format!(
        "bc-legacy-{}-{}.ammo",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, VALID_LEGACY).unwrap();
    let result = std::fs::File::open(&path)
        .map_err(|e| e.to_string())
        .and_then(|file| read_ammunition_from(file).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&path);
    assert_valid(&result.unwrap());
}

/// C# `LegacyDeserializerTest.ReadLegacy_MissingRequiredAttribute_Throws`: `name` is required.
#[test]
fn read_legacy_missing_required_attribute_throws() {
    assert!(is_invalid(read_ammunition(
        "<ammo-info-ex table=\"G1\" bc=\"0.297\" bullet-weight=\"7.70000g\" muzzle-velocity=\"730.00000m/s\" />"
    )));
}

/// C# `LegacyDeserializerTest.ReadLegacy_UnparseableBallisticCoefficient_Throws`.
#[test]
fn read_legacy_unparseable_ballistic_coefficient_throws() {
    assert!(is_invalid(read_ammunition(
        "<ammo-info-ex table=\"G1\" bc=\"not-a-number\" bullet-weight=\"7.70000g\" muzzle-velocity=\"730.00000m/s\" name=\"x\" />"
    )));
}

/// C# `LegacyDeserializerTest.ReadLegacy_UnparseableMeasurement_Throws`.
#[test]
fn read_legacy_unparseable_measurement_throws() {
    assert!(is_invalid(read_ammunition(
        "<ammo-info-ex table=\"G1\" bc=\"0.297\" bullet-weight=\"garbage\" muzzle-velocity=\"730.00000m/s\" name=\"x\" />"
    )));
}

/// C# `CalculatorSerializerTest.ReadLegacy_Imperial`.
#[test]
fn read_legacy_imperial() {
    let entry = read_ammunition("<ammo-info-ex table=\"G7\" bc=\"0.305\" bullet-weight=\"250.00000000gr\" muzzle-velocity=\"2960.00000000ft/s\" barrel-length=\"24.00000000in\" bullet-length=\"1.55000000in\" bullet-diameter=\"0.33800000in\" name=\".338 Lapua 250gr\" source=\"Lapua/Litz\" caliber=\".338 Lapua Magnum\" bullet-type=\"FMJ\" />").unwrap();

    assert_eq!(entry.name, ".338 Lapua 250gr");
    assert_eq!(entry.ammunition_type.as_deref(), Some("FMJ"));
    assert_eq!(entry.source.as_deref(), Some("Lapua/Litz"));
    assert_eq!(entry.caliber.as_deref(), Some(".338 Lapua Magnum"));
    assert_eq!(entry.barrel_length, Some(DistanceUnit::Inch.new(24.0)));

    let ammo = &entry.ammunition;
    assert_eq!(
        ammo.ballistic_coefficient,
        BallisticCoefficient::new(0.305, DragTableId::G7)
    );
    assert_eq!(ammo.weight, WeightUnit::Grain.new(250.0));
    assert_eq!(
        ammo.muzzle_velocity,
        VelocityUnit::FeetPerSecond.new(2960.0)
    );
    assert_eq!(ammo.bullet_length, Some(DistanceUnit::Inch.new(1.55)));
    assert_eq!(ammo.bullet_diameter, Some(DistanceUnit::Inch.new(0.338)));
}

/// C# `CalculatorSerializerTest.ReadLegacy_Metric`.
#[test]
fn read_legacy_metric() {
    let entry = read_ammunition("<ammo-info-ex table=\"G1\" bc=\"0.297\" bullet-weight=\"7.70000g\" muzzle-velocity=\"730.00000m/s\" barrel-length=\"410.00000mm\" name=\"7N23\" source=\"GRAU\" caliber=\"7.62x39mm M43\" bullet-type=\"FMJ\" bullet-diameter=\"7.85mm\" bullet-length=\"26mm\" />").unwrap();

    assert_eq!(entry.name, "7N23");
    assert_eq!(entry.ammunition_type.as_deref(), Some("FMJ"));
    assert_eq!(entry.source.as_deref(), Some("GRAU"));
    assert_eq!(entry.caliber.as_deref(), Some("7.62x39mm M43"));
    assert_eq!(
        entry.barrel_length,
        Some(DistanceUnit::Millimeter.new(410.0))
    );

    let ammo = &entry.ammunition;
    assert_eq!(
        ammo.ballistic_coefficient,
        BallisticCoefficient::new(0.297, DragTableId::G1)
    );
    assert_eq!(ammo.weight, WeightUnit::Gram.new(7.7));
    assert_eq!(
        ammo.muzzle_velocity,
        VelocityUnit::MetersPerSecond.new(730.0)
    );
    assert_eq!(ammo.bullet_length, Some(DistanceUnit::Millimeter.new(26.0)));
    assert_eq!(
        ammo.bullet_diameter,
        Some(DistanceUnit::Millimeter.new(7.85))
    );
}

/// C# `CalculatorSerializerTest.ReadLegacy_Incomplete`.
#[test]
fn read_legacy_incomplete() {
    let entry = read_ammunition("<ammo-info-ex table=\"G1\" bc=\"0.297\" bullet-weight=\"7.70000g\" muzzle-velocity=\"730.00000m/s\" name=\"7N23\"  />").unwrap();

    assert_eq!(entry.name, "7N23");
    assert_eq!(entry.ammunition_type, None);
    assert_eq!(entry.source, None);
    assert_eq!(entry.caliber, None);
    assert_eq!(entry.barrel_length, None);

    let ammo = &entry.ammunition;
    assert_eq!(
        ammo.ballistic_coefficient,
        BallisticCoefficient::new(0.297, DragTableId::G1)
    );
    assert_eq!(ammo.weight, WeightUnit::Gram.new(7.7));
    assert_eq!(
        ammo.muzzle_velocity,
        VelocityUnit::MetersPerSecond.new(730.0)
    );
    assert_eq!(ammo.bullet_length, None);
    assert_eq!(ammo.bullet_diameter, None);
}

/// An entry around a bare ammunition (C# serializes the `Ammunition` alone).
fn wrap(ammunition: Ammunition) -> AmmunitionLibraryEntry {
    AmmunitionLibraryEntry {
        ammunition,
        name: "wrapped".to_owned(),
        source: None,
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
    }
}

/// C# `CalculatorSerializerTest.Roundtrip_Ammunition1`.
#[test]
fn roundtrip_ammunition1() {
    let ammo = Ammunition::with_dimensions(
        WeightUnit::Gram.new(9.1),
        BallisticCoefficient::new(0.295, DragTableId::G1),
        VelocityUnit::FeetPerSecond.new(2956.5),
        DistanceUnit::Inch.new(0.224),
        DistanceUnit::Inch.new(0.98),
    );
    let ammo1 = read_ammunition(&write_ammunition(&wrap(ammo.clone())))
        .unwrap()
        .ammunition;

    assert_eq!(ammo1.ballistic_coefficient, ammo.ballistic_coefficient);
    assert_eq!(ammo1.weight, ammo.weight);
    assert_eq!(ammo1.muzzle_velocity, ammo.muzzle_velocity);
    assert_eq!(ammo1.bullet_diameter, ammo.bullet_diameter);
    assert_eq!(ammo1.bullet_length, ammo.bullet_length);
}

/// C# `CalculatorSerializerTest.Roundtrip_Ammunition2`.
#[test]
fn roundtrip_ammunition2() {
    let ammo = Ammunition::new(
        WeightUnit::Gram.new(9.1),
        BallisticCoefficient::new(0.295, DragTableId::G1),
        VelocityUnit::FeetPerSecond.new(2956.5),
    );
    let ammo1 = read_ammunition(&write_ammunition(&wrap(ammo.clone())))
        .unwrap()
        .ammunition;

    assert_eq!(ammo1.ballistic_coefficient, ammo.ballistic_coefficient);
    assert_eq!(ammo1.weight, ammo.weight);
    assert_eq!(ammo1.muzzle_velocity, ammo.muzzle_velocity);
    assert_eq!(ammo1.bullet_diameter, ammo.bullet_diameter);
    assert_eq!(ammo1.bullet_length, ammo.bullet_length);
}

/// C# `CalculatorSerializerTest.Roundtrip_AmmuntionLibraryEntry`.
#[test]
fn roundtrip_ammunition_library_entry() {
    let entry = AmmunitionLibraryEntry {
        name: "Entry name".to_owned(),
        source: Some("Entry source".to_owned()),
        caliber: Some("Entry caliber".to_owned()),
        ammunition_type: Some("BTHP".to_owned()),
        barrel_length: Some(DistanceUnit::Millimeter.new(410.0)),
        ammunition: Ammunition::with_dimensions(
            WeightUnit::Gram.new(9.1),
            BallisticCoefficient::new(0.295, DragTableId::G1),
            VelocityUnit::FeetPerSecond.new(2956.5),
            DistanceUnit::Inch.new(0.224),
            DistanceUnit::Inch.new(0.98),
        ),
    };
    let entry1 = read_ammunition(&write_ammunition(&entry)).unwrap();

    assert_eq!(entry1.name, entry.name);
    assert_eq!(entry1.source, entry.source);
    assert_eq!(entry1.caliber, entry.caliber);
    assert_eq!(entry1.ammunition_type, entry.ammunition_type);
    assert_eq!(entry1.barrel_length, entry.barrel_length);

    assert_eq!(
        entry1.ammunition.ballistic_coefficient,
        entry.ammunition.ballistic_coefficient
    );
    assert_eq!(entry1.ammunition.weight, entry.ammunition.weight);
    assert_eq!(
        entry1.ammunition.muzzle_velocity,
        entry.ammunition.muzzle_velocity
    );
    assert_eq!(
        entry1.ammunition.bullet_diameter,
        entry.ammunition.bullet_diameter
    );
    assert_eq!(
        entry1.ammunition.bullet_length,
        entry.ammunition.bullet_length
    );
}

/// C# `AmmunitionLibraryEntryTest.ParameterizedConstructor_SetsAllProperties`.
#[test]
fn parameterized_constructor_sets_all_properties() {
    let ammo = Ammunition::new(
        WeightUnit::Grain.new(168.0),
        BallisticCoefficient::new(0.45, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2700.0),
    );

    let entry = AmmunitionLibraryEntry::new(
        ammo.clone(),
        "168 gr BTHP",
        Some("unit-test"),
        Some(".308 Winchester"),
        Some("BTHP"),
        Some(DistanceUnit::Inch.new(24.0)),
    );

    // C# `BeSameAs(ammo)`: the entry holds the ammunition it was given
    assert_eq!(entry.ammunition, ammo);
    assert_eq!(entry.name, "168 gr BTHP");
    assert_eq!(entry.source.as_deref(), Some("unit-test"));
    assert_eq!(entry.caliber.as_deref(), Some(".308 Winchester"));
    assert_eq!(entry.ammunition_type.as_deref(), Some("BTHP"));
    assert_eq!(entry.barrel_length, Some(DistanceUnit::Inch.new(24.0)));
}

/// C# `AmmunitionLibraryEntryTest.ParameterizedConstructor_OptionalBarrelLengthDefaultsToNull`
/// (the C# optional argument is an explicit `None` here).
#[test]
fn parameterized_constructor_optional_barrel_length_defaults_to_none() {
    let ammo = Ammunition::new(
        WeightUnit::Grain.new(55.0),
        BallisticCoefficient::new(0.243, DragTableId::G1),
        VelocityUnit::FeetPerSecond.new(3200.0),
    );

    let entry = AmmunitionLibraryEntry::new(
        ammo,
        "55 gr FMJ",
        Some("src"),
        Some("5.56x45"),
        Some("FMJ"),
        None,
    );

    assert_eq!(entry.barrel_length, None);
    assert_eq!(entry.name, "55 gr FMJ");
}

/// Every real legacy `.ammo` file reads (they start with a UTF-8 byte order mark), and survives
/// the BXml round trip exactly: legacy → write → read gives the same values in the same units.
#[test]
fn every_legacy_file_reads_and_round_trips() {
    let files = files_with_extension(&data_path("legacy-ammo"), "ammo");
    assert_eq!(files.len(), 69, "the legacy-ammo test data is incomplete");
    for path in files {
        let bytes = std::fs::read(&path).unwrap();
        let entry =
            read_ammunition_from(&bytes[..]).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!entry.name.is_empty(), "{}", path.display());

        let text = write_ammunition(&entry);
        let again = read_ammunition(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(again, entry, "{}", path.display());
        // `==` is tolerance-based: the written text, which holds the exact values and units,
        // must be stable too
        assert_eq!(write_ammunition(&again), text, "{}", path.display());
    }
}

/// Field details of real legacy files: an escaped `&`, empty strings kept as empty (not
/// missing), a zero barrel length kept, metric and imperial units kept as written.
#[test]
fn legacy_file_details() {
    let read = |relative: &str| {
        let bytes = std::fs::read(data_path(&format!("legacy-ammo/{relative}"))).unwrap();
        read_ammunition_from(&bytes[..]).unwrap()
    };

    let air = read("Air/.22 H&N Barracuda Hunter.ammo");
    assert_eq!(air.name, ".22 H&N Barracuda Hunter");
    exactly(air.barrel_length, 0.0, DistanceUnit::Inch);

    let gp11 = read("7.5x55 GP11.ammo");
    assert_eq!(gp11.source.as_deref(), Some(""));
    assert_eq!(gp11.caliber.as_deref(), Some("7x55mm Swiss"));
    exactly(Some(gp11.ammunition.weight), 11.28, WeightUnit::Gram);
    exactly(
        gp11.ammunition.bullet_length,
        32.5,
        DistanceUnit::Millimeter,
    );

    let sierra = read(".223/.223 69gr Sierra (16in).ammo");
    assert_eq!(sierra.ammunition_type.as_deref(), Some(""));
    exactly(sierra.ammunition.bullet_diameter, 0.224, DistanceUnit::Inch);
    exactly(
        Some(sierra.ammunition.muzzle_velocity),
        2600.0,
        VelocityUnit::FeetPerSecond,
    );

    let eley = read(".22LR/.22LR 40gr Eley.ammo");
    assert_eq!(
        eley.ammunition.ballistic_coefficient.table,
        DragTableId::RA4
    );
}

/// .NET `Enum.TryParse` of the legacy `table`: white space around the name and the numeric
/// value are accepted, the name is case-sensitive.
#[test]
fn legacy_table_is_parsed_as_dotnet_enum() {
    let with_table = |table: &str| {
        read_ammunition(&format!(
            "<ammo-info-ex table=\"{table}\" bc=\"0.3\" bullet-weight=\"1gr\" muzzle-velocity=\"1ft/s\" name=\"x\" />"
        ))
    };
    let table = |text: &str| {
        with_table(text)
            .unwrap()
            .ammunition
            .ballistic_coefficient
            .table
    };
    assert_eq!(table("G7"), DragTableId::G7);
    assert_eq!(table(" RA4 "), DragTableId::RA4);
    assert_eq!(table("4"), DragTableId::G7);
    assert_eq!(table("9"), DragTableId::RA4);
    assert!(is_invalid(with_table("g7")));
    assert!(is_invalid(with_table("")));
    // the table is required even though `bc` is what it is used for
    assert!(is_invalid(read_ammunition(
        "<ammo-info-ex bc=\"0.3\" bullet-weight=\"1gr\" muzzle-velocity=\"1ft/s\" name=\"x\" />"
    )));
}

/// An optional legacy attribute that is present must parse.
#[test]
fn legacy_optional_measurement_must_parse() {
    assert!(is_invalid(read_ammunition(
        "<ammo-info-ex table=\"G1\" bc=\"0.3\" bullet-weight=\"1gr\" muzzle-velocity=\"1ft/s\" name=\"x\" bullet-length=\"long\" />"
    )));
}

const BXML: &str = "<ammunition-library-entry name=\"n\" source=\"s\" caliber=\"c\" ammunition-type=\"t\" barrel-length=\"24in\">\r\n  <ammunition bullet-weight=\"168gr\" ballistic-coefficient=\"0.223G7\" muzzle-velocity=\"2600ft/s\" bullet-diameter=\"0.308in\" bullet-length=\"1.215in\" />\r\n</ammunition-library-entry>";

#[test]
fn bxml_reads_every_field() {
    let entry = read_ammunition(BXML).unwrap();
    assert_eq!(entry.name, "n");
    assert_eq!(entry.source.as_deref(), Some("s"));
    assert_eq!(entry.caliber.as_deref(), Some("c"));
    assert_eq!(entry.ammunition_type.as_deref(), Some("t"));
    exactly(entry.barrel_length, 24.0, DistanceUnit::Inch);
    let ammo = &entry.ammunition;
    exactly(Some(ammo.weight), 168.0, WeightUnit::Grain);
    assert_eq!(
        ammo.ballistic_coefficient,
        BallisticCoefficient::new(0.223, DragTableId::G7)
    );
    exactly(
        Some(ammo.muzzle_velocity),
        2600.0,
        VelocityUnit::FeetPerSecond,
    );
    exactly(ammo.bullet_diameter, 0.308, DistanceUnit::Inch);
    exactly(ammo.bullet_length, 1.215, DistanceUnit::Inch);
    assert_eq!(write_ammunition(&entry), BXML);
}

/// What `XmlDocument.Load` accepts around the data: a byte order mark, an XML declaration,
/// comments, processing instructions, an empty `<ammunition></ammunition>`, unknown attributes
/// and elements; `custom-table` is read.
#[test]
fn bxml_accepts_the_usual_xml_variations() {
    let text = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- saved by hand -->\n<?app x?>\n<ammunition-library-entry extra=\"1\" name=\"a &amp; b &#x41;&#65;\">\n  <unknown><ammunition bullet-weight=\"bad\" /></unknown>\n  <ammunition bullet-weight=\"9.1g\" ballistic-coefficient=\"F1GC\" muzzle-velocity=\"800m/s\" custom-table=\"x.drg\"></ammunition>\n  <ammunition bullet-weight=\"bad\" />\n  some text\n</ammunition-library-entry>\n<!-- end -->\n";
    let entry = read_ammunition(text).unwrap();
    assert_eq!(entry.name, "a & b AA");
    assert_eq!(
        entry.ammunition.ballistic_coefficient,
        BallisticCoefficient::form_factor(1.0, DragTableId::GC)
    );
    exactly(Some(entry.ammunition.weight), 9.1, WeightUnit::Gram);
    assert_eq!(
        entry.ammunition.custom_table_file_name.as_deref(),
        Some("x.drg")
    );
}

/// `custom-table` (C# `Ammunition.CustomTableFileName`) is the last attribute of
/// `<ammunition>`, escaped like the others, written when it is present (even empty).
#[test]
fn bxml_custom_table_round_trips() {
    let mut entry = read_ammunition(BXML).unwrap();
    assert_eq!(entry.ammunition.custom_table_file_name, None);
    for name in ["my table.drg", "", "a&b\"c.drg"] {
        entry.ammunition.custom_table_file_name = Some(name.to_owned());
        let text = write_ammunition(&entry);
        let escaped = name.replace('&', "&amp;").replace('"', "&quot;");
        assert!(
            text.contains(&format!(
                "bullet-length=\"1.215in\" custom-table=\"{escaped}\" />"
            )),
            "{text}"
        );
        assert_eq!(read_ammunition(&text).unwrap(), entry);
    }
    // the legacy form has no such attribute
    let legacy = read_ammunition(VALID_LEGACY).unwrap();
    assert_eq!(legacy.ammunition.custom_table_file_name, None);
}

/// The errors say what is wrong.
#[test]
fn errors_describe_the_problem() {
    let error = read_ammunition(&BXML.replace("bullet-weight=\"168gr\" ", "")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "invalid ammunition XML: `ammunition` has no `bullet-weight`"
    );
    let error = read_ammunition("<rifle />").unwrap_err();
    assert!(error.to_string().contains("`rifle`"), "{error}");
}

/// The C# deserializer takes the type from `data-type` when the root has one.
#[test]
fn bxml_root_type_may_come_from_data_type() {
    let text = BXML
        .replacen(
            "<ammunition-library-entry ",
            "<entry data-type=\"ammunition-library-entry\" ",
            1,
        )
        .replace("</ammunition-library-entry>", "</entry>");
    assert_eq!(read_ammunition(&text).unwrap().name, "n");

    let not_an_entry = bxml_with_root_data_type("ammunition");
    assert!(is_invalid(read_ammunition(&not_an_entry)));
}

fn bxml_with_root_data_type(data_type: &str) -> String {
    BXML.replacen(
        "<ammunition-library-entry ",
        &format!("<ammunition-library-entry data-type=\"{data_type}\" "),
        1,
    )
}

/// Attribute values are not whitespace-normalized (the .NET reader keeps tabs and line breaks).
#[test]
fn bxml_attribute_values_are_not_normalized() {
    let entry =
        read_ammunition(&BXML.replace("source=\"s\"", "source=\"a\tb&#xA;c&#xD;&#xA;d\"")).unwrap();
    assert_eq!(entry.source.as_deref(), Some("a\tb\nc\r\nd"));
}

#[test]
fn bxml_missing_or_bad_values_are_errors() {
    for (what, text) in [
        ("no name", BXML.replace("name=\"n\" ", "")),
        (
            "no ammunition",
            "<ammunition-library-entry name=\"n\" />".to_owned(),
        ),
        (
            "ammunition only as a grandchild",
            "<ammunition-library-entry name=\"n\"><x><ammunition bullet-weight=\"1gr\" ballistic-coefficient=\"1G1\" muzzle-velocity=\"1ft/s\" /></x></ammunition-library-entry>".to_owned(),
        ),
        ("no weight", BXML.replace("bullet-weight=\"168gr\" ", "")),
        ("bad weight", BXML.replace("168gr", "168")),
        (
            "no coefficient",
            BXML.replace("ballistic-coefficient=\"0.223G7\" ", ""),
        ),
        ("bad coefficient", BXML.replace("0.223G7", "0.223G9")),
        (
            "no muzzle velocity",
            BXML.replace("muzzle-velocity=\"2600ft/s\" ", ""),
        ),
        ("bad optional barrel length", BXML.replace("24in", "24 parsecs")),
        ("bad optional diameter", BXML.replace("0.308in", "")),
        ("unknown root", BXML.replace("ammunition-library-entry", "rifle")),
        ("duplicate attribute", BXML.replace("source=\"s\"", "name=\"s\"")),
        ("unclosed root", BXML.replace("</ammunition-library-entry>", "")),
        ("mismatched end", BXML.replace("</ammunition-library-entry>", "</x>")),
        ("two roots", format!("{BXML}{BXML}")),
        ("text after the root", format!("{BXML}text")),
        ("unknown entity", BXML.replace("name=\"n\"", "name=\"&nbsp;\"")),
        ("empty document", String::new()),
        ("only a declaration", "<?xml version=\"1.0\"?>".to_owned()),
        ("not XML", "CFM,a,1,1".to_owned()),
    ] {
        assert!(is_invalid(read_ammunition(&text)), "{what}: {text}");
    }
}

/// `read_ammunition_from` needs UTF-8.
#[test]
fn read_from_bytes_needs_utf8() {
    let mut bytes = VALID_LEGACY.as_bytes().to_vec();
    let index = bytes.len() - 5;
    bytes[index] = 0xff;
    assert!(is_invalid(read_ammunition_from(&bytes[..])));
}

/// C# `Display` forms of the values that need care: the shortest round-trip number, `E`
/// notation, a form factor.
#[test]
fn writes_values_as_dotnet() {
    let entry = AmmunitionLibraryEntry {
        name: "x".to_owned(),
        source: None,
        caliber: Some(String::new()),
        ammunition_type: None,
        barrel_length: Some(DistanceUnit::Millimeter.new(1e21)),
        ammunition: Ammunition::with_dimensions(
            WeightUnit::Grain.new(0.1 + 0.2),
            BallisticCoefficient::form_factor(1.05, DragTableId::GC),
            VelocityUnit::MetersPerSecond.new(12345678901.5),
            DistanceUnit::Meter.new(1e-7),
            DistanceUnit::Line.new(0.0),
        ),
    };
    assert_eq!(
        write_ammunition(&entry),
        "<ammunition-library-entry name=\"x\" caliber=\"\" barrel-length=\"1E+21mm\">\r\n  <ammunition bullet-weight=\"0.30000000000000004gr\" ballistic-coefficient=\"F1.05GC\" muzzle-velocity=\"12345678901.5m/s\" bullet-diameter=\"1E-07m\" bullet-length=\"0ln\" />\r\n</ammunition-library-entry>"
    );
}

/// Attribute escaping as the .NET `XmlTextWriter` does it.
#[test]
fn writes_escapes_as_dotnet() {
    let mut entry = read_ammunition(BXML).unwrap();
    entry.name = "&<>\"'\t\n\r\u{1}\u{1f}\u{7f}\u{85}\u{2028}\u{fffe}\u{ffff}é😀".to_owned();
    let text = write_ammunition(&entry);
    assert!(
        text.starts_with("<ammunition-library-entry name=\"&amp;&lt;&gt;&quot;'\t&#xA;&#xD;&#x1;&#x1F;\u{7f}\u{85}\u{2028}&#xFFFE;&#xFFFF;é😀\" "),
        "{text}"
    );
    assert_eq!(read_ammunition(&text).unwrap().name, entry.name);
}
