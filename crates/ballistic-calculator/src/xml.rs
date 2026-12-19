//! Ammunition and reticle files in the XML of the C# application (C# `Serialization/`).
//!
//! Reticle files (`.reticle`, BXml `<reticle>`): [`read_reticle`], [`read_reticle_from`],
//! [`write_reticle`]; [`read_reticle`] describes the format.
//!
//! For ammunition files two forms are read:
//! - the BXml form the C# `BallisticXmlSerializer` writes (the application's `.ammox` files):
//!   `<ammunition-library-entry name=… [source=…] [caliber=…] [ammunition-type=…]
//!   [barrel-length=…]>` with a child `<ammunition bullet-weight=… ballistic-coefficient=…
//!   muzzle-velocity=… [bullet-diameter=…] [bullet-length=…] [custom-table=…] />`;
//! - the legacy form (the old application's `.ammo` files, C#
//!   `BallisticXmlDeserializer.ReadLegacyAmmunitionLibraryEntry`): one element
//!   `<ammo-info-ex table=… bc=… bullet-weight=… muzzle-velocity=… name=… [bullet-length=…]
//!   [bullet-diameter=…] [barrel-length=…] [source=…] [caliber=…] [bullet-type=…] />`.
//!
//! Only the BXml form is written, byte for byte as the C# serializer writes it, so the C#
//! application reads the files back. The file name extension is the caller's business.
//!
//! Measurements are written and read in their text form (`"168gr"`, `"2600ft/s"`), the
//! ballistic coefficient as `"0.223G7"` / `"F1GC"`. An attribute that is present must parse,
//! even an optional one; unknown attributes and elements are ignored.
//!
//! ```
//! use ballistic_calculator::xml;
//!
//! let entry = xml::read_ammunition(
//!     r#"<ammo-info-ex table="G7" bc="0.223" bullet-weight="168.00000000gr"
//!        muzzle-velocity="2600.00000000ft/s" name=".308 168gr" />"#,
//! )
//! .unwrap();
//! assert_eq!(
//!     xml::write_ammunition(&entry),
//!     "<ammunition-library-entry name=\".308 168gr\">\r\n  \
//!      <ammunition bullet-weight=\"168gr\" ballistic-coefficient=\"0.223G7\" \
//!      muzzle-velocity=\"2600ft/s\" />\r\n</ammunition-library-entry>"
//! );
//! ```

use gehtsoft_measurements::{Measurement, Unit, dotnet};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::Error;
use crate::data::{Ammunition, AmmunitionLibraryEntry};
use crate::drag::{BallisticCoefficient, DragTableId};

mod reticle;

pub use reticle::{read_reticle, read_reticle_from, write_reticle};

/// The root element of the BXml form (C# `[BXmlElement]` of `AmmunitionLibraryEntry`).
const ENTRY_ELEMENT: &str = "ammunition-library-entry";
/// The child element with the projectile (C# `[BXmlElement]` of `Ammunition`).
const AMMUNITION_ELEMENT: &str = "ammunition";
/// The root element of the legacy form.
const LEGACY_ELEMENT: &str = "ammo-info-ex";
/// The attribute that overrides the element name as the type name (C# `DATA_TYPE`).
const DATA_TYPE: &str = "data-type";

/// Every reading error: [`Error::InvalidXml`] with the detail.
fn invalid(detail: String) -> Error {
    Error::InvalidXml(detail)
}

/// Reads an ammunition library entry from the text of an ammunition file, in the BXml form
/// (root `<ammunition-library-entry>`, or any root whose `data-type` attribute names it) or
/// the legacy form (root `<ammo-info-ex>`). A leading byte order mark is ignored.
///
/// The BXml form needs `name` and the `<ammunition>` child with `bullet-weight`,
/// `ballistic-coefficient` and `muzzle-velocity`; the legacy form needs `table`, `bc`,
/// `bullet-weight`, `muzzle-velocity` and `name`. The BXml `custom-table` attribute is
/// [`Ammunition::custom_table_file_name`]; the legacy form has none.
///
/// Any problem is [`Error::InvalidXml`] with a description.
pub fn read_ammunition(text: &str) -> Result<AmmunitionLibraryEntry, Error> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let root = parse_document(text)?;
    let type_name = root.attribute(DATA_TYPE).unwrap_or(&root.name);
    if type_name == ENTRY_ELEMENT {
        read_entry(&root)
    } else if type_name == LEGACY_ELEMENT {
        read_legacy(&root)
    } else {
        Err(invalid(format!(
            "`{type_name}` is not an ammunition library entry"
        )))
    }
}

/// Reads an ammunition file from a reader: UTF-8, with or without a byte order mark (the
/// encoding named in an XML declaration is not looked at). See [`read_ammunition`].
pub fn read_ammunition_from(reader: impl std::io::Read) -> Result<AmmunitionLibraryEntry, Error> {
    read_ammunition(&read_text(reader)?)
}

/// The whole text of a reader: UTF-8, a byte order mark dropped.
fn read_text(mut reader: impl std::io::Read) -> Result<String, Error> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|e| invalid(e.to_string()))?;
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|e| invalid(e.to_string()))
}

/// Writes an ammunition library entry in the BXml form, exactly as the C#
/// `BallisticXmlSerializer.SerializeToStream` does: no XML declaration, no byte order mark,
/// two-space indentation, `\r\n` line ends and no line end after the root; attributes in the
/// C# property order, `None` values left out. The text is to be saved as UTF-8.
///
/// Measurements are written in their full-precision text form (C# `Text`), the ballistic
/// coefficient as C# `ToString(CultureInfo.InvariantCulture)`. In attribute values `&`, `<`,
/// `>` and `"` are escaped, line breaks and the other control characters except the tab are
/// written as character references (`&#xA;`), like the .NET `XmlTextWriter`.
pub fn write_ammunition(entry: &AmmunitionLibraryEntry) -> String {
    let mut out = String::with_capacity(256);
    out.push('<');
    out.push_str(ENTRY_ELEMENT);
    write_attribute(&mut out, "name", &entry.name);
    if let Some(source) = &entry.source {
        write_attribute(&mut out, "source", source);
    }
    if let Some(caliber) = &entry.caliber {
        write_attribute(&mut out, "caliber", caliber);
    }
    if let Some(ammunition_type) = &entry.ammunition_type {
        write_attribute(&mut out, "ammunition-type", ammunition_type);
    }
    if let Some(barrel_length) = entry.barrel_length {
        write_attribute(&mut out, "barrel-length", &barrel_length.to_string());
    }
    out.push_str(">\r\n  <");
    out.push_str(AMMUNITION_ELEMENT);
    write_ammunition_attributes(&mut out, &entry.ammunition);
    out.push_str(" />\r\n</");
    out.push_str(ENTRY_ELEMENT);
    out.push('>');
    out
}

/// The attributes of the BXml `<ammunition>` element (C# `Ammunition`), in the C# order.
fn write_ammunition_attributes(out: &mut String, ammo: &Ammunition) {
    write_attribute(out, "bullet-weight", &ammo.weight.to_string());
    write_attribute(
        out,
        "ballistic-coefficient",
        &ammo.ballistic_coefficient.to_string(),
    );
    write_attribute(out, "muzzle-velocity", &ammo.muzzle_velocity.to_string());
    if let Some(diameter) = ammo.bullet_diameter {
        write_attribute(out, "bullet-diameter", &diameter.to_string());
    }
    if let Some(length) = ammo.bullet_length {
        write_attribute(out, "bullet-length", &length.to_string());
    }
    if let Some(custom_table) = &ammo.custom_table_file_name {
        write_attribute(out, "custom-table", custom_table);
    }
}

/// ` name="value"` with the value escaped as the .NET `XmlTextWriter` escapes attributes.
fn write_attribute(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push('\t'),
            // the rest of C0 (line breaks included) and the non-characters U+FFFE/U+FFFF
            c if c < ' ' || c == '\u{fffe}' || c == '\u{ffff}' => {
                out.push_str(&format!("&#x{:X};", u32::from(c)));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The part of the document the readers look at: the root element with its attributes and its
/// direct children (their attributes only).
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<Element>,
}

impl Element {
    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// C# `FindChildElement`: the first direct child with the name.
    fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }
}

/// An element's name and attributes. Attribute values are unescaped but not whitespace
/// normalized: the .NET `XmlDocument.Load` reader keeps tabs and line breaks.
fn element(start: &BytesStart<'_>) -> Result<Element, Error> {
    let name = start.name().as_ref().to_owned();
    let mut attributes = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute.map_err(|e| invalid(e.to_string()))?;
        let key = attribute.key.as_ref().to_owned();
        let value = quick_xml::escape::unescape(&attribute.value)
            .map_err(|e| invalid(e.to_string()))?
            .into_owned();
        attributes.push((key, value));
    }
    Ok(Element {
        name,
        attributes,
        children: Vec::new(),
    })
}

fn is_xml_whitespace(text: &str) -> bool {
    text.chars().all(|c| matches!(c, ' ' | '\t' | '\r' | '\n'))
}

/// Parses the whole document (it must be well-formed, with one root element) into the tree of
/// its elements (text content is checked, not kept).
fn parse_document(text: &str) -> Result<Element, Error> {
    let mut reader = Reader::from_str(text);
    let mut root: Option<Element> = None;
    // the open elements, innermost last
    let mut open: Vec<Element> = Vec::new();
    // a closed element goes to its parent, or becomes the root
    let close =
        |e: Element, open: &mut Vec<Element>, root: &mut Option<Element>| match open.last_mut() {
            Some(parent) => parent.children.push(e),
            None => *root = Some(e),
        };
    loop {
        let event = reader.read_event().map_err(|e| invalid(e.to_string()))?;
        match event {
            Event::Start(_) | Event::Empty(_) if root.is_some() => {
                return Err(invalid("more than one root element".to_owned()));
            }
            Event::Start(start) => open.push(element(&start)?),
            Event::Empty(start) => close(element(&start)?, &mut open, &mut root),
            Event::End(_) => {
                let e = open
                    .pop()
                    .ok_or_else(|| invalid("an unmatched end tag".to_owned()))?;
                close(e, &mut open, &mut root);
            }
            Event::Text(t) => {
                if open.is_empty() && !is_xml_whitespace(&t) {
                    return Err(invalid("text outside the root element".to_owned()));
                }
            }
            Event::CData(_) => {
                if open.is_empty() {
                    return Err(invalid("CDATA outside the root element".to_owned()));
                }
            }
            Event::GeneralRef(r) => {
                if open.is_empty() {
                    return Err(invalid("a reference outside the root element".to_owned()));
                }
                quick_xml::escape::unescape(&format!("&{};", &*r))
                    .map_err(|e| invalid(e.to_string()))?;
            }
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) | Event::DocType(_) => {}
            Event::Eof => break,
        }
    }
    if !open.is_empty() {
        return Err(invalid("the document ends inside an element".to_owned()));
    }
    root.ok_or_else(|| invalid("no root element".to_owned()))
}

fn missing(element: &str, attribute: &str) -> Error {
    invalid(format!("`{element}` has no `{attribute}`"))
}

/// A measurement attribute that must parse when present (C# `new Measurement<T>(string)`).
fn optional_measurement<U: Unit>(
    element: &Element,
    attribute: &str,
) -> Result<Option<Measurement<U>>, Error> {
    element
        .attribute(attribute)
        .map(|text| {
            Measurement::parse(text)
                .map_err(|_| invalid(format!("`{attribute}`: `{text}` is not a measurement")))
        })
        .transpose()
}

fn required_measurement<U: Unit>(
    element: &Element,
    attribute: &str,
) -> Result<Measurement<U>, Error> {
    optional_measurement(element, attribute)?.ok_or_else(|| missing(&element.name, attribute))
}

/// C# `Deserialize` of `AmmunitionLibraryEntry` (the properties in declaration order).
fn read_entry(root: &Element) -> Result<AmmunitionLibraryEntry, Error> {
    let name = root
        .attribute("name")
        .ok_or_else(|| missing(&root.name, "name"))?
        .to_owned();
    let source = root.attribute("source").map(str::to_owned);
    let caliber = root.attribute("caliber").map(str::to_owned);
    let ammunition_type = root.attribute("ammunition-type").map(str::to_owned);
    let barrel_length = optional_measurement(root, "barrel-length")?;
    let ammunition = root
        .child(AMMUNITION_ELEMENT)
        .ok_or_else(|| invalid(format!("`{}` has no `{AMMUNITION_ELEMENT}`", root.name)))
        .and_then(read_bxml_ammunition)?;
    Ok(AmmunitionLibraryEntry {
        ammunition,
        name,
        source,
        caliber,
        ammunition_type,
        barrel_length,
    })
}

/// C# `Deserialize` of `Ammunition`.
fn read_bxml_ammunition(element: &Element) -> Result<Ammunition, Error> {
    let weight = required_measurement(element, "bullet-weight")?;
    // C#: a coefficient that does not parse counts as missing, and it is required
    let ballistic_coefficient = element
        .attribute("ballistic-coefficient")
        .and_then(|text| BallisticCoefficient::parse(text).ok())
        .ok_or_else(|| missing(&element.name, "ballistic-coefficient"))?;
    let muzzle_velocity = required_measurement(element, "muzzle-velocity")?;
    let bullet_diameter = optional_measurement(element, "bullet-diameter")?;
    let bullet_length = optional_measurement(element, "bullet-length")?;
    let custom_table_file_name = element.attribute("custom-table").map(str::to_owned);
    Ok(Ammunition {
        weight,
        ballistic_coefficient,
        muzzle_velocity,
        bullet_diameter,
        bullet_length,
        custom_table_file_name,
    })
}

/// .NET `Enum.TryParse<DragTableId>`: the case-sensitive name or the numeric value, white
/// space around it ignored. (A comma-separated list of names, which .NET combines as flags,
/// and a value outside the enumeration, which .NET accepts, are not supported.)
fn parse_table_id(text: &str) -> Option<DragTableId> {
    let text = text.trim();
    if let Ok(id) = text.parse::<DragTableId>() {
        return Some(id);
    }
    let digits = text.strip_prefix('+').unwrap_or(text);
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: usize = digits.parse().ok()?;
    DragTableId::ALL.get(value).copied()
}

/// C# `ReadLegacyAmmunitionLibraryEntry`: the `gLegacyReaderAction` table, in its order.
fn read_legacy(element: &Element) -> Result<AmmunitionLibraryEntry, Error> {
    let required = |attribute: &str| {
        element
            .attribute(attribute)
            .ok_or_else(|| missing(&element.name, attribute))
    };

    let table = required("table")?;
    let bc_text = required("bc")?;
    let ballistic_coefficient = match (parse_table_id(table), dotnet::parse_float(bc_text, false)) {
        (Some(table), Some(value)) => BallisticCoefficient::new(value, table),
        _ => {
            return Err(invalid(format!(
                "the value `{bc_text}` of the attribute `bc` could not be parsed"
            )));
        }
    };
    let weight = required_measurement(element, "bullet-weight")?;
    let muzzle_velocity = required_measurement(element, "muzzle-velocity")?;
    let bullet_length = optional_measurement(element, "bullet-length")?;
    let bullet_diameter = optional_measurement(element, "bullet-diameter")?;
    let name = required("name")?.to_owned();
    let barrel_length = optional_measurement(element, "barrel-length")?;
    let text = |attribute: &str| element.attribute(attribute).map(str::to_owned);

    Ok(AmmunitionLibraryEntry {
        ammunition: Ammunition {
            weight,
            ballistic_coefficient,
            muzzle_velocity,
            bullet_diameter,
            bullet_length,
            custom_table_file_name: None,
        },
        name,
        source: text("source"),
        caliber: text("caliber"),
        ammunition_type: text("bullet-type"),
        barrel_length,
    })
}
