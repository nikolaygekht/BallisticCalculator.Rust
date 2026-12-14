//! `calculateZero` and `calculateTrajectory`.

use ballistic_calculator as bc;
use serde::{Deserialize, Serialize};
#[cfg(feature = "js")]
use tsify::{Ts, Tsify};
#[cfg(feature = "js")]
use wasm_bindgen::prelude::*;

use crate::error::FacadeError;
#[cfg(feature = "js")]
use crate::error::{from_serde, internal};
use crate::input::{
    AmmunitionInput, AtmosphereInput, CalculatorOptions, DragTableInput, RifleInput, ShotInput,
    Units, WindInput, ZeroShotInput, atmosphere_opt, drag_table_opt, winds,
};
use crate::measurement::parse_opt;
use crate::output::{TrajectoryPoint, ZeroResult};

/// The engine objects of a calculation, converted from the input.
pub(crate) struct Setup {
    pub ammunition: bc::Ammunition,
    pub rifle: bc::Rifle,
    pub atmosphere: Option<bc::Atmosphere>,
    pub wind: Vec<bc::Wind>,
    pub drag_table: Option<bc::DragTable>,
    pub calculator: bc::TrajectoryCalculator,
    pub units: Units,
}

impl Setup {
    /// Converts the common properties of the calculation inputs.
    pub fn new(
        ammunition: &AmmunitionInput,
        rifle: &RifleInput,
        atmosphere: Option<&AtmosphereInput>,
        wind: Option<&[WindInput]>,
        drag_table: Option<&DragTableInput>,
        options: Option<&CalculatorOptions>,
    ) -> Result<Self, FacadeError> {
        let (calculator, units) = CalculatorOptions::to_engine(options, "options")?;
        Ok(Setup {
            ammunition: ammunition.to_engine("ammunition")?,
            rifle: rifle.to_engine("rifle")?,
            atmosphere: atmosphere_opt(atmosphere, "atmosphere")?,
            wind: winds(wind, "wind")?,
            drag_table: drag_table_opt(drag_table, "dragTable")?,
            calculator,
            units,
        })
    }
}

/// The input of `calculateZero`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ZeroInput {
    /// The ammunition of the shot (`rifle.zero.ammunition` overrides it for the zero).
    pub ammunition: AmmunitionInput,
    /// The rifle; it is zeroed at `rifle.zero.distance`.
    pub rifle: RifleInput,
    /// The atmosphere (`rifle.zero.atmosphere` overrides it); omitted: the engine default.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
    /// The shot geometry (shot angle, azimuth, latitude) the zero is calculated for.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot: Option<ZeroShotInput>,
    /// The winds during the zeroing; omitted: no wind.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind: Option<Vec<WindInput>>,
    /// The custom drag table; required for a `GC` ballistic coefficient.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag_table: Option<DragTableInput>,
    /// The accuracy of the zero at the zero distance; default 0.1 mm.
    #[cfg_attr(feature = "js", tsify(optional, type = "DistanceString"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accuracy: Option<String>,
    /// The calculator settings; `outputUnits.angle` sets the unit of the result.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<CalculatorOptions>,
}

/// The input of `calculateTrajectory`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "js", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TrajectoryInput {
    /// The ammunition.
    pub ammunition: AmmunitionInput,
    /// The rifle.
    pub rifle: RifleInput,
    /// The atmosphere; omitted: the engine default.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<AtmosphereInput>,
    /// The shot: the output rows and the barrel adjustments (spread the `calculateZero` result
    /// into it).
    pub shot: ShotInput,
    /// The winds, sorted by `maximumRange`; omitted: no wind.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind: Option<Vec<WindInput>>,
    /// The custom drag table; required for a `GC` ballistic coefficient.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag_table: Option<DragTableInput>,
    /// The calculator settings and the units of the result.
    #[cfg_attr(feature = "js", tsify(optional))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<CalculatorOptions>,
}

/// The pure part of `calculateZero`.
pub fn zero(input: &ZeroInput) -> Result<ZeroResult, FacadeError> {
    let setup = Setup::new(
        &input.ammunition,
        &input.rifle,
        input.atmosphere.as_ref(),
        input.wind.as_deref(),
        input.drag_table.as_ref(),
        input.options.as_ref(),
    )?;
    let shot = input
        .shot
        .as_ref()
        .map(|s| s.to_engine("shot"))
        .transpose()?;
    let accuracy = parse_opt(input.accuracy.as_deref(), "accuracy")?;
    let zero = setup.calculator.calculate_zero_parameters(
        &setup.ammunition,
        setup.atmosphere.as_ref(),
        &setup.rifle,
        &setup.rifle.zero,
        shot.as_ref(),
        &setup.wind,
        setup.drag_table.as_ref(),
        accuracy,
    )?;
    Ok(ZeroResult::from_engine(&zero, &setup.units))
}

/// The pure part of `calculateTrajectory`.
pub fn trajectory(input: &TrajectoryInput) -> Result<Vec<TrajectoryPoint>, FacadeError> {
    let setup = Setup::new(
        &input.ammunition,
        &input.rifle,
        input.atmosphere.as_ref(),
        input.wind.as_deref(),
        input.drag_table.as_ref(),
        input.options.as_ref(),
    )?;
    let shot = input.shot.to_engine("shot")?;
    let points = setup.calculator.calculate(
        &setup.ammunition,
        &setup.rifle,
        setup.atmosphere.as_ref(),
        &shot,
        &setup.wind,
        setup.drag_table.as_ref(),
    )?;
    Ok(points
        .iter()
        .map(|p| TrajectoryPoint::from_engine(p, &setup.units))
        .collect())
}

/// Calculates the barrel adjustments that zero the rifle at `rifle.zero.distance`: the impact
/// lands on the aim point (offset by the zero offsets) with spin drift, Coriolis, the wind and
/// the aerodynamic jump all included.
///
/// ```js
/// const zero = calculateZero({ ammunition, rifle, atmosphere });
/// const trajectory = calculateTrajectory({
///   ammunition, rifle, atmosphere,
///   shot: { ...zero, step: "100yd", maximumDistance: "1000yd" },
/// });
/// ```
///
/// Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `UNKNOWN_UNIT`,
/// `INVALID_BALLISTIC_COEFFICIENT`, `CUSTOM_DRAG_TABLE_REQUIRED`, `INVALID_DRAG_TABLE`,
/// `INVALID_ARGUMENT`, `UNUSABLE_BALLISTIC_COEFFICIENT`, `TRAJECTORY_CANNOT_BE_CALCULATED`,
/// `ZERO_RANGE_CANNOT_BE_REACHED`.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = calculateZero)]
pub fn calculate_zero(input: Ts<ZeroInput>) -> Result<Ts<ZeroResult>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    zero(&input)?.into_ts().map_err(internal)
}

/// Calculates the trajectory: rows every `shot.step` from the muzzle up to
/// `shot.maximumDistance` (fewer when the bullet slows below 50 ft/s or drops below
/// 10000 ft first). The barrel is not zeroed automatically: pass the `calculateZero` result in
/// `shot`.
///
/// Throws an `Error` with a `code`, like `calculateZero`.
#[cfg(feature = "js")]
#[wasm_bindgen(js_name = calculateTrajectory)]
pub fn calculate_trajectory(
    input: Ts<TrajectoryInput>,
) -> Result<Vec<Ts<TrajectoryPoint>>, JsValue> {
    let input = input.to_rust().map_err(from_serde)?;
    trajectory(&input)?
        .iter()
        .map(|p| p.into_ts().map_err(internal))
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::input::{OutputUnits, RiflingInput, SightInput, TwistDirection, ZeroingInput};
    use crate::measurement::convert_any;

    pub(crate) fn ammunition() -> AmmunitionInput {
        AmmunitionInput {
            weight: "220gr".into(),
            ballistic_coefficient: "0.325G7".into(),
            muzzle_velocity: "2600ft/s".into(),
            bullet_diameter: Some("0.308in".into()),
            bullet_length: Some("1.630in".into()),
            custom_table_file_name: None,
        }
    }

    pub(crate) fn rifle() -> RifleInput {
        RifleInput {
            sight: SightInput {
                sight_height: "1.5in".into(),
                vertical_click: None,
                horizontal_click: None,
            },
            zero: ZeroingInput {
                distance: "100yd".into(),
                ammunition: None,
                atmosphere: None,
                vertical_offset: None,
                horizontal_offset: None,
            },
            rifling: Some(RiflingInput {
                rifling_step: "7in".into(),
                direction: TwistDirection::Right,
            }),
        }
    }

    pub(crate) fn shot(zero: &ZeroResult) -> ShotInput {
        ShotInput {
            step: "100yd".into(),
            maximum_distance: "1000yd".into(),
            zero_drop_adjustment: Some(zero.zero_drop_adjustment.clone()),
            zero_windage_adjustment: zero.zero_windage_adjustment.clone(),
            shot_drop_adjustment: None,
            shot_windage_adjustment: None,
            cant_angle: None,
            shot_angle: None,
            barrel_azimuth: None,
            latitude: None,
        }
    }

    fn zero_input() -> ZeroInput {
        ZeroInput {
            ammunition: ammunition(),
            rifle: rifle(),
            atmosphere: None,
            shot: None,
            wind: None,
            drag_table: None,
            accuracy: None,
            options: None,
        }
    }

    /// The crate example of the engine, through the facade.
    #[test]
    fn zero_and_trajectory() {
        let zero = zero(&zero_input()).unwrap();
        let input = TrajectoryInput {
            ammunition: ammunition(),
            rifle: rifle(),
            atmosphere: None,
            shot: shot(&zero),
            wind: Some(vec![WindInput {
                velocity: "10mph".into(),
                direction: "90°".into(),
                maximum_range: None,
            }]),
            drag_table: None,
            options: Some(CalculatorOptions {
                output_units: Some(OutputUnits {
                    distance: Some("yd".into()),
                    drop: Some("in".into()),
                    ..OutputUnits::default()
                }),
                ..CalculatorOptions::default()
            }),
        };
        let points = trajectory(&input).unwrap();
        assert_eq!(points.len(), 11);
        assert!(points[10].distance.ends_with("yd"));
        assert!(convert_any(&points[10].drop, "in").unwrap().1 < -300.0);
        assert!(points[10].gyroscopic_stability.is_some());
    }

    #[test]
    fn gc_without_a_table_is_reported() {
        let mut input = zero_input();
        input.ammunition.ballistic_coefficient = "0.3GC".into();
        assert_eq!(zero(&input).unwrap_err().code, "CUSTOM_DRAG_TABLE_REQUIRED");
    }
}
