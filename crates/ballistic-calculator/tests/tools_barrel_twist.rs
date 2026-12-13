//! Port of the C# `Tools/BarrelTwistTest`.

mod common;

use ballistic_calculator::tools::barrel_twist;
use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// 30 cal 220 gr ELD-X, 2600 fps, 1:7" — the engine's Miller Sg for this is ~2.78.
fn eldx() -> Ammunition {
    Ammunition::with_dimensions(
        WeightUnit::Grain.new(220.0),
        BallisticCoefficient::new(0.325, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
        DistanceUnit::Inch.new(0.308),
        DistanceUnit::Inch.new(1.630),
    )
}

#[test]
fn stability_matches_engine_miller_for_eldx() {
    let sg = barrel_twist::stability(&eldx(), DistanceUnit::Inch.new(7.0), None).unwrap();
    approx(sg, 2.78, 0.02, "matches the engine / PLAN0 value");
}

#[test]
fn recommended_twist_is_inverse_of_stability() {
    let ammo = eldx();
    // known point: Sg 2.78 -> ~1:7"
    approx(
        barrel_twist::recommended_twist(&ammo, 2.78, None)
            .unwrap()
            .value_in(DistanceUnit::Inch),
        7.0,
        0.05,
        "Sg 2.78",
    );

    // round-trip across a range of targets, at standard and non-standard atmosphere
    let hot = Atmosphere::new(
        DistanceUnit::Foot.new(0.0),
        PressureUnit::InchesOfMercury.new(29.92),
        TemperatureUnit::Fahrenheit.new(100.0),
        0.5,
    );
    for atmo in [None, Some(&hot)] {
        for sg in [1.2, 1.5, 2.0, 2.5] {
            let twist = barrel_twist::recommended_twist(&ammo, sg, atmo).unwrap();
            approx(
                barrel_twist::stability(&ammo, twist, atmo).unwrap(),
                sg,
                1e-9,
                &format!("round-trip Sg={sg}"),
            );
        }
    }
}

/// The Sg=1.5 twist should reproduce manufacturers' published minimum twists (Litz/Berger design
/// to Sg 1.5). Grounds the default minimum-stability choice in real data.
#[test]
fn recommended_twist_at_1_5_matches_published_minimum() {
    let cases = [
        (180.0, 0.284, 1.517, 2900.0, 9.0), // Berger 7mm 180 VLD — published min 1:9"
        (185.0, 0.308, 1.495, 2650.0, 10.0), // Berger .30 185 Juggernaut — published min 1:10"
    ];
    for (gr, dia, len, mv, published_min_twist) in cases {
        let ammo = Ammunition::with_dimensions(
            WeightUnit::Grain.new(gr),
            BallisticCoefficient::new(0.3, DragTableId::G7),
            VelocityUnit::FeetPerSecond.new(mv),
            DistanceUnit::Inch.new(dia),
            DistanceUnit::Inch.new(len),
        );
        approx(
            barrel_twist::recommended_twist(&ammo, 1.5, None)
                .unwrap()
                .value_in(DistanceUnit::Inch),
            published_min_twist,
            0.4,
            "Sg 1.5 reproduces the published minimum twist",
        );
    }
}

#[test]
fn recommend_orders_twists_and_hits_targets() {
    let ammo = eldx();
    let r = barrel_twist::recommend(&ammo, None).unwrap(); // grounded defaults 1.5 / 2.0 / 3.0
    assert_eq!(r.minimum_stability, 1.5);
    assert_eq!(r.optimal_stability, 2.0);
    assert_eq!(r.maximum_stability, 3.0);

    // higher stability needs a faster twist => shorter step: min (slowest) > optimal > max (fastest)
    assert!(
        r.minimum_twist.value_in(DistanceUnit::Inch) > r.optimal_twist.value_in(DistanceUnit::Inch)
    );
    assert!(
        r.optimal_twist.value_in(DistanceUnit::Inch) > r.maximum_twist.value_in(DistanceUnit::Inch)
    );

    // each recommended twist actually reaches its stability target
    approx(
        barrel_twist::stability(&ammo, r.minimum_twist, None).unwrap(),
        r.minimum_stability,
        1e-9,
        "minimum",
    );
    approx(
        barrel_twist::stability(&ammo, r.optimal_twist, None).unwrap(),
        r.optimal_stability,
        1e-9,
        "optimal",
    );
    approx(
        barrel_twist::stability(&ammo, r.maximum_twist, None).unwrap(),
        r.maximum_stability,
        1e-9,
        "maximum",
    );
}

#[test]
fn guards() {
    let no_dims = Ammunition::new(
        WeightUnit::Grain.new(220.0),
        BallisticCoefficient::new(0.325, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2600.0),
    );

    assert!(matches!(
        barrel_twist::stability(&no_dims, DistanceUnit::Inch.new(7.0), None),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
    assert!(matches!(
        barrel_twist::recommended_twist(&no_dims, 1.5, None),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
    assert!(matches!(
        barrel_twist::recommended_twist(&eldx(), 0.0, None),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
    assert!(matches!(
        barrel_twist::recommend_with(&eldx(), None, 2.0, 1.5, 1.0),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
}
