//! A custom drag table from downrange velocity measurements, i.e. Doppler radar data (C#
//! `Tools/RadarDragTableFactory.cs`).
//!
//! At each interval the retardation is recovered from the velocity decay and converted to a drag
//! coefficient against Mach, inverting the engine's own drag law so the resulting table
//! reproduces the measured velocities. The result is a [`DrgDragTable`] in the same form as a
//! loaded `.drg` file (a `GC` table with a form factor of 1 plus the bullet weight and diameter),
//! valid over the Mach range the data spans.
//!
//! The data is assumed to be flat fire in still air, so the whole speed change is drag. Provide
//! the atmosphere the data was taken in; finer, cleaner spacing yields a better curve.

use gehtsoft_measurements::{Distance, DistanceUnit, Velocity, VelocityUnit, Weight, WeightUnit};

use crate::Error;
use crate::atmosphere::Atmosphere;
use crate::calculator::PIR;
use crate::data::{Ammunition, AmmunitionLibraryEntry};
use crate::drag::{BallisticCoefficient, DragTable, DragTableId, DragTablePoint, DrgDragTable};

/// A single downrange velocity measurement (typical Doppler radar output): a velocity at a
/// distance (C# `RadarReading`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadarReading {
    /// The distance from the muzzle at which the velocity was measured.
    pub distance: Distance,
    /// The measured velocity at that distance.
    pub velocity: Velocity,
}

impl RadarReading {
    /// A radar reading from a distance and the velocity measured there.
    pub const fn new(distance: Distance, velocity: Velocity) -> Self {
        RadarReading { distance, velocity }
    }
}

/// Creates a custom drag table from radar readings and the bullet's weight and diameter (C#
/// `RadarDragTableFactory.Create`).
///
/// Readings are sorted by distance; the velocity must strictly decrease with distance. At least
/// three readings are required.
///
/// - `atmosphere`: the atmosphere the data was measured in; `None` is the sea-level default
///   atmosphere.
/// - `name`: the name of the resulting ammunition entry (default `"radar"`).
/// - `bullet_length`: not used by the drag curve, but required for the spin drift and the
///   aerodynamic jump, and stored in the `.drg` file.
/// - `source`: the description of the data origin; when it is empty, the entry is marked as
///   `"radar data"`.
///
/// The muzzle velocity of the entry's ammunition is the velocity of the nearest reading.
///
/// Errors ([`Error::InvalidArgument`]): the weight or the diameter is not positive (C#
/// `ArgumentOutOfRangeException`), fewer than three readings, readings at the same distance, or
/// a velocity that does not strictly decrease with distance (C# `ArgumentException`).
pub fn create(
    readings: &[RadarReading],
    bullet_weight: Weight,
    bullet_diameter: Distance,
    atmosphere: Option<&Atmosphere>,
    name: Option<&str>,
    bullet_length: Option<Distance>,
    source: Option<&str>,
) -> Result<DrgDragTable, Error> {
    let weight_grains = bullet_weight.value_in(WeightUnit::Grain);
    let diameter_inch = bullet_diameter.value_in(DistanceUnit::Inch);
    if weight_grains <= 0.0 {
        return Err(Error::InvalidArgument("the bullet weight must be positive"));
    }
    if diameter_inch <= 0.0 {
        return Err(Error::InvalidArgument(
            "the bullet diameter must be positive",
        ));
    }

    let default_atmosphere;
    let atmosphere = match atmosphere {
        Some(a) => a,
        None => {
            default_atmosphere = Atmosphere::default();
            &default_atmosphere
        }
    };

    let mut sorted = readings.to_vec();
    // stable, like OrderBy
    sorted.sort_by(|a, b| {
        a.distance
            .value_in(DistanceUnit::Meter)
            .total_cmp(&b.distance.value_in(DistanceUnit::Meter))
    });
    if sorted.len() < 3 {
        return Err(Error::InvalidArgument(
            "at least three radar readings are required",
        ));
    }

    // density ratio and speed of sound are taken at the shot altitude and held constant over the
    // (flat, short) measured span, matching how the engine evaluates them along a level path
    let (density_factor, sound) = atmosphere.at_altitude(atmosphere.altitude());
    let sound_fps = sound.value_in(VelocityUnit::FeetPerSecond);

    // sectional density is the ballistic coefficient the engine derives from a form factor of 1;
    // the drag law is retardation = PIR * (1/SD) * densityFactor * Cd * v^2, so
    // Cd = R * SD / (PIR * df * v^2)
    let sectional_density = weight_grains / 7000.0 / (diameter_inch * diameter_inch);

    let mut points = Vec::with_capacity(sorted.len() - 1);
    for i in 0..sorted.len() - 1 {
        let x1 = sorted[i].distance.value_in(DistanceUnit::Foot);
        let x2 = sorted[i + 1].distance.value_in(DistanceUnit::Foot);
        let v1 = sorted[i].velocity.value_in(VelocityUnit::FeetPerSecond);
        let v2 = sorted[i + 1].velocity.value_in(VelocityUnit::FeetPerSecond);

        if x2 <= x1 {
            return Err(Error::InvalidArgument(
                "radar readings must be at distinct, increasing distances",
            ));
        }
        if v2 >= v1 {
            return Err(Error::InvalidArgument(
                "velocity must strictly decrease with distance (flat fire, still air)",
            ));
        }

        let v_mid = 0.5 * (v1 + v2);
        let retardation = -v_mid * (v2 - v1) / (x2 - x1); // ft/s^2, positive
        let mach = v_mid / sound_fps;
        let cd = retardation * sectional_density / (PIR * density_factor * v_mid * v_mid);
        points.push(DragTablePoint::new(mach, cd));
    }

    // ascending Mach for the interpolating table (readings are sorted by increasing distance,
    // hence decreasing Mach)
    points.reverse();

    let source = match source {
        Some(s) if !s.trim().is_empty() => s.trim().to_owned(),
        _ => "radar data".to_owned(),
    };
    let entry = AmmunitionLibraryEntry {
        name: name.unwrap_or("radar").to_owned(),
        source: Some(source),
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
        ammunition: Ammunition {
            bullet_diameter: Some(bullet_diameter),
            bullet_length,
            ..Ammunition::new(
                bullet_weight,
                BallisticCoefficient::form_factor(1.0, DragTableId::GC),
                sorted[0].velocity,
            )
        },
    };

    // C# uses the internal constructor, which skips the point checks; they hold here anyway
    // (strictly decreasing velocity gives strictly ascending Mach after the reversal)
    Ok(DrgDragTable {
        table: DragTable::custom(&points)?,
        ammunition: entry,
    })
}
