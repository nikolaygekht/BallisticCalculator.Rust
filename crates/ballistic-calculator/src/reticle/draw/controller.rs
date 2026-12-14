//! The draw controller (C# `ReticleDrawController`).

use gehtsoft_measurements::{Angle, Distance, DistanceUnit, Measurement, dotnet};

use super::canvas::{ReticleCanvas, ReticleCanvasPath};
use super::translator::CoordinateTranslator;
use crate::reticle::data::{
    ReticleBulletDropCompensatorPoint, ReticleDefinition, ReticleElement, ReticleLineStyle,
    ReticlePath, ReticlePathElement, ReticlePosition, ReticleRectangle, ReticleText, TextAnchor,
};
use crate::{Error, TrajectoryPoint};

/// The color of an element that has none (C# `BLACK`).
const BLACK: &str = "black";

/// Draws a reticle, its bullet drop compensator labels and targets on a canvas (C#
/// `ReticleDrawController`).
///
/// The reticle is mapped onto the whole canvas: its `size` onto the canvas
/// [`width`](ReticleCanvas::width) × [`height`](ReticleCanvas::height), its zero point onto the
/// corresponding canvas point (see [`CoordinateTranslator`]). The arithmetic is in `f32`, as in
/// C#.
///
/// ```
/// use ballistic_calculator::reticle::draw::{ReticleDrawController, SvgCanvas};
/// use ballistic_calculator::reticle::mil_dot_reticle;
///
/// let reticle = mil_dot_reticle();
/// let mut canvas = SvgCanvas::new("Mil-Dot", "5in", "5in");
/// ReticleDrawController::new(&reticle, &mut canvas).draw_reticle().unwrap();
/// let svg = canvas.to_svg();
/// assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
/// assert_eq!(svg.matches("<circle ").count(), 17);
/// ```
///
/// Differences from C#:
/// - a reticle without a zero point (`zero == None`) is drawn with the zero in its center (C#
///   throws a `NullReferenceException`);
/// - a [`ReticleText`] without a color is drawn `"black"`, like every other element (C# passes
///   `null` to the canvas, which the C# SVG canvas writes as an empty `fill`; an SVG renderer
///   draws both black);
/// - the near bullet drop compensator labels points (C# never labels anything, see
///   [`bullet_drop_compensator_labels`]);
/// - drawing returns a `Result`, as [`ReticleCanvas::path`] can fail.
pub struct ReticleDrawController<'a, C: ReticleCanvas> {
    reticle: &'a ReticleDefinition,
    canvas: &'a mut C,
    translator: CoordinateTranslator,
}

impl<'a, C: ReticleCanvas> ReticleDrawController<'a, C> {
    /// A controller drawing `reticle` on `canvas` (C# constructor).
    pub fn new(reticle: &'a ReticleDefinition, canvas: &'a mut C) -> Self {
        let zero = reticle
            .zero
            .unwrap_or_else(|| ReticlePosition::new(reticle.size.x / 2.0, reticle.size.y / 2.0));
        let translator = CoordinateTranslator::from_angular(
            reticle.size.x,
            reticle.size.y,
            zero.x,
            zero.y,
            canvas.width(),
            canvas.height(),
        );
        ReticleDrawController {
            reticle,
            canvas,
            translator,
        }
    }

    /// The reticle being drawn.
    pub fn reticle(&self) -> &ReticleDefinition {
        self.reticle
    }

    /// The canvas being drawn on.
    pub fn canvas(&mut self) -> &mut C {
        self.canvas
    }

    /// The translator from the reticle coordinates to the canvas coordinates.
    pub fn translator(&self) -> &CoordinateTranslator {
        &self.translator
    }

    /// Draws one element (C# `DrawElement`); usable for additional drawings in the reticle's
    /// coordinates.
    ///
    /// An element without a color is black, without a line style solid, without a fill not
    /// filled, and without a line width `1` canvas unit wide.
    ///
    /// # Errors
    ///
    /// The error of [`ReticleCanvas::path`] for a path.
    pub fn draw_element(&mut self, element: &ReticleElement) -> Result<(), Error> {
        let t = &self.translator;
        match element {
            ReticleElement::Line(line) => {
                let (x0, y0) = t.transform_angular(line.start.x, line.start.y);
                let (x1, y1) = t.transform_angular(line.end.x, line.end.y);
                self.canvas.line(
                    x0,
                    y0,
                    x1,
                    y1,
                    t.transform_length_angular(line.line_width),
                    color(&line.color),
                    style(line.line_style),
                );
            }
            ReticleElement::Circle(circle) => {
                let (x0, y0) = t.transform_angular(circle.center.x, circle.center.y);
                self.canvas.circle(
                    x0,
                    y0,
                    t.transform_length_angular(Some(circle.radius)),
                    t.transform_length_angular(circle.line_width),
                    circle.fill.unwrap_or(false),
                    color(&circle.color),
                    style(circle.line_style),
                );
            }
            ReticleElement::Rectangle(rectangle) => {
                let (x0, y0) = t.transform_angular(rectangle.top_left.x, rectangle.top_left.y);
                let x1 = t.transform_length_angular(Some(rectangle.size.x));
                let y1 = t.transform_length_angular(Some(rectangle.size.y));
                self.canvas.rectangle(
                    x0,
                    y0,
                    x0 + x1,
                    y0 + y1,
                    t.transform_length_angular(rectangle.line_width),
                    rectangle.fill.unwrap_or(false),
                    color(&rectangle.color),
                    style(rectangle.line_style),
                );
            }
            ReticleElement::Text(text) => {
                let (x0, y0) = t.transform_angular(text.position.x, text.position.y);
                let h = t.transform_length_angular(Some(text.text_height));
                self.canvas.text(
                    x0,
                    y0,
                    h,
                    &text.text,
                    color(&text.color),
                    text.anchor.unwrap_or(TextAnchor::Left),
                );
            }
            ReticleElement::Path(path) => self.draw_path(path)?,
        }
        Ok(())
    }

    /// C# `DrawPath`.
    fn draw_path(&mut self, path: &ReticlePath) -> Result<(), Error> {
        let t = &self.translator;
        let mut canvas_path = self.canvas.create_path();
        for element in &path.elements {
            match element {
                ReticlePathElement::MoveTo { position } => {
                    let (x, y) = t.transform_angular(position.x, position.y);
                    canvas_path.move_to(x, y);
                }
                ReticlePathElement::LineTo { position } => {
                    let (x, y) = t.transform_angular(position.x, position.y);
                    canvas_path.line_to(x, y);
                }
                ReticlePathElement::Arc {
                    position,
                    radius,
                    clockwise,
                    major_arc,
                } => {
                    let (x, y) = t.transform_angular(position.x, position.y);
                    canvas_path.arc(
                        t.transform_length_angular(Some(*radius)),
                        x,
                        y,
                        *major_arc,
                        *clockwise,
                    );
                }
            }
        }
        let fill = path.fill.unwrap_or(false);
        if fill {
            canvas_path.close();
        }
        self.canvas.path(
            &canvas_path,
            t.transform_length_angular(path.line_width),
            fill,
            color(&path.color),
            style(path.line_style),
        )
    }

    /// Draws the reticle: every element in order (C# `DrawReticle`).
    ///
    /// # Errors
    ///
    /// The error of [`ReticleCanvas::path`] for a path; the elements before it are drawn.
    pub fn draw_reticle(&mut self) -> Result<(), Error> {
        for element in &self.reticle.elements {
            self.draw_element(element)?;
        }
        Ok(())
    }

    /// Labels the bullet drop compensator points of the reticle with the distances at which the
    /// trajectory crosses them (C# `DrawBulletDropCompensator`); call it after drawing the
    /// reticle. The labels are [`bullet_drop_compensator_labels`].
    ///
    /// A label shows the distance of the first trajectory row after the crossing, so the step
    /// of the trajectory should be 25 yards or less for a usable precision.
    ///
    /// # Errors
    ///
    /// None in practice (the labels are texts); the signature matches the other draw methods.
    pub fn draw_bullet_drop_compensator(
        &mut self,
        trajectory: &[TrajectoryPoint],
        zero: Distance,
        close_bdc: bool,
        units: DistanceUnit,
        color: &str,
    ) -> Result<(), Error> {
        for label in
            bullet_drop_compensator_labels(self.reticle, trajectory, zero, close_bdc, units, color)
        {
            self.draw_element(&ReticleElement::Text(label))?;
        }
        Ok(())
    }

    /// Draws a square target, `target_size` wide, at `target_distance` where the trajectory
    /// hits (C# `DrawTarget`): centered on the `drop_adjustment` and the negated
    /// `windage_adjustment` of the last trajectory row not past `target_distance`, in `color`,
    /// not filled. Nothing is drawn when no row lies past `target_distance` (C#
    /// `FindByDistance`). The C# documentation says to draw the target before the reticle.
    ///
    /// The windage is negated and the drop is not: the reticle's X grows to the right while
    /// [`TrajectoryPoint::windage_adjustment`] is positive to the left, whereas the reticle's Y
    /// and the drop adjustment both take up as positive.
    ///
    /// # Errors
    ///
    /// None in practice (the target is a rectangle); the signature matches the other draw
    /// methods.
    pub fn draw_target(
        &mut self,
        trajectory: &[TrajectoryPoint],
        target_size: Distance,
        target_distance: Distance,
        color: &str,
    ) -> Result<(), Error> {
        self.draw_target_with_line_width(trajectory, target_size, target_distance, None, color)
    }

    /// [`draw_target`](Self::draw_target) with the width of the target's outline (not in C#).
    ///
    /// C# draws the target without a line width, which the translator turns into one canvas
    /// unit — on an SVG canvas (10000 units wide by default) an outline too thin to see at a
    /// usual image size. `None` is that C# behaviour.
    ///
    /// # Errors
    ///
    /// None in practice, as [`draw_target`](Self::draw_target).
    pub fn draw_target_with_line_width(
        &mut self,
        trajectory: &[TrajectoryPoint],
        target_size: Distance,
        target_distance: Distance,
        line_width: Option<Angle>,
        color: &str,
    ) -> Result<(), Error> {
        let angular_target_size = Angle::atan(target_size / target_distance);
        if let Some(trajectory_point) = find_by_distance(trajectory, target_distance) {
            let center_y = trajectory_point.drop_adjustment;
            let center_x = -trajectory_point.windage_adjustment;
            let x0 = center_x - angular_target_size / 2.0;
            let y0 = center_y + angular_target_size / 2.0;

            self.draw_element(&ReticleElement::Rectangle(ReticleRectangle {
                top_left: ReticlePosition::new(x0, y0),
                size: ReticlePosition::new(angular_target_size, angular_target_size),
                fill: Some(false),
                line_width,
                color: Some(color.to_owned()),
                line_style: None,
            }))?;
        }
        Ok(())
    }
}

/// The bullet drop compensator labels of a reticle for a trajectory (C# `CalculateBdc`,
/// private there), drawn by
/// [`ReticleDrawController::draw_bullet_drop_compensator`].
///
/// The trajectory rows are walked in order. With `close_bdc == false` (a far BDC) only the
/// rows at and past `zero` are considered, with `close_bdc == true` (a near BDC) only the
/// rows before it. For every pair of consecutive considered rows (in far mode the last row
/// before `zero` starts the first pair), each BDC point whose height lies between the
/// two rows' `drop_adjustment` (inclusive) gets a label: the distance of the later row in
/// `units`, rounded half to even and written as .NET writes the number (`"195"`), placed
/// `text_offset` to the right of the point and centered on it vertically, `text_height`
/// high, in `color`. The labels come in the order of the rows, then of the BDC points.
///
/// Difference from C# (a deliberate fix): C# starts a pair only after a row has been
/// remembered, and remembers a row only past that check, so in near mode — and in far mode
/// when the trajectory starts at or past `zero` — it never labels anything. Here the first
/// considered row is remembered and starts the first pair — except a row at distance 0 (the
/// muzzle row): its `drop_adjustment` is `0` by convention (the angle is not defined at
/// distance 0), and a pair starting there would cross every BDC point between `0` and the
/// next row's steeply negative adjustment. So in near mode the first pair starts at the first
/// step.
pub fn bullet_drop_compensator_labels(
    reticle: &ReticleDefinition,
    trajectory: &[TrajectoryPoint],
    zero: Distance,
    close_bdc: bool,
    units: DistanceUnit,
    color: &str,
) -> Vec<ReticleText> {
    let mut labels = Vec::new();
    let mut previous_point: Option<&TrajectoryPoint> = None;
    for point in trajectory {
        if !close_bdc && point.distance < zero {
            previous_point = Some(point);
            continue;
        }
        if close_bdc && point.distance >= zero {
            break;
        }
        let Some(previous) = previous_point else {
            // C# `continue`s here without remembering the point (see above); a row at
            // distance 0 (the muzzle) does not start a pair: its adjustment is 0 by convention
            if point.distance.value() != 0.0 {
                previous_point = Some(point);
            }
            continue;
        };

        for bdc_point in reticle
            .bullet_drop_compensator
            .iter()
            .filter(|bdc_point| bdc_point_reached(previous, point, bdc_point))
        {
            let x = bdc_point.position.x + bdc_point.text_offset;
            let y = bdc_point.position.y - bdc_point.text_height / 2.0;
            labels.push(ReticleText {
                position: ReticlePosition::new(x, y),
                text_height: bdc_point.text_height,
                text: dotnet::to_string(point.distance.value_in(units).round_ties_even()),
                anchor: None,
                color: Some(color.to_owned()),
            });
        }
        previous_point = Some(point);
    }
    labels
}

/// C# `element.Color ?? BLACK`.
fn color(color: &Option<String>) -> &str {
    color.as_deref().unwrap_or(BLACK)
}

/// C# `element.LineStyle ?? ReticleLineStyle.Solid`.
fn style(style: Option<ReticleLineStyle>) -> ReticleLineStyle {
    style.unwrap_or(ReticleLineStyle::Solid)
}

/// C# `BdcPointReached`: the BDC point's height lies between the two rows' drop adjustments.
fn bdc_point_reached(
    previous_point: &TrajectoryPoint,
    point: &TrajectoryPoint,
    bdc_point: &ReticleBulletDropCompensatorPoint,
) -> bool {
    let y = bdc_point.position.y;
    (previous_point.drop_adjustment >= y && point.drop_adjustment <= y)
        || (previous_point.drop_adjustment <= y && point.drop_adjustment >= y)
}

/// C# `FindByDistance`: the row before the first row past `distance`; `None` when no row is
/// past it.
fn find_by_distance(
    trajectory: &[TrajectoryPoint],
    distance: Measurement<DistanceUnit>,
) -> Option<&TrajectoryPoint> {
    let mut previous = None;
    for point in trajectory {
        if point.distance > distance {
            return previous;
        }
        previous = Some(point);
    }
    None
}
