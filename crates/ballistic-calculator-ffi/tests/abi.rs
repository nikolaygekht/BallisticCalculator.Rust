//! The C functions called through their C ABI (raw pointers, C strings), as a C program calls
//! them: the calling convention, the errors, and every function once. The results are checked
//! against the pure Rust layer of the JS facade (the same JSON).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use ballistic_calculator_ffi::*;
use ballistic_calculator_wasm::{files, measurement, reticle, tools, trajectory};
use serde::Serialize;
use serde::de::DeserializeOwned;

type Fn1 = unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> BcStatus;

/// Takes over an output string: its text, then frees it.
fn take(output: *mut c_char) -> Option<String> {
    if output.is_null() {
        return None;
    }
    let text = unsafe { CStr::from_ptr(output) }
        .to_str()
        .expect("UTF-8")
        .to_owned();
    unsafe { bc_free_string(output) };
    Some(text)
}

/// Calls a function of one text argument.
fn call(f: Fn1, input: &str) -> (BcStatus, String) {
    let input = CString::new(input).unwrap();
    let mut output = ptr::null_mut();
    let status = unsafe { f(input.as_ptr(), &mut output) };
    (status, take(output).expect("an output string"))
}

/// Calls a function of one text argument that must succeed.
fn ok(f: Fn1, input: &str) -> String {
    let (status, output) = call(f, input);
    assert_eq!(status, BcStatus::Ok, "{output}");
    output
}

/// Calls a function of no argument that must succeed.
fn ok0(f: unsafe extern "C" fn(*mut *mut c_char) -> BcStatus) -> String {
    let mut output = ptr::null_mut();
    let status = unsafe { f(&mut output) };
    let output = take(output).expect("an output string");
    assert_eq!(status, BcStatus::Ok, "{output}");
    output
}

/// The JSON the pure layer produces for `input` through `f`.
fn pure<I: DeserializeOwned, O: Serialize>(
    input: &str,
    f: impl FnOnce(&I) -> Result<O, ballistic_calculator_wasm::error::FacadeError>,
) -> String {
    serde_json::to_string(&f(&serde_json::from_str(input).unwrap()).unwrap()).unwrap()
}

fn data(path: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../tests/data/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

const AMMUNITION: &str = r#"{"weight":"220gr","ballisticCoefficient":"0.325G7","muzzleVelocity":"2600ft/s","bulletDiameter":"0.308in","bulletLength":"1.630in"}"#;
const RIFLE: &str = r#"{"sight":{"sightHeight":"1.5in"},"zero":{"distance":"100yd"},"rifling":{"riflingStep":"12in","direction":"right"}}"#;

fn zero_input() -> String {
    format!(r#"{{"ammunition":{AMMUNITION},"rifle":{RIFLE}}}"#)
}

/// A trajectory input zeroed with `bc_calculate_zero`.
fn trajectory_input(step: &str, maximum: &str) -> String {
    let zero: serde_json::Value =
        serde_json::from_str(&ok(bc_calculate_zero, &zero_input())).unwrap();
    format!(
        r#"{{"ammunition":{AMMUNITION},"rifle":{RIFLE},"shot":{{"step":"{step}","maximumDistance":"{maximum}","zeroDropAdjustment":{}}}}}"#,
        zero["zeroDropAdjustment"]
    )
}

// ---------------------------------------------------------------------------------------------
// the calling convention

#[test]
fn version_and_status_codes() {
    let version = unsafe { CStr::from_ptr(bc_version()) };
    assert_eq!(version.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
    let code = |n| {
        unsafe { CStr::from_ptr(bc_status_code(n)) }
            .to_str()
            .unwrap()
    };
    assert_eq!(code(0), "OK");
    assert_eq!(code(1), "INVALID_INPUT");
    assert_eq!(
        code(BcStatus::CustomDragTableRequired as i32),
        "CUSTOM_DRAG_TABLE_REQUIRED"
    );
    assert_eq!(code(99), "INTERNAL");
    assert_eq!(code(17), "UNKNOWN_TURRET_MARK");
    assert_eq!(code(19), "UNKNOWN_STATUS");
    assert_eq!(code(-1), "UNKNOWN_STATUS");
    // every number from 0 to 99 is a status with its own code, or unknown
    let mut codes: Vec<&str> = (0..100)
        .map(code)
        .filter(|c| *c != "UNKNOWN_STATUS")
        .collect();
    assert_eq!(codes.len(), 21);
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), 21);
}

#[test]
fn free_accepts_null() {
    unsafe { bc_free_string(ptr::null_mut()) };
}

#[test]
fn null_output_is_invalid_input() {
    let input = CString::new(zero_input()).unwrap();
    let status = unsafe { bc_calculate_zero(input.as_ptr(), ptr::null_mut()) };
    assert_eq!(status, BcStatus::InvalidInput);
    assert_eq!(
        unsafe { bc_ammunition_types(ptr::null_mut()) },
        BcStatus::InvalidInput
    );
}

#[test]
fn null_input_is_invalid_input() {
    let mut output = ptr::null_mut();
    let status = unsafe { bc_calculate_zero(ptr::null(), &mut output) };
    assert_eq!(status, BcStatus::InvalidInput);
    assert_eq!(take(output).unwrap(), "input: a null pointer");

    let mut output = ptr::null_mut();
    let unit = CString::new("m").unwrap();
    let status = unsafe { bc_convert_measurement(ptr::null(), unit.as_ptr(), &mut output) };
    assert_eq!(status, BcStatus::InvalidInput);
    assert_eq!(take(output).unwrap(), "value: a null pointer");
}

#[test]
fn input_that_is_not_utf8_is_invalid_input() {
    let input = CString::new(vec![b'{', 0xff, b'}']).unwrap();
    let mut output = ptr::null_mut();
    let status = unsafe { bc_calculate_zero(input.as_ptr(), &mut output) };
    assert_eq!(status, BcStatus::InvalidInput);
    assert!(take(output).unwrap().starts_with("input: not UTF-8 text"));
}

#[test]
fn bad_json_is_invalid_input() {
    for input in ["", "nonsense", "[]", r#"{"ammunition":{}}"#] {
        let (status, message) = call(bc_calculate_zero, input);
        assert_eq!(status, BcStatus::InvalidInput, "{input}");
        assert!(message.starts_with("input: "), "{message}");
    }
    let (_, message) = call(bc_calculate_zero, &format!(r#"{{"rifle":{RIFLE}}}"#));
    assert!(message.contains("missing field `ammunition`"), "{message}");
}

#[test]
fn errors_have_the_codes_and_messages_of_the_js_api() {
    let bad = zero_input().replace(r#""distance":"100yd""#, r#""distance":"100xyz""#);
    let (status, message) = call(bc_calculate_zero, &bad);
    assert_eq!(status, BcStatus::InvalidMeasurement);
    assert!(message.starts_with("rifle.zero.distance: "), "{message}");

    let gc = zero_input().replace("0.325G7", "0.3GC");
    assert_eq!(
        call(bc_calculate_zero, &gc).0,
        BcStatus::CustomDragTableRequired
    );
    assert_eq!(call(bc_read_drg, "nonsense").0, BcStatus::InvalidDrgFile);
    assert_eq!(call(bc_read_ammunition, "<x/>").0, BcStatus::InvalidXml);
    assert_eq!(call(bc_read_reticle, "not xml").0, BcStatus::InvalidXml);
}

#[test]
fn concurrent_calls() {
    let input = trajectory_input("50yd", "1000yd");
    let expected = ok(bc_calculate_trajectory, &input);
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..8)
            .map(|_| s.spawn(|| ok(bc_calculate_trajectory, &input)))
            .collect();
        for h in handles {
            assert_eq!(h.join().unwrap(), expected);
        }
    });
}

// ---------------------------------------------------------------------------------------------
// every function: the JSON of the pure layer

#[test]
fn zero_and_trajectory() {
    let zero = ok(bc_calculate_zero, &zero_input());
    assert_eq!(zero, pure(&zero_input(), trajectory::zero));
    let input = trajectory_input("100yd", "1000yd");
    let points = ok(bc_calculate_trajectory, &input);
    assert_eq!(points, pure(&input, trajectory::trajectory));
    let points: serde_json::Value = serde_json::from_str(&points).unwrap();
    assert_eq!(points.as_array().unwrap().len(), 11);
    // no output units: the distance in the base unit (m)
    let distance = measurement::convert_any(points[1]["distance"].as_str().unwrap(), "yd").unwrap();
    assert!((distance.1 - 100.0).abs() < 0.01, "{distance:?}");
}

#[test]
fn tools() {
    let input =
        r#"{"ballisticCoefficient":"0.325G7","targetTable":"G1","referenceVelocity":"2500ft/s"}"#;
    assert_eq!(
        ok(bc_convert_ballistic_coefficient, input),
        pure(input, tools::convert_bc)
    );

    let input = format!(r#"{{"ammunition":{AMMUNITION},"riflingStep":"7in"}}"#);
    let stability = ok(bc_barrel_twist_stability, &input);
    assert_eq!(stability, pure(&input, tools::stability));
    let factor = serde_json::from_str::<serde_json::Value>(&stability).unwrap()["stability"]
        .as_f64()
        .unwrap();
    assert!((factor - 2.78).abs() < 0.02, "{factor}");

    let input = format!(r#"{{"ammunition":{AMMUNITION},"targetStability":{factor}}}"#);
    assert_eq!(
        ok(bc_recommended_twist, &input),
        pure(&input, tools::twist_for)
    );

    let input = format!(r#"{{"ammunition":{AMMUNITION}}}"#);
    assert_eq!(
        ok(bc_recommend_twist, &input),
        pure(&input, tools::twist_range)
    );

    let input =
        r#"{"targetSpeed":"4m/s","movingDirection":"90°","timeOfFlight":"0.5s","range":"100m"}"#;
    assert_eq!(ok(bc_moving_target_lead, input), pure(input, tools::lead));

    let points: Vec<serde_json::Value> = serde_json::from_str(&ok(
        bc_calculate_trajectory,
        &trajectory_input("10yd", "600yd"),
    ))
    .unwrap();
    let corridor: Vec<serde_json::Value> = points
        .iter()
        .map(|p| serde_json::json!({ "distance": p["distance"], "drop": p["drop"] }))
        .collect();
    let input = serde_json::json!({ "trajectory": corridor, "vitalZoneSize": "8in" }).to_string();
    assert_eq!(
        ok(bc_point_blank_range, &input),
        pure(&input, tools::point_blank)
    );
}

#[test]
fn hit_probability() {
    let trajectory: serde_json::Value =
        serde_json::from_str(&trajectory_input("100yd", "500yd")).unwrap();
    let mut input = trajectory.clone();
    input["parameters"] = serde_json::json!({ "targetSize": "10in", "shots": 200, "seed": 42 });
    let input = input.to_string();
    let first = ok(bc_hit_probability, &input);
    assert_eq!(
        first,
        ok(bc_hit_probability, &input),
        "a seed is reproducible"
    );
    assert_eq!(first, pure(&input, |i| tools::hit(i, || unreachable!())));
    // without a seed: seeded from the OS
    let mut unseeded = trajectory;
    unseeded["parameters"] = serde_json::json!({ "targetSize": "10in", "shots": 200 });
    let result: serde_json::Value =
        serde_json::from_str(&ok(bc_hit_probability, &unseeded.to_string())).unwrap();
    assert_eq!(result["shots"].as_array().unwrap().len(), 200);
}

#[test]
fn drag_tables() {
    for name in ["reference/drg2.txt", "reference/sierra_168_brl.drg"] {
        let text = data(name);
        let table = ok(bc_read_drg, &text);
        assert_eq!(
            table,
            serde_json::to_string(&tools::drg(&text).unwrap()).unwrap()
        );
        let written = ok(bc_write_drg, &table);
        assert_eq!(
            written,
            files::write_drg_text(&serde_json::from_str(&table).unwrap()).unwrap()
        );
        // the written file reads back to the same table
        assert_eq!(ok(bc_read_drg, &written), table);
    }
    let input = r#"{"readings":[{"distance":"0m","velocity":"800m/s"},{"distance":"100m","velocity":"760m/s"},{"distance":"200m","velocity":"721m/s"},{"distance":"300m","velocity":"683m/s"}],"bulletWeight":"10g","bulletDiameter":"7.82mm"}"#;
    assert_eq!(ok(bc_radar_drag_table, input), pure(input, tools::radar));
}

/// A table that goes through JSON is the same table: the numbers are parsed exactly (serde_json
/// `float_roundtrip`; without it these points come back 1 ulp off and the `.drg` differs).
#[test]
fn json_numbers_are_exact() {
    let input = r#"{"readings":[{"distance":"0m","velocity":"808m/s"},{"distance":"100m","velocity":"766m/s"},{"distance":"200m","velocity":"725.5m/s"},{"distance":"300m","velocity":"686m/s"},{"distance":"400m","velocity":"648m/s"},{"distance":"500m","velocity":"611m/s"},{"distance":"600m","velocity":"575.5m/s"}],"bulletWeight":"175gr","bulletDiameter":"0.308in","bulletLength":"1.24in"}"#;
    let direct =
        files::write_drg_text(&tools::radar(&serde_json::from_str(input).unwrap()).unwrap())
            .unwrap();
    let through_json = ok(bc_write_drg, &ok(bc_radar_drag_table, input));
    assert_eq!(through_json, direct);
}

#[test]
fn ammunition_files() {
    for name in ["full", "minimal", "special", "ra4"] {
        let text = data(&format!("csharp-written/ammox/{name}.ammox"));
        let entry = ok(bc_read_ammunition, &text);
        assert_eq!(
            entry,
            serde_json::to_string(&files::read_entry(&text).unwrap()).unwrap()
        );
        // the C#-written file is written back byte for byte
        assert_eq!(ok(bc_write_ammunition, &entry), text, "{name}");
    }
    let calibers: serde_json::Value = serde_json::from_str(&ok0(bc_ammunition_calibers)).unwrap();
    assert_eq!(calibers, serde_json::to_value(files::calibers()).unwrap());
    assert!(!calibers.as_array().unwrap().is_empty());
    let types: serde_json::Value = serde_json::from_str(&ok0(bc_ammunition_types)).unwrap();
    assert_eq!(types, serde_json::to_value(files::types()).unwrap());
    assert!(!types.as_array().unwrap().is_empty());
}

#[test]
fn reticles() {
    for name in [
        "bdc",
        "chevron",
        "features",
        "mildot",
        "segmented",
        "zeroing",
        "zeroing-partial",
    ] {
        let text = data(&format!("csharp-written/reticle/{name}.reticle"));
        let definition = ok(bc_read_reticle, &text);
        assert_eq!(
            definition,
            serde_json::to_string(&reticle::read(&text).unwrap()).unwrap()
        );
        assert_eq!(ok(bc_write_reticle, &definition), text, "{name}");
    }
    let mil_dot = ok0(bc_mil_dot_reticle);
    assert_eq!(mil_dot, serde_json::to_string(&reticle::mil_dot()).unwrap());

    let points: Vec<serde_json::Value> = serde_json::from_str(&ok(
        bc_calculate_trajectory,
        &trajectory_input("5yd", "1000yd"),
    ))
    .unwrap();
    let options = serde_json::json!({
        "width": "400px",
        "height": "400px",
        "bdc": { "trajectory": points, "zero": "100yd", "near": false, "units": "yd" },
        "targets": [{ "trajectory": points, "size": "18in", "distance": "500yd" }],
    })
    .to_string();
    let (reticle_text, options_text) = (
        CString::new(mil_dot.clone()).unwrap(),
        CString::new(options.clone()).unwrap(),
    );
    let mut output = ptr::null_mut();
    let status =
        unsafe { bc_draw_reticle_svg(reticle_text.as_ptr(), options_text.as_ptr(), &mut output) };
    let svg = take(output).unwrap();
    assert_eq!(status, BcStatus::Ok, "{svg}");
    assert!(svg.contains("<svg") && svg.contains("<rect"));
    let expected = reticle::draw_svg(
        &serde_json::from_str(&mil_dot).unwrap(),
        &serde_json::from_str(&options).unwrap(),
    )
    .unwrap();
    assert_eq!(svg, expected);

    // a bad option names its argument and property
    let mut output = ptr::null_mut();
    let bad = CString::new(r#"{"width":"1px"}"#).unwrap();
    let status = unsafe { bc_draw_reticle_svg(reticle_text.as_ptr(), bad.as_ptr(), &mut output) };
    assert_eq!(status, BcStatus::InvalidInput);
    assert!(take(output).unwrap().starts_with("options: "));
}

#[test]
fn turrets() {
    let reticle: serde_json::Value = serde_json::from_str(&ok(
        bc_read_reticle,
        &data("csharp-written/reticle/zeroing.reticle"),
    ))
    .unwrap();
    let scale = &reticle["verticalScale"];
    let input =
        serde_json::json!({ "scale": scale, "mark": "4", "clicks": 3, "clickValue": "0.1mrad" })
            .to_string();
    let adjustment = ok(bc_turret_adjustment, &input);
    assert_eq!(adjustment, pure(&input, reticle::turret_adjustment_of));
    let input =
        serde_json::json!({ "scale": scale, "adjustment": "1.6mrad", "clickValue": "0.1mrad" })
            .to_string();
    let setting = ok(bc_turret_setting, &input);
    assert_eq!(setting, pure(&input, reticle::turret_setting_of));
    let setting: serde_json::Value = serde_json::from_str(&setting).unwrap();
    assert_eq!(setting["mark"]["name"], "4");
    assert_eq!(setting["clicks"], 2);

    let (status, message) = call(
        bc_turret_adjustment,
        &serde_json::json!({ "scale": scale, "mark": "x" }).to_string(),
    );
    assert_eq!(status, BcStatus::UnknownTurretMark, "{message}");
    let (status, message) = call(
        bc_turret_setting,
        &serde_json::json!({ "scale": { "marks": [] }, "adjustment": "1mrad" }).to_string(),
    );
    assert_eq!(status, BcStatus::InvalidTurretScale, "{message}");
}

#[test]
fn measurements() {
    let convert = |value: &str, unit: &str| {
        let (value, unit) = (CString::new(value).unwrap(), CString::new(unit).unwrap());
        let mut output = ptr::null_mut();
        let status = unsafe { bc_convert_measurement(value.as_ptr(), unit.as_ptr(), &mut output) };
        (status, take(output).unwrap())
    };
    assert_eq!(convert("100yd", "m"), (BcStatus::Ok, "91.44m".to_owned()));
    assert_eq!(convert("25400µm", "in"), (BcStatus::Ok, "1in".to_owned()));
    assert_eq!(convert("100yd", "kg").0, BcStatus::UnknownUnit);
    assert_eq!(convert("100xyz", "m").0, BcStatus::InvalidMeasurement);
    assert_eq!(
        measurement::convert_any("100yd", "m").unwrap().0,
        convert("100yd", "m").1
    );

    let (value, unit) = (CString::new("100yd").unwrap(), CString::new("m").unwrap());
    let mut result = 0.0;
    let mut output = ptr::null_mut();
    let status =
        unsafe { bc_measurement_value(value.as_ptr(), unit.as_ptr(), &mut result, &mut output) };
    assert_eq!(status, BcStatus::Ok);
    assert!(output.is_null());
    assert!((result - 91.44).abs() < 1e-12);

    let mut output = ptr::null_mut();
    let status = unsafe {
        bc_measurement_value(value.as_ptr(), unit.as_ptr(), ptr::null_mut(), &mut output)
    };
    assert_eq!(status, BcStatus::InvalidInput);
    assert_eq!(take(output).unwrap(), "result: a null pointer");

    let kg = CString::new("kg").unwrap();
    let mut result = 7.0;
    let mut output = ptr::null_mut();
    let status =
        unsafe { bc_measurement_value(value.as_ptr(), kg.as_ptr(), &mut result, &mut output) };
    assert_eq!(status, BcStatus::UnknownUnit);
    assert_eq!(result, 7.0, "unchanged on an error");
    assert!(take(output).is_some());
}
