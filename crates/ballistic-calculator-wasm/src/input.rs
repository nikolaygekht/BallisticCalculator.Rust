//! The input objects shared by the functions, and their conversion to the engine types.
//!
//! Every measurement is a string (`"100yd"`) parsed here; an error names the property path
//! (`rifle.zero.distance`). Optional properties may be omitted or `null`. Extra properties are
//! ignored (serde-wasm-bindgen reads only the declared fields; TypeScript flags them in object
//! literals).

use ballistic_calculator as bc;
use gehtsoft_measurements::{
    AngularUnit, DistanceUnit, EnergyUnit, TimeUnit, VelocityUnit, WeightUnit,
};
use serde::{Deserialize, Serialize};
#[cfg(feature = "js")]
use tsify::Tsify;

use crate::error::FacadeError;
use crate::measurement::{parse, parse_opt, unit_opt};

/// The projectile (engine `Ammunition`). Also the form `readDrg` and `radarDragTable` return
/// it in, so their result can be passed back as is.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct AmmunitionInput {
    /// The bullet weight, e.g. `"168gr"`.
    #[cfg_attr(feature = "js", tsify(type = "WeightString"))]
    pub weight: String,
    /// The ballistic coefficient: a coefficient and the drag table, e.g. `"0.325G7"`, or a
    /// form factor (prefix `F`), e.g. `"F1GC"` (a form factor needs `bulletDiameter`). `GC`
    /// (custom) needs a `dragTable` in the calculation.
    #[cfg_attr(feature = "js", tsify(type = "BallisticCoefficientString"))]
    pub ballistic_coefficient: String,
    /// The muzzle velocity, e.g. `"2600ft/s"`. The trajectory velocities come out in its unit
    /// (unless `outputUnits.velocity` says otherwise).
    #[cfg_attr(feature = "js", tsify(type = "VelocityString"))]
    pub muzzle_velocity: String,
    /// The bullet diameter; with `bulletLength` and the rifle's `rifling` it enables spin
    /// drift, the gyroscopic stability and the aerodynamic jump.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bullet_diameter: Option<String>,
    /// The bullet length (see `bulletDiameter`).
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bullet_length: Option<String>,
    /// The file name of the custom drag table the ammunition is used with, as ammunition files
    /// store it (`readAmmunition` / `writeAmmunition`). The calculation ignores it: pass the
    /// table itself as `dragTable`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_table_file_name: Option<String>,
}

impl AmmunitionInput {
    /// The engine ammunition; errors name `path.<property>`.
    pub fn to_engine(&self, path: &str) -> Result<bc::Ammunition, FacadeError> {
        let field = |name: &str| format!("{path}.{name}");
        let ballistic_coefficient = bc::BallisticCoefficient::parse(&self.ballistic_coefficient)
            .map_err(|e| FacadeError::engine_at(e, &field("ballisticCoefficient")))?;
        Ok(bc::Ammunition {
            weight: parse(&self.weight, &field("weight"))?,
            ballistic_coefficient,
            muzzle_velocity: parse(&self.muzzle_velocity, &field("muzzleVelocity"))?,
            bullet_diameter: parse_opt(self.bullet_diameter.as_deref(), &field("bulletDiameter"))?,
            bullet_length: parse_opt(self.bullet_length.as_deref(), &field("bulletLength"))?,
            custom_table_file_name: self.custom_table_file_name.clone(),
        })
    }

    /// The input form of engine ammunition (full-precision measurement strings).
    pub fn from_engine(ammunition: &bc::Ammunition) -> Self {
        AmmunitionInput {
            weight: ammunition.weight.to_string(),
            ballistic_coefficient: ammunition.ballistic_coefficient.to_string(),
            muzzle_velocity: ammunition.muzzle_velocity.to_string(),
            bullet_diameter: ammunition.bullet_diameter.map(|d| d.to_string()),
            bullet_length: ammunition.bullet_length.map(|l| l.to_string()),
            custom_table_file_name: ammunition.custom_table_file_name.clone(),
        }
    }
}

/// The atmosphere (engine `Atmosphere`). Omitted: the engine default — sea level,
/// 29.95 inHg, 15 °C, 78 % humidity.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct AtmosphereInput {
    /// The altitude above sea level, e.g. `"0ft"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub altitude: String,
    /// The pressure, e.g. `"29.92inHg"`: the station pressure (measured at `altitude`), or the
    /// pressure reduced to sea level when `pressureAtSeaLevel` is `true`.
    #[cfg_attr(feature = "js", tsify(type = "PressureString"))]
    pub pressure: String,
    /// The temperature, e.g. `"59°F"`.
    #[cfg_attr(feature = "js", tsify(type = "TemperatureString"))]
    pub temperature: String,
    /// The relative humidity as a fraction **0…1** (not percent).
    pub humidity: f64,
    /// `true`: `pressure` is reduced to sea level (as weather reports give it); default
    /// `false` (station pressure).
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressure_at_sea_level: Option<bool>,
}

impl AtmosphereInput {
    /// The engine atmosphere; errors name `path.<property>`.
    pub fn to_engine(&self, path: &str) -> Result<bc::Atmosphere, FacadeError> {
        let field = |name: &str| format!("{path}.{name}");
        let altitude = parse(&self.altitude, &field("altitude"))?;
        let pressure = parse(&self.pressure, &field("pressure"))?;
        let temperature = parse(&self.temperature, &field("temperature"))?;
        Ok(if self.pressure_at_sea_level == Some(true) {
            bc::Atmosphere::with_sea_level_pressure(altitude, pressure, temperature, self.humidity)
        } else {
            bc::Atmosphere::new(altitude, pressure, temperature, self.humidity)
        })
    }
}

/// An optional atmosphere converted to the engine type.
pub fn atmosphere_opt(
    atmosphere: Option<&AtmosphereInput>,
    path: &str,
) -> Result<Option<bc::Atmosphere>, FacadeError> {
    atmosphere.map(|a| a.to_engine(path)).transpose()
}

/// The sight (engine `Sight`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct SightInput {
    /// The height of the line of sight above the bore axis, e.g. `"1.5in"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub sight_height: String,
    /// The vertical click value, e.g. `"0.25moa"` (informational).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_click: Option<String>,
    /// The horizontal click value (informational).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_click: Option<String>,
}

/// How the rifle is zeroed (engine `ZeroingParameters`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ZeroingInput {
    /// The zero distance, e.g. `"100yd"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub distance: String,
    /// The ammunition the rifle was zeroed with, when it differs from the shot's.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ammunition: Option<AmmunitionInput>,
    /// The atmosphere the rifle was zeroed in, when it differs from the shot's.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
    /// The vertical offset of the zero impact from the aim point (+ up).
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_offset: Option<String>,
    /// The horizontal offset of the zero impact from the aim point (+ left, − right).
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_offset: Option<String>,
}

/// The direction of the rifling twist.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub enum TwistDirection {
    /// Left twist: the bullet drifts to the left.
    #[serde(rename = "left")]
    Left,
    /// Right twist: the bullet drifts to the right.
    #[serde(rename = "right")]
    Right,
}

/// The rifling of the barrel (engine `Rifling`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RiflingInput {
    /// The distance per one full turn, e.g. `"10in"` for 1:10″.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub rifling_step: String,
    /// The twist direction.
    pub direction: TwistDirection,
}

impl RiflingInput {
    /// The engine rifling; errors name `path.<property>`.
    pub fn to_engine(&self, path: &str) -> Result<bc::Rifling, FacadeError> {
        Ok(bc::Rifling::new(
            parse(&self.rifling_step, &format!("{path}.riflingStep"))?,
            match self.direction {
                TwistDirection::Left => bc::TwistDirection::Left,
                TwistDirection::Right => bc::TwistDirection::Right,
            },
        ))
    }

    /// The input form of an engine rifling (full-precision measurement strings).
    pub fn from_engine(rifling: &bc::Rifling) -> Self {
        RiflingInput {
            rifling_step: rifling.rifling_step.to_string(),
            direction: match rifling.direction {
                bc::TwistDirection::Left => TwistDirection::Left,
                bc::TwistDirection::Right => TwistDirection::Right,
            },
        }
    }
}

/// The rifle (engine `Rifle`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RifleInput {
    /// The sight.
    pub sight: SightInput,
    /// The zeroing.
    pub zero: ZeroingInput,
    /// The rifling; needed (with the bullet diameter and length) for spin drift, the
    /// gyroscopic stability and the aerodynamic jump.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rifling: Option<RiflingInput>,
}

impl RifleInput {
    /// The engine rifle; errors name `path.<property>`.
    pub fn to_engine(&self, path: &str) -> Result<bc::Rifle, FacadeError> {
        let field = |name: &str| format!("{path}.{name}");
        let sight = bc::Sight {
            sight_height: parse(&self.sight.sight_height, &field("sight.sightHeight"))?,
            vertical_click: parse_opt(
                self.sight.vertical_click.as_deref(),
                &field("sight.verticalClick"),
            )?,
            horizontal_click: parse_opt(
                self.sight.horizontal_click.as_deref(),
                &field("sight.horizontalClick"),
            )?,
        };
        let zero = &self.zero;
        let zero = bc::ZeroingParameters {
            distance: parse(&zero.distance, &field("zero.distance"))?,
            ammunition: zero
                .ammunition
                .as_ref()
                .map(|a| a.to_engine(&field("zero.ammunition")))
                .transpose()?,
            atmosphere: atmosphere_opt(zero.atmosphere.as_ref(), &field("zero.atmosphere"))?,
            vertical_offset: parse_opt(
                zero.vertical_offset.as_deref(),
                &field("zero.verticalOffset"),
            )?,
            horizontal_offset: parse_opt(
                zero.horizontal_offset.as_deref(),
                &field("zero.horizontalOffset"),
            )?,
        };
        let rifling = self
            .rifling
            .as_ref()
            .map(|r| r.to_engine(&field("rifling")))
            .transpose()?;
        Ok(bc::Rifle {
            sight,
            zero,
            rifling,
        })
    }
}

/// A wind (engine `Wind`). Direction: 0° blows toward the target (tailwind), 90° from the
/// right, 180° toward the shooter, 270° from the left.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct WindInput {
    /// The wind speed, e.g. `"10mph"`.
    #[cfg_attr(feature = "js", tsify(type = "VelocityString"))]
    pub velocity: String,
    /// The direction the wind blows from, e.g. `"90°"` (see the type documentation).
    #[cfg_attr(feature = "js", tsify(type = "AngleString"))]
    pub direction: String,
    /// The range up to which this wind applies; omitted for the rest of the trajectory. Several
    /// winds apply one after another and must be sorted by this range.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_range: Option<String>,
}

/// The winds converted to the engine type; errors name `path[i].<property>`.
pub fn winds(wind: Option<&[WindInput]>, path: &str) -> Result<Vec<bc::Wind>, FacadeError> {
    wind.unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let field = |name: &str| format!("{path}[{i}].{name}");
            Ok(bc::Wind {
                velocity: parse(&w.velocity, &field("velocity"))?,
                direction: parse(&w.direction, &field("direction"))?,
                maximum_range: parse_opt(w.maximum_range.as_deref(), &field("maximumRange"))?,
            })
        })
        .collect()
}

/// The parameters of a shot (engine `ShotParameters`). The barrel elevation at launch is
/// `zeroDropAdjustment + shotDropAdjustment + shotAngle`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ShotInput {
    /// The distance between the output rows, e.g. `"100yd"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub step: String,
    /// The distance of the last output row, e.g. `"1000yd"`.
    #[cfg_attr(feature = "js", tsify(type = "DistanceString"))]
    pub maximum_distance: String,
    /// The vertical barrel elevation of the zero, from `calculateZero` (spread its result into
    /// the shot: `{ ...zero, step, maximumDistance }`). **Omitted: 0** — the trajectory is
    /// then not zeroed.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_drop_adjustment: Option<String>,
    /// The horizontal adjustment of the zero (+ left), from `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_windage_adjustment: Option<String>,
    /// Extra elevation dialed for this shot (+ up).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_drop_adjustment: Option<String>,
    /// Extra windage dialed for this shot (+ left).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_windage_adjustment: Option<String>,
    /// The cant of the rifle.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cant_angle: Option<String>,
    /// The incline of the line of sight (+ up, − down).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_angle: Option<String>,
    /// The compass bearing of the barrel (0° = north, clockwise); orients the Coriolis terms.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barrel_azimuth: Option<String>,
    /// The geographic latitude (north +, south −); omitted: no Earth rotation effects.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<String>,
}

impl ShotInput {
    /// The engine shot parameters; errors name `path.<property>`.
    pub fn to_engine(&self, path: &str) -> Result<bc::ShotParameters, FacadeError> {
        let field = |name: &str| format!("{path}.{name}");
        let mut shot = bc::ShotParameters::new(
            parse(&self.step, &field("step"))?,
            parse(&self.maximum_distance, &field("maximumDistance"))?,
        );
        if let Some(zero) = parse_opt(
            self.zero_drop_adjustment.as_deref(),
            &field("zeroDropAdjustment"),
        )? {
            shot.zero_drop_adjustment = zero;
        }
        shot.zero_windage_adjustment = parse_opt(
            self.zero_windage_adjustment.as_deref(),
            &field("zeroWindageAdjustment"),
        )?;
        shot.shot_drop_adjustment = parse_opt(
            self.shot_drop_adjustment.as_deref(),
            &field("shotDropAdjustment"),
        )?;
        shot.shot_windage_adjustment = parse_opt(
            self.shot_windage_adjustment.as_deref(),
            &field("shotWindageAdjustment"),
        )?;
        shot.cant_angle = parse_opt(self.cant_angle.as_deref(), &field("cantAngle"))?;
        shot.shot_angle = parse_opt(self.shot_angle.as_deref(), &field("shotAngle"))?;
        shot.barrel_azimuth = parse_opt(self.barrel_azimuth.as_deref(), &field("barrelAzimuth"))?;
        shot.latitude = parse_opt(self.latitude.as_deref(), &field("latitude"))?;
        Ok(shot)
    }
}

/// The shot geometry used by `calculateZero`: of a shot only `shotAngle`, `barrelAzimuth` and
/// `latitude` affect the zero. Every property is optional, so a whole `ShotInput` can be passed;
/// the other properties are ignored.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ZeroShotInput {
    /// Ignored by `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// Ignored by `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_distance: Option<String>,
    /// Ignored by `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_drop_adjustment: Option<String>,
    /// Ignored by `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_windage_adjustment: Option<String>,
    /// Ignored by `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_drop_adjustment: Option<String>,
    /// Ignored by `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_windage_adjustment: Option<String>,
    /// Ignored by `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cant_angle: Option<String>,
    /// The incline of the line of sight (+ up, − down).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_angle: Option<String>,
    /// The compass bearing of the barrel (0° = north, clockwise).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barrel_azimuth: Option<String>,
    /// The geographic latitude (north +, south −).
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<String>,
}

impl ZeroShotInput {
    /// The engine shot parameters with the used properties (step and distance are
    /// placeholders the zeroing does not read); errors name `path.<property>`.
    pub fn to_engine(&self, path: &str) -> Result<bc::ShotParameters, FacadeError> {
        let field = |name: &str| format!("{path}.{name}");
        let mut shot =
            bc::ShotParameters::new(DistanceUnit::Meter.new(1.0), DistanceUnit::Meter.new(1.0));
        shot.shot_angle = parse_opt(self.shot_angle.as_deref(), &field("shotAngle"))?;
        shot.barrel_azimuth = parse_opt(self.barrel_azimuth.as_deref(), &field("barrelAzimuth"))?;
        shot.latitude = parse_opt(self.latitude.as_deref(), &field("latitude"))?;
        Ok(shot)
    }
}

/// A point of a drag curve: the drag coefficient at a Mach number (engine `DragTablePoint`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DragTablePoint {
    /// The Mach number.
    pub mach: f64,
    /// The drag coefficient.
    pub drag_coefficient: f64,
}

/// A custom (`GC`) drag table: at least two points in strictly ascending Mach order. The
/// result of `readDrg` / `radarDragTable` can be passed as is (its `points` are used).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DragTableInput {
    /// The points of the curve.
    pub points: Vec<DragTablePoint>,
}

impl DragTableInput {
    /// The engine drag table; errors name `path`.
    pub fn to_engine(&self, path: &str) -> Result<bc::DragTable, FacadeError> {
        let points: Vec<bc::DragTablePoint> = self
            .points
            .iter()
            .map(|p| bc::DragTablePoint::new(p.mach, p.drag_coefficient))
            .collect();
        bc::DragTable::custom(&points).map_err(|e| FacadeError::engine_at(e, path))
    }

    /// The points of an engine drag table.
    pub fn points_of(table: &bc::DragTable) -> Vec<DragTablePoint> {
        table
            .nodes()
            .iter()
            .map(|n| DragTablePoint {
                mach: n.mach(),
                drag_coefficient: n.drag_coefficient(),
            })
            .collect()
    }
}

/// The numerical integration scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
pub enum Integrator {
    /// Semi-implicit (symplectic) Euler, the original scheme.
    #[serde(rename = "euler")]
    Euler,
    /// Midpoint (second-order Runge-Kutta), the default.
    #[serde(rename = "midpointRK2")]
    MidpointRK2,
}

/// The units of the results; each omitted unit leaves the engine's unit (meters for
/// distances, the muzzle velocity's unit, joules, radians, pounds, seconds).
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct OutputUnits {
    /// `distance`, `distanceFlat`; point-blank ranges.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<String>,
    /// `drop`, `dropFlat`, `lineOfSightElevation`, `lineOfDepartureElevation`; the vertical
    /// impacts of `hitProbability`; the maximum ordinate of `pointBlankRange`.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop: Option<String>,
    /// `windage`; the horizontal impacts of `hitProbability`.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windage: Option<String>,
    /// `velocity`.
    #[cfg_attr(feature = "js", tsify(optional, type = "VelocityUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub velocity: Option<String>,
    /// `energy`.
    #[cfg_attr(feature = "js", tsify(optional, type = "EnergyUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy: Option<String>,
    /// `dropAdjustment`, `windageAdjustment`; the zero adjustments of `calculateZero`.
    #[cfg_attr(feature = "js", tsify(optional, type = "AngleUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angle: Option<String>,
    /// `optimalGameWeight`.
    #[cfg_attr(feature = "js", tsify(optional, type = "WeightUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    /// `time`.
    #[cfg_attr(feature = "js", tsify(optional, type = "TimeUnitName"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
}

/// [`OutputUnits`] parsed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Units {
    /// Distances along the range.
    pub distance: Option<DistanceUnit>,
    /// Vertical distances.
    pub drop: Option<DistanceUnit>,
    /// Horizontal distances.
    pub windage: Option<DistanceUnit>,
    /// Velocities.
    pub velocity: Option<VelocityUnit>,
    /// Energies.
    pub energy: Option<EnergyUnit>,
    /// Angles.
    pub angle: Option<AngularUnit>,
    /// Weights.
    pub weight: Option<WeightUnit>,
    /// Times.
    pub time: Option<TimeUnit>,
}

impl OutputUnits {
    /// The parsed units; errors (`UNKNOWN_UNIT`) name `path.<property>`.
    pub fn to_units(&self, path: &str) -> Result<Units, FacadeError> {
        let field = |name: &str| format!("{path}.{name}");
        Ok(Units {
            distance: unit_opt(self.distance.as_deref(), &field("distance"))?,
            drop: unit_opt(self.drop.as_deref(), &field("drop"))?,
            windage: unit_opt(self.windage.as_deref(), &field("windage"))?,
            velocity: unit_opt(self.velocity.as_deref(), &field("velocity"))?,
            energy: unit_opt(self.energy.as_deref(), &field("energy"))?,
            angle: unit_opt(self.angle.as_deref(), &field("angle"))?,
            weight: unit_opt(self.weight.as_deref(), &field("weight"))?,
            time: unit_opt(self.time.as_deref(), &field("time"))?,
        })
    }
}

/// The calculator settings and the units of the results.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct CalculatorOptions {
    /// The integration scheme; default `"midpointRK2"`.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrator: Option<Integrator>,
    /// The largest integration step; default `"1m"`.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_calculation_step_size: Option<String>,
    /// The units of the results; omitted: the engine's units.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_units: Option<OutputUnits>,
}

impl CalculatorOptions {
    /// The engine calculator and the output units; errors name `path.<property>`.
    pub fn to_engine(
        options: Option<&Self>,
        path: &str,
    ) -> Result<(bc::TrajectoryCalculator, Units), FacadeError> {
        let mut calculator = bc::TrajectoryCalculator::default();
        let Some(options) = options else {
            return Ok((calculator, Units::default()));
        };
        let field = |name: &str| format!("{path}.{name}");
        if let Some(integrator) = options.integrator {
            calculator.integrator = match integrator {
                Integrator::Euler => bc::IntegrationMethod::Euler,
                Integrator::MidpointRK2 => bc::IntegrationMethod::MidpointRK2,
            };
        }
        if let Some(step) = parse_opt(
            options.maximum_calculation_step_size.as_deref(),
            &field("maximumCalculationStepSize"),
        )? {
            calculator.maximum_calculation_step_size = step;
        }
        let units = match &options.output_units {
            Some(units) => units.to_units(&field("outputUnits"))?,
            None => Units::default(),
        };
        Ok((calculator, units))
    }
}

/// An optional custom drag table converted to the engine type.
pub fn drag_table_opt(
    table: Option<&DragTableInput>,
    path: &str,
) -> Result<Option<bc::DragTable>, FacadeError> {
    table.map(|t| t.to_engine(path)).transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{INVALID_MEASUREMENT, UNKNOWN_UNIT};

    fn ammunition() -> AmmunitionInput {
        AmmunitionInput {
            weight: "168gr".into(),
            ballistic_coefficient: "0.223G7".into(),
            muzzle_velocity: "2700ft/s".into(),
            bullet_diameter: Some("0.308in".into()),
            bullet_length: None,
            custom_table_file_name: Some("x.drg".into()),
        }
    }

    #[test]
    fn ammunition_round_trips_through_the_input_form() {
        let engine = ammunition().to_engine("ammunition").unwrap();
        assert_eq!(engine.weight, WeightUnit::Grain.new(168.0));
        assert_eq!(AmmunitionInput::from_engine(&engine), ammunition());
    }

    #[test]
    fn errors_name_the_property() {
        let mut bad = ammunition();
        bad.muzzle_velocity = "2700xx".into();
        let e = bad.to_engine("ammunition").unwrap_err();
        assert_eq!(e.code, INVALID_MEASUREMENT);
        assert!(
            e.message.starts_with("ammunition.muzzleVelocity: "),
            "{}",
            e.message
        );

        let mut bad = ammunition();
        bad.ballistic_coefficient = "0.2G9".into();
        let e = bad.to_engine("ammunition").unwrap_err();
        assert_eq!(e.code, "INVALID_BALLISTIC_COEFFICIENT");
        assert!(e.message.starts_with("ammunition.ballisticCoefficient: "));

        let units = OutputUnits {
            drop: Some("kg".into()),
            ..OutputUnits::default()
        };
        let e = units.to_units("options.outputUnits").unwrap_err();
        assert_eq!(e.code, UNKNOWN_UNIT);
        assert!(e.message.starts_with("options.outputUnits.drop: "));

        let wind = [WindInput {
            velocity: "10mph".into(),
            direction: "90x".into(),
            maximum_range: None,
        }];
        let e = winds(Some(&wind), "wind").unwrap_err();
        assert!(e.message.starts_with("wind[0].direction: "));
    }

    #[test]
    fn form_factor_text_round_trips() {
        let entry = bc::BallisticCoefficient::form_factor(1.0, bc::DragTableId::GC);
        assert_eq!(entry.to_string(), "F1GC");
    }
}
