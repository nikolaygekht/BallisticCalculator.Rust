//! Byte-for-byte compatibility of `xml::write_ammunition` with the C# `BallisticXmlSerializer`,
//! against files the C# library wrote (`tests/data/csharp-written/`, made by a one-off .NET 8
//! console over the C# `BallisticCalculator` 1.1.13):
//! - `legacy-ammo/**.ammox`: every `tests/data/legacy-ammo/**.ammo` read by the C#
//!   `ReadLegacyAmmunitionLibraryEntryFromFile` and written by `SerializeToStream`;
//! - `ammox/*.ammox`: entries built in C# (escaping, control characters, `E` notation, a form
//!   factor, empty strings, `custom-table`).
//!
//! The C# files end their lines with `\r\n`, and `.gitattributes` keeps
//! `tests/data/csharp-written/` byte for byte (`-text`); the expected text is still brought to
//! `\r\n` before the comparison, so a checkout that converted them anyway does not matter.

use std::path::{Path, PathBuf};

use ballistic_calculator::xml::{read_ammunition, read_ammunition_from, write_ammunition};
use ballistic_calculator::*;
use gehtsoft_measurements::*;

fn data_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data")
        .join(relative)
}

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

/// The text of a C#-written file with `\r\n` line ends whatever the checkout did.
fn csharp_text(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// Legacy `.ammo` → Rust BXml is exactly what C# writes for the same file.
#[test]
fn legacy_files_convert_exactly_as_csharp() {
    let legacy_root = data_path("legacy-ammo");
    let csharp_root = data_path("csharp-written/legacy-ammo");
    let files = files_with_extension(&legacy_root, "ammo");
    assert_eq!(files.len(), 69);
    for legacy in files {
        let relative = legacy.strip_prefix(&legacy_root).unwrap();
        let mut expected_path = csharp_root.join(relative).into_os_string();
        expected_path.push("x");
        let expected = csharp_text(Path::new(&expected_path));

        let bytes = std::fs::read(&legacy).unwrap();
        let entry = read_ammunition_from(&bytes[..]).unwrap();
        assert_eq!(write_ammunition(&entry), expected, "{}", relative.display());

        // and the C# file reads back to the same entry
        assert_eq!(
            read_ammunition(&expected).unwrap(),
            entry,
            "{}",
            relative.display()
        );
    }
}

/// C#-written entries read and write back byte for byte (`special.ammox` with its
/// `custom-table`; `special-nocustom.ammox` is the same entry without it).
#[test]
fn csharp_samples_write_back_identically() {
    let dir = data_path("csharp-written/ammox");
    let files = files_with_extension(&dir, "ammox");
    assert_eq!(files.len(), 6);
    for path in files {
        let text = csharp_text(&path);
        let entry = read_ammunition(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(write_ammunition(&entry), text, "{}", path.display());
    }

    // the two `special` files differ only by the custom table
    let mut special = read_ammunition(&csharp_text(&dir.join("special.ammox"))).unwrap();
    let nocustom = read_ammunition(&csharp_text(&dir.join("special-nocustom.ammox"))).unwrap();
    assert_ne!(special, nocustom);
    special.ammunition.custom_table_file_name = None;
    assert_eq!(special, nocustom);
}

#[track_caller]
fn exactly<U: Unit + std::fmt::Debug>(actual: Option<Measurement<U>>, value: f64, unit: U) {
    let actual = actual.expect("a value");
    assert_eq!(actual.unit(), unit);
    assert_eq!(actual.value().to_bits(), value.to_bits(), "{actual:?}");
}

/// The values of `special.ammox` as the C# deserializer reads them (its dump).
#[test]
fn csharp_special_sample_reads_as_in_csharp() {
    let entry = read_ammunition(&csharp_text(&data_path(
        "csharp-written/ammox/special.ammox",
    )))
    .unwrap();
    assert_eq!(
        entry.name,
        "A & B <\"quoted\"> 'apos' \u{dc}n\u{ef}c\u{f6}d\u{e9} 7,62 \u{2713} \u{1F600}"
    );
    assert_eq!(entry.source.as_deref(), Some("line1\nline2\tx\r\ny"));
    assert_eq!(entry.caliber.as_deref(), Some(""));
    assert_eq!(entry.ammunition_type, None);
    exactly(entry.barrel_length, 1e21, DistanceUnit::Millimeter);
    let ammo = &entry.ammunition;
    exactly(Some(ammo.weight), 0.1 + 0.2, WeightUnit::Grain);
    assert_eq!(
        ammo.ballistic_coefficient.value.to_bits(),
        1.05f64.to_bits()
    );
    assert_eq!(ammo.ballistic_coefficient.table, DragTableId::GC);
    assert_eq!(
        ammo.ballistic_coefficient.value_type,
        BallisticCoefficientValueType::FormFactor
    );
    exactly(
        Some(ammo.muzzle_velocity),
        12345678901.5,
        VelocityUnit::MetersPerSecond,
    );
    exactly(ammo.bullet_diameter, 1e-7, DistanceUnit::Meter);
    exactly(ammo.bullet_length, 0.0, DistanceUnit::Line);
    assert_eq!(ammo.custom_table_file_name.as_deref(), Some("my table.drg"));
}

/// The control characters and non-characters of `control.ammox` read as in C#.
#[test]
fn csharp_control_sample_reads_as_in_csharp() {
    let entry = read_ammunition(&csharp_text(&data_path(
        "csharp-written/ammox/control.ammox",
    )))
    .unwrap();
    assert_eq!(
        entry.name,
        "c\u{1}d\u{1f}e\u{7f}f\u{85}g\u{2028}h\u{fffd}i\u{fffe}x\u{ffff}y]]>j\u{a0}k"
    );
    assert_eq!(entry.source, None);
    assert_eq!(entry.caliber, None);
}
