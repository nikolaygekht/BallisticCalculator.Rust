//! Ammunition calibers (C# `AmmunitionCaliber.cs`, `AmmunitionCaliberType.cs`,
//! `AmmunitionCaliberDictionary.cs` with `AmmunitionCaliberFactory`).

use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Index;
use std::sync::LazyLock;

use gehtsoft_measurements::{Distance, DistanceUnit, Measurement};

use super::DEFAULT_CALIBERS_CSV;
use crate::Error;

/// The type of an ammunition caliber (C# `AmmunitionCaliberType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AmmunitionCaliberType {
    /// Pistol ammunition.
    Pistol,
    /// Rifle ammunition.
    Rifle,
    /// Shotgun ammunition.
    Shotgun,
    /// Large bore (>14mm) ammunition.
    Cannon,
}

/// An ammunition caliber (C# `AmmunitionCaliber`). Its name is the value for
/// [`AmmunitionLibraryEntry::caliber`](crate::AmmunitionLibraryEntry::caliber).
///
/// Two calibers are equal (C# `Equals`) when the type, the group, the bullet diameter, the name
/// and the alternative names (in order) are equal; the measurements compare with the
/// measurement tolerance. [`Hash`] follows the C# `GetHashCode`: the measurements are hashed by
/// their base-unit value quantized to 10 significant digits, so tolerance-equal calibers almost
/// always hash equal (a rare rounding-boundary straddle can make them differ, as in C#).
#[derive(Clone, Debug, PartialEq)]
pub struct AmmunitionCaliber {
    /// The type of ammunition.
    pub type_of_ammunition: AmmunitionCaliberType,
    /// The caliber group, e.g. 7mm for all cartridges between 7 and 8 mm.
    pub caliber_group: Option<Distance>,
    /// The bullet diameter.
    pub bullet_diameter: Distance,
    /// The name of the caliber.
    pub name: String,
    /// The alternative names of the caliber.
    pub alternative_names: Vec<String>,
}

impl AmmunitionCaliber {
    /// Creates a caliber. `alternative_names` is a comma-separated list: each name is trimmed
    /// and empty ones are dropped (C# constructor).
    pub fn new(
        type_of_ammunition: AmmunitionCaliberType,
        caliber_group: Option<Distance>,
        bullet_diameter: Distance,
        name: impl Into<String>,
        alternative_names: &str,
    ) -> Self {
        let alternative_names = alternative_names
            .split(',')
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(str::to_owned)
            .collect();
        AmmunitionCaliber {
            type_of_ammunition,
            caliber_group,
            bullet_diameter,
            name: name.into(),
            alternative_names,
        }
    }

    /// Whether `name` is the name or one of the alternative names of the caliber (C# `Is`;
    /// exact, case-sensitive comparison).
    pub fn is(&self, name: &str) -> bool {
        self.name == name || self.alternative_names.iter().any(|a| a == name)
    }
}

impl fmt::Display for AmmunitionCaliber {
    /// The name (C# `ToString`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// The base-unit value rounded to 10 significant digits (C# `Measurement.QuantizeForHash`).
fn quantize_for_hash(value: f64) -> f64 {
    const HASH_SIGNIFICANT_DIGITS: i32 = 10;
    if value == 0.0 {
        return 0.0;
    }
    if !value.is_finite() {
        return value;
    }
    let exponent = value.abs().log10().floor() as i32;
    let scale = 10f64.powi(HASH_SIGNIFICANT_DIGITS - 1 - exponent);
    (value * scale).round_ties_even() / scale
}

fn hash_measurement<H: Hasher>(value: Distance, state: &mut H) {
    quantize_for_hash(value.value_in(Measurement::<DistanceUnit>::base_unit()))
        .to_bits()
        .hash(state);
}

impl Hash for AmmunitionCaliber {
    /// Hashes the same fields C# `GetHashCode` does; see the type documentation.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.type_of_ammunition.hash(state);
        match self.caliber_group {
            Some(group) => {
                1u8.hash(state);
                hash_measurement(group, state);
            }
            None => 0u8.hash(state),
        }
        hash_measurement(self.bullet_diameter, state);
        self.name.hash(state);
        self.alternative_names.hash(state);
    }
}

/// The dictionary of ammunition calibers (C# `AmmunitionCaliberDictionary`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AmmunitionCaliberDictionary {
    list: Vec<AmmunitionCaliber>,
}

static STANDARD: LazyLock<AmmunitionCaliberDictionary> =
    LazyLock::new(AmmunitionCaliberDictionary::create);

impl AmmunitionCaliberDictionary {
    /// An empty dictionary.
    pub fn new() -> Self {
        AmmunitionCaliberDictionary::default()
    }

    /// A new dictionary filled with the default calibers, [`DEFAULT_CALIBERS_CSV`]
    /// (C# `AmmunitionCaliberFactory.Create`).
    pub fn create() -> Self {
        let mut dictionary = AmmunitionCaliberDictionary::new();
        dictionary
            .read_text(DEFAULT_CALIBERS_CSV, false)
            .expect("the embedded caliber list is valid (checked by the tests)");
        dictionary
    }

    /// A new dictionary filled from a text in the format of
    /// [`read_text`](Self::read_text).
    pub fn from_text(text: &str, ignore_errors: bool) -> Result<Self, Error> {
        let mut dictionary = AmmunitionCaliberDictionary::new();
        dictionary.read_text(text, ignore_errors)?;
        Ok(dictionary)
    }

    /// The shared default dictionary (the content of [`create`](Self::create)), built on the
    /// first use.
    pub fn standard() -> &'static AmmunitionCaliberDictionary {
        &STANDARD
    }

    /// Reads calibers from the text and appends them to the dictionary (C#
    /// `AmmunitionCaliberFactory.ReadStream`).
    ///
    /// - One line is one caliber; lines end with `\r\n`, `\n` or `\r`; empty lines are skipped
    ///   (a line of spaces is not empty, and is an error). A leading byte order mark is
    ///   ignored.
    /// - The fields are separated with `;`, and there must be exactly 5 of them:
    ///   1. the type: `pistol`, `rifle`, `shotgun` or `cannon` (exact, case-sensitive);
    ///   2. the caliber group, a distance such as `7mm` or `0.3"`, or empty;
    ///   3. the bullet diameter, a distance;
    ///   4. the primary name, not empty;
    ///   5. the alternative names separated with `,` (may be empty).
    ///
    /// Example: `rifle;4mm;0.172";.17 HMR;.17 Hornady Magnum Rimfire, .17 Hornady Magnum`.
    ///
    /// With `ignore_errors`, invalid lines are skipped; otherwise the first invalid line
    /// returns [`Error::InvalidData`] with the C# message, which names the 1-based line number
    /// (empty lines count) and the offending value, e.g.
    /// `Can't parse bullet diameter '4.2xx' (line 2)`; the calibers read before it stay in the
    /// dictionary (as in C#).
    ///
    /// The C# method reads a stream with an encoding (ASCII by default, BOM detection on);
    /// here the text is already decoded.
    pub fn read_text(&mut self, text: &str, ignore_errors: bool) -> Result<(), Error> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        // C# counts every line, the empty ones too
        for (index, line) in read_lines(text).enumerate() {
            if line.is_empty() {
                continue;
            }
            match parse_line(line, index + 1) {
                Ok(item) => self.add(item),
                Err(_) if ignore_errors => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// The number of items (C# `Count`).
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Whether the dictionary is empty.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The item at `index`, or `None` if the index is out of range.
    pub fn get(&self, index: usize) -> Option<&AmmunitionCaliber> {
        self.list.get(index)
    }

    /// The items in order.
    pub fn as_slice(&self) -> &[AmmunitionCaliber] {
        &self.list
    }

    /// Iterates over the items in order.
    pub fn iter(&self) -> std::slice::Iter<'_, AmmunitionCaliber> {
        self.list.iter()
    }

    /// Adds an item to the end of the list (C# `Add`).
    pub fn add(&mut self, value: AmmunitionCaliber) {
        self.list.push(value);
    }

    /// Removes and returns the item at `index` (C# `RemoveAt`); `None` if the index is out of
    /// range (C# throws `ArgumentOutOfRangeException`).
    pub fn remove_at(&mut self, index: usize) -> Option<AmmunitionCaliber> {
        if index < self.list.len() {
            Some(self.list.remove(index))
        } else {
            None
        }
    }

    /// The index of the first item that matches the predicate (C# `IndexOf`, which returns -1
    /// when nothing matches).
    pub fn index_of<P>(&self, predicate: P) -> Option<usize>
    where
        P: FnMut(&AmmunitionCaliber) -> bool,
    {
        self.list.iter().position(predicate)
    }

    /// The first item that matches the predicate (C# `Find`, which returns `null` when nothing
    /// matches).
    pub fn find<P>(&self, predicate: P) -> Option<&AmmunitionCaliber>
    where
        P: FnMut(&AmmunitionCaliber) -> bool,
    {
        self.index_of(predicate).map(|index| &self.list[index])
    }
}

impl Index<usize> for AmmunitionCaliberDictionary {
    type Output = AmmunitionCaliber;

    /// The item at `index` (C# indexer). Panics if the index is out of range; use
    /// [`get`](AmmunitionCaliberDictionary::get) for a checked access.
    fn index(&self, index: usize) -> &AmmunitionCaliber {
        &self.list[index]
    }
}

impl<'a> IntoIterator for &'a AmmunitionCaliberDictionary {
    type Item = &'a AmmunitionCaliber;
    type IntoIter = std::slice::Iter<'a, AmmunitionCaliber>;

    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

/// Splits the text into lines the way .NET `TextReader.ReadLine` does: a line ends with
/// `\r\n`, `\n` or `\r`, and a terminator at the very end does not start another line.
fn read_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        match rest.find(['\r', '\n']) {
            Some(end) => {
                let line = &rest[..end];
                let skip = if rest[end..].starts_with("\r\n") {
                    2
                } else {
                    1
                };
                rest = &rest[end + skip..];
                Some(line)
            }
            None => {
                let line = rest;
                rest = "";
                Some(line)
            }
        }
    })
}

/// Parses one caliber line (C# `AmmunitionCaliberFactory.ParseLine`); `ln` is the 1-based line
/// number. The error messages are the C# ones.
fn parse_line(line: &str, ln: usize) -> Result<AmmunitionCaliber, Error> {
    let parts: Vec<&str> = line.split(';').collect();
    if parts.len() != 5 {
        return Err(Error::InvalidData(format!(
            "The line must be exactly 5 fields separated by semicolon (line {ln})"
        )));
    }
    let type_of_ammunition = match parts[0] {
        "pistol" => AmmunitionCaliberType::Pistol,
        "rifle" => AmmunitionCaliberType::Rifle,
        "shotgun" => AmmunitionCaliberType::Shotgun,
        "cannon" => AmmunitionCaliberType::Cannon,
        other => {
            return Err(Error::InvalidData(format!(
                "The ammunition type {other} is unknown (line {ln})"
            )));
        }
    };

    let caliber_group = if parts[1].is_empty() {
        None
    } else {
        match Distance::parse(parts[1]) {
            Ok(group) => Some(group),
            Err(_) => {
                return Err(Error::InvalidData(format!(
                    "Can't parse group '{}' (line {ln})",
                    parts[1]
                )));
            }
        }
    };

    let bullet_diameter = match Distance::parse(parts[2]) {
        Ok(diameter) => diameter,
        Err(_) => {
            return Err(Error::InvalidData(format!(
                "Can't parse bullet diameter '{}' (line {ln})",
                parts[2]
            )));
        }
    };

    if parts[3].is_empty() {
        return Err(Error::InvalidData(format!(
            "No name is defined (line {ln})"
        )));
    }

    Ok(AmmunitionCaliber::new(
        type_of_ammunition,
        caliber_group,
        bullet_diameter,
        parts[3],
        parts[4],
    ))
}
