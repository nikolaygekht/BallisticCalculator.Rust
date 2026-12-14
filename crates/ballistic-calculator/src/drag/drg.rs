//! Custom drag tables in `.drg` files (C# `Drag/DrgDragTable.cs`): reading (`Open`) and writing
//! (`Save`).

use gehtsoft_measurements::{
    Distance, DistanceUnit, Measurement, Velocity, VelocityUnit, Weight, WeightUnit, dotnet,
};

use super::{BallisticCoefficient, DragTable, DragTableId, DragTablePoint};
use crate::Error;
use crate::data::{Ammunition, AmmunitionLibraryEntry};

/// A custom (`GC`) drag table with the projectile it was measured for (C# `DrgDragTable`).
///
/// The table holds the projectile's **physical** drag coefficients, so it must be run with
/// [`ammunition`](Self::ammunition)`.ammunition`, whose ballistic coefficient is the form factor
/// 1 of `GC`.
///
/// The `.drg` format: a header line `CFM|BRL, name, weight (kg), diameter (m)[, length (m)[,
/// source]]`, then one `"<Cd> <Mach>"` line per point.
#[derive(Clone, Debug, PartialEq)]
pub struct DrgDragTable {
    /// The drag table (`GC`).
    pub table: DragTable,
    /// The projectile.
    pub ammunition: AmmunitionLibraryEntry,
}

/// C# `MakeEntry`: the header metadata as an ammunition library entry.
fn make_entry(
    name: String,
    weight: Weight,
    diameter: Distance,
    length: Option<Distance>,
    source: Option<&str>,
    muzzle_velocity: Option<Velocity>,
) -> AmmunitionLibraryEntry {
    let source = match source {
        Some(s) if !s.trim().is_empty() => s.trim().to_owned(),
        _ => "drg file".to_owned(),
    };
    AmmunitionLibraryEntry {
        name,
        source: Some(source),
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
        ammunition: Ammunition {
            bullet_diameter: Some(diameter),
            bullet_length: length,
            ..Ammunition::new(
                weight,
                BallisticCoefficient::form_factor(1.0, DragTableId::GC),
                muzzle_velocity.unwrap_or(Measurement::new(500.0, VelocityUnit::MetersPerSecond)),
            )
        },
    }
}

/// .NET `double.Parse(text, CultureInfo.InvariantCulture)` (`Float | AllowThousands`).
fn parse_number(text: &str) -> Result<f64, Error> {
    dotnet::parse_float(text, true)
        .ok_or_else(|| Error::InvalidDrgFile(format!("`{text}` is not a number")))
}

impl DrgDragTable {
    /// A table from points and the projectile's data (C# public constructor): at least two
    /// points in strictly ascending Mach order. The muzzle velocity defaults to 500 m/s (a
    /// placeholder: the format has no slot for it), the source to `"drg file"`.
    pub fn new(
        points: &[DragTablePoint],
        name: &str,
        bullet_weight: Weight,
        bullet_diameter: Distance,
        bullet_length: Option<Distance>,
        source: Option<&str>,
        muzzle_velocity: Option<Velocity>,
    ) -> Result<Self, Error> {
        Ok(DrgDragTable {
            table: DragTable::custom(points)?,
            ammunition: make_entry(
                name.to_owned(),
                bullet_weight,
                bullet_diameter,
                bullet_length,
                source,
                muzzle_velocity,
            ),
        })
    }

    /// Reads the text of a `.drg` file (C# `Open`). A leading byte order mark is ignored;
    /// lines end with `\n` or `\r\n`.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut points = Vec::new();
        let mut header: Option<Header> = None;
        for line in text.lines() {
            // C#: a line is a header until a header with a name has been read
            match &header {
                Some(h) if !h.name.is_empty() => read_point(line, &mut points)?,
                _ => header = Some(read_header(line)?),
            }
        }
        let Some(header) = header else {
            return Err(Error::InvalidDrgFile("the file is empty".to_owned()));
        };
        if points.is_empty() {
            return Err(Error::InvalidDrgFile(
                "no points are found in the drg file".to_owned(),
            ));
        }
        // C# builds the table without the ascending-order check of the public constructor; a
        // single point fails there (an index out of range) — here it is an error
        if points.len() < 2 {
            return Err(Error::InvalidDrgFile(
                "at least two drag points are required".to_owned(),
            ));
        }
        Ok(DrgDragTable {
            table: DragTable::build(DragTableId::GC, &points),
            ammunition: make_entry(
                header.name,
                header.weight,
                header.diameter,
                header.length,
                header.source.as_deref(),
                None,
            ),
        })
    }

    /// Reads a `.drg` file from a reader (UTF-8).
    pub fn read(mut reader: impl std::io::Read) -> Result<Self, Error> {
        let mut text = String::new();
        reader
            .read_to_string(&mut text)
            .map_err(|e| Error::InvalidDrgFile(e.to_string()))?;
        Self::parse(&text)
    }

    /// The text of the `.drg` file (C# `Save`, before the encoding): the header
    /// `CFM,<name>,<weight kg>,<diameter m>,<length m>,<source>`, then one `"<Cd> <Mach>"` line
    /// per point. Numbers are written as .NET's shortest round-trip form (`{0:R}`), so the curve
    /// reads back bit for bit; commas in the name and the source become spaces, the source is
    /// trimmed, a missing diameter or length is written as `0`, a missing source as nothing.
    /// Every line, the last one included, ends with `\r\n` (C# `WriteLine` on Windows, where
    /// the C# application runs).
    ///
    /// The text keeps non-ASCII characters; [`write`](Self::write) produces the bytes the C#
    /// `Save` writes by default.
    pub fn to_drg_text(&self) -> String {
        let entry = &self.ammunition;
        let ammo = &entry.ammunition;
        let weight_kg = ammo.weight.value_in(WeightUnit::Kilogram);
        let diameter_m = ammo
            .bullet_diameter
            .map_or(0.0, |d| d.value_in(DistanceUnit::Meter));
        let length_m = ammo
            .bullet_length
            .map_or(0.0, |l| l.value_in(DistanceUnit::Meter));
        let name = entry.name.replace(',', " ");
        let source = entry.source.as_deref().unwrap_or("").replace(',', " ");
        let mut text = format!(
            "CFM,{name},{},{},{},{}\r\n",
            dotnet::to_string(weight_kg),
            dotnet::to_string(diameter_m),
            dotnet::to_string(length_m),
            source.trim()
        );
        for node in self.table.nodes() {
            text.push_str(&dotnet::to_string(node.drag_coefficient()));
            text.push(' ');
            text.push_str(&dotnet::to_string(node.mach()));
            text.push_str("\r\n");
        }
        text
    }

    /// Writes the `.drg` file (C# `Save` with the default encoding):
    /// [`to_drg_text`](Self::to_drg_text) in ASCII, every non-ASCII UTF-16 code unit replaced
    /// by `?` (so a character outside the Basic Multilingual Plane becomes `??`), like .NET's
    /// `Encoding.ASCII`.
    pub fn write(&self, mut writer: impl std::io::Write) -> std::io::Result<()> {
        let text = self.to_drg_text();
        let mut bytes = Vec::with_capacity(text.len());
        for c in text.chars() {
            if c.is_ascii() {
                bytes.push(c as u8);
            } else {
                bytes.resize(bytes.len() + c.len_utf16(), b'?');
            }
        }
        writer.write_all(&bytes)
    }
}

struct Header {
    name: String,
    weight: Weight,
    diameter: Distance,
    length: Option<Distance>,
    source: Option<String>,
}

/// C# `ReadHeader`.
fn read_header(line: &str) -> Result<Header, Error> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() < 4 {
        return Err(Error::InvalidDrgFile(
            "the first line must have at least 4 values".to_owned(),
        ));
    }
    if parts[0].trim() != "CFM" && parts[0].trim() != "BRL" {
        return Err(Error::InvalidDrgFile(
            "only CFM or BRL drg files are supported".to_owned(),
        ));
    }
    let name = parts[1].trim().to_owned();
    let weight = WeightUnit::Kilogram.new(parse_number(parts[2])?);
    let diameter = DistanceUnit::Meter.new(parse_number(parts[3])?);
    // the optional 5th field is the bullet length in meters, the optional 6th the source
    let length = parts
        .get(4)
        .and_then(|p| dotnet::parse_float(p.trim(), false))
        .filter(|meters| *meters > 0.0)
        .map(|meters| DistanceUnit::Meter.new(meters));
    let source = parts
        .get(5)
        .filter(|p| !p.trim().is_empty())
        .map(|p| p.trim().to_owned());
    Ok(Header {
        name,
        weight,
        diameter,
        length,
        source,
    })
}

/// C# `ReadPoint`: `"<Cd> <Mach>"`, separated by spaces or tabs; lines with another number of
/// fields are skipped.
fn read_point(line: &str, points: &mut Vec<DragTablePoint>) -> Result<(), Error> {
    let parts: Vec<&str> = line.split([' ', '\t']).filter(|p| !p.is_empty()).collect();
    if parts.len() != 2 {
        return Ok(());
    }
    let drag_coefficient = parse_number(parts[0])?;
    let mach = parse_number(parts[1])?;
    points.push(DragTablePoint::new(mach, drag_coefficient));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_header_and_points() {
        let text = "\u{feff}CFM, test bullet ,0.0107,0.00783,0.029,Radar Data\r\n0.180 0.000\r\n0.152\t0.5\r\n\r\nignored line with words\r\n0.210 5\r\n";
        let drg = DrgDragTable::parse(text).unwrap();
        assert_eq!(drg.ammunition.name, "test bullet");
        assert_eq!(drg.ammunition.source.as_deref(), Some("Radar Data"));
        let ammo = &drg.ammunition.ammunition;
        assert!((ammo.weight.value_in(WeightUnit::Gram) - 10.7).abs() < 1e-9);
        assert!(
            (ammo
                .bullet_length
                .unwrap()
                .value_in(DistanceUnit::Millimeter)
                - 29.0)
                .abs()
                < 1e-9
        );
        assert_eq!(drg.table.len(), 3);
        assert_eq!(drg.table.nodes()[1].mach(), 0.5);
        assert_eq!(drg.table.nodes()[1].drag_coefficient(), 0.152);
    }

    #[test]
    fn rejects_bad_files() {
        assert!(DrgDragTable::parse("").is_err());
        assert!(DrgDragTable::parse("XYZ,a,1,1\n0.1 0\n0.2 1\n").is_err());
        assert!(DrgDragTable::parse("CFM,a,1\n").is_err());
        assert!(DrgDragTable::parse("CFM,a,1,1\n").is_err());
        assert!(DrgDragTable::parse("CFM,a,x,1\n0.1 0\n0.2 1\n").is_err());
        assert!(DrgDragTable::parse("CFM,a,1,1\n0.1 zero\n").is_err());
    }
}
