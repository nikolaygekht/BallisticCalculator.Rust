//! Reticles (the C# `BallisticCalculator.Reticle` namespace): the reticle model ([`data`]), the
//! Mil-Dot reticle ([`mil_dot_reticle`]), and drawing ([`draw`]: the draw controller with the
//! bullet drop compensator and target overlays, and the SVG renderer). `.reticle` files:
//! [`crate::xml::read_reticle`], [`crate::xml::write_reticle`].

pub mod data;
pub mod draw;
mod mildot;

pub use mildot::mil_dot_reticle;
