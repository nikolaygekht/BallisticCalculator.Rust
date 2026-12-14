//! The reticle model (C# `BallisticCalculator.Reticle.Data`).
//!
//! A [`ReticleDefinition`] holds [`ReticleElement`]s (line, circle, rectangle, text, path) and
//! [`ReticleBulletDropCompensatorPoint`]s, all positioned with [`ReticlePosition`]s in angular
//! units relative to the zero point. The C# collection classes are plain `Vec`s; C# `Clone()`
//! is [`Clone`]. Equality follows the C# `Equals` (measurements compare in the base unit with
//! the C# tolerance), except that [`ReticleText`] also compares the anchor. `Display` is the
//! C# `ToString()` format of the elements (`Line(s=(1mil:2mil),…)`).

mod definition;
mod element;
mod path;
mod position;
mod style;

pub use definition::{ReticleBulletDropCompensatorPoint, ReticleDefinition};
pub use element::{ReticleCircle, ReticleElement, ReticleLine, ReticleRectangle, ReticleText};
pub use path::{ReticlePath, ReticlePathElement};
pub use position::ReticlePosition;
pub use style::{ReticleLineStyle, TextAnchor};
