//! The canvas abstraction (C# `IReticleCanvas` and `IReticleCanvasPath`).

use crate::Error;
use crate::reticle::data::{ReticleLineStyle, TextAnchor};

/// A surface a reticle is drawn on (C# `IReticleCanvas`).
///
/// Coordinates are in the canvas' own units (e.g. the view box of an SVG canvas), `y` grows
/// downwards. Colors are passed through to the canvas as given (e.g. `"black"`, `"#ff0000"`).
///
/// Differences from C#:
/// - there are no default arguments: the C# default `style = ReticleLineStyle.Solid` is
///   [`ReticleLineStyle::Solid`] (or `ReticleLineStyle::default()`), and the C# `Text`
///   overload without an anchor is [`text`](Self::text) with [`TextAnchor::Left`];
/// - the path type is the associated type [`Path`](Self::Path), so a path created by another
///   canvas cannot be passed to [`path`](Self::path) (the C# `ArgumentException` "Path is not
///   created by SvgCanvas.CreatePath" becomes a compile-time error).
pub trait ReticleCanvas {
    /// The path type of this canvas, created by [`create_path`](Self::create_path).
    type Path: ReticleCanvasPath;

    /// The minimum `y` coordinate (the top edge; C# `Top`).
    fn top(&self) -> f32;
    /// The minimum `x` coordinate (the left edge; C# `Left`).
    fn left(&self) -> f32;
    /// The maximum `y` coordinate (the bottom edge; C# `Bottom`).
    fn bottom(&self) -> f32;
    /// The maximum `x` coordinate (the right edge; C# `Right`).
    fn right(&self) -> f32;
    /// The width of the canvas (C# `Width`).
    fn width(&self) -> f32;
    /// The height of the canvas (C# `Height`).
    fn height(&self) -> f32;

    /// Removes everything drawn on the canvas (C# `Clear`).
    fn clear(&mut self);

    /// Draws a circle centered at (`x`, `y`) with the stroke `width`; `fill` fills it with
    /// `color` (C# `Circle`).
    #[allow(clippy::too_many_arguments)]
    fn circle(
        &mut self,
        x: f32,
        y: f32,
        radius: f32,
        width: f32,
        fill: bool,
        color: &str,
        style: ReticleLineStyle,
    );

    /// Draws a line from (`x1`, `y1`) to (`x2`, `y2`) with the stroke `width` (C# `Line`).
    #[allow(clippy::too_many_arguments)]
    fn line(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        width: f32,
        color: &str,
        style: ReticleLineStyle,
    );

    /// Draws a rectangle with the corners (`x1`, `y1`) and (`x2`, `y2`) and the stroke `width`;
    /// `fill` fills it with `color` (C# `Rectangle`).
    #[allow(clippy::too_many_arguments)]
    fn rectangle(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        width: f32,
        fill: bool,
        color: &str,
        style: ReticleLineStyle,
    );

    /// Draws `text` of the given `height` at (`x`, `y`), the position being where `anchor`
    /// says (C# `Text`; the C# overload without an anchor uses [`TextAnchor::Left`]).
    fn text(&mut self, x: f32, y: f32, height: f32, text: &str, color: &str, anchor: TextAnchor);

    /// Creates an empty path to be filled with segments and drawn by [`path`](Self::path)
    /// (C# `CreatePath`).
    fn create_path(&mut self) -> Self::Path;

    /// Draws a path created by [`create_path`](Self::create_path) with the stroke `width`;
    /// `fill` fills it with `color` instead of stroking it (C# `Path`).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidArgument`] when `fill` is set and the path is not
    /// [closed](ReticleCanvasPath::close) (C# `ArgumentException`).
    fn path(
        &mut self,
        path: &Self::Path,
        width: f32,
        fill: bool,
        color: &str,
        style: ReticleLineStyle,
    ) -> Result<(), Error>;
}

/// A path on a reticle canvas (C# `IReticleCanvasPath`), created by
/// [`ReticleCanvas::create_path`].
///
/// The C# interface is `IDisposable`; in Rust dropping the path releases whatever it holds.
pub trait ReticleCanvasPath {
    /// Starts a new sub-path at (`x`, `y`) (C# `MoveTo`).
    fn move_to(&mut self, x: f32, y: f32);

    /// Adds a straight segment to (`x`, `y`) (C# `LineTo`).
    fn line_to(&mut self, x: f32, y: f32);

    /// Adds a circular arc of radius `r` to (`x`, `y`); `large_arc` chooses the arc longer than
    /// a half circle, `clockwise` the direction (C# `Arc`, `largeArc`, `clockwiseDirection`).
    fn arc(&mut self, r: f32, x: f32, y: f32, large_arc: bool, clockwise: bool);

    /// Closes the path back to its first point (C# `Close`). Only a closed path can be filled.
    fn close(&mut self);
}
