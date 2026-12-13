//! WebAssembly / JavaScript facade of `ballistic-calculator`.
//!
//! Status: phase 0 (setup). The facade is built in phases 0b and 4 of `CLAUDE/PLAN0.md`.

#![forbid(unsafe_code)]

use wasm_bindgen::prelude::*;

/// The version of the package.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
