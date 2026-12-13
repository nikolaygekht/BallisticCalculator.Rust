# PLAN0 — port BallisticCalculator to Rust + WebAssembly

Written 2026-12-12. Baseline: C# **1.1.13 @ `18d59fc`** (`../../BallisticCalculator.Net`).
Depends on `../measurements` (see its `CLAUDE/PLAN0.md`; its phases 1–3 come first).
The "Decisions" table and the phase order were confirmed by the user; the design sections are
Claude's proposal, not yet reviewed in detail — raise deviations rather than treat them as settled.

## Decisions (confirmed by the user)

| Topic | Decision |
|---|---|
| Repository | Separate repo `BallisticCalculator.Rust/BallisticCalculator`; LGPL-2.1-or-later; private until published |
| Targets | Native Rust library **and** WebAssembly callable from JS |
| JS consumers | **All three**: bundlers (Vite/webpack), plain browser (`<script type="module">`), Node |
| TypeScript | Full `.d.ts` for the JS API, generated (not hand-written) |
| Measurements over JS | Strings (`"100yd"`), typed with template-literal TS types |
| File formats | Must **read** `.drg` and `.ammo` (both the legacy `<ammo-info-ex>` and the BXml `<ammunition-library-entry>` forms); `.reticle` too once reticles are ported |
| `HitProbability` RNG | Own RNG; a seed is reproducible within Rust only (no `System.Random` parity) |
| Numbers | `f64` everywhere |

## Workspace layout

```
Cargo.toml                         workspace
crates/ballistic-calculator/       the engine — pure Rust, no wasm deps, I/O via &str / io::Read
crates/ballistic-calculator-wasm/  cdylib: wasm-bindgen facade + tsify types
js/                                npm package assembly (package.json with conditional exports,
                                   build script, smoke tests for node / browser / bundler)
tools/golden/                      C# (.NET 8) golden-data generator, references the C# project
tests/data/                        the C# test resources (36 .txt reference tables incl. the two
                                   Warner reports, 1 .drg), .drg/.ammo/.reticle samples from
                                   ../../BallisticCalculator.Net/data, golden dumps
```

## Engine design (C# → Rust mapping)

- Classes → structs with public fields or builders; C# optional/nullable → `Option<T>`;
  `ShotParameters` object initializer → struct with `Default`.
- Exceptions (`TrajectoryCannotBeCalculatedException`, `ZeroRangeCantBeReachedException`,
  `ArgumentOutOfRangeException`, parse errors) → `enum Error` + `Result`.
- `DragTableNode` linked list (`Previous`/`Next`) → `Vec<DragTableNode>` + index; the hot loop
  keeps a `usize` cursor.
- Standard tables `Lazy<T>` singletons → `static LazyLock<DragTable>`; custom tables passed as
  `&DragTable`. `DragTable` becomes a concrete struct with a `DragTableId` (no subclassing).
- `TrajectoryPoint[]` with trailing `null`s → `Vec<TrajectoryPoint>` (only filled rows).
- `TimeSpan` → `Measurement<TimeUnit>` in the public API; inside the loop keep the C# tick
  quantization (`(seconds * 1e7) as i64` semantics **to be confirmed by a .NET 8 probe**, not from
  memory) so results match.
- `TrajectoryCalculator` config (`integrator`, `maximum_calculation_step_size`) → plain struct;
  methods take `&self` → `Send + Sync` for free (C# thread-safety contract).
- `Calibers.csv` (ammunition caliber dictionary) → `include_str!`.
- Port the hot loop **literally first** (same units, operation order, division vs. reciprocal);
  any optimization only after the golden tests pass, and must keep them passing.

## JS / wasm design

- Coarse-grained facade (generics do not cross wasm-bindgen): e.g.
  `calculateZero(input) → ZeroResult`, `calculateTrajectory(input) → TrajectoryPoint[]`,
  `readDrg(text)`, `readAmmo(text)`, tools (`barrelTwist…`, `pointBlankRange`, `movingTargetLead`,
  `hitProbability`, `convertBallisticCoefficient`, `radarDragTable`).
- Input/output objects are serde structs with `#[derive(Tsify)]` → precise TS interfaces;
  measurements are strings typed by the template-literal types from `gehtsoft-measurements`.
- Errors surface as thrown JS `Error`s with the Rust error message and a `code`.
- npm package: `wasm-pack build` three times (`--target bundler`, `web`, `nodejs`) into one
  package; `package.json` `exports` routes `node` → nodejs build, default/`import` → bundler
  build, and a `./web` subpath for direct browser use (`await init()`). One shared `.d.ts`.
- Smoke tests: Node (`node --test`), browser (static page), bundler (minimal Vite project).
- Check at phase 0b which of `tsify` / its maintained forks (e.g. `tsify-next`) is current and
  works with the installed wasm-bindgen (0.2.130 at setup time).
- `HitProbability` without a seed needs OS randomness: on wasm32 that means `getrandom` with its
  JS/web backend enabled — verify it builds for all three targets.

## Verification

1. **Reference tests**: port the C# tests with their original tolerances, including the
   reference tables in `BallisticCalculator.Test/resources/` (JBM / Ballistic Explorer / Hornady
   `.txt` in the `TableLoader` format, the Warner reports, `sierra_168_brl.drg`).
   File readers are tested on the **real** files in `../../BallisticCalculator.Net/data/`
   (the `.ammo` files start with a UTF-8 BOM).
2. **Golden data from C#** (`tools/golden/`): a scenario matrix run through the C# engine and
   dumped in full precision (round-trip `R`/bits) — both integrators; G1/G7/other tables; GC with
   `.drg`; single and multi-zone wind; cant; shot angle up/down; drift on/off; Coriolis
   (lat/azimuth combos); aero jump; zero with offsets, zero ammo/atmosphere overrides; ICAO and
   sea-level-pressure atmospheres; edge cases (short tables, early termination, errors).
   Acceptance: **≤ 1e-9 relative** per field (bit-exactness is not promised: `pow`/`sin`/`atan`
   differ between .NET, glibc and wasm libm in the last bit); row counts and error kinds identical.
3. Same golden suite run under wasm (Node) to confirm the wasm build matches native.

## Phases

From phase 1 on, every phase also passes `cargo check --target wasm32-unknown-unknown`.

0. **Setup**: workspace skeleton, golden generator project skeleton, .NET 8 probe of
   `TimeSpan.FromSeconds` quantization.
0b. **JS vertical slice** (de-risks the least certain part early, right after measurements
   parsing exists): one wasm function taking a struct with a measurement-string field typed by a
   template-literal TS type, built for all three targets into one npm package with conditional
   `exports`, smoke-tested from Node, a plain browser page and a Vite project.
1. **Drag & atmosphere**: `BallisticCoefficient` (text form `"0.325G7"`, `"F1GC"`), `DragTableId`,
   G1…RA4 tables, `DragTable` fit/find, `Atmosphere` (+ ICAO, density altitude). Tests + golden.
2. **Calculator** (main milestone): data model (`Ammunition`, `Rifle`, `Sight`, `Rifling`,
   `ZeroingParameters`, `Wind`, `ShotParameters`, `TrajectoryPoint`, `ZeroCalculatedParameters`),
   `BallisticMath`, `Calculate`, `CalculateZeroParameters`, both integrators. All reference
   tables + golden green. (`DrgDragTable` reading is pulled in here as far as the `.drg` reference
   tests need it.)
3. **Tools**: `BallisticCoefficientConverter`, `BarrelTwist`, `MovingTargetLead`,
   `PointBlankRange`, `RadarDragTableFactory`, `HitProbability`.
4. **wasm + npm + TypeScript**: full facade on top of the 0b slice, smoke tests, golden under
   wasm.
5. **Files**: `.drg` read/write (`DrgDragTable`, `DrgDragTableFactory`), `.ammo` legacy +
   BXml reader (`quick-xml`), `AmmunitionLibraryEntry`, caliber/ammo-type dictionaries, JSON
   (serde) for the data model; exposed through the wasm facade too.
6. **Reticles** (if/when wanted): reticle model, BXml `.reticle` read (and write), draw controller,
   SVG canvas. Decide then whether to port the open C# defect (`MilDotReticle` BDC points only
   below centre, `CLAUDE/DEFECTS.md` #1) as-is or fixed.

## Open questions (decide when the phase starts)

- JSON field naming: C# `System.Text.Json` writes PascalCase property names; idiomatic JS is
  camelCase. Keep C#-compatible JSON files (PascalCase) and choose separately for the JS API?
- Form of time in files: `TrajectoryPoint.Time` is a C# `TimeSpan` — BXml writes it as total
  milliseconds (reads a number as ms, else `TimeSpan.Parse`); System.Text.Json writes the
  `"hh:mm:ss.fffffff"` form. The Rust API uses `Measurement<TimeUnit>`; emit the C# forms in the
  C#-compatible file formats?
- BXml **writing** (`BallisticXmlSerializer`): needed in v1, or reading only?
- npm package name/scope and whether the wasm package is published at all while the repo is
  private.
