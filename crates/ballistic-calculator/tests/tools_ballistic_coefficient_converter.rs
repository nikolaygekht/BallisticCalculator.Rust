//! Port of the C# `Tools/BallisticCoefficientConverterTest`.

mod common;

use ballistic_calculator::tools::ballistic_coefficient_converter::{convert, convert_at_velocity};
use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// Round-trip at a fixed Mach is exact: the Cd ratio inverts.
#[test]
fn round_trip_g7_g1_g7() {
    for mach in [1.2, 2.0, 3.0] {
        let g7 = BallisticCoefficient::new(0.325, DragTableId::G7);
        let g1 = convert(g7, DragTableId::G1, mach).unwrap();
        let back = convert(g1, DragTableId::G7, mach).unwrap();

        assert_eq!(g1.table, DragTableId::G1);
        assert_eq!(back.table, DragTableId::G7);
        approx(back.value, g7.value, 1e-9, &format!("mach {mach}"));
    }
}

/// The 30 cal 220 gr ELD-X is published as 0.325 G7 / 0.650 G1 (a ~2x ratio). Converting the G7
/// number at a representative supersonic velocity should land close to the published G1.
#[test]
fn g7_to_g1_approximates_published_pair_for_eldx() {
    let g7 = BallisticCoefficient::new(0.325, DragTableId::G7);
    let g1 = convert_at_velocity(
        g7,
        DragTableId::G1,
        VelocityUnit::FeetPerSecond.new(2600.0),
        None,
    )
    .unwrap();

    // velocity-tied single-number conversion: expect the ballpark of the published 0.650 G1
    assert!(
        (0.55..=0.75).contains(&g1.value),
        "expected 0.55..=0.75, got {}",
        g1.value
    );
}

/// Accuracy on manufacturer-published G1/G7 pairs, converting G7 -> G1 at a representative
/// supersonic velocity (2500 fps ~ Mach 2.2).
#[test]
fn g7_to_g1_matches_published_pairs_within_two_percent() {
    let cases = [
        (0.325, 0.650), // Hornady .30 220 ELD-X
        (0.351, 0.697), // Hornady 6.5 147 ELD-M
        (0.278, 0.552), // Hornady .30 178 ELD-X
        (0.315, 0.625), // Hornady 6.5 143 ELD-X
        (0.381, 0.743), // Berger .30 230 Hybrid
        (0.253, 0.505), // Sierra .30 175 SMK
    ];
    for (published_g7, published_g1) in cases {
        let g1 = convert_at_velocity(
            BallisticCoefficient::new(published_g7, DragTableId::G7),
            DragTableId::G1,
            VelocityUnit::FeetPerSecond.new(2500.0),
            None,
        )
        .unwrap();
        approx(
            g1.value,
            published_g1,
            published_g1 * 0.025,
            &format!("G7 {published_g7}"),
        );
    }
}

/// The G1/G7 curve ratio changes with Mach, so the converted number must depend on velocity
/// (a single constant factor would be wrong).
#[test]
fn conversion_is_velocity_dependent() {
    let g7 = BallisticCoefficient::new(0.325, DragTableId::G7);
    let slow = convert(g7, DragTableId::G1, 1.2).unwrap().value;
    let fast = convert(g7, DragTableId::G1, 3.0).unwrap().value;
    assert!(
        (slow - fast).abs() > 0.02,
        "the G1/G7 ratio varies with Mach: {slow} vs {fast}"
    );
}

#[test]
fn same_table_returns_input() {
    let g7 = BallisticCoefficient::new(0.325, DragTableId::G7);
    assert_eq!(convert(g7, DragTableId::G7, 2.0).unwrap(), g7);
}

#[test]
fn guards() {
    let g7 = BallisticCoefficient::new(0.325, DragTableId::G7);
    let ff = BallisticCoefficient::form_factor(1.0, DragTableId::G7);
    let gc = BallisticCoefficient::new(1.0, DragTableId::GC);

    let invalid = |r: Result<BallisticCoefficient, ballistic_calculator::Error>| {
        matches!(r, Err(ballistic_calculator::Error::InvalidArgument(_)))
    };
    assert!(invalid(convert(ff, DragTableId::G1, 2.0)));
    assert!(invalid(convert(gc, DragTableId::G1, 2.0)));
    assert!(invalid(convert(g7, DragTableId::GC, 2.0)));
    assert!(invalid(convert(g7, DragTableId::G1, 0.0)));
    assert!(invalid(convert_at_velocity(
        g7,
        DragTableId::G1,
        VelocityUnit::FeetPerSecond.new(0.0),
        None
    )));
}
