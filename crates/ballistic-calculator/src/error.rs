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

    /// A `.drg` file cannot be read (C# `ArgumentException` / `FormatException` from
    /// `DrgDragTable.Open`).
    #[error("invalid drg file: {0}")]
    InvalidDrgFile(String),

    /// An argument is unusable (C# `ArgumentException`), e.g. a form factor without the bullet
    /// diameter, or a non-positive output step.
    #[error("invalid argument: {0}")]
    InvalidArgument(&'static str),

    /// The ballistic coefficient is not a positive finite number (C#
    /// `ArgumentOutOfRangeException` from `Calculate`).
    #[error("the ballistic coefficient must be a positive finite number")]
    UnusableBallisticCoefficient,

    /// The parameters cannot be integrated: a step does not move the projectile downrange, or
    /// its velocity is no longer finite (C# `TrajectoryCannotBeCalculatedException`).
    #[error("{0}")]
    TrajectoryCannotBeCalculated(&'static str),

    /// The rifle cannot be zeroed at the zero distance (C#
    /// `ZeroRangeCantBeReachedException`).
    #[error("{0}")]
    ZeroRangeCannotBeReached(&'static str),

    /// The input is valid but has no answer, e.g. a trajectory that never enters or never leaves
    /// the point-blank corridor (C# `InvalidOperationException`).
    #[error("{0}")]
    NoSolution(&'static str),

    /// An ammunition or reticle file is not well-formed XML, or not an ammunition library
    /// entry in the BXml or the legacy form / not a BXml reticle (a missing or unreadable
    /// attribute, an unknown element kind, another root element). The text says what is wrong
    /// (C# `XmlException`, `InvalidOperationException`, `ArgumentException`, … from
    /// `BallisticXmlDeserializer`). The message starts with "invalid XML: ".
    #[error("invalid XML: {0}")]
    InvalidXml(String),

    /// A data text (the `;`-separated caliber list) has an invalid line. The text is the C#
    /// message, with the 1-based line number, e.g. `Can't parse bullet diameter 'x' (line 3)`
    /// (C# `ArgumentException` from `AmmunitionCaliberFactory.ReadStream`).
    #[error("invalid data: {0}")]
    InvalidData(String),

    /// A turret scale has no mark with the name asked for (C# `ArgumentException` from
    /// `TurretScale.ToAdjustment`).
    #[error("the scale has no mark '{0}'")]
    UnknownTurretMark(String),

    /// A turret scale cannot answer: it has no marks, or its zero mark is not one of its marks
    /// (C# `InvalidOperationException` from `TurretScale`).
    #[error("invalid turret scale: {0}")]
    InvalidTurretScale(String),
}
