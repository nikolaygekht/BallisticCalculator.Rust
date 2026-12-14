use std::fmt;

use gehtsoft_measurements::{Angle, AngularUnit};
use serde::{Deserialize, Serialize};

use super::{ReticleElement, ReticlePosition};

/// A bullet drop compensator (BDC) point of a reticle (C# `ReticleBulletDropCompensatorPoint`):
/// a mark an application labels with the distance at which the trajectory crosses it.
///
/// [`Display`](fmt::Display) is the C# `ToString()`: `Bdc(p=(0mil:-5mil),o=1mil,h=0.5mil)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticleBulletDropCompensatorPoint {
    /// The position of the point on the reticle.
    pub position: ReticlePosition,
    /// The horizontal offset of the label from the point: positive puts it to the right,
    /// negative to the left.
    pub text_offset: Angle,
    /// The height of the label.
    pub text_height: Angle,
}

impl ReticleBulletDropCompensatorPoint {
    /// A BDC point.
    pub const fn new(position: ReticlePosition, text_offset: Angle, text_height: Angle) -> Self {
        ReticleBulletDropCompensatorPoint {
            position,
            text_offset,
            text_height,
        }
    }
}

impl fmt::Display for ReticleBulletDropCompensatorPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Bdc(p={},o={},h={})",
            self.position, self.text_offset, self.text_height
        )
    }
}

/// A reticle (C# `ReticleDefinition`): graphic elements in a 2D space measured in angles.
///
/// The reticle has a size (the field of view it covers, usually the same both ways) and a zero
/// point, the point the scope is zeroed to, which need not be the geometric center. All the
/// coordinates are relative to the zero point: X grows to the right, Y grows upwards.
///
/// JSON (camelCase): `{"name":…,"size":{"x":…,"y":…},"zero":{…},"elements":[…],
/// "bulletDropCompensator":[…]}`; `zero` is left out when `None`, `elements` and
/// `bulletDropCompensator` may be left out when reading. See [`ReticleElement`] for the
/// elements. `.reticle` files (BXml): [`crate::xml::read_reticle`],
/// [`crate::xml::write_reticle`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReticleDefinition {
    /// The name of the reticle.
    pub name: String,
    /// The size of the reticle: the width (`x`) and the height (`y`).
    pub size: ReticlePosition,
    /// The position of the zero point, measured from the top-left corner of the reticle
    /// (`x` to the right, `y` downwards). `None` means the center of the reticle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero: Option<ReticlePosition>,
    /// The graphic elements, in drawing order.
    #[serde(default)]
    pub elements: Vec<ReticleElement>,
    /// The bullet drop compensator points (C# `BulletDropCompensator`; `bdc` in the files).
    #[serde(default)]
    pub bullet_drop_compensator: Vec<ReticleBulletDropCompensatorPoint>,
}

impl ReticleDefinition {
    /// An empty reticle: no zero point (the center), no elements, no BDC points.
    pub fn new(name: impl Into<String>, size: ReticlePosition) -> Self {
        ReticleDefinition {
            name: name.into(),
            size,
            zero: None,
            elements: Vec::new(),
            bullet_drop_compensator: Vec::new(),
        }
    }

    /// Sorts the BDC points from the highest to the lowest (C#
    /// `ReticleBulletDropCompensatorPointCollection.Sort`: descending Y).
    ///
    /// The Y values are compared in radians as plain `f64` (a total order; points whose Y is
    /// equal keep their order), not with the C# measurement tolerance — that only matters for
    /// values within `1e-12` of each other.
    pub fn sort_bullet_drop_compensator(&mut self) {
        self.bullet_drop_compensator.sort_by(|a, b| {
            let a = a.position.y.value_in(AngularUnit::Radian);
            let b = b.position.y.value_in(AngularUnit::Radian);
            b.total_cmp(&a)
        });
    }
}
