//! The crate error type.

/// Errors reported by the engine. Ports the C# exceptions (`ArgumentException`,
/// `TrajectoryCannotBeCalculatedException`, …); the library never panics on bad input.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The text is not a ballistic coefficient such as `"0.325G7"` or `"F1GC"`.
    #[error("`{0}` is not a valid ballistic coefficient")]
    InvalidBallisticCoefficient(String),

    /// The text is not the name of a drag table (`G1`, …, `RA4`, `GC`).
    #[error("`{0}` is not a drag table identifier")]
    UnknownDragTable(String),

    /// A standard table was requested for `GC`, which has none: a custom table must be passed
    /// directly (C# `DragTable.Get(GC)` throws `ArgumentException`).
    #[error("the custom (GC) drag table has no standard data; pass the table directly")]
    CustomDragTableRequired,

    /// The points of a custom drag table are unusable.
    #[error("invalid drag table: {0}")]
    InvalidDragTable(&'static str),
}
