//! Hit probability by Monte Carlo over the shooter's error budget (C# `Tools/HitProbability.cs`).
//!
//! The random numbers come from a small built-in generator (xoshiro256\*\* seeded through
//! SplitMix64), not from .NET's `System.Random`: a seed reproduces a run within this port only,
//! the individual shots of a seeded run differ from the C# library.

use std::collections::hash_map::RandomState;
use std::f64::consts::PI;
use std::hash::{BuildHasher, Hasher};

use gehtsoft_measurements::{Angle, AngularUnit, Distance, DistanceUnit, Measurement};

use crate::Error;
use crate::atmosphere::Atmosphere;
use crate::calculator::TrajectoryCalculator;
use crate::data::{Ammunition, Rifle, Wind};
use crate::drag::DragTable;
use crate::shot::{ShotParameters, TrajectoryPoint};

/// The error inputs for a hit probability [`estimate`] (C# `HitProbabilityParameters`).
///
/// [`Default`] gives the C# defaults: position multipliers 1, 1000 shots, no seed, every other
/// value zero (a zero target size must be replaced before estimating).
#[derive(Clone, Debug, PartialEq)]
pub struct HitProbabilityParameters {
    /// The target size (diameter of a circular vital zone); a shot hits when it lands within
    /// half of it from the center.
    pub target_size: Distance,
    /// The muzzle velocity standard deviation, in percent of the muzzle velocity.
    pub muzzle_velocity_deviation_percent: f64,
    /// The shooter's group size (angular), taken directly as the per-axis standard deviation of
    /// the aim.
    ///
    /// Use the best group of up to about ten shots from a fully supported position; that is
    /// close to a one-standard-deviation group (about 4 MOA for an ordinary shooter and rifle,
    /// 1 MOA for a precision setup). The extreme spread of a large group is roughly four times
    /// this. Shooting positions widen it through
    /// [`horizontal_position_multiplier`](Self::horizontal_position_multiplier) and
    /// [`vertical_position_multiplier`](Self::vertical_position_multiplier).
    pub group_size: Angle,
    /// Widens the horizontal aim scatter relative to the fully supported group, for the shooting
    /// position.
    ///
    /// The default is 1 (fully supported). Rough values relative to supported: prone 2,
    /// kneeling 4, standing 5.
    pub horizontal_position_multiplier: f64,
    /// Widens the vertical aim scatter relative to the fully supported group, for the shooting
    /// position.
    ///
    /// The default is 1 (fully supported). Rough values relative to supported: prone 2,
    /// kneeling 3, standing 4.
    pub vertical_position_multiplier: f64,
    /// The distance estimation error, as a one-standard-deviation percent of the range.
    pub distance_error_percent: f64,
    /// The wind estimation error, as a one-standard-deviation percent of the wind speed.
    pub wind_error_percent: f64,
    /// The number of shots to simulate; the default is 1000.
    pub shots: usize,
    /// An optional random seed for reproducible runs (C# `int? Seed`).
    ///
    /// With `Some(seed)` the run is reproducible (within this port: the generator is not .NET's
    /// `System.Random`). With `None` the generator is seeded from
    /// [`RandomState`], which on native targets is OS randomness. On
    /// `wasm32-unknown-unknown` std has no entropy source, so `None` gives a poorly varying
    /// seed there: callers of the engine on wasm should pass a seed (the wasm facade passes one
    /// from JS `Math.random()`).
    pub seed: Option<u64>,
}

impl Default for HitProbabilityParameters {
    fn default() -> Self {
        HitProbabilityParameters {
            target_size: Measurement::zero(),
            muzzle_velocity_deviation_percent: 0.0,
            group_size: Measurement::zero(),
            horizontal_position_multiplier: 1.0,
            vertical_position_multiplier: 1.0,
            distance_error_percent: 0.0,
            wind_error_percent: 0.0,
            shots: 1000,
            seed: None,
        }
    }
}

/// A single simulated shot's impact relative to the center of the target (positive is left and
/// up, matching windage and drop) (C# `ShotImpact`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotImpact {
    /// The horizontal miss from center (positive left).
    pub horizontal: Distance,
    /// The vertical miss from center (positive up).
    pub vertical: Distance,
}

impl ShotImpact {
    /// Constructs a shot impact from its horizontal (positive left) and vertical (positive up)
    /// miss.
    pub const fn new(horizontal: Distance, vertical: Distance) -> Self {
        ShotImpact {
            horizontal,
            vertical,
        }
    }
}

/// The result of a hit probability [`estimate`] (C# `HitProbabilityResult`).
#[derive(Clone, Debug, PartialEq)]
pub struct HitProbabilityResult {
    /// The simulated shot impacts relative to the center of the target.
    pub shots: Vec<ShotImpact>,
    /// The single-shot hit probability (fraction from 0 to 1).
    pub hit_probability: f64,
    /// The minimum number of shots to hit at least once with 50% probability, or `None` when a
    /// hit is impossible.
    pub shots_for_50_percent: Option<usize>,
    /// The minimum number of shots to hit at least once with 75% probability, or `None` when a
    /// hit is impossible.
    pub shots_for_75_percent: Option<usize>,
    /// The minimum number of shots to hit at least once with 90% probability, or `None` when a
    /// hit is impossible.
    pub shots_for_90_percent: Option<usize>,
    /// The minimum number of shots to hit at least once with 95% probability, or `None` when a
    /// hit is impossible.
    pub shots_for_95_percent: Option<usize>,
    /// The minimum number of shots to hit at least once with 98% probability, or `None` when a
    /// hit is impossible.
    pub shots_for_98_percent: Option<usize>,
}

impl HitProbabilityResult {
    fn new(shots: Vec<ShotImpact>, hit_probability: f64) -> Self {
        HitProbabilityResult {
            shots,
            hit_probability,
            shots_for_50_percent: shots_to_hit(hit_probability, 0.50),
            shots_for_75_percent: shots_to_hit(hit_probability, 0.75),
            shots_for_90_percent: shots_to_hit(hit_probability, 0.90),
            shots_for_95_percent: shots_to_hit(hit_probability, 0.95),
            shots_for_98_percent: shots_to_hit(hit_probability, 0.98),
        }
    }
}

// n such that 1 - (1-p)^n >= target  =>  n = ceil( ln(1-target) / ln(1-p) ).
fn shots_to_hit(p: f64, target: f64) -> Option<usize> {
    if p <= 0.0 {
        return None;
    }
    if p >= 1.0 {
        return Some(1);
    }
    // `as` saturates where the C# `(int)` cast of a huge count is unspecified
    Some(((1.0 - target).ln() / (1.0 - p).ln()).ceil() as usize)
}

const MV_PERTURB: f64 = 0.05; // reference muzzle-velocity perturbation for the sensitivity runs

/// Estimates the hit probability against a target by Monte Carlo over the shooter's error budget
/// (C# `HitProbability.Estimate`). The target is at the shot's maximum distance.
///
/// Each simulated shot perturbs muzzle velocity, range estimate, wind estimate and aim (the
/// shooter's group), then lands where the (mis-)dialed hold puts it relative to the target
/// center. Nominal (zero-error) conditions land dead center, so the tool assumes the come-up and
/// wind hold are correct for the estimated range and wind. Muzzle velocity and wind enter through
/// the trajectory's sensitivities and range through the actual drop curve, all precomputed from a
/// few trajectory runs.
///
/// `atmosphere` `None` is the default (sea-level standard) atmosphere; `wind` is the true wind
/// (the shooter estimates it with error) and may be empty; `drag_table` is required (only) for a
/// `GC` ballistic coefficient. Errors: [`Error::InvalidArgument`] for a non-positive target size,
/// zero shots, a negative error percentage or a non-positive position multiplier; the errors of
/// [`TrajectoryCalculator::calculate`] propagate.
#[allow(clippy::too_many_arguments)] // the C# signature
pub fn estimate(
    calculator: &TrajectoryCalculator,
    ammunition: &Ammunition,
    atmosphere: Option<&Atmosphere>,
    rifle: &Rifle,
    shot: &ShotParameters,
    wind: &[Wind],
    parameters: &HitProbabilityParameters,
    drag_table: Option<&DragTable>,
) -> Result<HitProbabilityResult, Error> {
    let radius = parameters.target_size.value_in(DistanceUnit::Meter) / 2.0;
    if radius <= 0.0 {
        return Err(Error::InvalidArgument("the target size must be positive"));
    }
    if parameters.shots < 1 {
        return Err(Error::InvalidArgument(
            "the number of shots must be at least one",
        ));
    }
    if parameters.muzzle_velocity_deviation_percent < 0.0
        || parameters.distance_error_percent < 0.0
        || parameters.wind_error_percent < 0.0
    {
        return Err(Error::InvalidArgument(
            "error percentages must not be negative",
        ));
    }
    if parameters.horizontal_position_multiplier <= 0.0
        || parameters.vertical_position_multiplier <= 0.0
    {
        return Err(Error::InvalidArgument(
            "position multipliers must be positive",
        ));
    }

    let sig_mv = parameters.muzzle_velocity_deviation_percent / 100.0;
    let sig_range = parameters.distance_error_percent / 100.0;
    let sig_wind = parameters.wind_error_percent / 100.0;

    let range = shot.maximum_distance.value_in(DistanceUnit::Meter);
    // Curves must extend past the target so an over-estimated range still interpolates.
    let curve_max_yd =
        shot.maximum_distance.value_in(DistanceUnit::Yard) * (1.0 + 5.0 * sig_range) + 1.0;
    let curve_shot = clone_shot(
        shot,
        Measurement::new(curve_max_yd / 400.0, DistanceUnit::Yard),
        Measurement::new(curve_max_yd, DistanceUnit::Yard),
    );

    let with_wind =
        calculator.calculate(ammunition, rifle, atmosphere, &curve_shot, wind, drag_table)?;
    let no_wind =
        calculator.calculate(ammunition, rifle, atmosphere, &curve_shot, &[], drag_table)?;
    let mv_shifted = calculator.calculate(
        &perturb_muzzle_velocity(ammunition, 1.0 + MV_PERTURB),
        rifle,
        atmosphere,
        &curve_shot,
        wind,
        drag_table,
    )?;
    // not in C# (an empty curve throws there on the first index): interpolation needs a row
    if with_wind.is_empty() || no_wind.is_empty() || mv_shifted.is_empty() {
        return Err(Error::TrajectoryCannotBeCalculated(
            "the trajectory has no rows to estimate the hit probability from",
        ));
    }

    let r_w = ranges(&with_wind);
    let drop_w = values(&with_wind, |p| p.drop);
    let wind_w = values(&with_wind, |p| p.windage);
    let r_nw = ranges(&no_wind);
    let wind_nw = values(&no_wind, |p| p.windage);
    let r_mv = ranges(&mv_shifted);
    let drop_mv = values(&mv_shifted, |p| p.drop);
    let wind_mv = values(&mv_shifted, |p| p.windage);

    // Values at the (fixed) target range.
    let drop_at_r = interp(&r_w, &drop_w, range);
    let wind_at_r = interp(&r_w, &wind_w, range);
    let mv_drop = interp(&r_mv, &drop_mv, range) - drop_at_r; // drop change for +MV_PERTURB of MV
    let mv_wind = interp(&r_mv, &wind_mv, range) - wind_at_r;

    // Per-axis aim standard deviation at the target: the supported group scaled by the position.
    let group_linear_sd = parameters.group_size.value_in(AngularUnit::Radian).tan() * range;
    let group_sd_horizontal = group_linear_sd * parameters.horizontal_position_multiplier;
    let group_sd_vertical = group_linear_sd * parameters.vertical_position_multiplier;

    let mut rng = match parameters.seed {
        Some(seed) => Random::new(seed),
        None => Random::new(entropy_seed()),
    };
    // not in C# (an impossible count throws OutOfMemoryException there): no panic on allocation
    let mut shots: Vec<ShotImpact> = Vec::new();
    if shots.try_reserve_exact(parameters.shots).is_err() {
        return Err(Error::InvalidArgument("too many shots to simulate"));
    }
    let mut hits: usize = 0;

    for _ in 0..parameters.shots {
        let (e_mv, e_range, e_wind) = (gaussian(&mut rng), gaussian(&mut rng), gaussian(&mut rng));
        let (gx, gy) = (gaussian(&mut rng), gaussian(&mut rng));

        let mut r_est = range * (1.0 + sig_range * e_range);
        if r_est < range * 0.05 {
            r_est = range * 0.05;
        }
        let mv_scale = sig_mv * e_mv / MV_PERTURB; // fraction of the reference perturbation

        // Vertical: actual drop at the target minus the come-up dialed for the estimated range.
        let drop_actual = drop_at_r + mv_drop * mv_scale;
        let drop_dial = interp(&r_w, &drop_w, r_est) * (range / r_est);
        let miss_v = drop_actual - drop_dial + group_sd_vertical * gy;

        // Horizontal: actual windage (true wind) minus the hold dialed for the estimated wind and
        // range.
        let wind_actual = wind_at_r + mv_wind * mv_scale;
        let no_wind_est = interp(&r_nw, &wind_nw, r_est);
        let drift_est = interp(&r_w, &wind_w, r_est) - no_wind_est; // wind-induced part at r_est
        let wind_dial = (no_wind_est + drift_est * (1.0 + sig_wind * e_wind)) * (range / r_est);
        let miss_h = wind_actual - wind_dial + group_sd_horizontal * gx;

        shots.push(ShotImpact::new(
            Measurement::new(miss_h, DistanceUnit::Meter),
            Measurement::new(miss_v, DistanceUnit::Meter),
        ));

        if miss_h * miss_h + miss_v * miss_v <= radius * radius {
            hits += 1;
        }
    }

    Ok(HitProbabilityResult::new(
        shots,
        hits as f64 / parameters.shots as f64,
    ))
}

fn clone_shot(shot: &ShotParameters, step: Distance, maximum_distance: Distance) -> ShotParameters {
    ShotParameters {
        step,
        maximum_distance,
        ..shot.clone()
    }
}

fn perturb_muzzle_velocity(ammo: &Ammunition, factor: f64) -> Ammunition {
    Ammunition {
        muzzle_velocity: ammo.muzzle_velocity * factor,
        ..ammo.clone()
    }
}

fn ranges(traj: &[TrajectoryPoint]) -> Vec<f64> {
    traj.iter()
        .map(|p| p.distance.value_in(DistanceUnit::Meter))
        .collect()
}

fn values(traj: &[TrajectoryPoint], sel: impl Fn(&TrajectoryPoint) -> Distance) -> Vec<f64> {
    traj.iter()
        .map(|p| sel(p).value_in(DistanceUnit::Meter))
        .collect()
}

// Linear interpolation over an ascending range grid, clamped at the ends (non-empty grid).
fn interp(r: &[f64], v: &[f64], x: f64) -> f64 {
    if x <= r[0] {
        return v[0];
    }
    let last = r.len() - 1;
    if x >= r[last] {
        return v[last];
    }
    for i in 1..=last {
        if x <= r[i] {
            let t = (x - r[i - 1]) / (r[i] - r[i - 1]);
            return v[i - 1] + t * (v[i] - v[i - 1]);
        }
    }
    v[last]
}

fn gaussian(rng: &mut Random) -> f64 {
    let u1 = 1.0 - rng.next_f64(); // in (0, 1]
    let u2 = rng.next_f64();
    (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
}

/// A seed for a run without one: `RandomState` keys are OS randomness on native targets (on
/// `wasm32-unknown-unknown` std has no entropy source and they barely vary).
fn entropy_seed() -> u64 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(0x9E37_79B9_7F4A_7C15);
    hasher.finish()
}

/// xoshiro256** seeded through SplitMix64 (stands in for C# `System.Random`).
struct Random {
    s: [u64; 4],
}

impl Random {
    fn new(seed: u64) -> Self {
        let mut x = seed;
        let mut s = [0u64; 4];
        for word in &mut s {
            *word = split_mix64(&mut x);
        }
        Random { s }
    }

    fn next_u64(&mut self) -> u64 {
        let s = &mut self.s;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// Uniform in [0, 1) from the top 53 bits (C# `NextDouble`).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

fn split_mix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
