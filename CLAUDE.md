# BallisticCalculator (Rust)

Rust port of the C# ballistic engine `../../BallisticCalculator.Net` (baseline **1.1.13 @
`18d59fc`**): a 3DOF (point-mass) trajectory model — midpoint RK2 / semi-implicit Euler,
standard G1…RA4 and custom `.drg` drag curves, humid-air atmosphere, multi-zone wind, spin drift,
Coriolis/Eötvös, aerodynamic jump, zeroing, plus analysis tools. Also compiled to WebAssembly
and published as one npm package usable from bundlers, plain browsers and Node, with TypeScript
types.

Units come from `../measurements` (crate `gehtsoft-measurements`, path dependency for now).
License: LGPL-2.1-or-later. Repo is private until the port is done (then public; GitHub Releases
first, npm name `@nikolaygekht/ballistic-calculator` — `CLAUDE/PLAN0.md` phase 10).
Environment, build commands and shared conventions: `../CLAUDE.md`.

Status: **phases 0, 0b, 1, 2, 3, 4 and 5 done** (workspace skeleton, C# probe tool, `TimeSpan`
tick probe; JS vertical slice: npm package for Node / bundlers / browsers with generated TS
types; drag tables, ballistic coefficient, atmosphere; the trajectory calculation and zeroing;
the tools; the full JS/TS facade with the reference tables run through the npm package; files:
JSON, ammunition XML (legacy + BXml read, BXml write, byte-compatible with C#), `.drg` write,
the caliber / ammunition type dictionaries — 243 Rust tests (engine 209 + 11 doctests, facade
23), 28 Node tests pass). Next: phase 6 (reticles), if wanted; phase 7 (C API), phase 8 (samples in Rust / JS / C), phase 9 (docgen documentation), phase 10 (publish) — see `CLAUDE/PLAN0.md`.

## Layout

- `crates/ballistic-calculator/` — the engine (pure Rust). `src/calculator.rs` (the trajectory
  loop and zeroing — `TrajectoryCalculator.cs`), `src/data.rs` (ammunition, rifle, sight,
  rifling, zeroing, wind), `src/shot.rs` (shot parameters, zero result, output row),
  `src/tools/` (the C# `Tools` namespace, one module per class), `src/drag/` (`DragTableId`,
  `DragTable`, generated `standard.rs`, `BallisticCoefficient`, `bc_curve.rs`,
  `drg.rs` — `.drg` read and write), `src/xml.rs` (ammunition files: BXml + legacy read, BXml
  write), `src/dictionary/` (caliber and ammunition type dictionaries, embedded
  `Calibers.csv`), `src/atmosphere.rs`, `src/error.rs`, `src/time.rs` (.NET `TimeSpan` tick
  truncation used by the hot loop, and the `TimeSpan` text of the JSON time). JSON = serde
  derives on the data model (camelCase). `tests/`: ported C# tests; `tests/common` = the C#
  `TableLoader` + comparison helpers; reference data in `tests/data/reference/` (copied from the
  C# test resources); `tests/data/legacy-ammo/` (the 69 legacy `.ammo` files of the C#
  `data/`); `tests/data/csharp-written/` (files the C# library wrote — BXml conversions of the
  legacy files, BXml samples, `.drg` saves — compared byte for byte; `.gitattributes` keeps them
  verbatim with `-text`).
- `crates/ballistic-calculator-wasm/` — the wasm-bindgen facade (API: `js/README.md`).
  `src/input.rs` (input structs → engine types, measurement parsing with the property path in
  the error), `output.rs` (engine → result structs), `trajectory.rs` (`calculateZero`,
  `calculateTrajectory`), `tools.rs` (the tools, `readDrg`), `files.rs` (`readAmmunition`,
  `writeAmmunition`, `writeDrg`, `ammunitionCalibers`, `ammunitionTypes`), `measurement.rs`
  (`convertMeasurement`, `measurementValue`), `error.rs` (`FacadeError` → JS `Error` with a
  `code`), `types.d.ts` (hand-written TS types: `DragTableName`, `BallisticCoefficientString`,
  `MeasurementString`, `UnitName`). Pure Rust layer (testable natively) + a thin
  `#[wasm_bindgen]` shell; `build.rs` generates the measurement TS types; objects cross as
  `tsify::Ts<T>`.
- `js/` — npm package: `build.sh` (WSL) → `dist/{node,esm,web}`, `package.json` exports, smoke
  tests, the reference tables under wasm (`test/node/reference.test.mjs`); see its README.
- `tools/golden/` — C# probes of .NET behaviour, dumps into `tests/data/golden/`; see its
  README.
- `tests/data/golden/` — committed probe dumps (doubles as hex bits).

Checks (from `BallisticCalculator/`, in WSL, see `../CLAUDE.md`): `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo check --workspace --target wasm32-unknown-unknown`.

## Where to look in the C# source

The C# `CLAUDE.md` (`../../BallisticCalculator.Net/CLAUDE.md`) is the authoritative map of the
algorithm, the data model and the gotchas (humidity is 0..1, windage left-positive, drift needs
rifling + diameter + length, `GC` needs an explicit drag table, …). Read the relevant section
there before porting a piece; do not re-derive it.

Hot spots that must be ported **literally** (C# comments explain why — read them):
- `Calculations/TrajectoryCalculator.cs` `Calculate`: velocity kept in the muzzle-velocity unit,
  altitude in the atmosphere's unit, position in meters; `velUnit→m/s` by **division**;
  `dt` quantized through `TimeSpan.FromSeconds(...).TotalSeconds` (100 ns ticks) and floored at
  one tick; termination on `vx` as well as `|v|`; the inclined-fire `sightHeight·(cos−1)` term.
- `GetCalculationStep` (step halving / power-of-ten reduction).
- `Drag/DragTable.cs` per-node quadratic fit and nearest-node `Find`.
- `Data/Atmosphere.cs` (Wobus vapor polynomial, barometric formula, density altitude).
