//! The Mil-Dot reticle (C# `MilDotReticle`).

use gehtsoft_measurements::AngularUnit;

use super::data::{
    ReticleBulletDropCompensatorPoint, ReticleCircle, ReticleDefinition, ReticleElement,
    ReticleLine, ReticlePosition,
};

const BLACK: &str = "black";
const TITLE: &str = "Mil-Dot Reticle";

fn mrad(x: f64, y: f64) -> ReticlePosition {
    ReticlePosition::from_values(x, y, AngularUnit::MRad)
}

fn line(start: ReticlePosition, end: ReticlePosition, width: f64) -> ReticleElement {
    ReticleLine {
        line_width: Some(AngularUnit::MRad.new(width)),
        color: Some(BLACK.to_owned()),
        ..ReticleLine::new(start, end)
    }
    .into()
}

fn dot(center: ReticlePosition) -> ReticleElement {
    ReticleCircle {
        fill: Some(true),
        line_width: Some(AngularUnit::MRad.new(0.01)),
        color: Some(BLACK.to_owned()),
        ..ReticleCircle::new(center, AngularUnit::MRad.new(0.1))
    }
    .into()
}

/// The Mil-Dot reticle (the C# `MilDotReticle` constructor): 12×12 mrad with the zero in the
/// center, an outer circle of 6 mrad, thin crosshairs to ±5 mrad with thick posts to ±6 mrad,
/// and dots every mrad from −4 to +4 on both axes.
///
/// BDC points are at every dot of the vertical axis, **below and above** the center
/// (−1…−4 mrad, then +1…+4 mrad), each with the label 1 mrad to the right and 0.3 mrad high.
/// This deliberately fixes the C# 1.1.13 defect (C# `CLAUDE/DEFECTS.md` #1), which declares only
/// the points below the center, so a near-range BDC (where the bullet rises above the line of
/// sight before a long zero) labels nothing above the crosshair. The elements are the same as
/// in C#, in the same order.
pub fn mil_dot_reticle() -> ReticleDefinition {
    let mut reticle = ReticleDefinition::new(TITLE, mrad(12.0, 12.0));
    reticle.zero = Some(mrad(6.0, 6.0));

    let elements = &mut reticle.elements;
    elements.push(
        ReticleCircle {
            line_width: Some(AngularUnit::MRad.new(0.01)),
            color: Some(BLACK.to_owned()),
            ..ReticleCircle::new(mrad(0.0, 0.0), AngularUnit::MRad.new(6.0))
        }
        .into(),
    );
    elements.push(line(mrad(-5.0, 0.0), mrad(5.0, 0.0), 0.01));
    elements.push(line(mrad(0.0, -5.0), mrad(0.0, 5.0), 0.01));

    elements.push(line(mrad(-5.0, 0.0), mrad(-6.0, 0.0), 0.2));
    elements.push(line(mrad(5.0, 0.0), mrad(6.0, 0.0), 0.2));
    elements.push(line(mrad(0.0, -5.0), mrad(0.0, -6.0), 0.2));
    elements.push(line(mrad(0.0, 5.0), mrad(0.0, 6.0), 0.2));

    for i in (-4..=4).filter(|i| *i != 0) {
        let i = f64::from(i);
        elements.push(dot(mrad(i, 0.0)));
        elements.push(dot(mrad(0.0, i)));
    }

    // C#: -1 … -4 only (defect #1); the upper points +1 … +4 are the fix
    for i in (-4..=-1).rev().chain(1..=4) {
        reticle
            .bullet_drop_compensator
            .push(ReticleBulletDropCompensatorPoint::new(
                mrad(0.0, f64::from(i)),
                AngularUnit::MRad.new(1.0),
                AngularUnit::MRad.new(0.3),
            ));
    }
    reticle
}
