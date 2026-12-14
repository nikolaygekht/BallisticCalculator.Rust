//! Files and dictionaries: `readAmmunition`, `writeAmmunition`, `writeDrg`,
//! `ammunitionCalibers`, `ammunitionTypes` (`readDrg` is in [`crate::tools`]).
//!
//! The functions take and return text: reading the file and choosing its encoding is the
//! caller's business (the C# application writes ammunition files as UTF-8 and `.drg` files as
//! ASCII).

use ballistic_calculator as bc;
use ballistic_calculator::dictionary;
use serde::{Deserialize, Serialize};
#[cfg(feature = "js")]
use tsify::{Ts, Tsify};
#[cfg(feature = "js")]
use wasm_bindgen::prelude::*;

use crate::error::FacadeError;
#[cfg(feature = "js")]
use crate::error::{from_serde, internal};
use crate::input::{AmmunitionInput, DragTableInput};
use crate::measurement::parse_opt;
#[cfg(feature = "js")]
use crate::measurement::string_argument;
use crate::output::DrgDragTable;

// ---------------------------------------------------------------------------------------------
// readAmmunition, writeAmmunition

/// An entry of an ammunition library: the ammunition with its descriptive data (engine
/// `AmmunitionLibraryEntry`). `ammunition` can be passed to the calculation as is.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct AmmunitionLibraryEntry {
    /// The name of the projectile, e.g. `"168 gr BTHP"`.
    pub name: String,
    /// Where the data comes from.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The caliber, e.g. `".308 Winchester"` (a name of `ammunitionCalibers()`, by convention).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caliber: Option<String>,
    /// The bullet type, e.g. `"BTHP"` (an abbreviation of `ammunitionTypes()`, by convention).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ammunition_type: Option<String>,
    /// The length of the barrel the muzzle velocity was measured with.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barrel_length: Option<String>,
    /// The projectile.
    pub ammunition: AmmunitionInput,
}

impl AmmunitionLibraryEntry {
    /// The engine entry; errors name `path.<property>` (`path` may be empty).
    pub fn to_engine(&self, path: &str) -> Result<bc::AmmunitionLibraryEntry, FacadeError> {
        let field = |name: &str| {
            if path.is_empty() {
                name.to_owned()
            } else {
                format!("{path}.{name}")
            }
        };
        Ok(bc::AmmunitionLibraryEntry {
            ammunition: self.ammunition.to_engine(&field("ammunition"))?,
            name: self.name.clone(),
            source: self.source.clone(),
            caliber: self.caliber.clone(),
            ammunition_type: self.ammunition_type.clone(),
            barrel_length: parse_opt(self.barrel_length.as_deref(), &field("barrelLength"))?,
        })
    }

    /// The JS form of an engine entry (full-precision measurement strings).
    pub fn from_engine(entry: &bc::AmmunitionLibraryEntry) -> Self {
        AmmunitionLibraryEntry {
            name: entry.name.clone(),
            source: entry.source.clone(),
            caliber: entry.caliber.clone(),
            ammunition_type: entry.ammunition_type.clone(),
            barrel_length: entry.barrel_length.map(|l| l.to_string()),
            ammunition: AmmunitionInput::from_engine(&entry.ammunition),
        }
    }
}

/// The pure part of `readAmmunition`.
pub fn read_entry(text: &str) -> Result<AmmunitionLibraryEntry, FacadeError> {
    Ok(AmmunitionLibraryEntry::from_engine(
        &bc::xml::read_ammunition(text)?,
    ))
}

/// The pure part of `writeAmmunition`.
pub fn write_entry(entry: &AmmunitionLibraryEntry) -> Result<String, FacadeError> {
    Ok(bc::xml::write_ammunition(&entry.to_engine("")?))
}

/// Reads the text of an ammunition file: the XML of the C# application in its current form
/// (`<ammunition-library-entry>`, the `.ammox` files) or the legacy one (`<ammo-info-ex>`, the
/// old `.ammo` files). A byte order mark is ignored.
///
/// Throws an `Error` with the `code` `INVALID_XML` (not well-formed, not an ammunition entry, a
/// required attribute missing, a value that cannot be read), or `INVALID_INPUT` when `text` is
/// not a string.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = readAmmunition)]
pub fn read_ammunition(
    #[wasm_bindgen(unchecked_param_type = "string")] text: JsValue,
) -> Result<Ts<AmmunitionLibraryEntry>, JsValue> {
    let text = string_argument(&text, "text")?;
    read_entry(&text)?.into_ts().map_err(internal)
}

/// Writes an ammunition library entry as the C# application writes it (the
/// `<ammunition-library-entry>` XML, `\r\n` line ends, no XML declaration): save the text as
/// UTF-8. The legacy `<ammo-info-ex>` form is read-only.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `INVALID_BALLISTIC_COEFFICIENT`.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = writeAmmunition)]
pub fn write_ammunition(entry: Ts<AmmunitionLibraryEntry>) -> Result<String, JsValue> {
    let entry = entry.to_rust().map_err(from_serde)?;
    Ok(write_entry(&entry)?)
}

// ---------------------------------------------------------------------------------------------
// writeDrg

/// The pure part of `writeDrg`.
pub fn write_drg_text(table: &DrgDragTable) -> Result<String, FacadeError> {
    let ammunition = table.ammunition.to_engine("ammunition")?;
    let drg = bc::DrgDragTable {
        table: DragTableInput {
            points: table.points.clone(),
        }
        .to_engine("points")?,
        ammunition: bc::AmmunitionLibraryEntry::new(
            ammunition,
            table.name.as_str(),
            table.source.as_deref(),
            None,
            None,
            None,
        ),
    };
    Ok(drg.to_drg_text())
}

/// Writes a drag table as the text of a `.drg` file, as the C# application saves it: the
/// header `CFM,<name>,<weight kg>,<diameter m>,<length m>,<source>` (of the projectile only
/// `name`, `source`, `ammunition.weight`, `ammunition.bulletDiameter` and
/// `ammunition.bulletLength` are written; a missing diameter or length is `0`), then one
/// `"<Cd> <Mach>"` line per point, every line ending with `\r\n`. The numbers are written in
/// the shortest form that reads back exactly. The C# application saves the file as ASCII
/// (non-ASCII characters become `?`); the text here keeps them.
///
/// Takes the `DrgDragTable` of `readDrg` / `radarDragTable`.
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
/// `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_DRAG_TABLE` (fewer than 2 points, Mach not strictly
/// ascending).
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = writeDrg)]
pub fn write_drg(table: Ts<DrgDragTable>) -> Result<String, JsValue> {
    let table = table.to_rust().map_err(from_serde)?;
    Ok(write_drg_text(&table)?)
}

// ---------------------------------------------------------------------------------------------
// ammunitionCalibers, ammunitionTypes

/// The type of an ammunition caliber.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub enum AmmunitionCaliberType {
    /// Pistol ammunition.
    #[serde(rename = "pistol")]
    Pistol,
    /// Rifle ammunition.
    #[serde(rename = "rifle")]
    Rifle,
    /// Shotgun ammunition.
    #[serde(rename = "shotgun")]
    Shotgun,
    /// Large bore (> 14 mm) ammunition.
    #[serde(rename = "cannon")]
    Cannon,
}

/// An ammunition caliber (engine `dictionary::AmmunitionCaliber`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct AmmunitionCaliber {
    /// The type of ammunition.
    pub type_of_ammunition: AmmunitionCaliberType,
    /// The caliber group, e.g. `"7mm"` for all cartridges between 7 and 8 mm.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caliber_group: Option<String>,
    /// The bullet diameter.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub bullet_diameter: String,
    /// The name of the caliber (the value for `AmmunitionLibraryEntry.caliber`).
    pub name: String,
    /// The alternative names of the caliber.
    pub alternative_names: Vec<String>,
}

impl AmmunitionCaliber {
    /// The JS form of an engine caliber.
    pub fn from_engine(caliber: &dictionary::AmmunitionCaliber) -> Self {
        AmmunitionCaliber {
            type_of_ammunition: match caliber.type_of_ammunition {
                dictionary::AmmunitionCaliberType::Pistol => AmmunitionCaliberType::Pistol,
                dictionary::AmmunitionCaliberType::Rifle => AmmunitionCaliberType::Rifle,
                dictionary::AmmunitionCaliberType::Shotgun => AmmunitionCaliberType::Shotgun,
                dictionary::AmmunitionCaliberType::Cannon => AmmunitionCaliberType::Cannon,
            },
            caliber_group: caliber.caliber_group.map(|g| g.to_string()),
            bullet_diameter: caliber.bullet_diameter.to_string(),
            name: caliber.name.clone(),
            alternative_names: caliber.alternative_names.clone(),
        }
    }
}

/// An ammunition (bullet) type, e.g. `FMJ` — "Full Metal Jacket" (engine
/// `dictionary::AmmunitionType`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct AmmunitionType {
    /// The short name (the value for `AmmunitionLibraryEntry.ammunitionType`).
    pub abbreviation: String,
    /// The full name.
    pub name: String,
}

/// The pure part of `ammunitionCalibers`.
pub fn calibers() -> Vec<AmmunitionCaliber> {
    dictionary::AmmunitionCaliberDictionary::standard()
        .iter()
        .map(AmmunitionCaliber::from_engine)
        .collect()
}

/// The pure part of `ammunitionTypes`.
pub fn types() -> Vec<AmmunitionType> {
    dictionary::AmmunitionTypeDictionary::standard()
        .iter()
        .map(|t| AmmunitionType {
            abbreviation: t.abbreviation.clone(),
            name: t.name.clone(),
        })
        .collect()
}

/// The standard ammunition calibers (the list of the C# application), in its order.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = ammunitionCalibers)]
pub fn ammunition_calibers() -> Result<Vec<Ts<AmmunitionCaliber>>, JsValue> {
    calibers()
        .iter()
        .map(|c| c.into_ts().map_err(internal))
        .collect()
}

/// The standard ammunition (bullet) types, sorted by the abbreviation.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = ammunitionTypes)]
pub fn ammunition_types() -> Result<Vec<Ts<AmmunitionType>>, JsValue> {
    types()
        .iter()
        .map(|t| t.into_ts().map_err(internal))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::drg;

    const LEGACY: &str = "\u{feff}<ammo-info-ex table=\"G1\" bc=\"0.297\" bullet-weight=\"7.70000g\" muzzle-velocity=\"730.00000m/s\" name=\"7N23\" barrel-length=\"16in\" bullet-type=\"FMJ\" />";

    #[test]
    fn reads_legacy_and_writes_bxml() {
        let entry = read_entry(LEGACY).unwrap();
        assert_eq!(entry.name, "7N23");
        assert_eq!(entry.ammunition_type.as_deref(), Some("FMJ"));
        assert_eq!(entry.barrel_length.as_deref(), Some("16in"));
        assert_eq!(entry.ammunition.ballistic_coefficient, "0.297G1");
        assert_eq!(entry.ammunition.weight, "7.7g");

        let mut entry = entry;
        entry.ammunition.custom_table_file_name = Some("t.drg".into());
        let text = write_entry(&entry).unwrap();
        assert!(text.starts_with("<ammunition-library-entry name=\"7N23\""));
        assert!(text.contains(" custom-table=\"t.drg\" />"));
        assert_eq!(read_entry(&text).unwrap(), entry);
    }

    #[test]
    fn ammunition_errors_have_codes() {
        assert_eq!(read_entry("<x").unwrap_err().code, "INVALID_XML");
        assert_eq!(read_entry("<rifle />").unwrap_err().code, "INVALID_XML");
        let mut entry = read_entry(LEGACY).unwrap();
        entry.barrel_length = Some("16 parsecs".into());
        let e = write_entry(&entry).unwrap_err();
        assert_eq!(e.code, "INVALID_MEASUREMENT");
        assert!(e.message.starts_with("barrelLength: "), "{}", e.message);
        entry.barrel_length = None;
        entry.ammunition.weight = "heavy".into();
        let e = write_entry(&entry).unwrap_err();
        assert!(
            e.message.starts_with("ammunition.weight: "),
            "{}",
            e.message
        );
    }

    #[test]
    fn drg_round_trips() {
        let text =
            "CFM,test bullet,0.0107,0.00783,0.029,Radar Data\r\n0.18 0\r\n0.152 0.5\r\n0.21 5\r\n";
        let table = drg(text).unwrap();
        assert_eq!(write_drg_text(&table).unwrap(), text);
        let mut bad = table.clone();
        bad.points.truncate(1);
        assert_eq!(write_drg_text(&bad).unwrap_err().code, "INVALID_DRAG_TABLE");
    }

    #[test]
    fn standard_dictionaries() {
        let calibers = calibers();
        assert_eq!(
            calibers.len(),
            dictionary::AmmunitionCaliberDictionary::standard().len()
        );
        let wcf = calibers.iter().find(|c| c.name == ".32 WCF").unwrap();
        assert_eq!(wcf.type_of_ammunition, AmmunitionCaliberType::Pistol);
        assert!(wcf.alternative_names.iter().any(|a| a == ".32-20 Marlin"));
        let types = types();
        assert_eq!(types[0].abbreviation, "AP");
        assert!(types.iter().any(|t| t.abbreviation == "FMJ"));
    }
}
