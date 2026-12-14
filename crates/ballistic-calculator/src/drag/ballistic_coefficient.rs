//! The ballistic coefficient (C# `Drag/BallisticCoefficient.cs`).

use std::fmt;
use std::str::FromStr;

use gehtsoft_measurements::dotnet;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{DragTableId, FromStrVisitor};
use crate::Error;

/// What the number of a [`BallisticCoefficient`] means (C# `BallisticCoefficientValueType`).
///
/// JSON: `"coefficient"`, `"formFactor"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BallisticCoefficientValueType {
    /// The usual BC: the bullet's sectional density relative to the reference bullet of the
    /// table.
    #[default]
    Coefficient,
    /// The form factor: how the bullet behaves relative to the reference bullet. The bullet
    /// weight and diameter must be known to use it.
    FormFactor,
}

/// A ballistic coefficient: a value, the drag table it refers to, and what the value means.
///
/// The text form is the value followed by the table name, with a leading `F` for a form factor:
/// `"0.325G7"`, `"F1GC"`, `"0.132RA4"`.
///
/// ```
/// use ballistic_calculator::{BallisticCoefficient, DragTableId};
///
/// let bc: BallisticCoefficient = "0.325G7".parse().unwrap();
/// assert_eq!(bc, BallisticCoefficient::new(0.325, DragTableId::G7));
/// assert_eq!(bc.to_string(), "0.325G7");
/// ```
#[derive(Clone, Copy, Debug)]
pub struct BallisticCoefficient {
    /// The value.
    pub value: f64,
    /// The drag table the value refers to.
    pub table: DragTableId,
    /// What the value means.
    pub value_type: BallisticCoefficientValueType,
}

impl BallisticCoefficient {
    /// A coefficient (the usual BC).
    pub const fn new(value: f64, table: DragTableId) -> Self {
        Self::with_type(value, table, BallisticCoefficientValueType::Coefficient)
    }

    /// A form factor.
    pub const fn form_factor(value: f64, table: DragTableId) -> Self {
        Self::with_type(value, table, BallisticCoefficientValueType::FormFactor)
    }

    /// A value of the given type.
    pub const fn with_type(
        value: f64,
        table: DragTableId,
        value_type: BallisticCoefficientValueType,
    ) -> Self {
        BallisticCoefficient {
            value,
            table,
            value_type,
        }
    }

    /// Parses the text form (C# `TryParse` with the invariant culture): an optional `F`, a
    /// number (.NET `NumberStyles.Float`: no group separators), and the longest table name the
    /// text ends with.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let invalid = || Error::InvalidBallisticCoefficient(text.to_owned());
        // C# measures in UTF-16 units; the valid texts are ASCII, so chars are the same here
        let mut rest = text;
        if rest.chars().count() < 3 {
            return Err(invalid());
        }
        let mut value_type = BallisticCoefficientValueType::Coefficient;
        if let Some(stripped) = rest.strip_prefix('F') {
            rest = stripped;
            if rest.chars().count() < 3 {
                return Err(invalid());
            }
            value_type = BallisticCoefficientValueType::FormFactor;
        }
        // table ids are not all two characters long ("RA4"): the longest one that ends the text
        let table = DragTableId::ALL
            .into_iter()
            .filter(|id| rest.ends_with(id.name()))
            .max_by_key(|id| id.name().len())
            .ok_or_else(invalid)?;
        let number = &rest[..rest.len() - table.name().len()];
        let value = dotnet::parse_float(number, false).ok_or_else(invalid)?;
        Ok(Self::with_type(value, table, value_type))
    }

    /// The text form with the value formatted with `decimals` digits after the point
    /// (C# `ToString("N<decimals>")`): `"0.766GS"` for 0.7655678 and 3.
    pub fn format_number(&self, decimals: usize) -> String {
        format!(
            "{}{}{}",
            self.prefix(),
            dotnet::to_fixed(self.value, decimals, true),
            self.table
        )
    }

    fn prefix(&self) -> &'static str {
        match self.value_type {
            BallisticCoefficientValueType::FormFactor => "F",
            BallisticCoefficientValueType::Coefficient => "",
        }
    }
}

impl fmt::Display for BallisticCoefficient {
    /// The text form, the value as .NET writes it (`ToString(CultureInfo.InvariantCulture)`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}{}",
            self.prefix(),
            dotnet::to_string(self.value),
            self.table
        )
    }
}

impl FromStr for BallisticCoefficient {
    type Err = Error;

    /// Same as [`BallisticCoefficient::parse`].
    fn from_str(text: &str) -> Result<Self, Error> {
        BallisticCoefficient::parse(text)
    }
}

impl Serialize for BallisticCoefficient {
    /// The text form, `"0.325G7"`, `"F1GC"` (the value with all its digits, so it reads back
    /// exactly).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for BallisticCoefficient {
    /// The text form, read by [`BallisticCoefficient::parse`].
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(FromStrVisitor::<BallisticCoefficient>::new(
            "a ballistic coefficient such as \"0.325G7\"",
        ))
    }
}

impl PartialEq for BallisticCoefficient {
    /// The same table and value type, and values closer than 1e-7 (C# `Equals`).
    fn eq(&self, other: &Self) -> bool {
        self.value_type == other.value_type
            && self.table == other.table
            && (self.value - other.value).abs() < 1e-7
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BallisticCoefficientValueType::{Coefficient, FormFactor};

    /// C# `BallisticCoefficientTest.ToStringAndParse`.
    #[test]
    fn to_string_and_parse() {
        // (value, table, value type, N<k> decimals or None for the default format, text,
        // accuracy of the parsed value)
        let cases = [
            (1.0, DragTableId::G1, Coefficient, None, "1G1", 1e-7),
            (1.0, DragTableId::G1, FormFactor, None, "F1G1", 1e-7),
            (1.0, DragTableId::GC, FormFactor, None, "F1GC", 1e-7),
            (0.765, DragTableId::G7, Coefficient, None, "0.765G7", 1e-7),
            (0.765, DragTableId::G7, FormFactor, None, "F0.765G7", 1e-7),
            (
                0.7655678,
                DragTableId::G2,
                Coefficient,
                None,
                "0.7655678G2",
                1e-7,
            ),
            (
                0.7655678,
                DragTableId::GS,
                Coefficient,
                Some(3),
                "0.766GS",
                1e-3,
            ),
            // RA4 is the one table id that is not two characters long
            (0.132, DragTableId::RA4, Coefficient, None, "0.132RA4", 1e-7),
            (0.132, DragTableId::RA4, FormFactor, None, "F0.132RA4", 1e-7),
        ];
        for (value, table, value_type, decimals, expected, accuracy) in cases {
            let bc1 = BallisticCoefficient::with_type(value, table, value_type);
            let text = match decimals {
                Some(d) => bc1.format_number(d),
                None => bc1.to_string(),
            };
            assert_eq!(text, expected);
            let bc2: BallisticCoefficient = expected.parse().unwrap();
            assert_eq!(bc2.value_type, value_type, "{expected}");
            assert!((bc2.value - value).abs() <= accuracy, "{expected}");
            assert_eq!(bc2.table, table, "{expected}");
        }
    }

    /// C# `BallisticCoefficientTest.EveryTableId_RoundTrips`.
    #[test]
    fn every_table_id_round_trips() {
        for table in DragTableId::ALL {
            for value_type in [Coefficient, FormFactor] {
                let bc1 = BallisticCoefficient::with_type(0.3456, table, value_type);
                let text = bc1.to_string();
                let bc2: BallisticCoefficient = text.parse().unwrap();
                assert_eq!(bc2.table, table, "{text}");
                assert_eq!(bc2.value_type, value_type, "{text}");
                assert!((bc2.value - 0.3456).abs() <= 1e-7, "{text}");
            }
        }
    }

    #[test]
    fn invalid_texts_are_rejected() {
        for text in [
            "", "G7", "1G", "F1G", "FG7", "1,5G7", "1.5X7", "0.5g7", "abcG7",
        ] {
            assert_eq!(
                text.parse::<BallisticCoefficient>(),
                Err(Error::InvalidBallisticCoefficient(text.to_owned())),
                "{text:?}"
            );
        }
        // what .NET's Float style accepts is accepted
        assert_eq!(
            " 1e-1G7".parse::<BallisticCoefficient>(),
            Ok(BallisticCoefficient::new(0.1, DragTableId::G7))
        );
    }

    #[test]
    fn equality_is_tolerant() {
        let a = BallisticCoefficient::new(0.325, DragTableId::G7);
        assert_eq!(a, BallisticCoefficient::new(0.325 + 5e-8, DragTableId::G7));
        assert_ne!(a, BallisticCoefficient::new(0.325 + 2e-7, DragTableId::G7));
        assert_ne!(a, BallisticCoefficient::new(0.325, DragTableId::G1));
        assert_ne!(a, BallisticCoefficient::form_factor(0.325, DragTableId::G7));
    }
}
