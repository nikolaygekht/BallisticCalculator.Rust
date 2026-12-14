//! The input data model (C# `Data/`): ammunition, rifle, sight, rifling, zeroing, wind.

use gehtsoft_measurements::{Angle, Distance, DistanceUnit, Velocity, Weight, WeightUnit};
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::atmosphere::Atmosphere;
use crate::drag::{BallisticCoefficient, BallisticCoefficientValueType};

/// The projectile (C# `Ammunition`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ammunition {
    /// The bullet weight.
    pub weight: Weight,
    /// The ballistic coefficient.
    pub ballistic_coefficient: BallisticCoefficient,
    /// The muzzle velocity. Its unit is the unit the trajectory is integrated in.
    pub muzzle_velocity: Velocity,
    /// The bullet diameter; needed (with the length and the rifling) for spin drift, the
    /// gyroscopic stability and the aerodynamic jump, and by a form-factor BC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bullet_diameter: Option<Distance>,
    /// The bullet length; needed (with the diameter and the rifling) for spin drift, the
    /// gyroscopic stability and the aerodynamic jump.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bullet_length: Option<Distance>,
    /// The file name of the custom drag table the ammunition is used with (C#
    /// `CustomTableFileName`, the `custom-table` attribute of an ammunition file). Kept for the
    /// files only: the calculation does not read it (the table is passed to it directly).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_table_file_name: Option<String>,
}

impl Ammunition {
    /// Ammunition without the bullet dimensions (and without a custom table file name).
    pub fn new(
        weight: Weight,
        ballistic_coefficient: BallisticCoefficient,
        muzzle_velocity: Velocity,
    ) -> Self {
        Ammunition {
            weight,
            ballistic_coefficient,
            muzzle_velocity,
            bullet_diameter: None,
            bullet_length: None,
            custom_table_file_name: None,
        }
    }

    /// Ammunition with the bullet diameter and length.
    pub fn with_dimensions(
        weight: Weight,
        ballistic_coefficient: BallisticCoefficient,
        muzzle_velocity: Velocity,
        bullet_diameter: Distance,
        bullet_length: Distance,
    ) -> Self {
        Ammunition {
            bullet_diameter: Some(bullet_diameter),
            bullet_length: Some(bullet_length),
            ..Ammunition::new(weight, ballistic_coefficient, muzzle_velocity)
        }
    }

    /// The ballistic coefficient as a number (C# `GetBallisticCoefficient`): the value itself,
    /// or for a form factor `weight_gr / 7000 / diameter_in² / form_factor`, which needs a
    /// positive diameter, weight and form factor.
    pub fn ballistic_coefficient_value(&self) -> Result<f64, Error> {
        let bc = &self.ballistic_coefficient;
        if bc.value_type == BallisticCoefficientValueType::Coefficient {
            return Ok(bc.value);
        }
        let diameter = match self.bullet_diameter {
            Some(d) if d.value() > 0.0 => d,
            _ => {
                return Err(Error::InvalidArgument(
                    "if a form factor is used, the bullet diameter must be set",
                ));
            }
        };
        if bc.value <= 0.0 {
            return Err(Error::InvalidArgument(
                "the form factor must be greater than 0",
            ));
        }
        if self.weight.value() <= 0.0 {
            return Err(Error::InvalidArgument(
                "if a form factor is used, the bullet weight must be set",
            ));
        }
        Ok(self.weight.value_in(WeightUnit::Grain)
            / 7000.0
            / diameter.value_in(DistanceUnit::Inch).powf(2.0)
            / bc.value)
    }
}

/// An entry of an ammunition library: ammunition plus descriptive data
/// (C# `AmmunitionLibraryEntry`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmmunitionLibraryEntry {
    /// The ammunition.
    pub ammunition: Ammunition,
    /// The name.
    pub name: String,
    /// Where the data comes from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The caliber.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caliber: Option<String>,
    /// The ammunition type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ammunition_type: Option<String>,
    /// The barrel length the data was measured with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barrel_length: Option<Distance>,
}

impl AmmunitionLibraryEntry {
    /// An entry with all its data (C# parameterized constructor; its optional `barrelLength`
    /// is an explicit `None` here).
    pub fn new(
        ammunition: Ammunition,
        name: impl Into<String>,
        source: Option<&str>,
        caliber: Option<&str>,
        ammunition_type: Option<&str>,
        barrel_length: Option<Distance>,
    ) -> Self {
        AmmunitionLibraryEntry {
            ammunition,
            name: name.into(),
            source: source.map(str::to_owned),
            caliber: caliber.map(str::to_owned),
            ammunition_type: ammunition_type.map(str::to_owned),
            barrel_length,
        }
    }
}

/// The direction of the rifling twist (C# `TwistDirection`).
///
/// JSON: `"left"`, `"right"` (the strings of the wasm facade).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TwistDirection {
    /// Left twist: the bullet drifts to the left.
    #[serde(rename = "left")]
    Left,
    /// Right twist: the bullet drifts to the right.
    #[serde(rename = "right")]
    Right,
}

/// The rifling of the barrel (C# `Rifling`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rifling {
    /// The distance per one full turn (e.g. 1:10″ is 10 inches).
    pub rifling_step: Distance,
    /// The twist direction.
    pub direction: TwistDirection,
}

impl Rifling {
    /// Creates the rifling.
    pub fn new(rifling_step: Distance, direction: TwistDirection) -> Self {
        Rifling {
            rifling_step,
            direction,
        }
    }
}

/// The sight (C# `Sight`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sight {
    /// The height of the sight's line above the bore axis.
    pub sight_height: Distance,
    /// The vertical click value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_click: Option<Angle>,
    /// The horizontal click value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_click: Option<Angle>,
}

impl Sight {
    /// A sight of the given height, without click values.
    pub fn new(sight_height: Distance) -> Self {
        Sight {
            sight_height,
            vertical_click: None,
            horizontal_click: None,
        }
    }
}

/// How the rifle is zeroed (C# `ZeroingParameters`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZeroingParameters {
    /// The zero distance.
    pub distance: Distance,
    /// The ammunition the rifle was zeroed with, when it differs from the shot's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ammunition: Option<Ammunition>,
    /// The atmosphere the rifle was zeroed in, when it differs from the shot's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<Atmosphere>,
    /// The vertical offset of the zero impact from the aim point (+ up).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_offset: Option<Distance>,
    /// The horizontal offset of the zero impact from the aim point (+ left, − right, like the
    /// windage).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_offset: Option<Distance>,
}

impl ZeroingParameters {
    /// Zeroing at `distance`, with the shot's ammunition and atmosphere and no offsets.
    pub fn new(distance: Distance) -> Self {
        ZeroingParameters {
            distance,
            ammunition: None,
            atmosphere: None,
            vertical_offset: None,
            horizontal_offset: None,
        }
    }
}

/// The rifle (C# `Rifle`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rifle {
    /// The sight.
    pub sight: Sight,
    /// The zeroing.
    pub zero: ZeroingParameters,
    /// The rifling; needed for spin drift, the gyroscopic stability and the aerodynamic jump.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rifling: Option<Rifling>,
}

impl Rifle {
    /// A rifle without the rifling data.
    pub fn new(sight: Sight, zero: ZeroingParameters) -> Self {
        Rifle {
            sight,
            zero,
            rifling: None,
        }
    }

    /// A rifle with the rifling data.
    pub fn with_rifling(sight: Sight, zero: ZeroingParameters, rifling: Rifling) -> Self {
        Rifle {
            rifling: Some(rifling),
            ..Rifle::new(sight, zero)
        }
    }
}

/// The wind (C# `Wind`).
///
/// Direction: 0° blows toward the target (tailwind), 90° from the right, 180° toward the
/// shooter, 270° (−90°) from the left. Several winds apply one after another, each up to its
/// [`maximum_range`](Self::maximum_range); they must be sorted by it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wind {
    /// The wind speed.
    pub velocity: Velocity,
    /// The direction the wind blows from (see the type documentation).
    pub direction: Angle,
    /// The range up to which this wind applies; `None` for the rest of the trajectory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_range: Option<Distance>,
}

impl Wind {
    /// A wind for the whole trajectory.
    pub fn new(velocity: Velocity, direction: Angle) -> Self {
        Wind {
            velocity,
            direction,
            maximum_range: None,
        }
    }

    /// A wind up to `maximum_range`.
    pub fn up_to(velocity: Velocity, direction: Angle, maximum_range: Distance) -> Self {
        Wind {
            maximum_range: Some(maximum_range),
            ..Wind::new(velocity, direction)
        }
    }
}
