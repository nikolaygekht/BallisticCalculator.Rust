//! Port of the C# `HitProbabilityTest` (`Tools/HitProbabilityTest.cs`).
//!
//! The seeded runs use the port's own generator (not `System.Random`), so the simulated shots
//! differ from C#; every C# test checks a property (dead center, consistency, monotonicity,
//! the geometric formula, reproducibility), which holds for any generator.

mod common;

use ballistic_calculator::tools::hit_probability::{
    self, HitProbabilityErrorMode, HitProbabilityParameters,
};
use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

struct Setup {
    cal: TrajectoryCalculator,
    ammo: Ammunition,
    atmo: Atmosphere,
    rifle: Rifle,
    shot: ShotParameters,
    wind: Vec<Wind>,
}

impl Setup {
    fn estimate(
        &self,
        parameters: &HitProbabilityParameters,
    ) -> Result<hit_probability::HitProbabilityResult, ballistic_calculator::Error> {
        self.estimate_with(&self.wind, parameters)
    }

    fn estimate_with(
        &self,
        wind: &[Wind],
        parameters: &HitProbabilityParameters,
    ) -> Result<hit_probability::HitProbabilityResult, ballistic_calculator::Error> {
        hit_probability::estimate(
            &self.cal,
            &self.ammo,
            Some(&self.atmo),
            &self.rifle,
            &self.shot,
            wind,
            parameters,
            None,
        )
    }
}

fn setup(target_yd: f64) -> Setup {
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
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(25.0),
        DistanceUnit::Yard.new(target_yd),
    );
    shot.apply(&zero(&cal, &ammo, &atmo, &rifle, None));
    let wind = vec![Wind::new(
        VelocityUnit::MilesPerHour.new(10.0),
        AngularUnit::Degree.new(90.0),
    )];
    Setup {
        cal,
        ammo,
        atmo,
        rifle,
        shot,
        wind,
    }
}

fn params_full(
    target_in: f64,
    mv_pct: f64,
    group_moa: f64,
    range_pct: f64,
    wind_pct: f64,
    shots: usize,
    seed: u64,
) -> HitProbabilityParameters {
    HitProbabilityParameters {
        target_size: DistanceUnit::Inch.new(target_in),
        muzzle_velocity_deviation_percent: mv_pct,
        group_size: AngularUnit::MOA.new(group_moa),
        distance_error_percent: range_pct,
        wind_error_percent: wind_pct,
        shots,
        seed: Some(seed),
        ..Default::default()
    }
}

fn params(
    target_in: f64,
    mv_pct: f64,
    group_moa: f64,
    range_pct: f64,
    wind_pct: f64,
) -> HitProbabilityParameters {
    params_full(
        target_in, mv_pct, group_moa, range_pct, wind_pct, 4000, 12345,
    )
}

#[test]
fn perfect_shooter_all_hits_dead_center() {
    let s = setup(500.0);
    let r = s
        .estimate(&params_full(10.0, 0.0, 0.0, 0.0, 0.0, 500, 12345))
        .unwrap();

    assert_eq!(r.hit_probability, 1.0);
    assert!(
        r.shots
            .iter()
            .all(|s| s.horizontal.value_in(DistanceUnit::Inch).abs() < 1e-6
                && s.vertical.value_in(DistanceUnit::Inch).abs() < 1e-6)
    );
    assert_eq!(r.shots_for_50_percent, Some(1));
    assert_eq!(r.shots_for_98_percent, Some(1));
}

#[test]
fn shots_count_and_probability_consistent() {
    let s = setup(500.0);
    let r = s.estimate(&params(10.0, 1.0, 0.5, 5.0, 20.0)).unwrap();

    assert_eq!(r.shots.len(), 4000);
    let radius = 5.0; // inches
    let fraction = r
        .shots
        .iter()
        .filter(|s| {
            s.horizontal.value_in(DistanceUnit::Inch).powi(2)
                + s.vertical.value_in(DistanceUnit::Inch).powi(2)
                <= radius * radius
        })
        .count() as f64
        / r.shots.len() as f64;
    approx(r.hit_probability, fraction, 1e-9, "hit probability");
    assert!((0.0..=1.0).contains(&r.hit_probability));
}

#[test]
fn larger_group_lowers_probability() {
    let s = setup(500.0);
    let tight = s.estimate(&params(10.0, 1.0, 0.5, 5.0, 20.0)).unwrap();
    let loose = s.estimate(&params(10.0, 1.0, 3.0, 5.0, 20.0)).unwrap();

    assert!(
        loose.hit_probability < tight.hit_probability,
        "loose {} tight {}",
        loose.hit_probability,
        tight.hit_probability
    );
}

#[test]
fn shooting_position_widens_and_lowers_probability() {
    let s = setup(500.0);
    let supported = params(20.0, 1.0, 1.0, 5.0, 20.0); // multipliers default to 1
    let mut standing = params(20.0, 1.0, 1.0, 5.0, 20.0);
    standing.horizontal_position_multiplier = 5.0;
    standing.vertical_position_multiplier = 4.0;

    let sp = s.estimate(&supported).unwrap();
    let st = s.estimate(&standing).unwrap();

    assert!(
        st.hit_probability < sp.hit_probability,
        "standing {} supported {}",
        st.hit_probability,
        sp.hit_probability
    );
}

#[test]
fn smaller_target_lowers_probability() {
    let s = setup(500.0);
    let big = s.estimate(&params(12.0, 1.0, 1.0, 5.0, 20.0)).unwrap();
    let small = s.estimate(&params(4.0, 1.0, 1.0, 5.0, 20.0)).unwrap();

    assert!(
        small.hit_probability < big.hit_probability,
        "small {} big {}",
        small.hit_probability,
        big.hit_probability
    );
}

#[test]
fn shots_to_hit_follow_geometric_formula() {
    let s = setup(500.0);
    let r = s.estimate(&params(6.0, 1.0, 1.0, 5.0, 20.0)).unwrap();

    assert!(
        (0.01..=0.99).contains(&r.hit_probability),
        "the scenario should be a partial hit rate for this test to be meaningful: {}",
        r.hit_probability
    );
    let expected90 = ((1.0f64 - 0.90).ln() / (1.0 - r.hit_probability).ln()).ceil() as usize;
    assert_eq!(r.shots_for_90_percent, Some(expected90));
    assert!(r.shots_for_95_percent.unwrap() >= r.shots_for_90_percent.unwrap());
}

#[test]
fn same_seed_reproducible() {
    let s = setup(500.0);
    let a = s
        .estimate(&params_full(8.0, 1.0, 1.0, 5.0, 20.0, 4000, 777))
        .unwrap();
    let b = s
        .estimate(&params_full(8.0, 1.0, 1.0, 5.0, 20.0, 4000, 777))
        .unwrap();

    assert_eq!(a.hit_probability, b.hit_probability);
}

// C# `NullArguments_Throw` is not ported: references cannot be null in Rust.

#[test]
fn bad_parameters_throw() {
    let s = setup(500.0);
    let invalid = |p: &HitProbabilityParameters| {
        matches!(
            s.estimate(p),
            Err(ballistic_calculator::Error::InvalidArgument(_))
        )
    };
    assert!(invalid(&params(0.0, 1.0, 1.0, 5.0, 20.0)));
    assert!(invalid(&params(10.0, -1.0, 1.0, 5.0, 20.0)));
    assert!(invalid(&params_full(10.0, 1.0, 1.0, 5.0, 20.0, 0, 12345)));
    let mut bad_position = params(10.0, 1.0, 1.0, 5.0, 20.0);
    bad_position.vertical_position_multiplier = 0.0;
    assert!(invalid(&bad_position));
}

// Rust additions (no C# counterpart): the seed is part of the run, and an unseeded run works.

#[test]
fn same_seed_same_shots_different_seed_differs() {
    let s = setup(500.0);
    let a = s
        .estimate(&params_full(8.0, 1.0, 1.0, 5.0, 20.0, 500, 777))
        .unwrap();
    let b = s
        .estimate(&params_full(8.0, 1.0, 1.0, 5.0, 20.0, 500, 777))
        .unwrap();
    let c = s
        .estimate(&params_full(8.0, 1.0, 1.0, 5.0, 20.0, 500, 778))
        .unwrap();

    assert_eq!(a, b);
    assert_ne!(a.shots, c.shots);
}

#[test]
fn unseeded_run() {
    let s = setup(500.0);
    let mut p = params_full(8.0, 1.0, 1.0, 5.0, 20.0, 1000, 0);
    p.seed = None;
    let r = s.estimate(&p).unwrap();

    assert_eq!(r.shots.len(), 1000);
    assert!((0.0..=1.0).contains(&r.hit_probability));
}

// ------------------------------------------------------------------------------------------
// The absolute error modes (C# 1.1.14)

fn sd(values: impl Iterator<Item = f64>) -> f64 {
    let a: Vec<f64> = values.collect();
    let mean = a.iter().sum::<f64>() / a.len() as f64;
    (a.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (a.len() - 1) as f64).sqrt()
}

fn absolute_wind(mut p: HitProbabilityParameters, mph: f64) -> HitProbabilityParameters {
    p.wind_error_mode = HitProbabilityErrorMode::Absolute;
    p.wind_error = VelocityUnit::MilesPerHour.new(mph);
    p
}

fn absolute_distance(mut p: HitProbabilityParameters, yards: f64) -> HitProbabilityParameters {
    p.distance_error_mode = HitProbabilityErrorMode::Absolute;
    p.distance_error = DistanceUnit::Yard.new(yards);
    p
}

fn absolute_mv(mut p: HitProbabilityParameters, fps: f64) -> HitProbabilityParameters {
    p.muzzle_velocity_deviation_mode = HitProbabilityErrorMode::Absolute;
    p.muzzle_velocity_deviation = VelocityUnit::FeetPerSecond.new(fps);
    p
}

fn horizontal(r: &hit_probability::HitProbabilityResult) -> impl Iterator<Item = f64> + '_ {
    r.shots
        .iter()
        .map(|s| s.horizontal.value_in(DistanceUnit::Inch))
}

fn vertical(r: &hit_probability::HitProbabilityResult) -> impl Iterator<Item = f64> + '_ {
    r.shots
        .iter()
        .map(|s| s.vertical.value_in(DistanceUnit::Inch))
}

#[test]
fn absolute_wind_error_scatters_with_no_wind() {
    let s = setup(500.0);

    // Percent of a calm wind is nothing: no horizontal scatter at all.
    let pct = s
        .estimate_with(&[], &params(10.0, 0.0, 0.0, 0.0, 20.0))
        .unwrap();
    assert!(horizontal(&pct).all(|h| h.abs() < 1e-6));

    // A 2 mph absolute error scatters as a 2 mph crosswind drifts at the target.
    let abs = s
        .estimate_with(&[], &absolute_wind(params(10.0, 0.0, 0.0, 0.0, 0.0), 2.0))
        .unwrap();
    let calm = s
        .cal
        .calculate(&s.ammo, &s.rifle, Some(&s.atmo), &s.shot, &[], None)
        .unwrap();
    let cross = s
        .cal
        .calculate(
            &s.ammo,
            &s.rifle,
            Some(&s.atmo),
            &s.shot,
            &[Wind::new(
                VelocityUnit::MilesPerHour.new(2.0),
                AngularUnit::Degree.new(90.0),
            )],
            None,
        )
        .unwrap();
    let expected = (cross.last().unwrap().windage.value_in(DistanceUnit::Inch)
        - calm.last().unwrap().windage.value_in(DistanceUnit::Inch))
    .abs();

    assert!(expected > 1.0, "{expected}");
    let actual = sd(horizontal(&abs));
    assert!(
        (actual - expected).abs() <= expected * 0.07,
        "{actual} vs {expected}"
    );
    assert!(vertical(&abs).all(|v| v.abs() < 1e-6));
}

#[test]
fn absolute_wind_error_matches_equivalent_percent() {
    let s = setup(500.0); // 10 mph full crosswind: 2 mph is 20%
    let pct = s.estimate(&params(10.0, 0.0, 0.0, 0.0, 20.0)).unwrap();
    let abs = s
        .estimate(&absolute_wind(params(10.0, 0.0, 0.0, 0.0, 0.0), 2.0))
        .unwrap();
    let (sd_pct, sd_abs) = (sd(horizontal(&pct)), sd(horizontal(&abs)));
    assert!(
        (sd_abs - sd_pct).abs() <= sd_pct * 0.03,
        "{sd_abs} vs {sd_pct}"
    );
}

#[test]
fn absolute_distance_error_matches_equivalent_percent() {
    let s = setup(500.0); // 500 yd: 25 yd is 5%
    let pct = s.estimate(&params(10.0, 0.0, 0.0, 5.0, 0.0)).unwrap();
    let abs = s
        .estimate(&absolute_distance(params(10.0, 0.0, 0.0, 0.0, 0.0), 25.0))
        .unwrap();
    assert!((abs.hit_probability - pct.hit_probability).abs() <= 1e-9);
    for (a, p) in vertical(&abs).zip(vertical(&pct)) {
        assert!((a - p).abs() <= 1e-6, "{a} vs {p}");
    }
}

#[test]
fn absolute_muzzle_velocity_deviation_matches_equivalent_percent() {
    let s = setup(500.0); // 2700 ft/s: 27 ft/s is 1%
    let pct = s.estimate(&params(10.0, 1.0, 0.0, 0.0, 0.0)).unwrap();
    let abs = s
        .estimate(&absolute_mv(params(10.0, 0.0, 0.0, 0.0, 0.0), 27.0))
        .unwrap();

    assert!(sd(vertical(&pct)) > 0.5);
    for (a, p) in abs.shots.iter().zip(&pct.shots) {
        let (av, pv) = (
            a.vertical.value_in(DistanceUnit::Inch),
            p.vertical.value_in(DistanceUnit::Inch),
        );
        let (ah, ph) = (
            a.horizontal.value_in(DistanceUnit::Inch),
            p.horizontal.value_in(DistanceUnit::Inch),
        );
        assert!((av - pv).abs() <= 1e-6, "{av} vs {pv}");
        assert!((ah - ph).abs() <= 1e-6, "{ah} vs {ph}");
    }

    // The unit of the deviation does not have to match the muzzle velocity's.
    let mut metric = params(10.0, 0.0, 0.0, 0.0, 0.0);
    metric.muzzle_velocity_deviation_mode = HitProbabilityErrorMode::Absolute;
    metric.muzzle_velocity_deviation = VelocityUnit::MetersPerSecond.new(27.0 * 0.3048);
    let m = s.estimate(&metric).unwrap();
    assert!((m.hit_probability - abs.hit_probability).abs() <= 1e-9);
}

#[test]
fn error_mode_switch_selects_the_value_not_what_is_filled() {
    let s = setup(500.0);
    let baseline = s.estimate(&params(10.0, 1.0, 1.0, 5.0, 20.0)).unwrap();

    // Percent mode with absolute values filled in: they are ignored.
    let mut pct_filled = params(10.0, 1.0, 1.0, 5.0, 20.0);
    pct_filled.distance_error = DistanceUnit::Yard.new(100.0);
    pct_filled.wind_error = VelocityUnit::MilesPerHour.new(8.0);
    pct_filled.muzzle_velocity_deviation = VelocityUnit::FeetPerSecond.new(100.0);
    let a = s.estimate(&pct_filled).unwrap();
    assert_eq!(a.shots, baseline.shots);

    // Absolute mode with percentages filled in: they are ignored.
    let abs_clean = absolute_mv(
        absolute_distance(absolute_wind(params(10.0, 0.0, 1.0, 0.0, 0.0), 2.0), 25.0),
        20.0,
    );
    let abs_filled = absolute_mv(
        absolute_distance(absolute_wind(params(10.0, 7.0, 1.0, 50.0, 90.0), 2.0), 25.0),
        20.0,
    );
    let b = s.estimate(&abs_clean).unwrap();
    let c = s.estimate(&abs_filled).unwrap();
    assert_eq!(c.shots, b.shots);
}

#[test]
fn error_mode_validates_only_the_active_value() {
    let s = setup(500.0);
    let invalid = |p: &HitProbabilityParameters| {
        matches!(
            s.estimate(p),
            Err(ballistic_calculator::Error::InvalidArgument(_))
        )
    };

    assert!(invalid(&absolute_wind(
        params(10.0, 1.0, 1.0, 5.0, 0.0),
        -1.0
    )));
    assert!(invalid(&absolute_distance(
        params(10.0, 1.0, 1.0, 0.0, 20.0),
        -10.0
    )));
    assert!(invalid(&absolute_mv(
        params(10.0, 0.0, 1.0, 5.0, 20.0),
        -5.0
    )));

    // A negative value in the inactive mode is not looked at.
    assert!(
        s.estimate(&absolute_wind(params(10.0, 1.0, 1.0, 5.0, -20.0), 2.0))
            .is_ok()
    );
    assert!(
        s.estimate(&absolute_mv(params(10.0, -1.0, 1.0, 5.0, 20.0), 20.0))
            .is_ok()
    );
    let mut pct_with_bad_absolute = params(10.0, 1.0, 1.0, 5.0, 20.0);
    pct_with_bad_absolute.distance_error = DistanceUnit::Yard.new(-10.0);
    pct_with_bad_absolute.wind_error = VelocityUnit::MilesPerHour.new(-2.0);
    pct_with_bad_absolute.muzzle_velocity_deviation = VelocityUnit::FeetPerSecond.new(-20.0);
    assert!(s.estimate(&pct_with_bad_absolute).is_ok());
}
