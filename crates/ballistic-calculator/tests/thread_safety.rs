//! Port of the C# `ThreadSafetyTest`: the thread-safety contract of [`TrajectoryCalculator`] —
//! one configured instance is safe for concurrent use.
//!
//! In Rust the calculator is `Send + Sync` and its methods take `&self`, so the compiler already
//! rules out data races; the test keeps the C# *determinism-under-load* check anyway: establish
//! a single-threaded baseline for a set of diverse shots, then run the SAME shared calculator
//! from several threads with those shots interleaved, and assert every concurrent result is
//! bit-identical to its baseline.

use std::sync::Mutex;
use std::thread;

use ballistic_calculator::*;
use gehtsoft_measurements::*;

struct Case {
    name: &'static str,
    ammunition: Ammunition,
    rifle: Rifle,
    atmosphere: Atmosphere,
    wind: Vec<Wind>,
    shot: ShotParameters,
}

fn build_cases() -> Vec<Case> {
    let calculator = TrajectoryCalculator::default();
    let atmosphere = Atmosphere::default();

    let make = |name: &'static str,
                ammunition: Ammunition,
                rifle: Rifle,
                max_yd: f64,
                wind: Vec<Wind>,
                shot_angle: Option<Angle>,
                lat: Option<Angle>,
                az: Option<Angle>| {
        let mut shot =
            ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(max_yd));
        shot.shot_angle = shot_angle;
        shot.latitude = lat;
        shot.barrel_azimuth = az;
        shot.apply(
            &calculator
                .calculate_zero_parameters(
                    &ammunition,
                    Some(&atmosphere),
                    &rifle,
                    &rifle.zero,
                    None,
                    &[],
                    None,
                    None,
                )
                .unwrap(),
        );
        Case {
            name,
            ammunition,
            rifle,
            atmosphere: atmosphere.clone(),
            wind,
            shot,
        }
    };

    let rif = |zero_yd: f64, twist: f64| {
        let sight = Sight {
            sight_height: DistanceUnit::Inch.new(1.5),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        };
        let zero = ZeroingParameters::new(DistanceUnit::Yard.new(zero_yd));
        if twist > 0.0 {
            Rifle::with_rifling(
                sight,
                zero,
                Rifling::new(DistanceUnit::Inch.new(twist), TwistDirection::Right),
            )
        } else {
            Rifle::new(sight, zero)
        }
    };

    let full = |bc: f64, table: DragTableId, mv: f64| {
        Ammunition::with_dimensions(
            WeightUnit::Grain.new(168.0),
            BallisticCoefficient::new(bc, table),
            VelocityUnit::FeetPerSecond.new(mv),
            DistanceUnit::Inch.new(0.308),
            DistanceUnit::Inch.new(1.210),
        )
    };

    let wind = vec![Wind::new(
        VelocityUnit::MilesPerHour.new(10.0),
        AngularUnit::Degree.new(90.0),
    )];

    vec![
        make(
            "g7 drift",
            full(0.223, DragTableId::G7, 2700.0),
            rif(100.0, 11.0),
            1000.0,
            vec![],
            None,
            None,
            None,
        ),
        make(
            "g1 wind+drift",
            full(0.450, DragTableId::G1, 2700.0),
            rif(100.0, 11.0),
            1000.0,
            wind,
            None,
            None,
            None,
        ),
        make(
            "ra4 subsonic",
            full(0.132, DragTableId::RA4, 1080.0),
            rif(50.0, 16.0),
            300.0,
            vec![],
            None,
            None,
            None,
        ),
        make(
            "g7 coriolis",
            full(0.320, DragTableId::G7, 2960.0),
            rif(100.0, 9.0),
            1500.0,
            vec![],
            None,
            Some(AngularUnit::Degree.new(45.0)),
            Some(AngularUnit::Degree.new(90.0)),
        ),
        make(
            "g5 incline",
            full(0.250, DragTableId::G5, 2500.0),
            rif(200.0, 0.0),
            800.0,
            vec![],
            Some(AngularUnit::Degree.new(15.0)),
            None,
            None,
        ),
    ]
}

/// The first difference between two trajectories, `None` when they are bit-identical.
fn diff(a: &[TrajectoryPoint], b: &[TrajectoryPoint]) -> Option<String> {
    if a.len() != b.len() {
        return Some(format!("length {} vs {}", a.len(), b.len()));
    }
    for (i, (a, b)) in a.iter().zip(b).enumerate() {
        if a.drop.value_in(DistanceUnit::Meter) != b.drop.value_in(DistanceUnit::Meter) {
            return Some(format!("drop @{i}"));
        }
        if a.windage.value_in(DistanceUnit::Meter) != b.windage.value_in(DistanceUnit::Meter) {
            return Some(format!("windage @{i}"));
        }
        if a.velocity.value_in(VelocityUnit::FeetPerSecond)
            != b.velocity.value_in(VelocityUnit::FeetPerSecond)
        {
            return Some(format!("velocity @{i}"));
        }
        // C# compares `TimeSpan.Ticks`; the time is already truncated to whole ticks
        if a.time.value_in(TimeUnit::Second) != b.time.value_in(TimeUnit::Second) {
            return Some(format!("time @{i}"));
        }
    }
    None
}

/// C# `Parallel.For(0, iterations, MaxDegreeOfParallelism = threads, body)`: the iterations are
/// distributed over `threads` scoped threads; the errors the body reports are collected.
fn parallel_for(iterations: usize, threads: usize, body: impl Fn(usize) -> Option<String> + Sync) {
    let errors = Mutex::new(Vec::new());
    thread::scope(|s| {
        for worker in 0..threads {
            let body = &body;
            let errors = &errors;
            s.spawn(move || {
                for i in (worker..iterations).step_by(threads) {
                    if let Some(e) = body(i) {
                        errors.lock().unwrap().push(e);
                    }
                }
            });
        }
    });
    let errors = errors.into_inner().unwrap();
    assert!(errors.is_empty(), "{errors:#?}");
}

#[test]
fn shared_calculator_parallel_calculate_is_deterministic() {
    let cases = build_cases();
    let calculator = TrajectoryCalculator::default(); // one shared instance
    let calculate = |c: &Case| {
        calculator.calculate(
            &c.ammunition,
            &c.rifle,
            Some(&c.atmosphere),
            &c.shot,
            &c.wind,
            None,
        )
    };
    let baseline: Vec<Vec<TrajectoryPoint>> = cases.iter().map(|c| calculate(c).unwrap()).collect();

    const ITERATIONS: usize = 800;
    parallel_for(ITERATIONS, 8, |i| {
        let k = i % cases.len();
        let c = &cases[k];
        match calculate(c) {
            Ok(trajectory) => {
                diff(&trajectory, &baseline[k]).map(|d| format!("iter {i} [{}]: {d}", c.name))
            }
            Err(e) => Some(format!("iter {i}: {e:?} {e}")),
        }
    });
}

#[test]
fn shared_calculator_parallel_calculate_zero_parameters_is_deterministic() {
    let cases = build_cases();
    let calculator = TrajectoryCalculator::default();
    let zero = |c: &Case| {
        calculator.calculate_zero_parameters(
            &c.ammunition,
            Some(&c.atmosphere),
            &c.rifle,
            &c.rifle.zero,
            Some(&c.shot),
            &c.wind,
            None,
            None,
        )
    };
    let baseline: Vec<ZeroCalculatedParameters> = cases.iter().map(|c| zero(c).unwrap()).collect();

    // C# `double.Equals`: NaN equals NaN
    let same = |a: f64, b: f64| a == b || (a.is_nan() && b.is_nan());

    const ITERATIONS: usize = 800;
    parallel_for(ITERATIONS, 8, |i| {
        let k = i % cases.len();
        let c = &cases[k];
        match zero(c) {
            Ok(z) => {
                let mut errors = Vec::new();
                if z.zero_drop_adjustment.value_in(AngularUnit::MOA)
                    != baseline[k].zero_drop_adjustment.value_in(AngularUnit::MOA)
                {
                    errors.push(format!("iter {i} [{}]: drop zero", c.name));
                }
                let zw = z
                    .zero_windage_adjustment
                    .map_or(f64::NAN, |a| a.value_in(AngularUnit::MOA));
                let bw = baseline[k]
                    .zero_windage_adjustment
                    .map_or(f64::NAN, |a| a.value_in(AngularUnit::MOA));
                if !same(zw, bw) {
                    errors.push(format!("iter {i} [{}]: windage zero", c.name));
                }
                (!errors.is_empty()).then(|| errors.join("; "))
            }
            Err(e) => Some(format!("iter {i}: {e:?} {e}")),
        }
    });
}

/// The standard drag tables are process-wide singletons: concurrent lookups of the same id must
/// always return the identical (pointer-equal) instance, and never fail. Guards the lazy
/// initialization against a regression to per-call construction.
#[test]
fn drag_table_get_concurrent_returns_same_singleton_per_id() {
    let ids = [
        DragTableId::G1,
        DragTableId::G2,
        DragTableId::G5,
        DragTableId::G6,
        DragTableId::G7,
        DragTableId::G8,
        DragTableId::GI,
        DragTableId::GS,
        DragTableId::RA4,
    ];
    let expected: Vec<&'static DragTable> = ids
        .iter()
        .map(|&id| DragTable::standard(id).unwrap())
        .collect();

    let threads = thread::available_parallelism().map_or(1, |n| n.get());
    parallel_for(8000, threads, |i| {
        let k = i % ids.len();
        match DragTable::standard(ids[k]) {
            Ok(table) if std::ptr::eq(table, expected[k]) => None,
            Ok(_) => Some(format!("{}: different instance", ids[k])),
            Err(e) => Some(format!("{e:?} {e}")),
        }
    });
}
