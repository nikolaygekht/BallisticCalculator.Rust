# BallisticCalculator (Rust)

Rust port of the C# ballistic engine `../../BallisticCalculator.Net` (baseline **1.1.14 @
`a7d5764`**): a 3DOF (point-mass) trajectory model — midpoint RK2 / semi-implicit Euler,
standard G1…RA4 and custom `.drg` drag curves, humid-air atmosphere, multi-zone wind, spin drift,
Coriolis/Eötvös, aerodynamic jump, zeroing, plus analysis tools. Also compiled to WebAssembly
and published as one npm package usable from bundlers, plain browsers and Node, with TypeScript
types.

Units come from the crate `gehtsoft-measurements` (repo `../measurements`), a git dependency on its
release tag `v0.1.1`; see `../CLAUDE.md` for building against a local checkout.
License: LGPL-2.1-or-later. The repo is public; **released 0.1.1** (2026-12-19, tag `v0.1.1`,
C# 1.1.14; 0.1.0 on 2026-12-14), each a GitHub Release with the npm `.tgz` of
`@nikolaygekht/ballistic-calculator`, the browser build and the Linux C library; the browser
builds also on GitHub Pages, `docs/web/<version>/`; the browser sample online at `docs/demo/`
— `CLAUDE/PLAN0.md` phases 10 and 11.
Environment, build commands and shared conventions: `../CLAUDE.md`.

Status: **phases 0, 0b, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 and 11 done** (workspace skeleton, C# probe tool,
`TimeSpan` tick probe; JS vertical slice: npm package for Node / bundlers / browsers with
generated TS types; drag tables, ballistic coefficient, atmosphere; the trajectory calculation
and zeroing; the tools; the full JS/TS facade with the reference tables run through the npm
package; files: JSON, ammunition XML (legacy + BXml read, BXml write, byte-compatible with C#),
`.drg` write, the caliber / ammunition type dictionaries; reticles: model, Mil-Dot (with the
8 BDC points as C# 1.1.14), the zeroing data of a reticle and custom turret scales (C# 1.1.14), `.reticle` read/write byte-compatible with C#, the draw
controller, the SVG renderer, and their facade; the C API (`ballistic-calculator-ffi`, JSON in /
out, the JS facade's model and error codes; Linux only for now; Windows deferred until
after the first release, JS + Linux) — 428 Rust tests (engine 356 + 17 doctests, facade 29, C API 26), 33 Node tests, the C reference test (gcc, shared + static library) pass; the samples: six in Rust, JS and C with identical output and files, a TypeScript sample, a browser page — `examples/`; the docgen site for the three APIs —
`doc/`, built into `docs/` for GitHub Pages).
Deliberate differences from C# are listed under phase 6 of `CLAUDE/PLAN0.md` (and phase 11:
a reticle with a zero distance but no zero point reads back here, not in C# 1.1.14). Open: the Windows build of the C library (`.dll` / `.lib`, MSVC, a C# P/Invoke
check); crates.io / npmjs.com (need measurements on crates.io first); CI. Release procedure:
`tools/release.sh` and phases 10–11 of `CLAUDE/PLAN0.md`.

## Layout

- `crates/ballistic-calculator/` — the engine (pure Rust). `src/calculator.rs` (the trajectory
  loop and zeroing — `TrajectoryCalculator.cs`), `src/data.rs` (ammunition, rifle, sight,
  rifling, zeroing, wind), `src/shot.rs` (shot parameters, zero result, output row),
  `src/turret.rs` (`TurretMark`, `TurretScale`, `TurretSetting`),
  `src/tools/` (the C# `Tools` namespace, one module per class), `src/drag/` (`DragTableId`,
  `DragTable`, generated `standard.rs`, `BallisticCoefficient`, `bc_curve.rs`,
  `drg.rs` — `.drg` read and write), `src/xml.rs` (ammunition files: BXml + legacy read, BXml
  write; the shared BXml reader/writer helpers) and `src/xml/reticle.rs` (`.reticle` read and
  write), `src/reticle/` (C# `Reticle`: `data/` the model, `mildot.rs`, `draw/` — `canvas.rs`
  the canvas traits, `translator.rs`, `controller.rs` the draw controller and the BDC labels,
  `svg.rs` the SVG canvas), `src/dictionary/` (caliber and ammunition type dictionaries, embedded
  `Calibers.csv`), `src/atmosphere.rs`, `src/error.rs`, `src/time.rs` (.NET `TimeSpan` tick
  truncation used by the hot loop, and the `TimeSpan` text of the JSON time). JSON = serde
  derives on the data model (camelCase). `tests/`: ported C# tests; `tests/common` = the C#
  `TableLoader` + comparison helpers; reference data in `tests/data/reference/` (copied from the
  C# test resources); `tests/data/legacy-ammo/` (the 69 legacy `.ammo` files of the C#
  `data/`); `tests/data/csharp-written/` (files the C# library wrote — BXml conversions of the
  legacy files, BXml samples, `.drg` saves, `reticle/` the `.reticle` files, `svg/` SVG
  documents, `bdc/` trajectories and the BDC labels C# 1.1.14 draws for them — compared byte for byte; `.gitattributes` keeps them verbatim with `-text`);
  `tests/data/reticle/` (the four `.reticle` samples of the C# `data/reticle/`).
- `crates/ballistic-calculator-wasm/` — the wasm-bindgen facade (API: `js/README.md`).
  `src/input.rs` (input structs → engine types, measurement parsing with the property path in
  the error), `output.rs` (engine → result structs), `trajectory.rs` (`calculateZero`,
  `calculateTrajectory`), `tools.rs` (the tools, `readDrg`), `files.rs` (`readAmmunition`,
  `writeAmmunition`, `writeDrg`, `ammunitionCalibers`, `ammunitionTypes`), `reticle.rs`
  (`readReticle`, `writeReticle`, `milDotReticle`, `drawReticleSvg`; the reticle types
  mirror the engine's JSON shape), `measurement.rs`
  (`convertMeasurement`, `measurementValue`), `error.rs` (`FacadeError` → JS `Error` with a
  `code`), `types.d.ts` (hand-written TS types: `DragTableName`, `BallisticCoefficientString`,
  `MeasurementString`, `UnitName`). Pure Rust layer (testable natively) + a thin
  `#[wasm_bindgen]` shell; `build.rs` generates the measurement TS types; objects cross as
  `tsify::Ts<T>`. Feature `js` (default): the shell, tsify, wasm-bindgen, js-sys; without it
  (`default-features = false`) the crate is only the pure layer — every `#[tsify]` /
  `derive(Tsify)` is a `cfg_attr(feature = "js", …)`, every shell item `#[cfg(feature = "js")]`.
- `crates/ballistic-calculator-ffi/` — the C API (see its README): `cdylib` + `staticlib` (+
  `rlib` for the tests); one `bc_*` function per JS function over the facade's pure layer (same
  JSON, same error codes as `BcStatus`). `src/lib.rs` (the functions, the calling convention in
  the crate docs), `call.rs` (argument reading, JSON, `catch_unwind`, the output string),
  `status.rs`; `include/ballistic_calculator.h` (cbindgen, committed; `tests/header.rs` checks
  it, `BC_UPDATE_HEADER=1` regenerates); `tests/abi.rs` (through the C ABI); `tests/c/`
  (`reference.c` + `run.sh`, gcc). Own `[lints]` (needs `unsafe`; the workspace forbids it).
  Build the library with `-p ballistic-calculator-ffi` (feature unification, see README).
- `README.md` — the human-readable introduction (what, three APIs, the family of ports: C#, Go,
  Java; the app; videos; building; license).
- `doc/` — the docgen documentation (hand-written `.ds`, see `doc/README.md`); `publish.bat`
  (Windows, .NET SDK) builds it into `docs/` (committed, GitHub Pages). Rebuild and commit
  `docs/` after changing `doc/src/` or an API.
- `examples/` — the samples (phase 8; see its README): `data/` the input files, `expected/` the
  output every language must print, `js/` (a project installing the npm package: `node/*.mjs`,
  `node/typescript.ts`, `browser/index.html`), `c/` (Makefile, `common.[ch]`, vendored cJSON in
  `third_party/`), `check.sh`; the Rust samples are `crates/ballistic-calculator/examples/*.rs`
  (+ `common/mod.rs`).
- `js/` — npm package: `build.sh` (WSL) → `dist/{node,esm,web}`, `package.json` exports, smoke
  tests, the reference tables under wasm (`test/node/reference.test.mjs`); see its README.
- `tools/release.sh` — builds the GitHub release files (npm `.tgz`, browser build, C library
  archive, `SHA256SUMS`) and copies the browser build into `docs/web/<version>/` (served by
  Pages; `PublishDoc` keeps it). `docs/demo/` = the browser sample, copied by `PublishDoc`.
- `tools/golden/` — C# probes of .NET behaviour, dumps into `tests/data/golden/`; see its
  README.
- `tests/data/golden/` — committed probe dumps (doubles as hex bits).

Checks (from `BallisticCalculator/`, in WSL, see `../CLAUDE.md`): `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo check --workspace --target wasm32-unknown-unknown`,
`cargo clippy -p ballistic-calculator-wasm --no-default-features --all-targets -- -D warnings`,
`bash crates/ballistic-calculator-ffi/tests/c/run.sh`, `bash examples/check.sh`; after a facade change also
`bash js/build.sh` and `npm test` in `js/`.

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
