//! Barrel twist recommendation from the gyroscopic stability requirement, and the inverse — the
//! stability a given twist yields (C# `Tools/BarrelTwist.cs`).
//!
//! Uses the same Miller stability model as the trajectory engine (weight, diameter, length,
//! muzzle velocity, plus the velocity and temperature/pressure corrections), so a twist
//! recommended here reproduces the target stability when fed back through the engine.
//!
//! ```
//! use ballistic_calculator::tools::barrel_twist;
//! use ballistic_calculator::{Ammunition, BallisticCoefficient, DragTableId};
//! use gehtsoft_measurements::{DistanceUnit, VelocityUnit, WeightUnit};
//!
//! let ammunition = Ammunition::with_dimensions(
//!     WeightUnit::Grain.new(220.0),
//!     BallisticCoefficient::new(0.325, DragTableId::G7),
//!     VelocityUnit::FeetPerSecond.new(2600.0),
//!     DistanceUnit::Inch.new(0.308),
//!     DistanceUnit::Inch.new(1.630),
//! );
//! let sg = barrel_twist::stability(&ammunition, DistanceUnit::Inch.new(7.0), None).unwrap();
//! assert!((sg - 2.78).abs() < 0.02);
//!
//! let r = barrel_twist::recommend(&ammunition, None).unwrap();
//! assert!(r.minimum_twist.value_in(DistanceUnit::Inch) > r.optimal_twist.value_in(DistanceUnit::Inch));
//! ```

use gehtsoft_measurements::{
    Distance, DistanceUnit, PressureUnit, TemperatureUnit, VelocityUnit, WeightUnit,
};

use crate::Error;
use crate::atmosphere::Atmosphere;
use crate::data::Ammunition;

/// The default stability target of the slowest twist: 1.5, the recommended floor for full
/// stability and undegraded BC (below it the bullet flies but its BC drops); it reproduces
/// manufacturers' published minimum twists.
pub const DEFAULT_MINIMUM_STABILITY: f64 = 1.5;

/// The default stability target of the recommended twist: 2.0, a comfortable margin robust to
/// cold/dense air, low muzzle velocity and lot variation.
pub const DEFAULT_OPTIMAL_STABILITY: f64 = 2.0;

/// The default stability target of the fastest twist: 3.0, an over-stabilization ceiling (beyond
/// it precision may suffer slightly).
pub const DEFAULT_MAXIMUM_STABILITY: f64 = 3.0;

/// A recommended range of barrel twists for a projectile, from the slowest twist that still
/// reaches a minimum gyroscopic stability to the fastest twist at an over-stable ceiling (C#
/// `TwistRecommendation`).
///
/// Twist is a barrel step (distance per turn), so a slower twist is a longer step and a faster
/// twist is a shorter step. Higher stability needs a faster twist, therefore
/// `minimum_twist >= optimal_twist >= maximum_twist` as step lengths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwistRecommendation {
    /// The slowest twist (longest step) that still reaches
    /// [`minimum_stability`](Self::minimum_stability). A longer step under-stabilizes.
    pub minimum_twist: Distance,
    /// The twist (step) that reaches [`optimal_stability`](Self::optimal_stability) — the
    /// recommended choice.
    pub optimal_twist: Distance,
    /// The fastest twist (shortest step) at [`maximum_stability`](Self::maximum_stability), i.e.
    /// the over-stable ceiling.
    pub maximum_twist: Distance,
    /// The minimum gyroscopic stability factor targeted by
    /// [`minimum_twist`](Self::minimum_twist).
    pub minimum_stability: f64,
    /// The optimal gyroscopic stability factor targeted by
    /// [`optimal_twist`](Self::optimal_twist).
    pub optimal_stability: f64,
    /// The maximum gyroscopic stability factor targeted by
    /// [`maximum_twist`](Self::maximum_twist).
    pub maximum_stability: f64,
}

/// The gyroscopic (Miller) stability factor of the projectile fired from a barrel with the given
/// twist (C# `BarrelTwist.Stability`).
///
/// `rifling_step` is the twist as a step (distance per turn), for example 1 turn in 8 inches.
/// The bullet diameter and length are required ([`Error::InvalidArgument`] otherwise). With no
/// atmosphere the temperature/pressure correction is 1 (ICAO standard, 29.92 inHg / 59 °F).
pub fn stability(
    ammunition: &Ammunition,
    rifling_step: Distance,
    atmosphere: Option<&Atmosphere>,
) -> Result<f64, Error> {
    let (diameter, length) = validate_bullet(ammunition)?;
    let diameter = diameter.value_in(DistanceUnit::Inch);
    let t = rifling_step.value_in(DistanceUnit::Inch) / diameter;
    let l = length.value_in(DistanceUnit::Inch) / diameter;
    let sd = 30.0 * ammunition.weight.value_in(WeightUnit::Grain)
        / (t * t * diameter * diameter * diameter * l * (1.0 + l * l));
    Ok(sd * velocity_factor(ammunition) * pressure_temperature_factor(atmosphere))
}

/// The barrel twist (step, distance per turn, in inches) needed to reach the target gyroscopic
/// stability (C# `BarrelTwist.RecommendedTwist`).
///
/// The inverse of [`stability`]: feeding the result back into it reproduces the target. The
/// bullet diameter and length are required and `target_stability` must be greater than 0
/// ([`Error::InvalidArgument`] otherwise). With no atmosphere the temperature/pressure
/// correction is 1.
pub fn recommended_twist(
    ammunition: &Ammunition,
    target_stability: f64,
    atmosphere: Option<&Atmosphere>,
) -> Result<Distance, Error> {
    let (diameter, length) = validate_bullet(ammunition)?;
    if target_stability <= 0.0 {
        return Err(Error::InvalidArgument(
            "the target stability must be greater than zero",
        ));
    }

    let diameter = diameter.value_in(DistanceUnit::Inch);
    let l = length.value_in(DistanceUnit::Inch) / diameter;
    let sd_needed =
        target_stability / (velocity_factor(ammunition) * pressure_temperature_factor(atmosphere));
    // t = twist in calibers per turn; rifling step = t * diameter
    let t = (30.0 * ammunition.weight.value_in(WeightUnit::Grain)
        / (sd_needed * diameter * diameter * diameter * l * (1.0 + l * l)))
        .sqrt();
    Ok(DistanceUnit::Inch.new(t * diameter))
}

/// The slowest, optimal and fastest twists for the projectile at the default stability targets
/// [`DEFAULT_MINIMUM_STABILITY`] (1.5), [`DEFAULT_OPTIMAL_STABILITY`] (2.0) and
/// [`DEFAULT_MAXIMUM_STABILITY`] (3.0) — C# `BarrelTwist.Recommend` with its default arguments.
///
/// The defaults are grounded in Litz/Berger practice and cross-checked against published minimum
/// twists. The theoretical stability threshold is 1.0, but it is not a usable recommendation.
pub fn recommend(
    ammunition: &Ammunition,
    atmosphere: Option<&Atmosphere>,
) -> Result<TwistRecommendation, Error> {
    recommend_with(
        ammunition,
        atmosphere,
        DEFAULT_MINIMUM_STABILITY,
        DEFAULT_OPTIMAL_STABILITY,
        DEFAULT_MAXIMUM_STABILITY,
    )
}

/// The slowest, optimal and fastest twists for the projectile, targeting the given minimum,
/// optimal and maximum gyroscopic stability factors (C# `BarrelTwist.Recommend`).
///
/// The targets must satisfy `minimum <= optimal <= maximum` ([`Error::InvalidArgument`]
/// otherwise); the requirements of [`recommended_twist`] apply to each of them.
pub fn recommend_with(
    ammunition: &Ammunition,
    atmosphere: Option<&Atmosphere>,
    minimum_stability: f64,
    optimal_stability: f64,
    maximum_stability: f64,
) -> Result<TwistRecommendation, Error> {
    // the negated form, as in C#, also rejects NaN
    let ordered = minimum_stability <= optimal_stability && optimal_stability <= maximum_stability;
    if !ordered {
        return Err(Error::InvalidArgument(
            "stability targets must satisfy minimum <= optimal <= maximum",
        ));
    }

    Ok(TwistRecommendation {
        minimum_twist: recommended_twist(ammunition, minimum_stability, atmosphere)?,
        minimum_stability,
        optimal_twist: recommended_twist(ammunition, optimal_stability, atmosphere)?,
        optimal_stability,
        maximum_twist: recommended_twist(ammunition, maximum_stability, atmosphere)?,
        maximum_stability,
    })
}

/// C# `VelocityFactor`: `(v_fps / 2800)^(1/3)`.
fn velocity_factor(ammunition: &Ammunition) -> f64 {
    (ammunition
        .muzzle_velocity
        .value_in(VelocityUnit::FeetPerSecond)
        / 2800.0)
        .powf(1.0 / 3.0)
}

/// C# `PressureTemperatureFactor`: 1 without an atmosphere.
fn pressure_temperature_factor(atmosphere: Option<&Atmosphere>) -> f64 {
    let Some(atmosphere) = atmosphere else {
        return 1.0;
    };
    let ft = atmosphere
        .temperature()
        .value_in(TemperatureUnit::Fahrenheit);
    let pt = atmosphere
        .pressure()
        .value_in(PressureUnit::InchesOfMercury);
    ((ft + 460.0) / (59.0 + 460.0)) * (29.92 / pt)
}

/// C# `ValidateBullet`: the bullet diameter and length, both required.
fn validate_bullet(ammunition: &Ammunition) -> Result<(Distance, Distance), Error> {
    match (ammunition.bullet_diameter, ammunition.bullet_length) {
        (Some(diameter), Some(length)) => Ok((diameter, length)),
        _ => Err(Error::InvalidArgument(
            "bullet diameter and length are required to compute gyroscopic stability",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gehtsoft_measurements::{PressureUnit, TemperatureUnit};

    #[test]
    fn standard_atmosphere_factor_is_one() {
        let icao_like = Atmosphere::new(
            DistanceUnit::Foot.new(0.0),
            PressureUnit::InchesOfMercury.new(29.92),
            TemperatureUnit::Fahrenheit.new(59.0),
            0.5,
        );
        assert!((pressure_temperature_factor(Some(&icao_like)) - 1.0).abs() < 1e-12);
        assert_eq!(pressure_temperature_factor(None), 1.0);
    }

    #[test]
    fn nan_targets_are_rejected() {
        let ammunition = Ammunition::new(
            WeightUnit::Grain.new(220.0),
            crate::BallisticCoefficient::new(0.325, crate::DragTableId::G7),
            VelocityUnit::FeetPerSecond.new(2600.0),
        );
        assert!(matches!(
            recommend_with(&ammunition, None, f64::NAN, 2.0, 3.0),
            Err(Error::InvalidArgument(_))
        ));
    }
}
