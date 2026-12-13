//! Converts a ballistic coefficient from one standard drag table to another (C#
//! `Tools/BallisticCoefficientConverter.cs`).
//!
//! The conversion is table-driven and velocity-aware: the same projectile experiences the same
//! physical drag regardless of the reference used, so at a given Mach number
//! `BC_target = BC_source · Cd_target(M) / Cd_source(M)`, where the Cd values come from the two
//! standard drag curves. Because the G1 and G7 curves have different shapes across Mach, a single
//! converted number is only exact at the reference velocity it was computed for; pass the
//! velocity (or Mach) representative of the intended range band.
//!
//! Accuracy against manufacturer-published G1/G7 pairs is within about 1 percent at supersonic
//! velocities (Mach 1.8 to 2.5, where the G1/G7 drag ratio is near 2.0), and degrades toward the
//! transonic region (near Mach 1.3, roughly 9 percent low) where the two reference curves diverge
//! in shape. Use a supersonic reference velocity for the best result.
//!
//! ```
//! use ballistic_calculator::tools::ballistic_coefficient_converter;
//! use ballistic_calculator::{BallisticCoefficient, DragTableId};
//! use gehtsoft_measurements::VelocityUnit;
//!
//! let g7 = BallisticCoefficient::new(0.325, DragTableId::G7);
//! let g1 = ballistic_coefficient_converter::convert_at_velocity(
//!     g7,
//!     DragTableId::G1,
//!     VelocityUnit::FeetPerSecond.new(2500.0),
//!     None,
//! )
//! .unwrap();
//! assert_eq!(g1.table, DragTableId::G1);
//! assert!((g1.value - 0.650).abs() < 0.650 * 0.025);
//! ```

use gehtsoft_measurements::{Velocity, VelocityUnit};

use crate::Error;
use crate::atmosphere::Atmosphere;
use crate::drag::{BallisticCoefficient, BallisticCoefficientValueType, DragTable, DragTableId};

/// The drag coefficient of a standard table at `mach`, by the node nearest to it (C#
/// `DragTable.Get(id).Find(mach).CalculateDrag(mach)`).
fn standard_drag(id: DragTableId, mach: f64) -> Result<f64, Error> {
    let table = DragTable::standard(id)?;
    Ok(table.nodes()[table.find(mach)].calculate_drag(mach))
}

/// Converts a ballistic coefficient to another drag table at the specified reference Mach number
/// (C# `Convert(BallisticCoefficient, DragTableId, double)`).
///
/// `source` must be a coefficient (not a form factor) and must not refer to the custom `GC`
/// table; `target_table` must not be `GC`; `reference_mach` must be greater than 0. Otherwise
/// [`Error::InvalidArgument`]. A source already in `target_table` is returned unchanged.
pub fn convert(
    source: BallisticCoefficient,
    target_table: DragTableId,
    reference_mach: f64,
) -> Result<BallisticCoefficient, Error> {
    if source.value_type != BallisticCoefficientValueType::Coefficient {
        return Err(Error::InvalidArgument(
            "only a coefficient (not a form factor) can be converted between tables",
        ));
    }
    if source.table == DragTableId::GC || target_table == DragTableId::GC {
        return Err(Error::InvalidArgument(
            "conversion requires standard drag tables on both sides; the custom GC table has no fixed curve",
        ));
    }
    if reference_mach <= 0.0 {
        return Err(Error::InvalidArgument(
            "the reference Mach number must be greater than zero",
        ));
    }

    if source.table == target_table {
        return Ok(source);
    }

    let cd_source = standard_drag(source.table, reference_mach)?;
    let cd_target = standard_drag(target_table, reference_mach)?;

    let value = source.value * cd_target / cd_source;
    Ok(BallisticCoefficient::new(value, target_table))
}

/// Converts a ballistic coefficient to another drag table at the specified reference velocity
/// (C# `Convert(BallisticCoefficient, DragTableId, Measurement<VelocityUnit>, Atmosphere)`).
///
/// The Mach number is the velocity over the speed of sound of `atmosphere`; `None` means the
/// default atmosphere ([`Atmosphere::default`], like C# `new Atmosphere()`). The velocity must be
/// greater than 0 ([`Error::InvalidArgument`]); the other requirements are those of [`convert`].
pub fn convert_at_velocity(
    source: BallisticCoefficient,
    target_table: DragTableId,
    reference_velocity: Velocity,
    atmosphere: Option<&Atmosphere>,
) -> Result<BallisticCoefficient, Error> {
    // C# checks the raw value, in whatever unit the velocity is
    if reference_velocity.value() <= 0.0 {
        return Err(Error::InvalidArgument(
            "the reference velocity must be greater than zero",
        ));
    }

    let default_atmosphere;
    let atmosphere = match atmosphere {
        Some(atmosphere) => atmosphere,
        None => {
            default_atmosphere = Atmosphere::default();
            &default_atmosphere
        }
    };
    let mach = reference_velocity.value_in(VelocityUnit::MetersPerSecond)
        / atmosphere
            .sound_velocity()
            .value_in(VelocityUnit::MetersPerSecond);
    convert(source, target_table, mach)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_drag_rejects_gc() {
        assert_eq!(
            standard_drag(DragTableId::GC, 2.0),
            Err(Error::CustomDragTableRequired)
        );
    }

    #[test]
    fn g1_to_g7_and_back_is_exact() {
        let g1 = BallisticCoefficient::new(0.5, DragTableId::G1);
        let g7 = convert(g1, DragTableId::G7, 2.5).unwrap();
        assert!(g7.value < g1.value);
        let back = convert(g7, DragTableId::G1, 2.5).unwrap();
        assert!((back.value - g1.value).abs() < 1e-12);
    }
}
