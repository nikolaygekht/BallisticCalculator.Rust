//! Custom turret scales (C# `TurretMark`, `TurretScale`, `TurretSetting`, 1.1.14).

use gehtsoft_measurements::{Angle, Measurement};
use serde::{Deserialize, Serialize};

use crate::Error;

/// One mark of a custom turret scale (C# `TurretMark`).
///
/// A custom turret is marked with labels instead of (or in addition to) evenly spaced clicks,
/// e.g. a PSO-1 elevation turret is marked 1 to 10 for 100 to 1000 meters. Each mark carries the
/// label printed on the turret and the adjustment angle it corresponds to.
///
/// JSON (camelCase): `{"name":"3","angle":"2mrad"}`; BXml: `<turret-mark name angle />`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurretMark {
    /// The label of the mark as printed on the turret, e.g. `"3"` or `"300"`.
    pub name: String,
    /// The adjustment angle of the mark, measured from the same origin for all the marks of a
    /// scale (e.g. as the manufacturer's table gives it). The adjustment relative to the zeroing
    /// setting is calculated by the scale, see [`TurretScale::zero_mark`].
    pub angle: Angle,
}

impl TurretMark {
    /// A mark.
    pub fn new(name: impl Into<String>, angle: Angle) -> Self {
        TurretMark {
            name: name.into(),
            angle,
        }
    }
}

/// A custom turret scale: a list of labeled marks, each with its adjustment angle (C#
/// `TurretScale`).
///
/// A scale belongs to the scope and is kept in the reticle definition
/// ([`ReticleDefinition::vertical_scale`](crate::reticle::data::ReticleDefinition::vertical_scale),
/// [`horizontal_scale`](crate::reticle::data::ReticleDefinition::horizontal_scale)).
///
/// A custom scale works together with the regular clicks: the adjustment of a setting is the
/// adjustment of the mark plus the number of clicks multiplied by the click value. The click
/// value is the reticle's
/// ([`vertical_click`](crate::reticle::data::ReticleDefinition::vertical_click) /
/// [`horizontal_click`](crate::reticle::data::ReticleDefinition::horizontal_click)), or the
/// sight's ([`Sight::vertical_click`](crate::Sight::vertical_click) /
/// [`horizontal_click`](crate::Sight::horizontal_click)) when the reticle does not set it. The
/// scale does not pick the click value itself: it is passed to each call. There is no
/// interpolation between the marks.
///
/// All adjustments are relative to the zeroing setting, the mark the turret is set to when the
/// weapon is zeroed ([`zero_mark`](Self::zero_mark)). The resulting angle is what goes into
/// [`ShotParameters::shot_drop_adjustment`](crate::ShotParameters::shot_drop_adjustment) or
/// [`shot_windage_adjustment`](crate::ShotParameters::shot_windage_adjustment).
///
/// JSON (camelCase): `{"name":…,"zeroMark":…,"marks":[…]}`, `name` and `zeroMark` left out
/// when `None`, `marks` may be left out when reading. BXml (inside a `.reticle`):
/// `<vertical-scale data-type="turret-scale" [name] [zero-mark]><marks><turret-mark … />…
/// </marks></vertical-scale>`.
///
/// ```
/// use ballistic_calculator::{TurretMark, TurretScale};
/// use gehtsoft_measurements::AngularUnit;
///
/// let scale = TurretScale::new(
///     Some("Range drum".into()),
///     Some("3".into()),
///     vec![
///         TurretMark::new("1", AngularUnit::MRad.new(0.0)),
///         TurretMark::new("2", AngularUnit::MRad.new(0.9)),
///         TurretMark::new("3", AngularUnit::MRad.new(2.0)),
///         TurretMark::new("4", AngularUnit::MRad.new(3.4)),
///     ],
/// );
/// let click = Some(AngularUnit::MRad.new(0.1));
///
/// // "4" is 1.4 mrad above the zeroing mark "3"; three clicks more is 1.7 mrad
/// let adjustment = scale.to_adjustment_by_name("4", 3, click).unwrap();
/// assert!((adjustment.value_in(AngularUnit::MRad) - 1.7).abs() < 1e-12);
///
/// // and back: 1.6 mrad is "4" plus two clicks
/// let setting = scale.to_setting(AngularUnit::MRad.new(1.6), click).unwrap();
/// assert_eq!((setting.mark.name.as_str(), setting.clicks), ("4", 2));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurretScale {
    /// The name of the scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The name of the mark the turret is set to when the weapon is zeroed. The adjustment of
    /// every mark is its angle minus the angle of this mark; `None` takes the angles of the
    /// marks as adjustments relative to the zeroing setting as they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_mark: Option<String>,
    /// The marks of the scale.
    #[serde(default)]
    pub marks: Vec<TurretMark>,
}

/// A turret setting: a mark of a custom scale plus a number of clicks (C# `TurretSetting`), the
/// result of [`TurretScale::to_setting`].
///
/// JSON (camelCase): `{"mark":{…},"clicks":2,"adjustment":"1.6mrad","remainder":"0mrad"}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurretSetting {
    /// The mark of the custom scale to set the turret to.
    pub mark: TurretMark,
    /// The number of clicks to add to the mark: positive clicks add to the adjustment of the
    /// mark, negative clicks reduce it; 0 when no click value is known.
    pub clicks: i32,
    /// The adjustment the setting actually gives, relative to the zeroing setting.
    pub adjustment: Angle,
    /// The part of the requested adjustment the setting cannot give (requested minus actual).
    pub remainder: Angle,
}

impl TurretScale {
    /// A scale.
    pub fn new(name: Option<String>, zero_mark: Option<String>, marks: Vec<TurretMark>) -> Self {
        TurretScale {
            name,
            zero_mark,
            marks,
        }
    }

    /// The first mark with the name, `None` when there is none.
    pub fn find(&self, name: &str) -> Option<&TurretMark> {
        self.marks.iter().find(|mark| mark.name == name)
    }

    /// The adjustment of the mark relative to the zeroing setting, in the unit of the mark's
    /// angle.
    ///
    /// [`Error::InvalidTurretScale`] when the zero mark is set but the scale has no mark with
    /// that name.
    pub fn mark_adjustment(&self, mark: &TurretMark) -> Result<Angle, Error> {
        let unit = mark.angle.unit();
        Ok(unit.new(mark.angle.value_in(unit) - self.zero_angle()?.value_in(unit)))
    }

    /// The adjustment of a turret setting (the mark plus the clicks), relative to the zeroing
    /// setting, in the unit of the mark's angle. The click value may be `None` when `clicks`
    /// is 0.
    ///
    /// [`Error::InvalidArgument`] when the clicks are not 0 but there is no click value;
    /// [`Error::InvalidTurretScale`] as in [`mark_adjustment`](Self::mark_adjustment).
    pub fn to_adjustment(
        &self,
        mark: &TurretMark,
        clicks: i32,
        click_value: Option<Angle>,
    ) -> Result<Angle, Error> {
        let adjustment = self.mark_adjustment(mark)?;
        if clicks == 0 {
            return Ok(adjustment);
        }
        let click_value = click_value.ok_or(Error::InvalidArgument(
            "the click value must be set when the clicks are used",
        ))?;
        let unit = adjustment.unit();
        Ok(unit.new(adjustment.value() + f64::from(clicks) * click_value.value_in(unit)))
    }

    /// [`to_adjustment`](Self::to_adjustment) with the mark given by its name;
    /// [`Error::UnknownTurretMark`] when the scale has no mark with the name.
    pub fn to_adjustment_by_name(
        &self,
        mark_name: &str,
        clicks: i32,
        click_value: Option<Angle>,
    ) -> Result<Angle, Error> {
        let mark = self
            .find(mark_name)
            .ok_or_else(|| Error::UnknownTurretMark(mark_name.to_owned()))?;
        self.to_adjustment(mark, clicks, click_value)
    }

    /// The turret setting for the requested adjustment (relative to the zeroing setting, e.g.
    /// [`TrajectoryPoint::drop_adjustment`](crate::TrajectoryPoint::drop_adjustment) with the
    /// sign inverted): the mark nearest to it (the first of equally near marks) plus the number
    /// of clicks, rounded to the nearest whole click (half away from zero), that covers the
    /// rest. The clicks may be negative. Without a click value (or with a zero one) only the
    /// nearest mark is chosen and the whole rest goes to [`TurretSetting::remainder`]. The
    /// adjustment and the remainder of the setting are in the unit of `adjustment`.
    ///
    /// [`Error::InvalidTurretScale`] when the scale has no marks or the zero mark is not found.
    /// (A click count beyond the `i32` range saturates; C# casts it unchecked.)
    pub fn to_setting(
        &self,
        adjustment: Angle,
        click_value: Option<Angle>,
    ) -> Result<TurretSetting, Error> {
        let unit = adjustment.unit();
        let requested = adjustment.value();
        let zero = self.zero_angle()?.value_in(unit);

        let mut best: Option<(&TurretMark, f64)> = None;
        for mark in &self.marks {
            let mark_adjustment = mark.angle.value_in(unit) - zero;
            let nearer = match best {
                None => true,
                Some((_, best_adjustment)) => {
                    (requested - mark_adjustment).abs() < (requested - best_adjustment).abs()
                }
            };
            if nearer {
                best = Some((mark, mark_adjustment));
            }
        }
        let (best, best_adjustment) =
            best.ok_or_else(|| Error::InvalidTurretScale("the scale has no marks".to_owned()))?;

        let mut clicks = 0;
        let mut actual = best_adjustment;
        if let Some(click_value) = click_value {
            let click = click_value.value_in(unit).abs();
            if click > 0.0 {
                // C# (int)Math.Round(x, MidpointRounding.AwayFromZero)
                clicks = ((requested - best_adjustment) / click).round() as i32;
                actual = best_adjustment + f64::from(clicks) * click;
            }
        }

        Ok(TurretSetting {
            mark: best.clone(),
            clicks,
            adjustment: unit.new(actual),
            remainder: unit.new(requested - actual),
        })
    }

    /// The angle of the zero mark; zero when there is no zero mark.
    fn zero_angle(&self) -> Result<Angle, Error> {
        let Some(zero_mark) = &self.zero_mark else {
            return Ok(Measurement::zero());
        };
        self.find(zero_mark).map(|mark| mark.angle).ok_or_else(|| {
            Error::InvalidTurretScale(format!(
                "the zero mark '{zero_mark}' is not found in the scale"
            ))
        })
    }
}
