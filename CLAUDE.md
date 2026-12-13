# BallisticCalculator (Rust)

Rust port of the C# ballistic engine `../../BallisticCalculator.Net` (baseline **1.1.13 @
`18d59fc`**): a 3DOF (point-mass) trajectory model — midpoint RK2 / semi-implicit Euler,
standard G1…RA4 and custom `.drg` drag curves, humid-air atmosphere, multi-zone wind, spin drift,
Coriolis/Eötvös, aerodynamic jump, zeroing, plus analysis tools. Also compiled to WebAssembly
and published as one npm package usable from bundlers, plain browsers and Node, with TypeScript
types.

Units come from `../measurements` (crate `gehtsoft-measurements`, path dependency for now).
License: LGPL-2.1-or-later. Repo is private for now.
Environment, build commands and shared conventions: `../CLAUDE.md`.

Status: **phase 0 done** (workspace skeleton, C# probe tool, `TimeSpan` tick probe) — see
`CLAUDE/PLAN0.md`.

## Layout

- `crates/ballistic-calculator/` — the engine (pure Rust). `src/time.rs`: .NET `TimeSpan` tick
  truncation used by the hot loop.
- `crates/ballistic-calculator-wasm/` — the wasm-bindgen facade (stub so far).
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
