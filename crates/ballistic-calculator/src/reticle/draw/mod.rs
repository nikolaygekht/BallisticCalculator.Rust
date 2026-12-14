//! Drawing reticles (C# `BallisticCalculator.Reticle.Draw`): the canvas abstraction
//! ([`ReticleCanvas`], [`ReticleCanvasPath`]), the coordinate translator
//! ([`CoordinateTranslator`]), the draw controller ([`ReticleDrawController`]) and the SVG
//! renderer ([`SvgCanvas`]).

mod canvas;
mod controller;
mod svg;
mod translator;

pub use canvas::{ReticleCanvas, ReticleCanvasPath};
pub use controller::{ReticleDrawController, bullet_drop_compensator_labels};
pub use svg::{DEFAULT_VIEW_BOX_WIDTH, SVG_NAMESPACE, SvgCanvas, SvgPath};
pub use translator::CoordinateTranslator;
