//! Port of the C# `B1DragTest`.
//!
//! b1: a per-bullet effective ballistic-coefficient-vs-Mach curve (`bc_*.txt`), synthesized into
//! a custom drag table by [`DrgDragTable::from_bc_curve`] (C# `DrgDragTableFactory.Build`),
//! reproduces the Hornady 4DOF reference (`b1_*.txt`) far better than the published box BC.
//!
//! Unlike C#, `from_bc_curve` does not mutate the caller's entry: the ammunition stamped with
//! the GC form factor is taken from the returned table (`table.ammunition.ammunition`), which is
//! what the C# test uses after `Build` mutated `template.Ammunition`.

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

/// `bc_*.txt`: comment lines (`#`) ignored, the first real line is
/// `<base DragTableId>;<bullet diameter>`, the remaining lines are `mach;bc`. The diameter is
/// there because the synthesized curve is scaled by the bullet's sectional density; the
/// `b1_*.txt` trajectory templates carry only the weight.
fn load_bc_curve(name: &str) -> (DragTableId, Distance, Vec<BcAtMach>) {
    let text = reference_text(&format!("{name}.txt"));
    let mut base_id: Option<DragTableId> = None;
    let mut diameter: Distance = Measurement::zero();
    let mut knots = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(';').collect();
        if base_id.is_none() {
            base_id = Some(parts[0].parse().unwrap());
            diameter = m(parts[1]);
            continue;
        }
        knots.push(BcAtMach::new(
            dotnet::parse_float(parts[0], true).unwrap(),
            dotnet::parse_float(parts[1], true).unwrap(),
        ));
    }
    (base_id.expect("base table"), diameter, knots)
}

/// Synthesizes the drag table of `template`'s ammunition (C# `template.Ammunition.BulletDiameter
/// ??= diameter` + `DrgDragTableFactory.Build`).
fn synthesize(template: &mut Template, name: &str, bc_res: &str) -> DrgDragTable {
    let (base_table, diameter, knots) = load_bc_curve(bc_res);
    template.ammunition.bullet_diameter.get_or_insert(diameter);
    let entry = AmmunitionLibraryEntry {
        ammunition: template.ammunition.clone(),
        name: name.to_owned(),
        source: None,
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
    };
    DrgDragTable::from_bc_curve(entry, base_table, &knots).unwrap()
}

/// C# `InchTol`: `moa` at `yards` in inches, at least 0.001.
fn inch_tol(moa: f64, yards: f64) -> f64 {
    let t =
        Measurement::<AngularUnit>::convert(moa, AngularUnit::MOA, AngularUnit::InchesPer100Yards)
            * yards
            / 100.0;
    if t < 0.001 { 0.001 } else { t }
}

/// C# `MoaOf`: the angle of `inches` at `yards`, in MOA.
fn moa_of(inches: f64, yards: f64) -> f64 {
    Measurement::<AngularUnit>::convert(
        inches / (yards / 100.0),
        AngularUnit::InchesPer100Yards,
        AngularUnit::MOA,
    )
}

/// The distance of the last reference row, in yards.
fn max_yards(template: &Template) -> f64 {
    template
        .trajectory
        .last()
        .unwrap()
        .distance
        .value_in(DistanceUnit::Yard)
}

/// Each row: trajectory resource, bc-curve resource, velocity tolerance (relative), drop
/// tolerance (MOA), windage tolerance (MOA), assert drop?, and the minimum drop error (MOA) the
/// *published-BC* control run must exceed (guards that b1 closes a real gap; 0 = skip).
#[test]
fn synthesized_curve_matches_4dof() {
    let cases = [
        ("b1_eldx", "bc_eldx", 0.003, 0.10, 0.05, true, 0.5),
        ("b1_eldm", "bc_eldm", 0.003, 0.10, 0.05, true, 1.0),
        ("b1_eldm_10kft", "bc_eldm", 0.010, 0.10, 0.05, true, 0.5),
        ("b1_bthp", "bc_bthp", 0.030, 1.50, 0.05, true, 3.0),
        ("b1_bthp_hot", "bc_bthp", 0.030, 1.20, 0.05, true, 3.0),
        ("b1_bthp_3200", "bc_bthp", 0.035, 1.20, 0.05, true, 3.0),
        ("b1_bthp_7kft", "bc_bthp", 0.030, 1.50, 0.05, true, 3.0),
        // wind case: the drop carries 4DOF's vertical wind jump (not modeled) — assert the
        // velocity and the windage only
        ("b1_eldx_wind", "bc_eldx", 0.003, 0.0, 0.10, false, 0.0),
    ];
    for (
        traj_res,
        bc_res,
        vel_tol,
        drop_tol_moa,
        wind_tol_moa,
        assert_drop,
        min_published_drop_moa,
    ) in cases
    {
        let mut template = Template::load(traj_res);
        let calculator = TrajectoryCalculator::default();
        let max_yd = max_yards(&template);
        let winds = template.winds();

        // synthesized-drg run: the factory scales the curve by the bullet's sectional density
        // and stamps the ammunition with the matching GC form factor, replacing the published BC
        let table = synthesize(&mut template, traj_res, bc_res);
        let ammunition = &table.ammunition.ammunition;

        let mut shot =
            ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(max_yd));
        shot.zero_drop_adjustment = zero(
            &calculator,
            ammunition,
            &template.atmosphere,
            &template.rifle,
            Some(&table.table),
        )
        .zero_drop_adjustment;
        let traj = calculator
            .calculate(
                ammunition,
                &template.rifle,
                Some(&template.atmosphere),
                &shot,
                &winds,
                Some(&table.table),
            )
            .unwrap();

        assert_eq!(
            traj.len(),
            template.trajectory.len(),
            "{traj_res}: row count"
        );
        for (p, r) in traj.iter().zip(&template.trajectory) {
            let yd = r.distance.value_in(DistanceUnit::Yard);
            let ref_v = r.velocity.value();
            approx(
                p.velocity.value_in(r.velocity.unit()),
                ref_v,
                ref_v * vel_tol,
                &format!("{traj_res}: vel@{yd:.0}"),
            );
            if yd <= 0.0 {
                continue;
            }
            if assert_drop {
                approx(
                    p.drop.value_in(DistanceUnit::Inch),
                    r.drop.value_in(DistanceUnit::Inch),
                    inch_tol(drop_tol_moa, yd),
                    &format!("{traj_res}: drop@{yd:.0}"),
                );
            }
            approx(
                p.windage.value_in(DistanceUnit::Inch),
                r.windage.value_in(DistanceUnit::Inch),
                inch_tol(wind_tol_moa, yd),
                &format!("{traj_res}: wind@{yd:.0}"),
            );
        }

        // control: the published-BC (plain 3DOF) run must be materially worse than the
        // synthesized curve — proves b1 closes a real drag-data gap, not a trivial pass
        if min_published_drop_moa > 0.0 {
            // fresh load keeps the published BC
            let control = Template::load(traj_res);
            let mut cshot =
                ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(max_yd));
            cshot.zero_drop_adjustment = zero(
                &calculator,
                &control.ammunition,
                &control.atmosphere,
                &control.rifle,
                None,
            )
            .zero_drop_adjustment;
            let ctrl = calculator
                .calculate(
                    &control.ammunition,
                    &control.rifle,
                    Some(&control.atmosphere),
                    &cshot,
                    &winds,
                    None,
                )
                .unwrap();
            let mut max_ctrl_drop_moa: f64 = 0.0;
            for (i, point) in ctrl.iter().enumerate() {
                let yd = control.trajectory[i].distance.value_in(DistanceUnit::Yard);
                if yd <= 0.0 {
                    continue;
                }
                let err = (point.drop.value_in(DistanceUnit::Inch)
                    - control.trajectory[i].drop.value_in(DistanceUnit::Inch))
                .abs();
                max_ctrl_drop_moa = max_ctrl_drop_moa.max(moa_of(err, yd));
            }
            assert!(
                max_ctrl_drop_moa > min_published_drop_moa,
                "{traj_res}: the published-BC 3DOF run should be materially worse than the \
                 synthesized curve: expected > {min_published_drop_moa} MOA, got {max_ctrl_drop_moa}"
            );
        }
    }
}

/// Aerodynamic (crosswind) jump — Litz Applied Ballistics Eq 5.4 (C# `CLAUDE/AERO_JUMP.md`).
/// The b1_eldx_wind drop gap is exactly this: 4DOF's "drop" carries a vertical crosswind jump.
/// b1_eldx_wind_twist is b1_eldx_wind + 1:7" twist and the bullet dimensions (so Sg — hence the
/// jump — can be computed); b1_eldx_wind (no twist/dims) is the jump-off baseline. Both run on
/// the synthesized (b1) drag curve, so the only remaining drop gap is the jump.
#[test]
fn aerodynamic_jump_closes_hornady_wind_drop_gap() {
    // Hornady 4DOF drop (with jump)
    let reference = Template::load("b1_eldx_wind_twist");
    // twist + dims ⇒ jump modelled
    let with_jump = run_synth(Template::load("b1_eldx_wind_twist"), None, None);
    // no dims ⇒ jump absent
    let no_jump = run_synth(Template::load("b1_eldx_wind"), None, None);

    let mut max_err_with: f64 = 0.0;
    let mut max_err_no: f64 = 0.0;
    let mut jump_moa_min = f64::MAX;
    let mut jump_moa_max: f64 = 0.0;
    for i in 0..with_jump.len() {
        let yd = reference.trajectory[i]
            .distance
            .value_in(DistanceUnit::Yard);
        if yd <= 0.0 {
            continue;
        }
        let ref_drop = reference.trajectory[i].drop.value_in(DistanceUnit::Inch);
        max_err_with = max_err_with.max(moa_of(
            (with_jump[i].drop.value_in(DistanceUnit::Inch) - ref_drop).abs(),
            yd,
        ));
        max_err_no = max_err_no.max(moa_of(
            (no_jump[i].drop.value_in(DistanceUnit::Inch) - ref_drop).abs(),
            yd,
        ));
        let jump_moa = moa_of(
            with_jump[i].drop.value_in(DistanceUnit::Inch)
                - no_jump[i].drop.value_in(DistanceUnit::Inch),
            yd,
        );
        jump_moa_min = jump_moa_min.min(jump_moa);
        jump_moa_max = jump_moa_max.max(jump_moa);
    }

    // the unmodeled jump is a real, large drop gap vs 4DOF...
    assert!(
        max_err_no > 0.6,
        "the unmodeled crosswind jump is a real ~0.8 MOA drop gap: expected > 0.6, got {max_err_no}"
    );
    // ...that the aerodynamic jump largely closes; the residual is the Litz-Eq5.4-vs-4DOF model
    // difference
    assert!(
        max_err_with < 0.25,
        "aerodynamic jump closes most of the drop gap: expected < 0.25, got {max_err_with}"
    );
    assert!(
        max_err_with < max_err_no * 0.4,
        "with-jump is materially better than without: {max_err_with} vs {max_err_no} * 0.4"
    );

    // the jump is a constant angle at all ranges and matches Litz Eq 5.4 for this
    // bullet/crosswind (Sg from the same Miller calculation the engine uses)
    let sg = miller_sg(220.0, 0.308, 7.0, 1.630, 2600.0, 29.92, 59.0);
    let expect_jump_moa = (0.01 * sg - 0.0024 * (1.630 / 0.308) + 0.032) * 20.0; // Eq 5.4 × 20 mph
    approx(
        jump_moa_min,
        jump_moa_max,
        0.005,
        "jump is range-independent (constant angle)",
    );
    approx(
        jump_moa_max,
        expect_jump_moa,
        0.02,
        "jump magnitude matches Litz Eq 5.4",
    );
}

/// The jump at 1000 yd (MOA): the synthesized run of b1_eldx_wind_twist (jump on) minus that of
/// b1_eldx_wind (jump off, no dims) under the same `winds`.
fn jump_moa_at_1000(winds: &[Wind], twist: Option<TwistDirection>) -> f64 {
    let on = run_synth(Template::load("b1_eldx_wind_twist"), Some(winds), twist);
    let off = run_synth(Template::load("b1_eldx_wind"), Some(winds), None);
    let i = on
        .iter()
        .position(|p| (p.distance.value_in(DistanceUnit::Yard) - 1000.0).abs() < 1.0)
        .expect("row at 1000 yd");
    moa_of(
        on[i].drop.value_in(DistanceUnit::Inch) - off[i].drop.value_in(DistanceUnit::Inch),
        1000.0,
    )
}

/// Structural guards: linearity in crosswind, sign by wind side and twist direction, zero for a
/// pure head/tailwind. Bullet/rifle config comes from the b1_eldx_wind_twist template; only the
/// scenario wind (and, for one case, the twist direction under test) is varied.
#[test]
fn aerodynamic_jump_structural_properties() {
    let jump = |wind_mph: f64, dir_deg: f64, twist: Option<TwistDirection>| {
        let winds = [Wind::new(
            VelocityUnit::MilesPerHour.new(wind_mph),
            AngularUnit::Degree.new(dir_deg),
        )];
        jump_moa_at_1000(&winds, twist)
    };

    let right20 = jump(20.0, 90.0, None); // wind from right, template's right twist
    let right10 = jump(10.0, 90.0, None);
    let left20 = jump(20.0, 270.0, None); // wind from left
    let left_twist20 = jump(20.0, 90.0, Some(TwistDirection::Left)); // flip twist under test
    let head20 = jump(20.0, 0.0, None); // pure tail/headwind axis

    assert!(
        right20 > 0.0,
        "right twist + wind from right ⇒ jump up (drop less negative): got {right20}"
    );
    approx(
        right10,
        right20 / 2.0,
        0.01,
        "jump is linear in crosswind speed",
    );
    approx(
        left20,
        -right20,
        0.01,
        "wind from the left flips the vertical sign",
    );
    approx(
        left_twist20,
        -right20,
        0.01,
        "left-hand twist flips the vertical sign",
    );
    approx(
        head20,
        0.0,
        1e-6,
        "a pure head/tailwind has no crosswind component ⇒ no jump",
    );
}

/// The aerodynamic jump is a muzzle transient, so it must be driven by the wind zone at the
/// muzzle (the first zone) and be unaffected by downrange zones.
#[test]
fn aerodynamic_jump_uses_muzzle_wind_zone() {
    let deg90 = AngularUnit::Degree.new(90.0);
    let to200 = DistanceUnit::Yard.new(200.0);
    let w = |mph: f64, max: Option<Distance>| match max {
        Some(max) => Wind::up_to(VelocityUnit::MilesPerHour.new(mph), deg90, max),
        None => Wind::new(VelocityUnit::MilesPerHour.new(mph), deg90),
    };

    let single = jump_moa_at_1000(&[w(20.0, None)], None);
    // windy to 200 yd, calm after
    let muzzle_windy = jump_moa_at_1000(&[w(20.0, Some(to200)), w(0.0, None)], None);
    // calm to 200 yd, windy after
    let muzzle_calm = jump_moa_at_1000(&[w(0.0, Some(to200)), w(20.0, None)], None);

    assert!(
        single > 0.5,
        "sanity: the muzzle-windy jump is a real, sizable value: got {single}"
    );
    approx(
        muzzle_windy,
        single,
        0.005,
        "jump is set by the muzzle wind zone; a downrange zone must not change it",
    );
    approx(
        muzzle_calm,
        0.0,
        1e-6,
        "no crosswind at the muzzle ⇒ no aerodynamic jump, even if a later zone is windy",
    );
}

/// Miller stability with Litz's velocity + temperature/pressure corrections (mirrors the
/// engine's stability calculation) — used to predict Eq 5.4 above.
fn miller_sg(
    grains: f64,
    dia_in: f64,
    twist_in: f64,
    len_in: f64,
    mv_fps: f64,
    pres_in_hg: f64,
    temp_f: f64,
) -> f64 {
    let t = twist_in / dia_in;
    let l = len_in / dia_in;
    let sd = 30.0 * grains / (t * t * dia_in * dia_in * dia_in * l * (1.0 + l * l));
    let fv = (mv_fps / 2800.0).powf(1.0 / 3.0);
    let ftp = ((temp_f + 460.0) / (59.0 + 460.0)) * (29.92 / pres_in_hg);
    sd * fv * ftp
}

/// Runs a template on the synthesized (GC) b1 drag curve of `bc_eldx` (C# `RunSynth`). The
/// bullet, rifle and atmosphere come from the template; `winds` overrides the scenario wind
/// (default: the template's own); `twist_override` flips only the twist direction (reusing the
/// template's step).
fn run_synth(
    mut template: Template,
    winds: Option<&[Wind]>,
    twist_override: Option<TwistDirection>,
) -> Vec<TrajectoryPoint> {
    let calculator = TrajectoryCalculator::default();
    let max_yd = max_yards(&template);

    let rifle = match twist_override {
        None => template.rifle.clone(),
        Some(direction) => Rifle::with_rifling(
            template.rifle.sight.clone(),
            template.rifle.zero.clone(),
            Rifling::new(
                template.rifle.rifling.as_ref().unwrap().rifling_step,
                direction,
            ),
        ),
    };

    let table = synthesize(&mut template, "eldx", "bc_eldx");
    let ammunition = &table.ammunition.ammunition;
    let mut shot =
        ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(max_yd));
    shot.zero_drop_adjustment = zero(
        &calculator,
        ammunition,
        &template.atmosphere,
        &rifle,
        Some(&table.table),
    )
    .zero_drop_adjustment;
    let template_winds = template.winds();
    let winds = winds.unwrap_or(&template_winds);
    calculator
        .calculate(
            ammunition,
            &rifle,
            Some(&template.atmosphere),
            &shot,
            winds,
            Some(&table.table),
        )
        .unwrap()
}
