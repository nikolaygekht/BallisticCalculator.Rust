//! The ammunition caliber and ammunition type dictionaries (C# `Data/Dictionary/`).
//!
//! - [`AmmunitionCaliberDictionary`]: calibers (type, group, bullet diameter, names), read from
//!   a `;`-separated text; the default set is the C# embedded resource `Calibers.csv`
//!   ([`DEFAULT_CALIBERS_CSV`]).
//! - [`AmmunitionTypeDictionary`]: bullet types (`FMJ`, `JHP`, …).
//!
//! The C# factories (`AmmunitionCaliberFactory.Create`, `AmmunitionTypeFactory.Create`) are
//! [`AmmunitionCaliberDictionary::create`] and [`AmmunitionTypeDictionary::create`], which
//! return a new, modifiable dictionary each time. A shared, lazily built copy of each default
//! dictionary is available through [`AmmunitionCaliberDictionary::standard`] and
//! [`AmmunitionTypeDictionary::standard`].
//!
//! ```
//! use ballistic_calculator::dictionary::*;
//!
//! let calibers = AmmunitionCaliberDictionary::standard();
//! let caliber = calibers.find(|c| c.is(".32-20 Marlin")).unwrap();
//! assert_eq!(caliber.name, ".32 WCF");
//! assert_eq!(caliber.type_of_ammunition, AmmunitionCaliberType::Pistol);
//!
//! let types = AmmunitionTypeDictionary::standard();
//! assert_eq!(types[0].abbreviation, "AP");
//! ```

mod ammunition_type;
mod caliber;

pub use ammunition_type::{AmmunitionType, AmmunitionTypeDictionary};
pub use caliber::{AmmunitionCaliber, AmmunitionCaliberDictionary, AmmunitionCaliberType};

/// The text of the default caliber list (the C# embedded resource
/// `BallisticCalculator.Resources.Calibers.csv`), in the format read by
/// [`AmmunitionCaliberDictionary::read_text`].
pub const DEFAULT_CALIBERS_CSV: &str = include_str!("Calibers.csv");
