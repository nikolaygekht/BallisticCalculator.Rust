//! Port of the C# `AmmunitionTest`: the ballistic coefficient of an ammunition given as a
//! coefficient or as a form factor.

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// C# `new Ammunition() { BallisticCoefficient, Weight, BulletDiameter }`.
fn ammunition(bc: BallisticCoefficient, weight_gr: f64, diameter_in: f64) -> Ammunition {
    Ammunition {
        weight: WeightUnit::Grain.new(weight_gr),
        ballistic_coefficient: bc,
        muzzle_velocity: Measurement::zero(),
        bullet_diameter: Some(DistanceUnit::Inch.new(diameter_in)),
        bullet_length: None,
    }
}

#[test]
fn get_ballistic_coefficient_for_ballistic_coefficient() {
    let ammo = ammunition(
        BallisticCoefficient::new(0.234, DragTableId::G1),
        55.0,
        0.224,
    );
    approx(
        ammo.ballistic_coefficient_value().unwrap(),
        0.234,
        5e-4,
        "bc",
    );
}

#[test]
fn get_ballistic_coefficient_for_form_factor() {
    for (weight, diameter, form_factor, bc) in
        [(40.0, 0.204, 1.184, 0.116), (155.0, 0.308, 0.981, 0.238)]
    {
        let ammo = ammunition(
            BallisticCoefficient::with_type(
                form_factor,
                DragTableId::G1,
                BallisticCoefficientValueType::FormFactor,
            ),
            weight,
            diameter,
        );
        approx(
            ammo.ballistic_coefficient_value().unwrap(),
            bc,
            5e-4,
            &format!("{weight}gr {diameter}in FF {form_factor}"),
        );
    }
}
