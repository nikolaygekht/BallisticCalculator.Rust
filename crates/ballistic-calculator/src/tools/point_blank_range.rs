//! The maximum point-blank range and danger space of a trajectory (C# `Tools/PointBlankRange.cs`).
//!
//! The corridor is the contiguous range span over which the path stays inside the vital zone, so
//! a fixed hold still hits. Its position relative to the line of sight depends on the aim:
//! centered on the sight line for optics, or resting at the bottom of the zone for iron sights.
//! This is pure post-processing of the path (its drop relative to the line of sight) at the
//! trajectory's own resolution: compute the trajectory with the intended zero and the step that
//! suits the needed accuracy. The far edge is the maximum point-blank range.

use gehtsoft_measurements::{Distance, DistanceUnit};

use crate::Error;
use crate::shot::TrajectoryPoint;

/// The aiming point within the vital zone, which fixes where the point-blank corridor sits
/// relative to the line of sight (C# `PointBlankAim`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PointBlankAim {
    /// The line of sight passes through the center of the vital zone (typical for optics).
    #[default]
    Center,
    /// The line of sight rests at the bottom of the vital zone (typical for iron sights).
    Bottom,
}

/// The point-blank range (danger space) analysis of a trajectory produced by [`analyze`] (C#
/// `PointBlankRangeResult`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointBlankRangeResult {
    /// The near edge of the corridor: the first range at which the path is inside the corridor.
    pub minimum_range: Distance,
    /// The far edge of the corridor (the maximum point-blank range): the last range still within
    /// the vital zone.
    pub maximum_range: Distance,
    /// The length of the point-blank corridor (the danger space for a dead-center hold).
    pub danger_space: Distance,
    /// The highest point of the path above the line of sight (the maximum ordinate).
    pub maximum_ordinate: Distance,
    /// The range at which the maximum ordinate occurs.
    pub maximum_ordinate_range: Distance,
    /// The near range at which the ascending path crosses the line of sight, or `None` when it
    /// never does.
    pub near_zero: Option<Distance>,
    /// The far range at which the descending path crosses the line of sight, or `None` when it
    /// never does.
    pub far_zero: Option<Distance>,
}

impl PointBlankRangeResult {
    /// C# constructor: the danger space is `maximum_range - minimum_range`.
    fn new(
        minimum_range: Distance,
        maximum_range: Distance,
        maximum_ordinate: Distance,
        maximum_ordinate_range: Distance,
        near_zero: Option<Distance>,
        far_zero: Option<Distance>,
    ) -> Self {
        PointBlankRangeResult {
            minimum_range,
            maximum_range,
            danger_space: maximum_range - minimum_range,
            maximum_ordinate,
            maximum_ordinate_range,
            near_zero,
            far_zero,
        }
    }
}

/// Analyzes a trajectory for its point-blank corridor against the given vital zone size and aim
/// (C# `PointBlankRange.Analyze`; the C# default aim is [`PointBlankAim::Center`]).
///
/// The vital zone size is the full target height. With a center aim the corridor is half the
/// zone above and below the line of sight; with a bottom aim it is the whole zone above the line
/// of sight. The trajectory must extend past the corridor so the far edge can be found, and all
/// ranges are reported (in meters) at the resolution of the trajectory's output points.
///
/// Errors: [`Error::InvalidArgument`] when the vital zone size is not positive (C#
/// `ArgumentOutOfRangeException`); [`Error::NoSolution`] when the trajectory has fewer than two
/// points, never enters, or never leaves the corridor (C# `InvalidOperationException`: extend
/// the trajectory or change the zone).
pub fn analyze(
    trajectory: &[TrajectoryPoint],
    vital_zone_size: Distance,
    aim: PointBlankAim,
) -> Result<PointBlankRangeResult, Error> {
    let size = vital_zone_size.value_in(DistanceUnit::Meter);
    if size <= 0.0 {
        return Err(Error::InvalidArgument(
            "the vital zone size must be positive",
        ));
    }

    // corridor bounds relative to the line of sight: center hold straddles it (±size/2),
    // bottom hold sits the line of sight at the base of the zone (0 .. +size)
    let lower = if aim == PointBlankAim::Bottom {
        0.0
    } else {
        -size / 2.0
    };
    let upper = if aim == PointBlankAim::Bottom {
        size
    } else {
        size / 2.0
    };

    // range and height above the line of sight (drop, negative below), in meters
    if trajectory.len() < 2 {
        return Err(Error::NoSolution(
            "the trajectory has too few points to analyze",
        ));
    }
    let r: Vec<f64> = trajectory
        .iter()
        .map(|p| p.distance.value_in(DistanceUnit::Meter))
        .collect();
    let d: Vec<f64> = trajectory
        .iter()
        .map(|p| p.drop.value_in(DistanceUnit::Meter))
        .collect();

    let peak = index_of_max(&d);
    if d[peak] < lower {
        return Err(Error::NoSolution(
            "the trajectory never rises into the vital zone corridor",
        ));
    }

    let Some(min_idx) = first_inside(&d, lower, upper) else {
        return Err(Error::NoSolution(
            "the trajectory never enters the corridor",
        ));
    };

    let max_idx = last_contiguous_inside(&d, min_idx, lower, upper);
    if max_idx == d.len() - 1 {
        return Err(Error::NoSolution(
            "the trajectory does not extend past the point-blank corridor; compute it to a longer range",
        ));
    }

    Ok(PointBlankRangeResult::new(
        meters(r[min_idx]),
        meters(r[max_idx]),
        meters(d[peak]),
        meters(r[peak]),
        crossing_range(&r, &d, 0, peak, true),
        crossing_range(&r, &d, peak + 1, d.len() - 1, false),
    ))
}

/// The index of the first maximum.
fn index_of_max(values: &[f64]) -> usize {
    let mut max = 0;
    for i in 1..values.len() {
        if values[i] > values[max] {
            max = i;
        }
    }
    max
}

/// The first index whose value lies inside the corridor.
fn first_inside(d: &[f64], lower: f64, upper: f64) -> Option<usize> {
    d.iter().position(|&v| v >= lower && v <= upper)
}

/// The last index of the contiguous run inside the corridor that starts at `start`.
fn last_contiguous_inside(d: &[f64], start: usize, lower: f64, upper: f64) -> usize {
    let mut last = start;
    while last + 1 < d.len() && d[last + 1] >= lower && d[last + 1] <= upper {
        last += 1;
    }
    last
}

/// The first range in `[from, to]` where the path reaches the line of sight: rising (drop at or
/// above 0) for the near crossing, falling (drop below 0) for the far crossing; `None` if it
/// never does.
fn crossing_range(r: &[f64], d: &[f64], from: usize, to: usize, rising: bool) -> Option<Distance> {
    let mut i = from;
    while i <= to && i < d.len() {
        if if rising { d[i] >= 0.0 } else { d[i] < 0.0 } {
            return Some(meters(r[i]));
        }
        i += 1;
    }
    None
}

fn meters(m: f64) -> Distance {
    DistanceUnit::Meter.new(m)
}
