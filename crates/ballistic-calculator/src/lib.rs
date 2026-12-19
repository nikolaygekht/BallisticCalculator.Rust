//! 3DOF (point-mass) exterior ballistics: a Rust port of the C# `BallisticCalculator` library
//! (1.1.14).
//!
//! ```
//! use ballistic_calculator::*;
//! use gehtsoft_measurements::*;
//!
//! let ammunition = Ammunition::with_dimensions(
//!     WeightUnit::Grain.new(220.0),
//!     BallisticCoefficient::new(0.325, DragTableId::G7),
//!     VelocityUnit::FeetPerSecond.new(2600.0),
//!     DistanceUnit::Inch.new(0.308),
//!     DistanceUnit::Inch.new(1.630),
//! );
//! let rifle = Rifle::with_rifling(
//!     Sight::new(DistanceUnit::Inch.new(1.5)),
//!     ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
//!     Rifling::new(DistanceUnit::Inch.new(7.0), TwistDirection::Right),
//! );
//! let atmosphere = Atmosphere::default();
//! let calculator = TrajectoryCalculator::default();
//!
//! let mut shot = ShotParameters::new(DistanceUnit::Yard.new(100.0), DistanceUnit::Yard.new(1000.0));
//! let zero = calculator
//!     .calculate_zero_parameters(&ammunition, Some(&atmosphere), &rifle, &rifle.zero, None, &[], None, None)
//!     .unwrap();
//! shot.apply(&zero);
//!
//! let wind = [Wind::new(VelocityUnit::MilesPerHour.new(10.0), AngularUnit::Degree.new(90.0))];
//! let trajectory = calculator
//!     .calculate(&ammunition, &rifle, Some(&atmosphere), &shot, &wind, None)
//!     .unwrap();
//! assert_eq!(trajectory.len(), 11);
//! assert!(trajectory[10].drop.value_in(DistanceUnit::Inch) < -300.0);
//! ```
//!
//! Status: phases 1–6 — drag tables, atmosphere, the data model, the trajectory calculation and
//! zeroing, the tools ([`tools`]), the files: JSON (serde, camelCase), ammunition and reticle
//! XML ([`xml`]), `.drg` read and write ([`DrgDragTable`]), the caliber and ammunition type
//! dictionaries ([`dictionary`]), and the reticles ([`reticle`]: the model, the Mil-Dot
//! reticle, the draw controller with the bullet drop compensator and target overlays, the SVG
//! renderer). See `CLAUDE/PLAN0.md`.

#![forbid(unsafe_code)]

mod atmosphere;
mod calculator;
mod data;
pub mod dictionary;
pub mod drag;
mod error;
pub mod reticle;
mod shot;
pub mod time;
pub mod tools;
mod turret;
pub mod xml;

pub use atmosphere::{Atmosphere, STANDARD_DENSITY};
pub use calculator::{IntegrationMethod, MAXIMUM_DROP, MINIMUM_VELOCITY, TrajectoryCalculator};
pub use data::{
    Ammunition, AmmunitionLibraryEntry, Rifle, Rifling, Sight, TwistDirection, Wind,
    ZeroingParameters,
};
pub use drag::{
    BallisticCoefficient, BallisticCoefficientValueType, BcAtMach, DragTable, DragTableId,
    DragTableNode, DragTablePoint, DrgDragTable,
};
pub use error::Error;
pub use shot::{ShotParameters, TrajectoryPoint, ZeroCalculatedParameters};
pub use turret::{TurretMark, TurretScale, TurretSetting};
