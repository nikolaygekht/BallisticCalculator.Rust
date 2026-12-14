//! Ammunition (bullet) types (C# `AmmunitionType.cs`, `AmmunitionTypeDictionary.cs`,
//! `AmmunitionTypeFactory.cs`).

use std::cmp::Ordering;
use std::fmt;
use std::ops::Index;
use std::sync::LazyLock;

/// An entry of the ammunition type dictionary (C# `AmmunitionType`), e.g. `FMJ` —
/// "Full Metal Jacket". Its abbreviation is the value for
/// [`AmmunitionLibraryEntry::ammunition_type`](crate::AmmunitionLibraryEntry::ammunition_type).
///
/// Equal when both the abbreviation and the name are equal (C# `Equals`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AmmunitionType {
    /// The short name.
    pub abbreviation: String,
    /// The full name.
    pub name: String,
}

impl AmmunitionType {
    /// Creates an ammunition type.
    pub fn new(abbreviation: impl Into<String>, name: impl Into<String>) -> Self {
        AmmunitionType {
            abbreviation: abbreviation.into(),
            name: name.into(),
        }
    }
}

impl fmt::Display for AmmunitionType {
    /// The abbreviation (C# `ToString`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.abbreviation)
    }
}

/// The list of ammunition types (C# `AmmunitionTypeDictionary`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AmmunitionTypeDictionary {
    list: Vec<AmmunitionType>,
}

/// The predefined types, in the C# `AmmunitionTypeFactory.Create` order (before sorting).
const DEFAULT_TYPES: [(&str, &str); 18] = [
    ("FMJ", "Full Metal Jacket"),
    ("FMJBT", "Full Metal Jacketed Boat Tail"),
    ("MC", "Metal Cased"),
    ("HP", "Hollow Point"),
    ("HPBT", "Hollow Point Boat Tail"),
    ("JHP", "Jacketed Hollow Point"),
    ("JFP", "Jacketed Flat Point"),
    ("JSP", "Jacketed Soft Point"),
    ("JRN", "Jacketed Round Nose"),
    ("LRN", "Led Round Nose"),
    ("EFMJ", "Expanding Full Metal Jacket"),
    ("WC", "Wad Cutter"),
    ("SWC", "Semi Wad Cutter"),
    ("RFP", "Rounded Flat Point"),
    ("AP", "Armor Piercing"),
    ("API", "Armor Piercing Incendiary"),
    ("FR", "Frangible"),
    ("SL", "Slug"),
];

static STANDARD: LazyLock<AmmunitionTypeDictionary> =
    LazyLock::new(AmmunitionTypeDictionary::create);

impl AmmunitionTypeDictionary {
    /// An empty dictionary.
    pub fn new() -> Self {
        AmmunitionTypeDictionary::default()
    }

    /// A new dictionary with the predefined types, sorted by the abbreviation
    /// (C# `AmmunitionTypeFactory.Create`).
    pub fn create() -> Self {
        let mut dictionary = AmmunitionTypeDictionary::new();
        for (abbreviation, name) in DEFAULT_TYPES {
            dictionary.add(AmmunitionType::new(abbreviation, name));
        }
        // C# sorts with the culture-sensitive `string.CompareTo`; for the predefined
        // abbreviations (upper-case ASCII letters only) the ordinal order is the same.
        dictionary.sort_by(|a, b| a.abbreviation.cmp(&b.abbreviation));
        dictionary
    }

    /// The shared default dictionary (the content of [`create`](Self::create)), built on the
    /// first use.
    pub fn standard() -> &'static AmmunitionTypeDictionary {
        &STANDARD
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
    pub fn get(&self, index: usize) -> Option<&AmmunitionType> {
        self.list.get(index)
    }

    /// The items in order.
    pub fn as_slice(&self) -> &[AmmunitionType] {
        &self.list
    }

    /// Iterates over the items in order.
    pub fn iter(&self) -> std::slice::Iter<'_, AmmunitionType> {
        self.list.iter()
    }

    /// Adds an item to the end of the list (C# `Add`).
    pub fn add(&mut self, value: AmmunitionType) {
        self.list.push(value);
    }

    /// Removes and returns the item at `index` (C# `RemoveAt`); `None` if the index is out of
    /// range (C# throws `ArgumentOutOfRangeException`).
    pub fn remove_at(&mut self, index: usize) -> Option<AmmunitionType> {
        if index < self.list.len() {
            Some(self.list.remove(index))
        } else {
            None
        }
    }

    /// Sorts the dictionary with the comparison function (C# `Sort`). The sort is stable
    /// (C# `List.Sort` is not; this matters only for items that compare equal).
    pub fn sort_by<F>(&mut self, compare: F)
    where
        F: FnMut(&AmmunitionType, &AmmunitionType) -> Ordering,
    {
        self.list.sort_by(compare);
    }
}

impl Index<usize> for AmmunitionTypeDictionary {
    type Output = AmmunitionType;

    /// The item at `index` (C# indexer). Panics if the index is out of range; use
    /// [`get`](AmmunitionTypeDictionary::get) for a checked access.
    fn index(&self, index: usize) -> &AmmunitionType {
        &self.list[index]
    }
}

impl<'a> IntoIterator for &'a AmmunitionTypeDictionary {
    type Item = &'a AmmunitionType;
    type IntoIter = std::slice::Iter<'a, AmmunitionType>;

    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}
