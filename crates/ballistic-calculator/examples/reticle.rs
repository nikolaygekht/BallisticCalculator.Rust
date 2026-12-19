//! Reticles: draws the Mil-Dot reticle as SVG with the bullet drop compensator labels and a
//! target, reads a `.reticle` file of the C# application and draws it, builds a reticle of
//! every element kind in code, saves it as `.reticle` and draws it; dials a come-up on a custom
//! turret scale.
//!
//! `cargo run -p ballistic-calculator --example reticle [output folder]`
//!
//! The same sample exists in JavaScript (`examples/js/node/reticle.mjs`) and in C
//! (`examples/c/reticle.c`); all three print the same text and write the same files. Open the
//! `.svg` files in a browser.

use ballistic_calculator::reticle::data::{
    ReticleBulletDropCompensatorPoint, ReticleCircle, ReticleDefinition, ReticleElement,
    ReticleLine, ReticleLineStyle, ReticlePath, ReticlePathElement, ReticlePosition,
    ReticleRectangle, ReticleText, TextAnchor,
};
use ballistic_calculator::reticle::draw::{
    DEFAULT_VIEW_BOX_WIDTH, ReticleDrawController, SvgCanvas,
};
use ballistic_calculator::reticle::mil_dot_reticle;
use ballistic_calculator::{
    Ammunition, BallisticCoefficient, DragTableId, Rifle, ShotParameters, Sight,
    TrajectoryCalculator, TrajectoryPoint, TurretMark, TurretScale, ZeroingParameters, xml,
};
use gehtsoft_measurements::{Angle, AngularUnit, DistanceUnit, VelocityUnit, WeightUnit};

mod common;
use common::{data, fixed, output_dir};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// The trajectory the BDC labels and the targets are drawn for: .308 Win 175 gr, zero 100 yd,
/// a row every 5 yd (use 25 yd or less for the BDC) to 1000 yd.
fn trajectory() -> Result<Vec<TrajectoryPoint>> {
    let ammunition = Ammunition::new(
        WeightUnit::Grain.new(175.0),
        BallisticCoefficient::new(0.243, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
    );
    let rifle = Rifle::new(
        Sight::new(DistanceUnit::Inch.new(1.5)),
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    );
    let calculator = TrajectoryCalculator::default();
    let zero = calculator.calculate_zero_parameters(
        &ammunition,
        None,
        &rifle,
        &rifle.zero,
        None,
        &[],
        None,
        None,
    )?;
    let mut shot = ShotParameters::new(DistanceUnit::Yard.new(5.0), DistanceUnit::Yard.new(1000.0));
    shot.apply(&zero);
    Ok(calculator.calculate(&ammunition, &rifle, None, &shot, &[], None)?)
}

/// Draws a reticle as an SVG document 400 px wide: the reticle, the far BDC labels (in
/// yards, zero 100 yd, blue), and the targets (`(size in inches, distance in yards)`, red).
fn draw(
    reticle: &ReticleDefinition,
    title: &str,
    trajectory: &[TrajectoryPoint],
    targets: &[(f64, f64)],
) -> Result<String> {
    let mut canvas = SvgCanvas::with_view_box(title, "400px", "400px", DEFAULT_VIEW_BOX_WIDTH, 1.0);
    let mut controller = ReticleDrawController::new(reticle, &mut canvas);
    controller.draw_reticle()?;
    if !reticle.bullet_drop_compensator.is_empty() {
        controller.draw_bullet_drop_compensator(
            trajectory,
            DistanceUnit::Yard.new(100.0),
            false,
            DistanceUnit::Yard,
            "blue",
        )?;
    }
    for &(size, distance) in targets {
        // the outline 1/500 of the reticle wide (the JS and C APIs' default)
        controller.draw_target_with_line_width(
            trajectory,
            DistanceUnit::Inch.new(size),
            DistanceUnit::Yard.new(distance),
            Some(reticle.size.x / 500.0),
            "red",
        )?;
    }
    Ok(canvas.to_svg())
}

/// The BDC labels of an SVG document: the texts drawn in blue.
fn labels(svg: &str) -> String {
    svg.split("<text ")
        .skip(1)
        .filter(|element| element.contains("fill=\"blue\""))
        .filter_map(|element| element.split_once('>')?.1.split_once("</text>"))
        .map(|(text, _)| text)
        .collect::<Vec<_>>()
        .join(", ")
}

fn save(out: &std::path::Path, name: &str, text: &str) -> Result<()> {
    std::fs::write(out.join(name), text)?;
    Ok(())
}

fn moa(x: f64, y: f64) -> ReticlePosition {
    ReticlePosition::from_values(x, y, AngularUnit::MOA)
}

fn moa_angle(value: f64) -> Angle {
    AngularUnit::MOA.new(value)
}

/// A reticle with every kind of element, defined in code. Coordinates are angles, `x` to the
/// right and `y` up from the zero point.
fn sample_reticle() -> ReticleDefinition {
    let mut reticle = ReticleDefinition::new("Sample duplex", moa(40.0, 40.0));
    reticle.zero = Some(moa(20.0, 20.0)); // from the top-left corner: the center
    let mut element = |e: ReticleElement| reticle.elements.push(e);
    // thick posts and a thin cross
    for (start, end) in [
        ((-20.0, 0.0), (-5.0, 0.0)),
        ((20.0, 0.0), (5.0, 0.0)),
        ((0.0, -20.0), (0.0, -5.0)),
        ((0.0, 20.0), (0.0, 5.0)),
    ] {
        let mut post = ReticleLine::new(moa(start.0, start.1), moa(end.0, end.1));
        post.line_width = Some(moa_angle(1.0));
        element(ReticleElement::Line(post));
    }
    for (start, end) in [((-5.0, 0.0), (5.0, 0.0)), ((0.0, -5.0), (0.0, 5.0))] {
        let mut cross = ReticleLine::new(moa(start.0, start.1), moa(end.0, end.1));
        cross.line_width = Some(moa_angle(0.1));
        element(ReticleElement::Line(cross));
    }
    // a center dot and a dashed range circle
    let mut dot = ReticleCircle::new(moa(0.0, 0.0), moa_angle(0.25));
    dot.fill = Some(true);
    element(ReticleElement::Circle(dot));
    let mut ring = ReticleCircle::new(moa(0.0, 0.0), moa_angle(10.0));
    ring.line_width = Some(moa_angle(0.1));
    ring.color = Some("gray".into());
    ring.line_style = Some(ReticleLineStyle::Dashed);
    element(ReticleElement::Circle(ring));
    // a framed caption
    let mut frame = ReticleRectangle::new(moa(-19.0, 19.0), moa(12.0, 3.0));
    frame.line_width = Some(moa_angle(0.1));
    element(ReticleElement::Rectangle(frame));
    let mut caption = ReticleText::new(moa(-18.0, 16.5), moa_angle(2.0), "SAMPLE");
    caption.anchor = Some(TextAnchor::Left);
    caption.color = Some("navy".into());
    element(ReticleElement::Text(caption));
    // a red chevron closed by an arc
    let mut chevron = ReticlePath::new();
    chevron.color = Some("red".into());
    chevron.line_width = Some(moa_angle(0.2));
    chevron.elements = vec![
        ReticlePathElement::MoveTo {
            position: moa(-2.0, -9.0),
        },
        ReticlePathElement::LineTo {
            position: moa(0.0, -7.0),
        },
        ReticlePathElement::LineTo {
            position: moa(2.0, -9.0),
        },
        ReticlePathElement::Arc {
            position: moa(-2.0, -9.0),
            radius: moa_angle(2.5),
            clockwise: true,
            major_arc: false,
        },
    ];
    element(ReticleElement::Path(chevron));
    // bullet drop compensator points on the lower thin line
    for y in [-2.0, -3.5, -5.0] {
        reticle
            .bullet_drop_compensator
            .push(ReticleBulletDropCompensatorPoint::new(
                moa(0.0, y),
                moa_angle(2.0),
                moa_angle(1.2),
            ));
    }
    reticle
}

fn main() -> Result<()> {
    let out = output_dir();
    let trajectory = trajectory()?;

    // 1. the built-in Mil-Dot reticle with the far BDC and an 18 in target at 500 yd
    let mil_dot = mil_dot_reticle();
    let svg = draw(&mil_dot, "Mil-Dot", &trajectory, &[(18.0, 500.0)])?;
    save(&out, "mildot.svg", &svg)?;
    println!(
        "{}: {} elements, {} BDC points",
        mil_dot.name,
        mil_dot.elements.len(),
        mil_dot.bullet_drop_compensator.len()
    );
    println!(
        "  mildot.svg: {} bytes, BDC labels (yd): {}",
        svg.len(),
        labels(&svg)
    );

    // 2. a .reticle file of the C# application
    let bdc = xml::read_reticle(&std::fs::read_to_string(data("bdc.reticle"))?)?;
    println!(
        "{}: {} x {}, {} elements, {} BDC points",
        bdc.name,
        bdc.size.x,
        bdc.size.y,
        bdc.elements.len(),
        bdc.bullet_drop_compensator.len()
    );
    let svg = draw(
        &bdc,
        &bdc.name,
        &trajectory,
        &[(10.0, 300.0), (10.0, 600.0)],
    )?;
    save(&out, "bdc.svg", &svg)?;
    println!(
        "  bdc.svg: {} bytes, BDC labels (yd): {}",
        svg.len(),
        labels(&svg)
    );

    // 3. a reticle defined in code, saved as .reticle, read back and drawn
    let sample = sample_reticle();
    let text = xml::write_reticle(&sample);
    save(&out, "sample.reticle", &text)?;
    let back = xml::read_reticle(&text)?;
    println!(
        "{}: {} elements, {} BDC points",
        back.name,
        back.elements.len(),
        back.bullet_drop_compensator.len()
    );
    println!(
        "  sample.reticle: {} bytes, written again: {}",
        text.len(),
        if xml::write_reticle(&back) == text {
            "identical"
        } else {
            "DIFFERENT"
        }
    );
    let svg = draw(&back, &back.name, &trajectory, &[])?;
    save(&out, "sample.svg", &svg)?;
    println!(
        "  sample.svg: {} bytes, BDC labels (yd): {}",
        svg.len(),
        labels(&svg)
    );

    // 4. a custom turret scale (a reticle keeps it as its vertical_scale): the turret setting
    //    for the 500 yd come-up, and back from the setting to its adjustment
    let scale = TurretScale::new(
        Some("Range drum".into()),
        Some("1".into()), // zeroed (at 100 yd) on "1"
        [("1", 0.0), ("2", 0.8), ("3", 2.2), ("4", 3.9), ("5", 5.9)]
            .into_iter()
            .map(|(name, angle)| TurretMark::new(name, AngularUnit::MRad.new(angle)))
            .collect(),
    );
    let click = Some(AngularUnit::MRad.new(0.1));
    // the row at 500 yd (a row every 5 yd from the muzzle); the come-up is the drop
    // adjustment with the sign inverted
    let come_up = -trajectory[100].drop_adjustment.value_in(AngularUnit::MRad);
    let setting = scale.to_setting(AngularUnit::MRad.new(come_up), click)?;
    println!(
        "Range drum: 500 yd needs {} mrad: mark {} {:+} clicks = {} mrad, {} mrad off",
        fixed(come_up, 2),
        setting.mark.name,
        setting.clicks,
        fixed(setting.adjustment.value_in(AngularUnit::MRad), 2),
        fixed(setting.remainder.value_in(AngularUnit::MRad), 3)
    );
    let back = scale.to_adjustment_by_name(&setting.mark.name, setting.clicks, click)?;
    println!(
        "  mark {} {:+} clicks: {} mrad",
        setting.mark.name,
        setting.clicks,
        fixed(back.value_in(AngularUnit::MRad), 2)
    );
    Ok(())
}
