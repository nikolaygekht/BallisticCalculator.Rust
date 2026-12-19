use std::fmt;

use gehtsoft_measurements::{Angle, AngularUnit, Distance};
use serde::{Deserialize, Serialize};

use super::{ReticleElement, ReticlePosition};
use crate::{Ammunition, Rifling, TurretScale};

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
/// Since C# 1.1.14 a reticle may also carry the scope's data: the setup it is zeroed for
/// (sight height, zero distance, vertical offset, ammunition, rifling; informational, e.g. for
/// which setup its BDC is made), its click values and custom turret scales ([`TurretScale`]).
/// All of them are optional.
///
/// JSON (camelCase): `{"name":…,"size":{"x":…,"y":…},"zero":{…},"description":…,
/// "sightHeight":…,"zeroDistance":…,"verticalOffset":…,"ammunition":{…},"rifling":{…},
/// "verticalClick":…,"horizontalClick":…,"verticalScale":{…},"horizontalScale":{…},
/// "elements":[…],"bulletDropCompensator":[…]}`; the optional fields are left out when `None`,
/// `elements` and `bulletDropCompensator` may be left out when reading. See [`ReticleElement`] for the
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
    /// The description of the reticle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The sight height the reticle is zeroed with (informational, like the zero distance, the
    /// ammunition and the rifling).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sight_height: Option<Distance>,
    /// The distance the reticle is zeroed at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_distance: Option<Distance>,
    /// The vertical offset of the zero impact point from the aim point: positive is up, as
    /// [`ZeroingParameters::vertical_offset`](crate::ZeroingParameters::vertical_offset) (a
    /// sight zeroed at 6 o'clock hits above the aim point).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_offset: Option<Distance>,
    /// The ammunition the reticle is zeroed with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ammunition: Option<Ammunition>,
    /// The rifling (twist rate and direction) of the barrel the reticle is zeroed with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rifling: Option<Rifling>,
    /// The vertical adjustment per click of the scope's standard turret. When set, it is used
    /// instead of [`Sight::vertical_click`](crate::Sight::vertical_click) while the reticle is
    /// selected; it is also the click value of [`vertical_scale`](Self::vertical_scale).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_click: Option<Angle>,
    /// The horizontal adjustment per click of the scope's standard turret (as
    /// [`vertical_click`](Self::vertical_click), for [`horizontal_scale`](Self::horizontal_scale)
    /// and [`Sight::horizontal_click`](crate::Sight::horizontal_click)).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_click: Option<Angle>,
    /// The custom scale of the scope's vertical turret; `None` when the turret has only regular
    /// clicks. The adjustment is the adjustment of the mark plus the clicks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_scale: Option<TurretScale>,
    /// The custom scale of the scope's horizontal turret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_scale: Option<TurretScale>,
    /// The graphic elements, in drawing order.
    #[serde(default)]
    pub elements: Vec<ReticleElement>,
    /// The bullet drop compensator points (C# `BulletDropCompensator`; `bdc` in the files).
    #[serde(default)]
    pub bullet_drop_compensator: Vec<ReticleBulletDropCompensatorPoint>,
}

impl ReticleDefinition {
    /// An empty reticle: no zero point (the center), none of the optional data, no elements,
    /// no BDC points.
    pub fn new(name: impl Into<String>, size: ReticlePosition) -> Self {
        ReticleDefinition {
            name: name.into(),
            size,
            zero: None,
            description: None,
            sight_height: None,
            zero_distance: None,
            vertical_offset: None,
            ammunition: None,
            rifling: None,
            vertical_click: None,
            horizontal_click: None,
            vertical_scale: None,
            horizontal_scale: None,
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
