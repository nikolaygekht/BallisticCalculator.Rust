//! Port of the C# `SightAdjustmentTest`: the dialed sight settings of `ShotParameters` — the
//! zeroing adjustments (`zero_drop_adjustment` / `zero_windage_adjustment`) accumulated with the
//! per-shot clicks (`shot_drop_adjustment` / `shot_windage_adjustment`) into the initial barrel
//! orientation.
//!
//! Not ported: `Apply_Null_Throws` (`apply` takes a reference, it cannot be null).

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// Rifling + bullet dimensions so spin drift is active (needed for the "positive windage
/// correction cancels the right drift" test).
fn config() -> (Ammunition, Rifle, Atmosphere) {
    let ammo = Ammunition::with_dimensions(
        WeightUnit::Grain.new(168.0),
        BallisticCoefficient::new(0.223, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2700.0),
        DistanceUnit::Inch.new(0.308),
        DistanceUnit::Inch.new(1.210),
    );
    let rifle = Rifle::with_rifling(
        Sight {
            sight_height: DistanceUnit::Inch.new(1.5),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        },
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
        Rifling::new(DistanceUnit::Inch.new(11.0), TwistDirection::Right),
    );
    (ammo, rifle, Atmosphere::default())
}

fn base_shot(zero_drop: Angle) -> ShotParameters {
    let mut shot = ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(800.0));
    shot.zero_drop_adjustment = zero_drop;
    shot
}

fn point_at(trajectory: &[TrajectoryPoint], yards: f64) -> &TrajectoryPoint {
    trajectory
        .iter()
        .find(|p| (p.distance.value_in(DistanceUnit::Yard) - yards).abs() < 0.5)
        .unwrap_or_else(|| panic!("no row at {yards}yd"))
}

fn run(
    cal: &TrajectoryCalculator,
    ammo: &Ammunition,
    rifle: &Rifle,
    atmo: &Atmosphere,
    shot: &ShotParameters,
) -> Vec<TrajectoryPoint> {
    cal.calculate(ammo, rifle, Some(atmo), shot, &[], None)
        .unwrap()
}

fn zero_drop(
    cal: &TrajectoryCalculator,
    ammo: &Ammunition,
    rifle: &Rifle,
    atmo: &Atmosphere,
) -> Angle {
    zero(cal, ammo, atmo, rifle, None).zero_drop_adjustment
}

/// A pure windage tilt preserves vz/vx exactly per step, so the resulting windage adjustment
/// equals the dialed angle at every range (positive = left).
#[test]
fn shot_windage_adjustment_produces_equal_angular_windage() {
    let (ammo, rifle, atmo) = config();
    let cal = TrajectoryCalculator::default();
    let zero = zero_drop(&cal, &ammo, &rifle, &atmo);

    let mut shot = base_shot(zero);
    shot.shot_windage_adjustment = Some(AngularUnit::MOA.new(5.0));

    let baseline = run(&cal, &ammo, &rifle, &atmo, &base_shot(zero));
    let adjusted = run(&cal, &ammo, &rifle, &atmo, &shot);

    for yards in [100.0, 400.0, 800.0] {
        let delta = point_at(&adjusted, yards)
            .windage_adjustment
            .value_in(AngularUnit::MOA)
            - point_at(&baseline, yards)
                .windage_adjustment
                .value_in(AngularUnit::MOA);
        // positive (left) and equal to the dialed 5 MOA at all ranges
        approx(delta, 5.0, 0.01, &format!("@{yards}yd"));
    }
}

/// A right-twist bullet drifts right (negative windage adjustment); dialing the
/// equal-and-opposite positive correction returns the windage to ~0 at the range it was read
/// at.
#[test]
fn positive_windage_correction_cancels_right_drift() {
    let (ammo, rifle, atmo) = config();
    let cal = TrajectoryCalculator::default();
    let zero = zero_drop(&cal, &ammo, &rifle, &atmo);

    let baseline = run(&cal, &ammo, &rifle, &atmo, &base_shot(zero));
    let drift_moa = point_at(&baseline, 600.0)
        .windage_adjustment
        .value_in(AngularUnit::MOA);
    assert!(
        drift_moa < 0.0,
        "a right twist drifts right => negative windage ({drift_moa})"
    );

    let mut corrected = base_shot(zero);
    corrected.shot_windage_adjustment = Some(AngularUnit::MOA.new(-drift_moa));
    let result = run(&cal, &ammo, &rifle, &atmo, &corrected);

    approx(
        point_at(&result, 600.0)
            .windage_adjustment
            .value_in(AngularUnit::MOA),
        0.0,
        0.05,
        "windage @600yd",
    );
}

/// A positive per-shot elevation click raises the point of impact by ~the dialed angle.
#[test]
fn shot_drop_adjustment_raises_impact() {
    let (ammo, rifle, atmo) = config();
    let cal = TrajectoryCalculator::default();
    let zero = zero_drop(&cal, &ammo, &rifle, &atmo);

    let mut shot = base_shot(zero);
    shot.shot_drop_adjustment = Some(AngularUnit::MOA.new(5.0));

    let baseline = run(&cal, &ammo, &rifle, &atmo, &base_shot(zero));
    let adjusted = run(&cal, &ammo, &rifle, &atmo, &shot);

    let delta = point_at(&adjusted, 500.0)
        .drop_adjustment
        .value_in(AngularUnit::MOA)
        - point_at(&baseline, 500.0)
            .drop_adjustment
            .value_in(AngularUnit::MOA);
    approx(delta, 5.0, 0.15, "@500yd");
}

/// Windage accumulation: splitting the total across the zeroing and per-shot fields, or
/// putting it all in either one, yields identical trajectories.
#[test]
fn windage_adjustments_accumulate_identically() {
    let (ammo, rifle, atmo) = config();
    let cal = TrajectoryCalculator::default();
    let zero = zero_drop(&cal, &ammo, &rifle, &atmo);

    let shot = |zero_w: Option<f64>, shot_w: Option<f64>| {
        let mut s = base_shot(zero);
        if let Some(w) = zero_w {
            s.zero_windage_adjustment = Some(AngularUnit::MOA.new(w));
        }
        if let Some(w) = shot_w {
            s.shot_windage_adjustment = Some(AngularUnit::MOA.new(w));
        }
        s
    };

    let split = run(&cal, &ammo, &rifle, &atmo, &shot(Some(2.0), Some(3.0)));
    let all_zero = run(&cal, &ammo, &rifle, &atmo, &shot(Some(5.0), None));
    let all_shot = run(&cal, &ammo, &rifle, &atmo, &shot(None, Some(5.0)));

    assert_eq!(split.len(), all_zero.len());
    assert_eq!(split.len(), all_shot.len());
    for i in 0..split.len() {
        assert_eq!(split[i].windage, all_zero[i].windage, "@{i}");
        assert_eq!(split[i].windage, all_shot[i].windage, "@{i}");
    }
}

/// Drop accumulation: folding the per-shot elevation into `zero_drop_adjustment` gives the same
/// trajectory as keeping it in `shot_drop_adjustment`.
#[test]
fn drop_adjustments_accumulate_identically() {
    let (ammo, rifle, atmo) = config();
    let cal = TrajectoryCalculator::default();
    let zero = zero_drop(&cal, &ammo, &rifle, &atmo);
    let extra = AngularUnit::MOA.new(4.0);

    let mut split = base_shot(zero);
    split.shot_drop_adjustment = Some(extra);

    let combined = base_shot(zero + extra);

    let a = run(&cal, &ammo, &rifle, &atmo, &split);
    let b = run(&cal, &ammo, &rifle, &atmo, &combined);

    assert_eq!(a.len(), b.len());
    for i in 0..a.len() {
        assert_eq!(a[i].drop, b[i].drop, "@{i}");
    }
}

/// `apply` copies both calculated zeroing adjustments onto the shot.
#[test]
fn apply_copies_both_adjustments() {
    let mut shot = ShotParameters::new(Measurement::zero(), Measurement::zero());
    let zero = ZeroCalculatedParameters {
        zero_drop_adjustment: AngularUnit::MOA.new(6.5),
        zero_windage_adjustment: Some(AngularUnit::MOA.new(-1.25)),
    };

    shot.apply(&zero);

    assert_eq!(shot.zero_drop_adjustment, zero.zero_drop_adjustment);
    assert_eq!(shot.zero_windage_adjustment, zero.zero_windage_adjustment);
}

/// A `None` windage on the calculated parameters clears the shot's windage adjustment.
#[test]
fn apply_null_windage_clears_windage() {
    let mut shot = ShotParameters::new(Measurement::zero(), Measurement::zero());
    shot.zero_windage_adjustment = Some(AngularUnit::MOA.new(3.0));
    let zero = ZeroCalculatedParameters {
        zero_drop_adjustment: AngularUnit::MOA.new(5.0),
        zero_windage_adjustment: None,
    };

    shot.apply(&zero);

    assert_eq!(shot.zero_drop_adjustment, zero.zero_drop_adjustment);
    assert!(shot.zero_windage_adjustment.is_none());
}

/// A shot with applied adjustments produces the same trajectory as setting the fields
/// directly.
#[test]
fn apply_matches_direct_field_assignment() {
    let (ammo, rifle, atmo) = config();
    let cal = TrajectoryCalculator::default();
    let drop = zero_drop(&cal, &ammo, &rifle, &atmo);
    let wind = AngularUnit::MOA.new(2.0);

    let mut applied = base_shot(Measurement::zero());
    applied.apply(&ZeroCalculatedParameters {
        zero_drop_adjustment: drop,
        zero_windage_adjustment: Some(wind),
    });

    let mut direct = base_shot(drop);
    direct.zero_windage_adjustment = Some(wind);

    let a = run(&cal, &ammo, &rifle, &atmo, &applied);
    let b = run(&cal, &ammo, &rifle, &atmo, &direct);

    assert_eq!(a.len(), b.len());
    for i in 0..a.len() {
        assert_eq!(a[i].drop, b[i].drop, "@{i}");
        assert_eq!(a[i].windage, b[i].windage, "@{i}");
    }
}

/// Absence of the optional fields is a bit-identical no-op vs supplying explicit zeros.
#[test]
fn null_adjustments_match_explicit_zeros() {
    let (ammo, rifle, atmo) = config();
    let cal = TrajectoryCalculator::default();
    let zero = zero_drop(&cal, &ammo, &rifle, &atmo);

    let with_nulls = base_shot(zero);
    let mut with_zeros = base_shot(zero);
    with_zeros.zero_windage_adjustment = Some(Measurement::zero());
    with_zeros.shot_windage_adjustment = Some(Measurement::zero());
    with_zeros.shot_drop_adjustment = Some(Measurement::zero());

    let a = run(&cal, &ammo, &rifle, &atmo, &with_nulls);
    let b = run(&cal, &ammo, &rifle, &atmo, &with_zeros);

    assert_eq!(a.len(), b.len());
    for i in 0..a.len() {
        assert_eq!(a[i].drop, b[i].drop, "@{i}");
        assert_eq!(a[i].windage, b[i].windage, "@{i}");
    }
}
