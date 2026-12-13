//! 3DOF (point-mass) exterior ballistics: a Rust port of the C# `BallisticCalculator` library
//! (1.1.13).
//!
//! Status: phase 1 — the drag tables, the ballistic coefficient and the atmosphere. The engine
//! is ported in the phases of `CLAUDE/PLAN0.md`.

#![forbid(unsafe_code)]

mod atmosphere;
pub mod drag;
mod error;
pub mod time;

pub use atmosphere::{Atmosphere, STANDARD_DENSITY};
pub use drag::{
    BallisticCoefficient, BallisticCoefficientValueType, DragTable, DragTableId, DragTableNode,
    DragTablePoint,
};
pub use error::Error;
