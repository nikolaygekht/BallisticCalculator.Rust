//! Helpers shared by the examples: where the sample files are, where the output goes, and
//! the number format of the printed tables (the same in the Rust, JS and C samples).

#![allow(dead_code)] // not every example uses every helper

use std::path::PathBuf;

/// The sample files: `examples/data/` of the repository.
pub fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/data")
        .join(name)
}

/// The folder for the files an example writes: the first command-line argument, or
/// `<temp>/ballistic-calculator-examples/rust`. Created if missing.
pub fn output_dir() -> PathBuf {
    let dir = std::env::args().nth(1).map_or_else(
        || std::env::temp_dir().join("ballistic-calculator-examples/rust"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).expect("create the output folder");
    dir
}

/// `value` with `decimals` digits after the point; never `-0`.
pub fn fixed(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    match text.strip_prefix('-') {
        Some(rest) if rest.chars().all(|c| c == '0' || c == '.') => rest.to_owned(),
        _ => text,
    }
}

/// `text`, or `-` when it is missing or empty.
pub fn or_dash(text: Option<&str>) -> &str {
    text.filter(|t| !t.is_empty()).unwrap_or("-")
}
