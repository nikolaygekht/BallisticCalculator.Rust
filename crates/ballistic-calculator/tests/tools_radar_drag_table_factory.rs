//! Port of the C# `Tools/RadarDragTableFactoryTest`.
//!
//! Not ported: `NullReadings_Throws` (a Rust slice cannot be null).

mod common;

use ballistic_calculator::tools::radar_drag_table_factory::{self, RadarReading};
use ballistic_calculator::*;
use common::*;
use gehtsoft_measurements::*;

const WEIGHT_GR: f64 = 168.0;
const DIAMETER_IN: f64 = 0.308;
const MUZZLE_FPS: f64 = 2700.0;
const REF_BC: f64 = 0.223;

fn rifle() -> Rifle {
    Rifle::new(
        Sight {
            sight_height: DistanceUnit::Inch.new(1.5),
            vertical_click: Some(Measurement::zero()),
            horizontal_click: Some(Measurement::zero()),
        },
        ZeroingParameters::new(DistanceUnit::Yard.new(100.0)),
    )
}

/// A reference G7 trajectory, and radar-like (distance, velocity) readings sampled from it.
fn reference(step_yd: f64, max_yd: f64) -> (Vec<TrajectoryPoint>, Vec<RadarReading>) {
    let ammo = Ammunition::new(
        WeightUnit::Grain.new(WEIGHT_GR),
        BallisticCoefficient::new(REF_BC, DragTableId::G7),
        VelocityUnit::FeetPerSecond.new(MUZZLE_FPS),
    );
    let rifle = rifle();
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(
        DistanceUnit::Yard.new(step_yd),
        DistanceUnit::Yard.new(max_yd),
    );
    shot.apply(&zero(&cal, &ammo, &atmo, &rifle, None));
    let traj = cal
        .calculate(&ammo, &rifle, Some(&atmo), &shot, &[], None)
        .unwrap();

    let readings = traj
        .iter()
        .map(|p| RadarReading::new(p.distance, p.velocity))
        .collect();
    (traj, readings)
}

fn default_reference() -> (Vec<TrajectoryPoint>, Vec<RadarReading>) {
    reference(10.0, 600.0)
}

fn build_table(readings: &[RadarReading]) -> Result<DrgDragTable, ballistic_calculator::Error> {
    radar_drag_table_factory::create(
        readings,
        WeightUnit::Grain.new(WEIGHT_GR),
        DistanceUnit::Inch.new(DIAMETER_IN),
        Some(&Atmosphere::default()),
        None,
        None,
        None,
    )
}

/// C# `table.Find(mach).CalculateDrag(mach)`.
fn drag_at(table: &DragTable, mach: f64) -> f64 {
    table.nodes()[table.find(mach)].calculate_drag(mach)
}

#[test]
fn round_trip_reproduces_reference_velocity() {
    let (reference, readings) = reference(10.0, 600.0);
    let table = build_table(&readings).unwrap();

    let ammo = &table.ammunition.ammunition; // GC, form-factor 1, weight + diameter, MV from data
    let rifle = rifle();
    let atmo = Atmosphere::default();
    let cal = TrajectoryCalculator::default();
    let mut shot = ShotParameters::new(DistanceUnit::Yard.new(50.0), DistanceUnit::Yard.new(600.0));
    shot.apply(&zero(&cal, ammo, &atmo, &rifle, Some(&table.table)));
    let rebuilt = cal
        .calculate(ammo, &rifle, Some(&atmo), &shot, &[], Some(&table.table))
        .unwrap();

    for p in &rebuilt {
        let ref_point = reference
            .iter()
            .find(|x| {
                (x.distance.value_in(DistanceUnit::Yard) - p.distance.value_in(DistanceUnit::Yard))
                    .abs()
                    < 0.5
            })
            .unwrap();
        let expected = ref_point.velocity.value_in(VelocityUnit::FeetPerSecond);
        approx(
            p.velocity.value_in(VelocityUnit::FeetPerSecond),
            expected,
            expected * 0.01,
            &format!("@{:.0}yd", p.distance.value_in(DistanceUnit::Yard)),
        );
    }
}

#[test]
fn recovers_physical_drag_coefficient() {
    let (_, readings) = reference(5.0, 600.0);
    let table = build_table(&readings).unwrap();

    // the physical Cd of this bullet is the G7 curve scaled by the form factor (SD / BC)
    let sd = WEIGHT_GR / 7000.0 / (DIAMETER_IN * DIAMETER_IN);
    let form_factor = sd / REF_BC;
    let g7 = DragTable::standard(DragTableId::G7).unwrap();

    for mach in [1.8, 2.0, 2.2] {
        let got = drag_at(&table.table, mach);
        let expected = drag_at(g7, mach) * form_factor;
        approx(got, expected, expected * 0.05, &format!("@M{mach}"));
    }
}

#[test]
fn produces_gc_table_with_bullet_metadata() {
    let (_, readings) = default_reference();
    let table = build_table(&readings).unwrap();

    assert_eq!(table.table.id(), DragTableId::GC);
    let ammo = &table.ammunition.ammunition;
    approx(
        ammo.weight.value_in(WeightUnit::Grain),
        WEIGHT_GR,
        1e-6,
        "weight",
    );
    approx(
        ammo.bullet_diameter.unwrap().value_in(DistanceUnit::Inch),
        DIAMETER_IN,
        1e-6,
        "diameter",
    );
    assert!(ammo.bullet_length.is_none());
    assert_eq!(table.ammunition.source.as_deref(), Some("radar data"));
}

/// The optional length and source must reach the entry and survive a drg round-trip.
#[test]
fn optional_length_and_source_are_preserved() {
    let (_, readings) = default_reference();
    let table = radar_drag_table_factory::create(
        &readings,
        WeightUnit::Grain.new(WEIGHT_GR),
        DistanceUnit::Inch.new(DIAMETER_IN),
        Some(&Atmosphere::default()),
        Some("168 SMK"),
        Some(DistanceUnit::Inch.new(1.226)),
        Some("LabRadar 2026-07-26"),
    )
    .unwrap();

    approx(
        table
            .ammunition
            .ammunition
            .bullet_length
            .unwrap()
            .value_in(DistanceUnit::Inch),
        1.226,
        1e-6,
        "length",
    );
    assert_eq!(
        table.ammunition.source.as_deref(),
        Some("LabRadar 2026-07-26")
    );
    assert_eq!(table.ammunition.name, "168 SMK");

    let mut stream = Vec::new();
    table.write(&mut stream).unwrap();
    let reopened = DrgDragTable::read(&stream[..]).unwrap();

    assert_eq!(reopened.ammunition.name, "168 SMK");
    approx(
        reopened
            .ammunition
            .ammunition
            .bullet_length
            .unwrap()
            .value_in(DistanceUnit::Inch),
        1.226,
        1e-6,
        "length",
    );
    assert_eq!(
        reopened.ammunition.source.as_deref(),
        Some("LabRadar 2026-07-26")
    );
}

#[test]
fn too_few_readings_throws() {
    let readings = [
        RadarReading::new(
            DistanceUnit::Yard.new(0.0),
            VelocityUnit::FeetPerSecond.new(2700.0),
        ),
        RadarReading::new(
            DistanceUnit::Yard.new(100.0),
            VelocityUnit::FeetPerSecond.new(2500.0),
        ),
    ];
    assert!(matches!(
        build_table(&readings),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
}

#[test]
fn non_decreasing_velocity_throws() {
    let readings = [
        RadarReading::new(
            DistanceUnit::Yard.new(0.0),
            VelocityUnit::FeetPerSecond.new(2700.0),
        ),
        RadarReading::new(
            DistanceUnit::Yard.new(100.0),
            VelocityUnit::FeetPerSecond.new(2500.0),
        ),
        RadarReading::new(
            DistanceUnit::Yard.new(200.0),
            VelocityUnit::FeetPerSecond.new(2550.0),
        ), // rises
    ];
    assert!(matches!(
        build_table(&readings),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
}

#[test]
fn non_positive_weight_throws() {
    let (_, readings) = default_reference();
    assert!(matches!(
        radar_drag_table_factory::create(
            &readings,
            WeightUnit::Grain.new(0.0),
            DistanceUnit::Inch.new(DIAMETER_IN),
            None,
            None,
            None,
            None,
        ),
        Err(ballistic_calculator::Error::InvalidArgument(_))
    ));
}
