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
| Verification (2026-12-13) | The ported **C# tests with their original data and tolerances** are the acceptance criterion — they are set to real-world accuracy (vs JBM / Hornady / Ballistic Explorer). **No** trajectory-by-trajectory comparison with the C# engine (the planned 1e-9 golden suite is dropped): runtime/library differences make some divergence inevitable, and staying within real-world accuracy is what matters. `tools/golden` stays for targeted probes of .NET behaviour the port must reproduce (e.g. `TimeSpan` ticks) |

## Workspace layout

```
Cargo.toml                         workspace
crates/ballistic-calculator/       the engine — pure Rust, no wasm deps, I/O via &str / io::Read
crates/ballistic-calculator-wasm/  cdylib: wasm-bindgen facade + tsify types
js/                                npm package assembly (package.json with conditional exports,
                                   build script, smoke tests for node / browser / bundler)
tools/golden/                      C# (.NET 8) probes of .NET behaviour, references the C# project
tests/data/                        the C# test resources (36 .txt reference tables incl. the two
                                   Warner reports, 1 .drg), .drg/.ammo/.reticle samples from
                                   ../../BallisticCalculator.Net/data, probe dumps (golden/)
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
  quantization so results match. **Confirmed 2026-12-13** by the .NET 8.0.31 probe
  (`tools/golden` `timespan`, 4004 values; .NET 10.0.12 identical):
  `TimeSpan.FromSeconds(x).TotalSeconds == (long)(x * 1e7) / 1e7` bit for bit — truncation to
  whole ticks, then a **division** by 1e7 (`* 1e-7` differs in ~29% of the values). Ported as
  `time::timespan_seconds` (`None` where .NET throws: NaN, tick overflow).
- `TrajectoryCalculator` config (`integrator`, `maximum_calculation_step_size`) → plain struct;
  methods take `&self` → `Send + Sync` for free (C# thread-safety contract).
- `Calibers.csv` (ammunition caliber dictionary) → `include_str!`.
- Port the hot loop **literally first** (same units, operation order, division vs. reciprocal):
  it is the cheapest way to stay inside the C# tests' tolerances. Any optimization only after the
  ported tests pass, and must keep them passing.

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
   **This is the acceptance criterion** (user, 2026-12-13): the tolerances are real-world
   accuracy, and staying inside them is enough.
2. ~~Golden data from C#~~ — **dropped** 2026-12-13 (a 1e-9 trajectory comparison with the C#
   engine). `tools/golden` is kept only for probes of specific .NET behaviour the port must
   reproduce exactly (`TimeSpan` tick truncation so far).
3. The reference tests also run under wasm (Node) to confirm the wasm build behaves like native.

## Phases

From phase 1 on, every phase also passes `cargo check --target wasm32-unknown-unknown`.

0. ✅ (2026-12-13, uncommitted) **Setup**: workspace skeleton, golden generator project
   skeleton, .NET 8 probe of `TimeSpan.FromSeconds` quantization. Done: workspace
   (`crates/ballistic-calculator`, `crates/ballistic-calculator-wasm` with a `version()` stub),
   `tools/golden` (net8.0 + net10.0, `timespan` mode), `tests/data/golden/timespan.tsv`,
   `time::timespan_seconds` + its golden test. Workspace dependencies are added when first used
   (cargo warns about unused ones). `measurements/Cargo.toml` got a `[lints]` table: cargo
   1.100 warns about a path dependency without one when the using workspace has
   `[workspace.lints]`.
0b. **JS vertical slice** (de-risks the least certain part early, right after measurements
   parsing exists): one wasm function taking a struct with a measurement-string field typed by a
   template-literal TS type, built for all three targets into one npm package with conditional
   `exports`, smoke-tested from Node, a plain browser page and a Vite project.
1. **Drag & atmosphere**: `BallisticCoefficient` (text form `"0.325G7"`, `"F1GC"`), `DragTableId`,
   G1…RA4 tables, `DragTable` fit/find, `Atmosphere` (+ ICAO, density altitude). Ported tests.
2. **Calculator** (main milestone): data model (`Ammunition`, `Rifle`, `Sight`, `Rifling`,
   `ZeroingParameters`, `Wind`, `ShotParameters`, `TrajectoryPoint`, `ZeroCalculatedParameters`),
   `BallisticMath`, `Calculate`, `CalculateZeroParameters`, both integrators. All reference
   tables green. (`DrgDragTable` reading is pulled in here as far as the `.drg` reference
   tests need it.)
3. **Tools**: `BallisticCoefficientConverter`, `BarrelTwist`, `MovingTargetLead`,
   `PointBlankRange`, `RadarDragTableFactory`, `HitProbability`.
4. **wasm + npm + TypeScript**: full facade on top of the 0b slice, smoke tests, the reference tests under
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
