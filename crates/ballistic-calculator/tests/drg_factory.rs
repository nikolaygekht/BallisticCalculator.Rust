//! Port of the C# `DrgDragTableFactoryTest`: custom (`GC`) tables synthesized from a BC-vs-Mach
//! profile (`DrgDragTable::from_bc_curve`, C# `DrgDragTableFactory.Build`) and `.drg` files:
//! header reading, saving and reopening.
//!
//! Unlike C#, `from_bc_curve` takes the entry by value and returns the stamped `GC` form-factor
//! ammunition in the table's `.ammunition.ammunition`, so the assertions the C# tests make on
//! the mutated input entry are made on the returned table's entry here.
//!
//! C# `Save` + `Open` over a `MemoryStream` is `DrgDragTable::write` into a `Vec<u8>` +
//! `DrgDragTable::read` here.
//!
//! Not portable: the `null` entry / `null` knots cases of `Build_GuardsBadInput`, and its entry
//! without ammunition (`AmmunitionLibraryEntry { Name = "no-ammo" }`) — a Rust entry always has
//! ammunition; the missing weight and diameter cases that follow it are ported.

mod common;

use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

fn sample_entry() -> AmmunitionLibraryEntry {
    AmmunitionLibraryEntry {
        name: "test-bullet".to_owned(),
        source: Some("unit-test".to_owned()),
        caliber: None,
        ammunition_type: None,
        barrel_length: None,
        ammunition: Ammunition::with_dimensions(
            WeightUnit::Grain.new(168.0),
            BallisticCoefficient::new(1.0, DragTableId::GC),
            VelocityUnit::FeetPerSecond.new(2700.0),
            DistanceUnit::Inch.new(0.308),
            DistanceUnit::Inch.new(1.215),
        ),
    }
}

/// The sectional density of the sample bullet: the scale the synthesized curve is on.
const SAMPLE_SD: f64 = 168.0 / 7000.0 / (0.308 * 0.308);

fn is_invalid_argument(result: Result<DrgDragTable, ballistic_calculator::Error>) -> bool {
    matches!(result, Err(ballistic_calculator::Error::InvalidArgument(_)))
}

/// A flat BC(M) = k must produce Cd(M) = Cd_base(M) / k * SD at every base node, and the entry
/// must come back carrying the form factor of one that curve is run with.
#[test]
fn flat_bc_scales_base_curve() {
    let k = 0.5;
    let base_curve = DragTable::standard(DragTableId::G7).unwrap();
    let table = DrgDragTable::from_bc_curve(
        sample_entry(),
        DragTableId::G7,
        &[BcAtMach::new(0.0, k), BcAtMach::new(5.0, k)],
    )
    .unwrap();

    assert_eq!(table.table.len(), base_curve.len());
    for (node, base) in table.table.nodes().iter().zip(base_curve.nodes()) {
        assert_eq!(node.mach(), base.mach());
        approx(
            node.drag_coefficient(),
            base.drag_coefficient() / k * SAMPLE_SD,
            1e-12,
            &format!("cd@M{}", base.mach()),
        );
    }

    // C# asserts on the mutated input entry; here the stamped entry is the returned one
    let ammo = &table.ammunition.ammunition;
    assert_eq!(
        ammo.ballistic_coefficient.value_type,
        BallisticCoefficientValueType::FormFactor
    );
    assert_eq!(ammo.ballistic_coefficient.value, 1.0);
    assert_eq!(ammo.ballistic_coefficient.table, DragTableId::GC);
    // and that form factor resolves to the sectional density the curve was scaled by
    approx(
        ammo.ballistic_coefficient_value().unwrap(),
        SAMPLE_SD,
        1e-12,
        "bc",
    );
}

fn test_rifle() -> Rifle {
    Rifle::new(
        Sight {
            sight_height: DistanceUnit::Inch.new(1.5),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        },
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    )
}

/// Running the synthesized (flat-BC) table with BC = 1.0 must reproduce the standard table run
/// with BC = k, to well within measurement noise.
#[test]
fn flat_bc_reproduces_standard_trajectory() {
    let k = 0.475;
    let cal = TrajectoryCalculator::default();
    let rifle = test_rifle();
    let atmo = Atmosphere::default();

    let ammo_std = Ammunition::new(
        WeightUnit::Grain.new(168.0),
        BallisticCoefficient::new(k, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(2700.0),
    );

    let table = DrgDragTable::from_bc_curve(
        sample_entry(),
        DragTableId::G7,
        &[BcAtMach::new(0.0, k), BcAtMach::new(5.0, k)],
    )
    .unwrap();
    // GC with the form factor of one the factory stamped (C#: the mutated input entry)
    let ammo_gc = &table.ammunition.ammunition;

    let shot_for = |a: &Ammunition, t: Option<&DragTable>| {
        let mut shot = ShotParameters::new(
            DistanceUnit::Yard.new(100.0),
            DistanceUnit::Yard.new(1000.0),
        );
        shot.zero_drop_adjustment = cal
            .calculate_zero_parameters(a, Some(&atmo), &rifle, &rifle.zero, None, &[], t, None)
            .unwrap()
            .zero_drop_adjustment;
        shot
    };

    let traj_std = cal
        .calculate(
            &ammo_std,
            &rifle,
            Some(&atmo),
            &shot_for(&ammo_std, None),
            &[],
            None,
        )
        .unwrap();
    let traj_gc = cal
        .calculate(
            ammo_gc,
            &rifle,
            Some(&atmo),
            &shot_for(ammo_gc, Some(&table.table)),
            &[],
            Some(&table.table),
        )
        .unwrap();

    assert_eq!(traj_gc.len(), traj_std.len());
    for (gc, std) in traj_gc.iter().zip(&traj_std) {
        let at = format!("@{:.0}", std.distance);
        approx(
            gc.velocity.value_in(VelocityUnit::FeetPerSecond),
            std.velocity.value_in(VelocityUnit::FeetPerSecond),
            0.05,
            &format!("velocity {at}"),
        );
        approx(
            gc.drop.value_in(DistanceUnit::Inch),
            std.drop.value_in(DistanceUnit::Inch),
            0.02,
            &format!("drop {at}"),
        );
    }
}

/// The bullet length and the source are optional in the header: when they are missing (or
/// zeroed, as older versions of Save wrote them) the load must not fail.
#[test]
fn save_omitted_length_and_source() {
    let text = "CFM, no-metadata, 0.01089, 0.00782,0,\n0.14 0\n0.30 1\n0.25 5\n";
    let table = DrgDragTable::read(text.as_bytes()).unwrap();

    assert_eq!(table.ammunition.name, "no-metadata");
    assert!(table.ammunition.ammunition.bullet_length.is_none());
    assert_eq!(table.ammunition.source.as_deref(), Some("drg file"));
}

/// BC is interpolated linearly between knots and held flat beyond them.
#[test]
fn bc_interpolates_between_knots() {
    // two knots at Mach 1 (BC 0.2) and Mach 2 (BC 0.4); at Mach 1.5 BC = 0.3
    let table = DrgDragTable::from_bc_curve(
        sample_entry(),
        DragTableId::G1,
        &[BcAtMach::new(1.0, 0.2), BcAtMach::new(2.0, 0.4)],
    )
    .unwrap();
    let base_curve = DragTable::standard(DragTableId::G1).unwrap();

    for (node, base) in table.table.nodes().iter().zip(base_curve.nodes()) {
        let m = base.mach();
        let expected_bc = if m <= 1.0 {
            0.2
        } else if m >= 2.0 {
            0.4
        } else {
            0.2 + (m - 1.0) * 0.2
        };
        approx(
            node.drag_coefficient(),
            base.drag_coefficient() / expected_bc * SAMPLE_SD,
            1e-12,
            &format!("cd@M{m}"),
        );
    }
}

/// C# `Save` + `Open` through memory.
fn save_and_open(table: &DrgDragTable) -> DrgDragTable {
    let mut stream = Vec::new();
    table.write(&mut stream).unwrap();
    DrgDragTable::read(&stream[..]).unwrap()
}

/// Synthesize -> Save -> Open must round-trip the points and ammo metadata.
#[test]
fn save_round_trips() {
    let entry = sample_entry();
    let knots = [
        BcAtMach::new(0.0, 0.30),
        BcAtMach::new(1.0, 0.28),
        BcAtMach::new(3.0, 0.33),
    ];
    let table = DrgDragTable::from_bc_curve(entry.clone(), DragTableId::G1, &knots).unwrap();

    let reopened = save_and_open(&table);

    assert_eq!(reopened.table.len(), table.table.len());
    for (r, t) in reopened.table.nodes().iter().zip(table.table.nodes()) {
        approx(r.mach(), t.mach(), 1e-9, "mach");
        approx(r.drag_coefficient(), t.drag_coefficient(), 1e-9, "cd");
    }
    let ammo = &reopened.ammunition.ammunition;
    assert_eq!(reopened.ammunition.name, "test-bullet");
    approx(
        ammo.weight.value_in(WeightUnit::Kilogram),
        entry.ammunition.weight.value_in(WeightUnit::Kilogram),
        1e-9,
        "weight",
    );
    approx(
        ammo.bullet_diameter.unwrap().value_in(DistanceUnit::Meter),
        entry
            .ammunition
            .bullet_diameter
            .unwrap()
            .value_in(DistanceUnit::Meter),
        1e-9,
        "diameter",
    );
    let length = ammo.bullet_length.expect("bullet length");
    approx(
        length.value_in(DistanceUnit::Meter),
        entry
            .ammunition
            .bullet_length
            .unwrap()
            .value_in(DistanceUnit::Meter),
        1e-9,
        "length",
    );
    assert_eq!(reopened.ammunition.source.as_deref(), Some("unit-test"));
}

/// A real 3rd-party .drg (BRL header, radar data) must survive Open -> Save -> Open.
#[test]
fn real_drg_file_save_round_trips() {
    let original = reference_drg("sierra_168_brl.drg");
    let reopened = save_and_open(&original);

    assert_eq!(reopened.table.len(), original.table.len());
    for (r, o) in reopened.table.nodes().iter().zip(original.table.nodes()) {
        approx(r.mach(), o.mach(), 1e-9, "mach");
        approx(r.drag_coefficient(), o.drag_coefficient(), 1e-9, "cd");
    }
    let original_ammo = &original.ammunition.ammunition;
    let reopened_ammo = &reopened.ammunition.ammunition;
    assert_eq!(reopened.ammunition.name, original.ammunition.name);
    approx(
        reopened_ammo.weight.value_in(WeightUnit::Kilogram),
        original_ammo.weight.value_in(WeightUnit::Kilogram),
        1e-9,
        "weight",
    );
    approx(
        reopened_ammo
            .bullet_diameter
            .unwrap()
            .value_in(DistanceUnit::Meter),
        original_ammo
            .bullet_diameter
            .unwrap()
            .value_in(DistanceUnit::Meter),
        1e-9,
        "diameter",
    );

    // the 5th and the 6th header fields of the reference file: length in meters and the data
    // source
    let length = original_ammo.bullet_length.expect("bullet length");
    approx(
        length.value_in(DistanceUnit::Meter),
        0.03114,
        1e-9,
        "length",
    );
    assert_eq!(original.ammunition.source.as_deref(), Some("Radar Data"));

    approx(
        reopened_ammo
            .bullet_length
            .expect("bullet length")
            .value_in(DistanceUnit::Meter),
        length.value_in(DistanceUnit::Meter),
        1e-9,
        "length",
    );
    assert_eq!(reopened.ammunition.source, original.ammunition.source);
}

/// C# `Trajectory`: zeroed at 100 yd, 100..1000 yd every 100 yd, standard atmosphere.
fn trajectory(ammunition: &Ammunition, table: &DragTable) -> Vec<TrajectoryPoint> {
    let cal = TrajectoryCalculator::default();
    let rifle = test_rifle();
    let atmo = Atmosphere::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(100.0),
        DistanceUnit::Yard.new(1000.0),
    );
    let zero = cal
        .calculate_zero_parameters(
            ammunition,
            Some(&atmo),
            &rifle,
            &rifle.zero,
            None,
            &[],
            Some(table),
            None,
        )
        .unwrap();
    shot.apply(&zero);
    cal.calculate(ammunition, &rifle, Some(&atmo), &shot, &[], Some(table))
        .unwrap()
}

/// The point of putting the synthesized curve on the physical (drg) scale: a table built from a
/// BC profile is a drg file like any other, so writing it out and reading it back gives the
/// same drag curve, the same effective ballistic coefficient and the same trajectory.
#[test]
fn build_save_open_produces_the_same_trajectory() {
    let table = DrgDragTable::from_bc_curve(
        sample_entry(),
        DragTableId::G7,
        &[
            BcAtMach::new(0.8, 0.21),
            BcAtMach::new(1.6, 0.23),
            BcAtMach::new(3.0, 0.25),
        ],
    )
    .unwrap();
    // C#: the entry Build stamped with the GC form factor of one
    let built_ammo = &table.ammunition.ammunition;

    let mut reopened = save_and_open(&table);

    // the curve itself survives exactly - Save writes round-trippable doubles
    assert_eq!(reopened.table.len(), table.table.len());
    for (r, t) in reopened.table.nodes().iter().zip(table.table.nodes()) {
        assert_eq!(r.mach(), t.mach());
        assert_eq!(r.drag_coefficient(), t.drag_coefficient());
    }

    // ... and so does the ballistic coefficient the engine derives from the pair
    approx(
        reopened
            .ammunition
            .ammunition
            .ballistic_coefficient_value()
            .unwrap(),
        built_ammo.ballistic_coefficient_value().unwrap(),
        1e-9,
        "bc",
    );

    // the drg header has no slot for the muzzle velocity, so restore it before comparing
    reopened.ammunition.ammunition.muzzle_velocity = built_ammo.muzzle_velocity;

    let built = trajectory(built_ammo, &table.table);
    let loaded = trajectory(&reopened.ammunition.ammunition, &reopened.table);

    assert_eq!(loaded.len(), built.len());
    for (l, b) in loaded.iter().zip(&built) {
        approx(
            l.velocity.value_in(VelocityUnit::FeetPerSecond),
            b.velocity.value_in(VelocityUnit::FeetPerSecond),
            1e-6,
            &format!("velocity@{}", b.distance),
        );
        approx(
            l.drop.value_in(DistanceUnit::Inch),
            b.drop.value_in(DistanceUnit::Inch),
            1e-6,
            &format!("drop@{}", b.distance),
        );
    }
}

#[test]
fn build_guards_bad_input() {
    let ok = [BcAtMach::new(0.0, 0.3)];

    // C#: null entry / null knots — not representable
    assert!(is_invalid_argument(DrgDragTable::from_bc_curve(
        sample_entry(),
        DragTableId::GC,
        &ok
    )));
    assert!(is_invalid_argument(DrgDragTable::from_bc_curve(
        sample_entry(),
        DragTableId::G7,
        &[]
    )));
    assert!(is_invalid_argument(DrgDragTable::from_bc_curve(
        sample_entry(),
        DragTableId::G7,
        &[BcAtMach::new(1.0, 0.0)]
    )));

    // the weight and the diameter set the scale of the curve, so they are required
    // (C#: an entry without ammunition — not representable)
    let mut no_diameter = sample_entry();
    no_diameter.ammunition.bullet_diameter = None;
    assert!(is_invalid_argument(DrgDragTable::from_bc_curve(
        no_diameter,
        DragTableId::G7,
        &ok
    )));

    let mut no_weight = sample_entry();
    no_weight.ammunition.weight = Measurement::zero();
    assert!(is_invalid_argument(DrgDragTable::from_bc_curve(
        no_weight,
        DragTableId::G7,
        &ok
    )));
}

/// The format has two header tags in the wild, CFM and BRL, and they mean the same table: the
/// reader must accept either and read them identically.
#[test]
fn cfm_and_brl_headers_read_identically() {
    let body = "0.14 0\n0.43 1\n0.35 2\n0.32 2.5\n";
    let header = " a bullet, 0.01089, 0.00782, 0.03114, Radar Data";
    let parse = |tag: &str| DrgDragTable::read(format!("{tag},{header}\n{body}").as_bytes());

    let cfm = parse("CFM").unwrap();
    let brl = parse("BRL").unwrap();

    assert_eq!(brl.table.len(), cfm.table.len());
    for (b, c) in brl.table.nodes().iter().zip(cfm.table.nodes()) {
        assert_eq!(b.mach(), c.mach());
        assert_eq!(b.drag_coefficient(), c.drag_coefficient());
    }
    assert_eq!(brl.ammunition.name, cfm.ammunition.name);
    assert_eq!(brl.ammunition.source, cfm.ammunition.source);
    assert_eq!(
        brl.ammunition.ammunition.ballistic_coefficient_value(),
        cfm.ammunition.ammunition.ballistic_coefficient_value()
    );

    // an unknown tag is still rejected
    assert!(matches!(
        parse("XYZ"),
        Err(ballistic_calculator::Error::InvalidDrgFile(_))
    ));
}

/// Third-party drg compatibility, both directions. A real BRL radar file holds the projectile's
/// physical drag coefficient and is run with a form factor of one; inverting it into a
/// BC-vs-Mach profile and feeding that back through the factory must return the very same
/// curve. If the factory were on any other scale this could not hold.
#[test]
fn real_drg_file_inverts_and_rebuilds_to_the_same_curve() {
    let file = reference_drg("sierra_168_brl.drg");

    let ammo = &file.ammunition.ammunition;
    let sd = ammo.weight.value_in(WeightUnit::Grain)
        / 7000.0
        / ammo
            .bullet_diameter
            .unwrap()
            .value_in(DistanceUnit::Inch)
            .powf(2.0);
    // the file pairs with a form factor of one, so its effective BC is that sectional density
    approx(ammo.ballistic_coefficient_value().unwrap(), sd, 1e-12, "bc");

    let cd_at = |table: &DragTable, mach: f64| table.nodes()[table.find(mach)].calculate_drag(mach);

    // BC(M) = SD * Cd_base(M) / Cd_file(M), sampled on the base curve's own grid inside the
    // range the file covers, so the two interpolations are compared at shared nodes
    let g7 = DragTable::standard(DragTableId::G7).unwrap();
    let mach_max = file.table.nodes()[file.table.len() - 1].mach();
    let mut knots = Vec::new();
    let mut nodes = Vec::new();
    for node in g7.nodes() {
        let mach = node.mach();
        if mach <= 0.0 || mach > mach_max {
            continue;
        }
        let cd_file = cd_at(&file.table, mach);
        knots.push(BcAtMach::new(mach, sd * node.drag_coefficient() / cd_file));
        nodes.push(mach);
    }
    assert!(
        knots.len() > 20,
        "the sample file spans a usable Mach range ({} knots)",
        knots.len()
    );

    let rebuilt = DrgDragTable::from_bc_curve(
        AmmunitionLibraryEntry {
            name: file.ammunition.name.clone(),
            source: None,
            caliber: None,
            ammunition_type: None,
            barrel_length: None,
            ammunition: ammo.clone(),
        },
        DragTableId::G7,
        &knots,
    )
    .unwrap();

    for mach in nodes {
        let expected = cd_at(&file.table, mach);
        approx(
            cd_at(&rebuilt.table, mach),
            expected,
            expected.abs() * 1e-9,
            &format!("cd@M{mach}"),
        );
    }
}
