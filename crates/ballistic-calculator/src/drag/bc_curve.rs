//! A custom drag table from a BC-vs-Mach profile (C# `Calculations/DrgDragTableFactory.cs`,
//! `BcAtMach.cs`).

use gehtsoft_measurements::{DistanceUnit, WeightUnit};

use super::{BallisticCoefficient, DragTable, DragTableId, DragTablePoint, DrgDragTable};
use crate::Error;
use crate::data::AmmunitionLibraryEntry;

/// A ballistic coefficient valid at a Mach number: one knot of a BC curve (C# `BcAtMach`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BcAtMach {
    /// The Mach number.
    pub mach: f64,
    /// The ballistic coefficient (relative to the base table) at that Mach number.
    pub bc: f64,
}

impl BcAtMach {
    /// Creates a knot.
    pub const fn new(mach: f64, bc: f64) -> Self {
        BcAtMach { mach, bc }
    }
}

/// Piecewise-linear BC(M); flat beyond the end knots (C# `InterpolateBc`).
fn interpolate_bc(knots: &[BcAtMach], mach: f64) -> f64 {
    let last = knots[knots.len() - 1];
    if mach <= knots[0].mach {
        return knots[0].bc;
    }
    if mach >= last.mach {
        return last.bc;
    }
    for pair in knots.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if mach <= b.mach {
            let t = (mach - a.mach) / (b.mach - a.mach);
            return a.bc + t * (b.bc - a.bc);
        }
    }
    last.bc
}

impl DrgDragTable {
    /// Builds a custom table by scaling a standard curve with a BC-vs-Mach profile, e.g. the
    /// banded BCs a bullet maker publishes (C# `DrgDragTableFactory.Build`).
    ///
    /// The table holds the projectile's **physical** drag coefficient
    /// (`Cd_base / BC(M) · sectional density`), so the ammunition's weight and diameter are
    /// required, and its ballistic coefficient is replaced by the form factor 1 of `GC` — the
    /// pairing every `.drg` table needs. An empty source becomes `"bc curve"`.
    pub fn from_bc_curve(
        mut entry: AmmunitionLibraryEntry,
        base_table: DragTableId,
        bc_curve: &[BcAtMach],
    ) -> Result<Self, Error> {
        if base_table == DragTableId::GC {
            return Err(Error::InvalidArgument(
                "the base table must be a standard drag curve, not GC",
            ));
        }
        let mut knots = bc_curve.to_vec();
        knots.sort_by(|a, b| a.mach.total_cmp(&b.mach)); // stable, like OrderBy
        if knots.is_empty() {
            return Err(Error::InvalidArgument("at least one BC knot is required"));
        }
        if knots.iter().any(|k| k.bc <= 0.0) {
            return Err(Error::InvalidArgument(
                "the ballistic coefficient must be positive",
            ));
        }

        // the sectional density puts the curve on the physical scale a drg file uses
        let ammunition = &mut entry.ammunition;
        let weight_grains = ammunition.weight.value_in(WeightUnit::Grain);
        let diameter_inch = ammunition
            .bullet_diameter
            .map_or(0.0, |d| d.value_in(DistanceUnit::Inch));
        if weight_grains <= 0.0 {
            return Err(Error::InvalidArgument("the bullet weight must be positive"));
        }
        if diameter_inch <= 0.0 {
            return Err(Error::InvalidArgument(
                "the bullet diameter is required to scale the drag curve",
            ));
        }
        let sectional_density = weight_grains / 7000.0 / (diameter_inch * diameter_inch);

        let base = DragTable::standard(base_table)?;
        let points: Vec<DragTablePoint> = base
            .nodes()
            .iter()
            .map(|node| {
                let mach = node.mach();
                let bc = interpolate_bc(&knots, mach);
                DragTablePoint::new(mach, node.drag_coefficient() / bc * sectional_density)
            })
            .collect();

        // the table holds the projectile's own Cd, so it pairs with a form factor of one
        ammunition.ballistic_coefficient = BallisticCoefficient::form_factor(1.0, DragTableId::GC);
        if entry.source.as_deref().is_none_or(|s| s.trim().is_empty()) {
            entry.source = Some("bc curve".to_owned());
        }
        Ok(DrgDragTable {
            table: DragTable::build(DragTableId::GC, &points),
            ammunition: entry,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolation_is_piecewise_linear_and_flat_outside() {
        let knots = [BcAtMach::new(1.0, 0.2), BcAtMach::new(2.0, 0.4)];
        assert_eq!(interpolate_bc(&knots, 0.5), 0.2);
        assert_eq!(interpolate_bc(&knots, 1.5), 0.30000000000000004);
        assert_eq!(interpolate_bc(&knots, 3.0), 0.4);
    }
}
