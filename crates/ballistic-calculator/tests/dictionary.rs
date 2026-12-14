//! Port of the C# `AmmunitionDictionaryTest` (ammunition types and calibers), plus checks of
//! the caliber text reader that the C# test does not make (the whole embedded list parses,
//! line endings, error handling).
//!
//! Hashes are computed with `DefaultHasher::new()` (fixed keys), so they are deterministic.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use ballistic_calculator::Error;
use ballistic_calculator::dictionary::*;
use gehtsoft_measurements::*;

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn ammunition_type_equality_and_hash_code() {
    let cases = [
        ("a", "b", "a", "b", true),
        ("a", "b", "c", "b", false),
        ("a", "b", "a", "c", false),
        ("a", "b", "c", "d", false),
    ];
    for (a1, a2, b1, b2, equals) in cases {
        let a = AmmunitionType::new(a1, a2);
        let b = AmmunitionType::new(b1, b2);

        assert_eq!(a == b, equals, "{a1} {a2} {b1} {b2}");

        if equals {
            assert_eq!(hash_of(&a), hash_of(&b), "{a1} {a2} {b1} {b2}");
        } else {
            assert_ne!(hash_of(&a), hash_of(&b), "{a1} {a2} {b1} {b2}");
        }
    }
}

#[test]
fn ammunition_type_default_factory() {
    let dictionary = AmmunitionTypeDictionary::create();

    assert!(!dictionary.is_empty());
    assert!(
        dictionary
            .as_slice()
            .windows(2)
            .all(|w| w[0].abbreviation <= w[1].abbreviation)
    );
    assert!(dictionary.iter().any(|t| t.abbreviation == "FMJ"));
    assert!(dictionary.iter().any(|t| t.abbreviation == "JHP"));

    assert_eq!(dictionary[0].abbreviation, "AP");
    assert_eq!(dictionary[0].name, "Armor Piercing");
    let max = dictionary.iter().map(|t| &t.abbreviation).max().unwrap();
    assert_eq!(&dictionary[dictionary.len() - 1].abbreviation, max);

    assert_eq!(AmmunitionTypeDictionary::standard(), &dictionary);
}

fn construct_caliber(
    t: AmmunitionCaliberType,
    group: Option<&str>,
    diameter: &str,
    name: &str,
    altname: &str,
) -> AmmunitionCaliber {
    let g = group.map(|g| g.parse::<Distance>().unwrap());
    let d = diameter.parse::<Distance>().unwrap();
    AmmunitionCaliber::new(t, g, d, name, altname)
}

#[test]
fn ammunition_caliber_equality_and_hash_code() {
    use AmmunitionCaliberType::{Pistol, Rifle};
    type Row<'a> = (
        AmmunitionCaliberType,
        Option<&'a str>,
        &'a str,
        &'a str,
        &'a str,
    );
    let cases: [(Row, Row, bool); 8] = [
        (
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            true,
        ),
        (
            (Pistol, None, "10.5mm", "name", ""),
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            false,
        ),
        (
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            (Rifle, Some("10mm"), "10.5mm", "name", ""),
            false,
        ),
        (
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            (Pistol, Some("9mm"), "10.5mm", "name", ""),
            false,
        ),
        (
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            (Pistol, Some("10mm"), "10.6mm", "name", ""),
            false,
        ),
        (
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            (Pistol, Some("10mm"), "10.5mm", "name1", ""),
            false,
        ),
        (
            (Pistol, Some("10mm"), "10.5mm", "name", ""),
            (Pistol, Some("10mm"), "10.5mm", "name", "name1"),
            false,
        ),
        (
            (Pistol, Some("10mm"), "10.5mm", "name", "name1"),
            (Pistol, Some("10mm"), "10.5mm", "name", "name2"),
            false,
        ),
    ];
    for (index, ((t1, g1, d1, n1, an1), (t2, g2, d2, n2, an2), equals)) in
        cases.into_iter().enumerate()
    {
        let a1 = construct_caliber(t1, g1, d1, n1, an1);
        let a2 = construct_caliber(t2, g2, d2, n2, an2);

        assert_eq!(a1 == a2, equals, "case {index}");
        assert_eq!(a2 == a1, equals, "case {index}");

        if equals {
            assert_eq!(hash_of(&a1), hash_of(&a2), "case {index}");
        } else {
            assert_ne!(hash_of(&a1), hash_of(&a2), "case {index}");
        }
    }
}

#[test]
fn ammunition_caliber_default_factory() {
    let dictionary = AmmunitionCaliberDictionary::create();
    assert!(!dictionary.is_empty());

    let ammo = dictionary.find(|c| c.is("12ga")).unwrap();

    assert_eq!(ammo.type_of_ammunition, AmmunitionCaliberType::Shotgun);
    assert!(ammo.caliber_group.is_none());
    assert_eq!(ammo.bullet_diameter, DistanceUnit::Millimeter.new(18.53));
    assert_eq!(ammo.name, "12ga");
    assert!(ammo.alternative_names.is_empty());

    let ammo = dictionary.find(|c| c.is(".32 WCF")).unwrap();
    assert_eq!(ammo.type_of_ammunition, AmmunitionCaliberType::Pistol);
    assert!(ammo.caliber_group.is_some());
    assert_eq!(ammo.caliber_group, Some(DistanceUnit::Millimeter.new(7.0)));
    assert_eq!(ammo.bullet_diameter, DistanceUnit::Inch.new(0.312));
    assert!(
        ammo.alternative_names
            .iter()
            .any(|a| a == ".32-20 Winchester")
    );
    assert!(ammo.alternative_names.iter().any(|a| a == ".32-20 Marlin"));

    let ammo1 = dictionary.find(|c| c.is(".32-20 Marlin")).unwrap();
    assert!(std::ptr::eq(ammo1, ammo));
}

// --- not in the C# test -------------------------------------------------------------------

#[test]
fn ammunition_caliber_whole_default_list_parses() {
    let lines = DEFAULT_CALIBERS_CSV
        .lines()
        .filter(|l| !l.is_empty())
        .count();
    assert_eq!(lines, 217);
    let dictionary = AmmunitionCaliberDictionary::from_text(DEFAULT_CALIBERS_CSV, false).unwrap();
    assert_eq!(dictionary.len(), 217);
    assert_eq!(AmmunitionCaliberDictionary::standard(), &dictionary);

    let mauser = dictionary.find(|c| c.is("8x57IS")).unwrap();
    assert_eq!(mauser.name, "7.92x57mm Mauser");
    assert_eq!(mauser.alternative_names, ["8mm Mauser", "8x57", "8x57IS"]);
    assert_eq!(mauser.to_string(), "7.92x57mm Mauser");
}

#[test]
fn ammunition_caliber_read_text() {
    let text = "\u{feff}rifle;4mm;0.172\";.17 HMR;.17 Hornady Magnum Rimfire, .17 Hornady Magnum\r\
                \rcannon;;20mm;20mm Vulcan;\npistol;9mm;9mm;9mm Luger;9x19,,  Parabellum ,\n";
    let dictionary = AmmunitionCaliberDictionary::from_text(text, false).unwrap();
    assert_eq!(dictionary.len(), 3);
    assert_eq!(dictionary[0].name, ".17 HMR");
    assert_eq!(
        dictionary[0].caliber_group,
        Some(DistanceUnit::Millimeter.new(4.0))
    );
    assert_eq!(dictionary[0].bullet_diameter, DistanceUnit::Inch.new(0.172));
    assert_eq!(
        dictionary[0].alternative_names,
        [".17 Hornady Magnum Rimfire", ".17 Hornady Magnum"]
    );
    assert_eq!(
        dictionary[1].type_of_ammunition,
        AmmunitionCaliberType::Cannon
    );
    assert_eq!(dictionary[1].caliber_group, None);
    assert_eq!(dictionary[2].alternative_names, ["9x19", "Parabellum"]);
    assert_eq!(dictionary.index_of(|c| c.is("Parabellum")), Some(2));
    assert_eq!(dictionary.index_of(|c| c.is("parabellum")), None);
}

#[test]
fn ammunition_caliber_read_text_errors() {
    const FIELDS: &str = "The line must be exactly 5 fields separated by semicolon (line 2)";
    let bad = [
        ("rifle;4mm;4.2mm;name", FIELDS),
        ("rifle;4mm;4.2mm;name;;", FIELDS),
        (
            "Rifle;4mm;4.2mm;name;",
            "The ammunition type Rifle is unknown (line 2)",
        ),
        ("rifle;4xx;4.2mm;name;", "Can't parse group '4xx' (line 2)"),
        ("rifle; ;4.2mm;name;", "Can't parse group ' ' (line 2)"),
        (
            "rifle;4mm;;name;",
            "Can't parse bullet diameter '' (line 2)",
        ),
        ("rifle;4mm;4.2mm;;", "No name is defined (line 2)"),
        (" ", FIELDS),
    ];
    for (line, message) in bad {
        let text = format!("pistol;9mm;9mm;9mm Luger;\n{line}\nrifle;8mm;8.22mm;8mm Mauser;\n");

        let mut dictionary = AmmunitionCaliberDictionary::new();
        let result = dictionary.read_text(&text, false);
        assert_eq!(
            result,
            Err(Error::InvalidData(message.to_owned())),
            "{line:?}"
        );
        // the lines before the bad one stay read, as in C#
        assert_eq!(dictionary.len(), 1, "{line:?}");

        let dictionary = AmmunitionCaliberDictionary::from_text(&text, true).unwrap();
        assert_eq!(dictionary.len(), 2, "{line:?}");
    }

    // the line number counts the empty lines (C# increments it before the empty-line check)
    let result = AmmunitionCaliberDictionary::from_text(
        "\n\r\npistol;9mm;9mm;9mm Luger;\r\n\rrifle;4mm;4.2xx;name;\n",
        false,
    );
    let error = result.unwrap_err();
    assert_eq!(
        error,
        Error::InvalidData("Can't parse bullet diameter '4.2xx' (line 5)".to_owned())
    );
    assert_eq!(
        error.to_string(),
        "invalid data: Can't parse bullet diameter '4.2xx' (line 5)"
    );
}

#[test]
fn dictionaries_add_and_remove() {
    let mut types = AmmunitionTypeDictionary::new();
    types.add(AmmunitionType::new("B", "b"));
    types.add(AmmunitionType::new("A", "a"));
    types.sort_by(|a, b| a.abbreviation.cmp(&b.abbreviation));
    assert_eq!(types[0].to_string(), "A");
    assert_eq!(types.remove_at(5), None);
    assert_eq!(types.remove_at(0), Some(AmmunitionType::new("A", "a")));
    assert_eq!(types.len(), 1);

    let mut calibers = AmmunitionCaliberDictionary::create();
    let count = calibers.len();
    let removed = calibers.remove_at(0).unwrap();
    assert_eq!(removed.name, "10ga");
    assert_eq!(calibers.len(), count - 1);
    assert!(calibers.remove_at(count).is_none());
    assert!(calibers.get(count).is_none());
}
