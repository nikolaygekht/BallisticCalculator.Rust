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
                                   build.sh, smoke tests: test/node, test/types, test/browser,
                                   test/vite)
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
  **Settled in 0b:** `tsify` **0.5.8** (the original crate, maintained again and newer than
  `tsify-next` 0.5.6), feature `js` (serde-wasm-bindgen). Functions take/return **`Ts<T>`** and
  call `to_rust()` / `into_ts()` inside — `#[tsify(into_wasm_abi, from_wasm_abi)]` is deprecated
  (leaks on a failed conversion, tsify #65). `deny_unknown_fields` has no effect
  (serde-wasm-bindgen reads only declared fields): extra JS properties are ignored. The
  measurement types are generated by `build.rs` (`gehtsoft_measurements::typescript`) into
  `$OUT_DIR` and appended to the `.d.ts` via `typescript_custom_section` + `include_str!`
  (works with wasm-bindgen 0.2.130).
- Errors surface as thrown JS `Error`s with the Rust error message and a `code`
  (`Reflect::set` on a `js_sys::Error`); a malformed argument is `INVALID_INPUT`.
- npm package (`js/`, see its README) — **changed in 0b**: `wasm-pack` `--target web` and
  `--target nodejs` only. `exports` `"."`: `node` → the nodejs build (CommonJS, with its own
  `{"type":"commonjs"}`), `default` → `dist/esm/index.js`, a 3-line wrapper over the web build
  with top-level `await init()`; `"./web"` → the web build (`await init()` by the caller).
  `--target bundler` was dropped: it imports the `.wasm` as an ES module, which Vite 7 rejects
  without `vite-plugin-wasm`; the wrapper needs no bundler configuration. The `.d.ts` of
  `"."` (node and esm) is the same file content; `./web` adds `init`.
- Smoke tests: Node (`node --test`), TypeScript (`tsc` with `@ts-expect-error` negatives),
  browser (static page), bundler (minimal Vite project) — all pass (0b).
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
0b. ✅ (2026-12-13, uncommitted) **JS vertical slice** (de-risks the least certain part early, right after measurements
   parsing exists): one wasm function taking a struct with a measurement-string field typed by a
   template-literal TS type, built for all three targets into one npm package with conditional
   `exports`, smoke-tested from Node, a plain browser page and a Vite project.
1. ✅ (2026-12-13, uncommitted) **Drag & atmosphere**: `BallisticCoefficient` (text form `"0.325G7"`, `"F1GC"`), `DragTableId`,
   G1…RA4 tables, `DragTable` fit/find, `Atmosphere` (+ ICAO, density altitude). Ported tests.
   Done (`src/drag/`, `src/atmosphere.rs`, `src/error.rs`):
   - `DragTable::standard(id) -> Result<&'static DragTable>` (`LazyLock` per table; `GC` →
     `Error::CustomDragTableRequired`), `DragTable::custom(&[DragTablePoint])` (≥ 2 points,
     strictly ascending Mach — the `DrgDragTable` ctor checks). Nodes in a `Vec`; C#
     `Previous`/`Next` → `index ∓ 1`, `DragTableNode.In` → `DragTable::node_contains(index,
     mach)`, `Find` → `find(mach) -> usize`.
   - The standard tables (`src/drag/standard.rs`) were **generated** from the C# files and all
     730 points cross-checked against them; counts G1 79, G2 85, G5 76, G6 79, G7 84, G8 78,
     GI 81, GS 81, RA4 87 (the C# `CLAUDE.md` says "G1=81, G7=86" — wrong, the sources have
     79/84).
   - `BallisticCoefficient`: public fields, `new`/`form_factor`/`with_type`, `parse`/`FromStr`
     (invariant culture only; .NET `NumberStyles.Float`, no group separators), `Display` (.NET
     shortest form), `format_number(k)` (= C# `ToString("Nk")`), `PartialEq` with the C# 1e-7
     tolerance. Number text via the new public `gehtsoft_measurements::dotnet` module.
   - `Atmosphere`: the C# bool `pressureAtSeaLevel` ctor split into `new` (station pressure)
     and `with_sea_level_pressure`; `Default` = C# `new Atmosphere()`; `icao(altitude,
     humidity)`; `at_altitude` is public (C# internal). `STANDARD_DENSITY` const.
   - Ported: `AtmosphereTest` (not `SaveAndRestore`: JSON, phase 5), `BallisticCoefficientTest`
     (not `Serialize`: JSON), `DragTableTest.TestTable` for **all 9** tables (C#: 5). The
     `.drg` tests come with phase 2/5.
2. ✅ (2026-12-13, uncommitted) **Calculator** (main milestone): data model (`Ammunition`, `Rifle`, `Sight`, `Rifling`,
   `ZeroingParameters`, `Wind`, `ShotParameters`, `TrajectoryPoint`, `ZeroCalculatedParameters`),
   `BallisticMath`, `Calculate`, `CalculateZeroParameters`, both integrators. All reference
   tables green. (`DrgDragTable` reading is pulled in here as far as the `.drg` reference
   tests need it.)
   Engine done 2026-12-13 (uncommitted): `src/data.rs` (`Ammunition` +
   `ballistic_coefficient_value` = C# `GetBallisticCoefficient`, `AmmunitionLibraryEntry`,
   `TwistDirection`, `Rifling`, `Sight`, `ZeroingParameters`, `Rifle`, `Wind`), `src/shot.rs`
   (`ShotParameters` + `apply`, `ZeroCalculatedParameters`, `TrajectoryPoint`),
   `src/calculator.rs` (the hot loop ported literally, both integrators, drag node cursor as an
   index, `time::timespan_seconds` for `dt` and the row time), `src/drag/drg.rs`
   (`DrgDragTable::new`/`parse`/`read`; `Save` → phase 5). API notes: C# optional arguments are
   explicit (`atmosphere: Option<&Atmosphere>`, `wind: &[Wind]`, `drag_table:
   Option<&DragTable>`, `shot`/`accuracy` `Option`), `calculate` returns only the filled rows
   (`Vec`), errors are `Error` variants (`CustomDragTableRequired` for a missing GC table,
   `UnusableBallisticCoefficient`, `TrajectoryCannotBeCalculated`, `ZeroRangeCannotBeReached`,
   `InvalidArgument`, `InvalidDrgFile`). Added beyond C#: a non-positive/non-finite step or a
   negative maximum distance is `InvalidArgument` (C# fails on the row array size). The C#
   reference resources are copied to `tests/data/reference/`; `tests/common` ports
   `TableLoader`. `TrajectoryCalculatorTest` ported (`tests/trajectory.rs`): 12/12 pass with the
   original tolerances on the first run.
   Pulled forward from phase 5 (small, and needed by the aero-jump / B1 / Exbal / Warner tests):
   `DrgDragTableFactory.Build` + `BcAtMach` → `DrgDragTable::from_bc_curve(entry, base_table,
   &[BcAtMach])` (`src/drag/bc_curve.rs`; takes the entry by value — the stamped GC form-factor
   ammunition is in the returned table, where C# mutated the caller's entry).
   ✅ Phase 2 tests (2026-12-13): **96 tests, all pass, none ignored**, C# data and tolerances
   unchanged. Ported files: `TrajectoryCalculatorTest`, `ZeroParametersTest`,
   `SightAdjustmentTest`, `CoriolisTest`, `B1DragTest` (incl. aerodynamic jump),
   `StandardDragTableReferenceTest` (RA4/GI/G5/G6; worst RA4 drop 0.102 MOA vs tolerance 0.15 —
   the C# comment says "well under 0.1", not re-measured in C#), `ThreadSafetyTest`
   (`std::thread::scope`), `ExbalReportTest`, `WarnerReportTest` (partly), `AmmunitionTest`,
   `DrgDragTableTest`, `DrgDragTableFactoryTest`, the `.drg` parts of `DragTableTest`.
   **Still to port** (they need later phases): `WarnerReportTest.RadarTable_*`,
   `MultiBcAndRadarTables_DifferOnlyByAirDensity`, `BothPaths_AgreeOnTheWholeTrajectory`
   (`RadarDragTableFactory`, phase 3); `WarnerReportTest.MultiBcTable_SurvivesTheDrgRoundTrip`,
   `DrgDragTableTest.SaveToFile_ThenOpenFromFile_RoundTrips`, `DrgDragTableFactoryTest.Save_RoundTrips`,
   `Build_SaveOpen_ProducesTheSameTrajectory`, the save half of `RealDrgFile_SaveRoundTrips`
   (`DrgDragTable.Save`, phase 5). Not portable: the C# `null`-argument tests.
3. ✅ (2026-12-13, uncommitted) **Tools**: `BallisticCoefficientConverter`, `BarrelTwist`, `MovingTargetLead`,
   `PointBlankRange`, `RadarDragTableFactory`, `HitProbability`.
   Done in `src/tools/` (module per C# class, free functions, result structs with public
   fields): `ballistic_coefficient_converter::{convert, convert_at_velocity}`,
   `barrel_twist::{stability, recommended_twist, recommend, recommend_with}` +
   `TwistRecommendation`, `moving_target_lead::{lead, lead_at_point, lead_angle,
   lead_angle_at_point}` (time of flight as `Time`; a caller-supplied time is not tick-truncated),
   `point_blank_range::analyze` + `PointBlankAim`/`PointBlankRangeResult`,
   `radar_drag_table_factory::create` + `RadarReading` (builds via `DragTable::custom`, i.e. with
   the ascending-Mach check C# skips there), `hit_probability::estimate` +
   `HitProbabilityParameters`/`HitProbabilityResult`/`ShotImpact`. **RNG** (decided: own RNG, no
   `System.Random` parity): private xoshiro256** seeded by SplitMix64, no dependency;
   `seed: Option<u64>`, `None` seeds from `RandomState` (OS randomness on native; on
   wasm32-unknown-unknown std has no entropy, so the phase 4 facade passes a seed from JS
   `Math.random()`); C#'s Box-Muller `Gaussian` ported literally. New error variant
   `Error::NoSolution` (C# `InvalidOperationException` of `PointBlankRange`: the corridor is never
   entered/left). Tests: all six C# tool test files ported (data and tolerances unchanged; no C#
   test depended on a specific `System.Random` sequence) + the three Warner tests that needed
   the radar factory. **151 tests in the crate, all pass, none ignored.** Still skipped: the C#
   `null`-argument tests; the `.drg` save/reopen halves (phase 5, listed under phase 2).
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
