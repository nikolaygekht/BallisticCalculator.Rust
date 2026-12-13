//! Writes `$OUT_DIR/measurements.d.ts`: the TypeScript types of the measurement strings
//! (`DistanceString`, `DistanceUnitName`, …), generated from the unit tables of
//! `gehtsoft-measurements` and appended to the package's `.d.ts` by `src/lib.rs`.

fn main() {
    let out_dir = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    let path = std::path::Path::new(&out_dir).join("measurements.d.ts");
    std::fs::write(&path, gehtsoft_measurements::typescript::all_declarations())
        .expect("write measurements.d.ts");
    println!("cargo::rerun-if-changed=build.rs");
}
