# PLAN0 — port BallisticCalculator to Rust + WebAssembly

Written 2026-12-12. Baseline: C# **1.1.14 @ `a7d5764`** (`../../BallisticCalculator.Net`; phases
0–10 ported 1.1.13 @ `18d59fc`, phase 11 the changes up to 1.1.14).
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
  `readDrg(text)`, `readAmmunition(text)` (phase 5), tools (`barrelTwist…`, `pointBlankRange`, `movingTargetLead`,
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
- `HitProbability` without a seed: **settled in phase 3** — no `getrandom`; the engine takes
  `seed: Option<u64>`, and the facade passes a seed made from JS `Math.random()` when the caller
  gives none (std has no entropy on wasm32-unknown-unknown).

### Phase 4 facade API (Claude's design, 2026-12-13)

All functions take one object and return a plain object/array (`Ts<T>` in Rust). JS field names
are **camelCase** (the JS API only; file formats are decided in phase 5). Every measurement is a
string typed with the generated template-literal types (`DistanceString`, `AngleString`, …);
every unit name parameter uses the generated `…UnitName` types. Optional fields may be omitted
(`undefined`); `null` is accepted where serde accepts it.

- Inputs mirror the engine structs: `AmmunitionInput { weight, ballisticCoefficient: string
  ("0.325G7", "F1GC"), muzzleVelocity, bulletDiameter?, bulletLength? }`, `AtmosphereInput
  { altitude, pressure, temperature, humidity (0…1), pressureAtSeaLevel? }` (omitted atmosphere =
  the engine default), `RifleInput { sight: { sightHeight, verticalClick?, horizontalClick? },
  zero: { distance, ammunition?, atmosphere?, verticalOffset?, horizontalOffset? }, rifling?:
  { riflingStep, direction: "left" | "right" } }`, `WindInput { velocity, direction,
  maximumRange? }`, `ShotInput { step, maximumDistance, zeroDropAdjustment?,
  zeroWindageAdjustment?, shotDropAdjustment?, shotWindageAdjustment?, cantAngle?, shotAngle?,
  barrelAzimuth?, latitude? }`, `DragTableInput { points: { mach, dragCoefficient }[] }` (a custom
  GC table), `CalculatorOptions { integrator?: "euler" | "midpointRK2", maximumCalculationStepSize?,
  outputUnits?: { distance?, drop?, windage?, velocity?, energy?, angle?, weight?, time? } }`.
- `calculateZero({ ammunition, rifle, atmosphere?, shot?, wind?, dragTable?, accuracy?, options? })
  → { zeroDropAdjustment, zeroWindageAdjustment? }`.
- `calculateTrajectory({ ammunition, rifle, atmosphere?, shot, wind?, dragTable?, options? }) →
  TrajectoryPoint[]` (all fields of the Rust `TrajectoryPoint`, measurements as strings in
  `outputUnits` or the engine's units: m, the muzzle velocity's unit, J, rad, lb, s).
- Tools: `convertBallisticCoefficient`, `barrelTwistStability`, `recommendedTwist`,
  `recommendTwist`, `movingTargetLead`, `pointBlankRange` (input: the `TrajectoryPoint[]` from
  `calculateTrajectory`), `hitProbability` (seed from `Math.random()` when omitted),
  `radarDragTable`; `readDrg(text) → { name, source, ammunition, points }`.
- Measurement helpers: `convertMeasurement(value, unit) → string` and `measurementValue(value,
  unit) → number`, trying the unit kinds in a fixed order (unit names repeat across kinds, e.g.
  `N`, `oz`).
- Errors: `Error` with `code` — `INVALID_INPUT`, `INVALID_MEASUREMENT`, `UNKNOWN_UNIT`, and one
  code per engine `Error` variant (`CUSTOM_DRAG_TABLE_REQUIRED`, `TRAJECTORY_CANNOT_BE_CALCULATED`,
  `ZERO_RANGE_CANNOT_BE_REACHED`, `NO_SOLUTION`, `INVALID_ARGUMENT`, …).
- Reference tests under wasm: `js/test/node/reference.test.mjs` runs the C# reference tables
  (`tests/data/reference/`) through the **npm package** in Node — a JS port of the `TableLoader`
  and the `TrajectoryCalculatorTest` comparisons with the same tolerances.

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

0. ✅ (2026-12-13) **Setup**: workspace skeleton, golden generator project
   skeleton, .NET 8 probe of `TimeSpan.FromSeconds` quantization. Done: workspace
   (`crates/ballistic-calculator`, `crates/ballistic-calculator-wasm` with a `version()` stub),
   `tools/golden` (net8.0 + net10.0, `timespan` mode), `tests/data/golden/timespan.tsv`,
   `time::timespan_seconds` + its golden test. Workspace dependencies are added when first used
   (cargo warns about unused ones). `measurements/Cargo.toml` got a `[lints]` table: cargo
   1.100 warns about a path dependency without one when the using workspace has
   `[workspace.lints]`.
0b. ✅ (2026-12-13) **JS vertical slice** (de-risks the least certain part early, right after measurements
   parsing exists): one wasm function taking a struct with a measurement-string field typed by a
   template-literal TS type, built for all three targets into one npm package with conditional
   `exports`, smoke-tested from Node, a plain browser page and a Vite project.
1. ✅ (2026-12-13) **Drag & atmosphere**: `BallisticCoefficient` (text form `"0.325G7"`, `"F1GC"`), `DragTableId`,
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
   - Ported: `AtmosphereTest` (`SaveAndRestore`, JSON, in phase 5), `BallisticCoefficientTest`
     (`Serialize`, JSON, in phase 5), `DragTableTest.TestTable` for **all 9** tables (C#: 5). The
     `.drg` tests come with phase 2/5.
2. ✅ (2026-12-13) **Calculator** (main milestone): data model (`Ammunition`, `Rifle`, `Sight`, `Rifling`,
   `ZeroingParameters`, `Wind`, `ShotParameters`, `TrajectoryPoint`, `ZeroCalculatedParameters`),
   `BallisticMath`, `Calculate`, `CalculateZeroParameters`, both integrators. All reference
   tables green. (`DrgDragTable` reading is pulled in here as far as the `.drg` reference
   tests need it.)
   Engine done 2026-12-13: `src/data.rs` (`Ammunition` +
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
   **Still to port:** nothing of phases 1–5 — the tests that waited for later phases
   (`WarnerReportTest.RadarTable_*`, `MultiBcAndRadarTables_DifferOnlyByAirDensity`,
   `BothPaths_AgreeOnTheWholeTrajectory` in phase 3; `MultiBcTable_SurvivesTheDrgRoundTrip`,
   `DrgDragTableTest.SaveToFile_ThenOpenFromFile_RoundTrips`,
   `DrgDragTableFactoryTest.Save_RoundTrips`, `Build_SaveOpen_ProducesTheSameTrajectory`,
   `RealDrgFile_SaveRoundTrips` in phase 5) are ported. Unported (checked 2026-12-13 against
   the C# test files): the C# `null`-argument tests (not portable: references cannot be null);
   by scope, the generic reflection-based BXml serializer `SerializerTest` and the
   non-ammunition round trips of `CalculatorSerializerTest` (only ammunition and reticle XML
   are in scope; see the header of `tests/xml_ammunition.rs`). The reticle tests (`Reticle/*`,
   `ReticleSerializerTest`) came with phase 6.
3. ✅ (2026-12-13) **Tools**: `BallisticCoefficientConverter`, `BarrelTwist`, `MovingTargetLead`,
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
   `null`-argument tests; the `.drg` save/reopen halves (since ported in phase 5, see phase 2).
4. ✅ (2026-12-13; browser and Vite pages checked in Chrome: PASS, identical rows) **wasm + npm + TypeScript**: full facade on top of the 0b slice, smoke tests, the reference tests under
   wasm. Done: the API of "Phase 4 facade API" (`convertDistance` of 0b removed), see
   `js/README.md`. Choices where the design was open: `wind` is an array (`WindInput[]`);
   `calculateZero`'s `shot` is a `ZeroShotInput` (every `ShotInput` property optional, only
   `shotAngle`/`barrelAzimuth`/`latitude` used); an omitted `shot.zeroDropAdjustment` is 0 (no
   auto-zero, engine semantics); `outputUnits` groups: distance → `distance`/`distanceFlat`,
   drop → `drop`/`dropFlat`/the two elevations (and the vertical impacts of `hitProbability`),
   windage → `windage` (horizontal impacts), angle → the adjustments; the tools answer in the
   engine's units; `convertBallisticCoefficient` takes exactly one of
   `referenceVelocity`/`referenceMach`; `movingTargetLead` returns `{ lead, leadAngle }` from a
   time of flight and a range; `pointBlankRange` reads only `distance`/`drop` of the rows;
   `hitProbability` nests the error budget under `parameters` (seed: a safe-integer `number`);
   `readDrg`/`radarDragTable` return `DrgDragTable { name, source?, ammunition, points }`,
   usable directly as `ammunition` and `dragTable`; `convertMeasurement`/`measurementValue`
   take the first kind (fixed order) that reads the value **and** has the unit, else
   `UNKNOWN_UNIT` (value read by some kind) or `INVALID_MEASUREMENT`. Error codes: one per
   engine variant (`INVALID_BALLISTIC_COEFFICIENT`, `UNKNOWN_DRAG_TABLE`,
   `CUSTOM_DRAG_TABLE_REQUIRED`, `INVALID_DRAG_TABLE`, `INVALID_DRG_FILE`, `INVALID_ARGUMENT`,
   `UNUSABLE_BALLISTIC_COEFFICIENT`, `TRAJECTORY_CANNOT_BE_CALCULATED`,
   `ZERO_RANGE_CANNOT_BE_REACHED`, `NO_SOLUTION`) + `INVALID_INPUT`, `INVALID_MEASUREMENT`,
   `UNKNOWN_UNIT`, `INTERNAL` (a result that cannot be serialized: a bug), and the fallbacks `ERROR` / `INVALID_FORMAT` for future non-exhaustive variants. Non-string arguments of `convertMeasurement`/`measurementValue`/`readDrg` are `INVALID_INPUT` (they are `JsValue` parameters: with `&str` the glue threw a bare `TypeError`, and `readDrg(123)` read out of bounds). Tests: 19 facade unit tests (native); Node 25 (smoke +
   all 16 reference tables with the original tolerances — pass); `tsc` with 7
   `@ts-expect-error` negatives; `vite build`. The wasm trajectories of the 15 reference runs
   were compared with native as full-precision text: **bit-identical** (430 rows).
   Known gap: `readDrg` returns the points, and `dragTable` rebuilds through
   `DragTable::custom` (strictly ascending Mach), while `DrgDragTable::parse` (C# `Open`) skips
   that check — a `.drg` with non-ascending points reads but is rejected as `dragTable`
   (`INVALID_DRAG_TABLE`); the reference files are fine.
5. ✅ (2026-12-13) **Files**: `.drg` read/write (`DrgDragTable`, `DrgDragTableFactory`), `.ammo` legacy +
   BXml reader (`quick-xml`), `AmmunitionLibraryEntry`, caliber/ammo-type dictionaries, JSON
   (serde) for the data model; exposed through the wasm facade too.
   Done (the decisions of "Decided at the start of phase 5" as implemented):
   - **JSON** (serde derives on the data model, camelCase, `None` omitted): measurements are
     their full-precision strings (`gehtsoft-measurements` `src/serde_impl.rs`: bare string
     written; the C# `System.Text.Json` default `{"value":"100yd"}` is read too), a
     `BallisticCoefficient` its text (`"0.325G7"`, `"F1GC"`), `DragTableId` its name, enums
     camelCase (`"formFactor"`, `"left"`/`"right"`); `Atmosphere` writes only its inputs
     (`altitude`, `pressure` = station pressure, `temperature`, `humidity`) and recomputes the
     rest on reading. `TrajectoryPoint.time` (the only time) is the .NET `TimeSpan` constant
     text `[-][d.]hh:mm:ss[.fffffff]` (`time::format_timespan`/`parse_timespan`,
     `time::serde_timespan`), read also from a number of milliseconds (C# BXml); whole ticks
     either way. Tests `tests/json.rs`: ports of `AtmosphereTest.SaveAndRestore`,
     `BallisticCoefficientTest.Serialize`, the shape of every type, bit-exact round trips incl.
     a whole calculated trajectory.
   - **Ammunition XML** (`src/xml.rs`): `read_ammunition`/`read_ammunition_from` read the BXml
     `<ammunition-library-entry>` (also via `data-type`) and the legacy `<ammo-info-ex>` (C#
     `ReadLegacyAmmunitionLibraryEntry`, its attribute table in order; BOM ignored);
     `write_ammunition` writes **only BXml** (the legacy form is read-only), byte for byte as
     the C# `BallisticXmlSerializer`: no declaration, two-space indent, `\r\n`, attributes in
     the C# property order, the .NET `XmlTextWriter` attribute escaping. New:
     `Ammunition.custom_table_file_name` (C# `CustomTableFileName`, `custom-table`, last
     attribute of `<ammunition>`; JSON `customTableFileName`), `AmmunitionLibraryEntry::new`
     (the C# parameterized constructor; `AmmunitionLibraryEntryTest` ported with it). Errors:
     `Error::InvalidXml(detail)`. Tests: `tests/xml_ammunition.rs` (`LegacyDeserializerTest`,
     the ammunition parts of `CalculatorSerializerTest`, `AmmunitionLibraryEntryTest`, every
     real legacy file in `tests/data/legacy-ammo/` — 69, copied from the C# `data/`),
     `tests/xml_csharp_compat.rs`.
   - **C# compatibility, checked by the XML agent with one-off .NET 8 consoles over the C#
     library 1.1.13** (outputs kept in `tests/data/csharp-written/`, verbatim by
     `.gitattributes` `-text`): the 69 legacy files converted to BXml by Rust are
     **byte-identical** to C#'s conversion (`csharp-written/legacy-ammo/`, re-checked by
     `xml_csharp_compat.rs`); **71 Rust-written files read by C#**; the
     C#-written samples (`csharp-written/ammox/`: escaping, control characters, `E` notation, a
     form factor, empty strings, `custom-table`) read and write back byte for byte; `.drg`
     `Save` is **byte-identical** to C# (`csharp-written/drg/`, `tests/drg.rs`
     `save_writes_exactly_as_csharp`).
   - **`.drg` writing** (`src/drag/drg.rs`): `to_drg_text` (C# `Save` before the encoding:
     `CFM` header, `{0:R}` numbers, `\r\n` after every line) and `write` (ASCII, a `?` per
     non-ASCII UTF-16 unit, like .NET `Encoding.ASCII`). The `.drg` save tests listed under
     phase 2 are ported.
   - **Dictionaries** (`src/dictionary/`): `AmmunitionCaliberDictionary` (the C# embedded
     `Calibers.csv` as `DEFAULT_CALIBERS_CSV`, `create`/`from_text`/`read_text` with C#
     line splitting; an invalid line is `Error::InvalidData` with the C# message and 1-based
     line number, e.g. `Can't parse group '4xx' (line 2)`), `AmmunitionTypeDictionary`
     (the 18 C# types, sorted), each with a shared `standard()`; C# `Equals`/`GetHashCode`
     semantics. Tests: `tests/dictionary.rs` (`AmmunitionDictionaryTest` + the reader).
   - **Facade** (`crates/ballistic-calculator-wasm/src/files.rs`): `readAmmunition(text)` →
     `AmmunitionLibraryEntry { name, source?, caliber?, ammunitionType?, barrelLength?,
     ammunition }` (both forms; `ammunition` is an `AmmunitionInput`, now with
     `customTableFileName?`, so it goes straight into `calculateTrajectory`),
     `writeAmmunition(entry)` (BXml only), `writeDrg(table)` (the `DrgDragTable` of
     `readDrg`/`radarDragTable`; returns `to_drg_text`, encoding left to the caller),
     `ammunitionCalibers()`, `ammunitionTypes()`. New codes `INVALID_XML`, `INVALID_DATA`.
     Node tests: a real legacy `.ammo` read → calculated → BXml → read back, `writeDrg` →
     `readDrg`, the dictionaries; `tsc` checks the new types (3 more `@ts-expect-error`).
   - Totals (2026-12-13): engine 209 tests + 11 doctests, facade 23 unit tests (243 in the
     workspace, none ignored); Node 28/28; `tsc` clean; `vite build` passes. Browser pages
     not re-checked for phase 5.
6. ✅ (2026-12-13; browser page checked in Chrome 2026-12-14: PASS, drawing as expected) **Reticles** (wanted, user
   2026-12-13): the reticle model, `MilDotReticle`, `.reticle` BXml read **and** write, the
   draw controller and the SVG renderer; exposed through the wasm facade.
   Decided (user, 2026-12-13): the **Mil-Dot BDC defect is fixed** (C# `CLAUDE/DEFECTS.md` #1,
   a deliberate divergence from C# 1.1.13); the **SVG need not be byte-identical** to C#
   ("improvements allowed": same drawing, start from the C# output, change it only for a
   reason and document it). Done:
   - **Model** (`src/reticle/data/`, C# `Reticle/Data`): `ReticleDefinition` (`zero:
     Option` — `None` = the center), `ReticlePosition`, `ReticleElement` enum (`Line`, `Circle`,
     `Rectangle`, `Text`, `Path`) with one struct per kind, `ReticlePathElement` enum (`MoveTo`,
     `LineTo`, `Arc`), `ReticleBulletDropCompensatorPoint`, `ReticleLineStyle`, `TextAnchor`;
     the C# collection classes are `Vec`s, `Clone()` is `Clone`; equality as C# (measurements in
     the base unit within the C# tolerance); `Display` = the C# `ToString()` element format;
     `sort_bullet_drop_compensator` (descending Y). JSON (serde, camelCase): elements internally
     tagged `{"type":"line"|"circle"|"rectangle"|"text"|"path"}`, path steps
     `{"type":"moveTo"|"lineTo"|"arc"}`, measurements as strings. `reticle::mil_dot_reticle()`
     (`src/reticle/mildot.rs`).
   - **`.reticle` files** (`src/xml/reticle.rs`): `xml::read_reticle` / `read_reticle_from` /
     `write_reticle`, byte for byte as the C# `BallisticXmlSerializer` (same conventions as the
     ammunition XML of phase 5; the format is in the rustdoc of `read_reticle`).
   - **Drawing** (`src/reticle/draw/`): `ReticleCanvas` (associated `type Path:
     ReticleCanvasPath`; `path()` returns `Result`) = C# `IReticleCanvas` / `IReticleCanvasPath`;
     `CoordinateTranslator` (public here, `f32` as in C#; `from_angular`, `transform_angular`,
     `transform_length_angular(None) = 1`); `ReticleDrawController<'a, C: ReticleCanvas>`
     (`new(&reticle, &mut canvas)`, `draw_element`, `draw_reticle`,
     `draw_bullet_drop_compensator(trajectory: &[TrajectoryPoint], zero, close_bdc, units,
     color)`, `draw_target(trajectory, target_size, target_distance, color)`, all
     `Result<(), Error>`) and the free function `bullet_drop_compensator_labels` (C# private
     `CalculateBdc`); ported literally (`f32`, the rectangle `x0 + transform_length(size.x)`,
     windage negated / drop not for the target, `FindByDistance`); the label text is C#
     `Math.Round(d).ToString()` = `round_ties_even` + `dotnet::to_string` (`"195"`, `"-0"`,
     `"1E+16"`). `SvgCanvas::new` / `with_view_box` / `to_svg` (C# `SvgCanvas` +
     `SvgCanvasFactory`), `SvgPath`.
   - **Deliberate differences from C#** (all documented in the rustdoc and tested):
     - ~~Mil-Dot: BDC points at −1…−4 **and** +1…+4 mrad (C# only −1…−4; DEFECTS.md #1).~~
       No longer a difference: C# 1.1.14 has the same 8 points (phase 11).
     - ~~`CalculateBdc`: C# never assigned `previousPoint` while it was `null`, so a near BDC
       labelled nothing; fixed here, except a pair starting at the muzzle row.~~ No longer a
       difference: C# 1.1.14 fixed it the same way (rows at distance ≤ 0 skipped) and also
       joins the crossings of one point into one label (`"65/163"`); ported (phase 11) and
       checked byte for byte against C# 1.1.14 (`tests/bdc_csharp_compat.rs`).
     - Target outline: C# draws the target with no line width (one canvas unit, invisible in
       an SVG 10000 units wide); the engine adds `draw_target_with_line_width` (`draw_target`
       keeps the C# behaviour) and the facade's `targets[].lineWidth` defaults to 1/500 of the
       reticle's width (found when the browser page was checked in Chrome).
     - Text element color: C# passes `text.Color` without the `?? "black"` of the other
       elements (the C# SVG writes `fill=""`); here `None` is `"black"` (same rendering).
     - A reticle without a zero point is drawn with the zero in its center (C#
       `NullReferenceException`).
     - SVG: characters XML 1.0 does not allow are written as U+FFFD (C# writes `&#x1;`, a
       document that is not well-formed); coordinates out of the `i32` range / NaN saturate as
       .NET 9+ converts (C# targets .NET 8: `int.MinValue`).
     - `ReticleText` equality compares the anchor (the C# `Equals` ignores it, its hash code
       does not). The BDC sort compares Y in radians with `total_cmp` (no C# tolerance; only
       matters within 1e-12). An out-of-range enum number in a `.reticle` file is an error
       (C# keeps the undefined enum value).
     - API shape: no `SvgCanvasFactory` (`SvgCanvas::new`/`to_svg`); a path of another canvas
       and a foreign canvas for `ToSvg` are compile-time errors (associated `Path` type), so the
       C# `ArgumentException`s and their tests do not exist; the controller borrows the canvas
       (`&mut C`) so it can be serialized afterwards; the C# default arguments are explicit.
   - **C# compatibility, checked with one-off .NET 8 consoles over the C# library 1.1.13**
     (outputs kept in `tests/data/csharp-written/{reticle,svg}/`, verbatim by `.gitattributes`
     `-text`): reticles — the **7** C#-written files (the four `data/reticle` samples written
     back by C#, the C# `MilDotReticle`, `features`, `features-zero`) are read and written back
     **byte for byte**; **13** Rust-written files were read by C# and re-serialized
     identically; **13/13** element `Display` strings equal the C# `ToString()`. SVG — **6**
     C#-written documents are reproduced **byte-identical** (`tests/reticle_svg_csharp_compat.rs`).
   - **Error text**: `Error::InvalidXml` now displays `invalid XML: …` (it was `invalid
     ammunition XML: …`, also for reticles).
   - **Facade** (`crates/ballistic-calculator-wasm/src/reticle.rs`): `readReticle(text)`,
     `writeReticle(reticle)`, `milDotReticle()` → `ReticleDefinition` — the engine's JSON
     shape, declared again with `Tsify` (TS: `ReticleElement` / `ReticlePathElement` unions on
     `type`, `ReticleLineStyle` / `TextAnchor` string unions, `AngleString` everywhere) so a bad
     measurement is `INVALID_MEASUREMENT` with its property path (`elements[3].start.x: …`); a
     unit test checks the facade JSON equals the engine's serde JSON both ways for every element
     kind (`elements` may be omitted in an input, as in the engine; TS still requires it). `drawReticleSvg(reticle, { title?, width, height, viewBoxWidth? (default 10000),
     yToXRatio? (default 1), bdc?: { trajectory, zero, near, units: DistanceUnitName, color?
     (default "black") }, targets?: [{ trajectory, size, distance, color? (default "red") }] })`
     → SVG text; `trajectory` is the `calculateTrajectory` result as is (TS `Pick<TrajectoryPoint,
     "distance" | "dropAdjustment" | "windageAdjustment">[]`, any output units); draw order:
     reticle, BDC, targets; a view box under 1 × 1 is `INVALID_ARGUMENT`, a bad `bdc.units`
     `UNKNOWN_UNIT`.
   - Tests (2026-12-13): engine **320 tests + 16 doctests** (reticle: `reticle_model` 44,
     `xml_reticle` 18, `reticle_svg` 18, `reticle_svg_csharp_compat` 9, `reticle_translator` 3,
     `reticle_controller` 19), facade **28** unit tests — **364** in the workspace, none
     ignored. `reticle_controller.rs` ports `ReticleControllerTest` fully (a recording canvas
     whose path logs into the same call list: order, arguments, path identity) + the BDC fix
     with the DEFECTS.md load (.308 175 gr, 0.243 G7, 2600 ft/s, 3 in sight, 300 yd zero, 1 yd
     step): near BDC labels +1 mrad at **65 and 163 yd**, the lower points at 24 / 18 / 15 /
     13 yd, +2…+4 nothing; far BDC 405 / 496 / 578 / 651 yd
     for −1…−4, identical with and without the upper points; the label rounding (ties to even)
     and .NET number text; an end-to-end Mil-Dot + BDC + target SVG parsed back with quick-xml.
     Node **32/32** (4 new: the sample and C#-written `.reticle` files, Mil-Dot, `drawReticleSvg`
     with a real trajectory passed as returned — far and near BDC, a target, a well-formedness
     check —, the error codes); `tsc` clean (16 `@ts-expect-error`, 6 new); `vite build`
     passes; `cargo doc` without warnings. `js/test/browser/index.html` also draws the Mil-Dot
     with a far BDC and a target (inline SVG, `DOMParser` checks) — opened in Chrome
     2026-12-14 (rebuilt `js/dist`, served over HTTP): PASS, no console errors; crosshair with
     dots, labels 405 / 500 / 580 / 655 yd (the 5 yd step of the page) right of the lower dots,
     the red 18 in target outline visible around the 500 yd dot.
7. ✅ (2026-12-14; Linux `.so` / `.a` only — Windows `.dll` / `.lib` deferred, user
   2026-12-14, see "Decided about the first release") **C API** (user, 2026-12-13; "go ahead", 2026-12-14 — the details below are Claude's design, not yet reviewed by the user): a new crate
   `crates/ballistic-calculator-ffi` — the third facade next to the engine and the wasm one, so
   the engine stays free of `unsafe`. `cdylib` + `staticlib` (+ `rlib` for the tests); header
   `include/ballistic_calculator.h` generated by cbindgen 0.29 (dev-dependency; committed;
   `tests/header.rs` fails when it is stale, `BC_UPDATE_HEADER=1` regenerates it, and checks
   that it declares exactly the 25 exported functions). The original proposal said "over the
   phase 5 serde model"; done instead over the **JS facade's pure layer**, so C and JS share one
   JSON model, one set of conversions, property-path messages and error codes:
   - **The facade's `js` feature** (default on): wasm-bindgen, js-sys, tsify and the
     `#[wasm_bindgen]` shell are optional; every `#[tsify]` / `derive(Tsify)` became
     `cfg_attr(feature = "js", …)`, every shell item `#[cfg(feature = "js")]` (also
     `FacadeError::into_js`, `internal`, `string_argument`, the `Math.random` seed); a pure
     `reticle::mil_dot()` was added. Why: a spike that depended on the facade as it was exported
     8 `__wbindgen_*` runtime symbols from the `.so` (wasm-bindgen's `#[no_mangle]` items are
     not target-gated). The ffi crate depends on it with `default-features = false`. Caveat:
     `cargo build --workspace` unifies features (the facade is then built with `js`), so the C
     library is built with `-p ballistic-calculator-ffi`; `tests/c/run.sh` checks the exports.
     The generated `.d.ts` of `js/dist/{web,node}` is byte-identical before and after.
   - **API**: one function per JS function — `bc_calculate_zero`, `bc_calculate_trajectory`,
     the tools (`bc_convert_ballistic_coefficient`, `bc_barrel_twist_stability`,
     `bc_recommended_twist`, `bc_recommend_twist`, `bc_moving_target_lead`,
     `bc_point_blank_range`, `bc_hit_probability`, `bc_radar_drag_table`), files (`bc_read_drg`,
     `bc_write_drg`, `bc_read_ammunition`, `bc_write_ammunition`, `bc_ammunition_calibers`,
     `bc_ammunition_types`), reticles (`bc_read_reticle`, `bc_write_reticle`,
     `bc_mil_dot_reticle`, `bc_draw_reticle_svg(reticle, options, output)`), measurements
     (`bc_convert_measurement(value, unit, output)`, `bc_measurement_value(value, unit, double
     *result, output)`), `bc_version`, `bc_status_code`, `bc_free_string` — 25 in all. Reticles
     and measurements are in although the plan predates them (parity with JS: one model to
     document in phase 9).
   - **Calling convention** (stateless, thread-safe; no "last error" global):
     `BcStatus f(inputs…, char **output)`; inputs NUL-terminated UTF-8 (JSON, or file text for
     the `read_*` functions); `*output` = the result (JSON / file text) on success, the plain
     error **message** on an error (the code is the return value), freed by `bc_free_string`
     (accepts `NULL`); `*output` is `NULL` when there is nothing to return
     (`bc_measurement_value` on success). `NULL` / non-UTF-8 input or JSON of the wrong shape →
     `BC_STATUS_INVALID_INPUT` ("input: …", "options: …"); `NULL` `output` →
     `INVALID_INPUT` with nothing written; `catch_unwind` → `BC_STATUS_INTERNAL` ("panic: …");
     a result with a NUL character → `INTERNAL` (a message drops its NULs).
   - **`BcStatus`** (`#[repr(i32)]`; in C `typedef int32_t BcStatus` + `BC_STATUS_*`
     constants): OK 0, INVALID_INPUT 1, INVALID_MEASUREMENT 2, UNKNOWN_UNIT 3, INVALID_FORMAT 4,
     INVALID_BALLISTIC_COEFFICIENT 5, UNKNOWN_DRAG_TABLE 6, CUSTOM_DRAG_TABLE_REQUIRED 7,
     INVALID_DRAG_TABLE 8, INVALID_DRG_FILE 9, INVALID_ARGUMENT 10,
     UNUSABLE_BALLISTIC_COEFFICIENT 11, TRAJECTORY_CANNOT_BE_CALCULATED 12,
     ZERO_RANGE_CANNOT_BE_REACHED 13, NO_SOLUTION 14, INVALID_XML 15, INVALID_DATA 16, ERROR 98
     (an unknown code), INTERNAL 99 — exactly the JS `code`s; numbers stable.
     `bc_status_code(int32_t)` takes a plain integer (an out-of-range enum value would be UB in
     Rust) and gives `"UNKNOWN_STATUS"` for a non-status.
   - `bc_hit_probability` without a seed: `RandomState` (OS randomness) hashed with the time.
   - Lints: own `[lints.rust]` (`missing_docs`, `unsafe_op_in_unsafe_fn = deny`) — the
     workspace `forbid(unsafe_code)` cannot be relaxed per crate; every entry point is
     `pub unsafe extern "C"` with a `# Safety` section.
   - Tests (2026-12-14): **24** in the crate (25 since phase 8: `json_numbers_are_exact`, after
     the `float_roundtrip` fix described there) — 7 unit (panic → INTERNAL, NUL handling, unknown
     code, the status table covers every facade code), 15 through the C ABI (`tests/abi.rs`:
     NULLs, non-UTF-8, bad JSON, error codes and property paths, 8 concurrent threads, every
     function compared with the pure layer's JSON, the C#-written `.ammox` (4) and `.reticle`
     (5) files read and written back byte for byte, `.drg` round trip), 2 header tests.
     `tests/c/run.sh` (WSL): release build, `nm -D` shows only the 25 `bc_*` symbols,
     `reference.c` compiled with gcc 13 `-std=c11 -Wall -Wextra -Wpedantic -Werror`, the
     header also as C++17, linked with the `.so` and with the `.a` (`-lgcc_s -lutil -lrt
     -lpthread -lm -ldl -lc` from `--print native-static-libs`); both run the C#
     `TrajectoryTest` (8 tables, 1000 yd) and `CoriolisTrajectoryTest` (6 tables, 2000 yd)
     with the C# tolerances: **PASS**; with tolerances tightened 100× the Coriolis tables fail
     (519 checks), so the comparison is live. Workspace: 388 Rust tests, clippy (also the
     facade without `js`), fmt, wasm32 check, `cargo doc` clean; `js/build.sh` + Node 32/32.
   - **Not done (deferred, user 2026-12-14)**: the Windows `.dll` / `.lib` (Rust exists only in
     WSL; needs the MSVC toolchain on Windows or the `x86_64-pc-windows-gnu` target + mingw-w64
     in WSL — ask before installing); a C# P/Invoke or Python ctypes check.
8. ✅ (2026-12-14) **Samples** (user, 2026-12-13; "a good set, showing everything",
   2026-12-14 — the set below is Claude's design): `examples/` (README with the table of samples)
   - **Six samples in each language**, the same content: `trajectory` (zero, atmosphere, two
     wind zones with `maximumRange`, Coriolis, spin drift, output units, clicks, stability),
     `measurements` (units; the Rust one also the serde JSON of the data model), `ammunition`
     (legacy `.ammo` + `.ammox` read, `.ammox` write, the caliber / bullet type dictionaries,
     calculate with an entry), `drag_table` (`.drg` read + calculate vs G7 0.218, a radar table
     from Doppler readings, `.drg` write and read back), `tools` (BC conversion at a velocity
     and at Mach, twist stability / recommended / range, moving target lead, point-blank range,
     hit probability with a seed), `reticle` (Mil-Dot SVG with the far BDC in blue and a target,
     `bdc.reticle` read and drawn, a reticle of every element kind built in code, written as
     `.reticle`, read back, drawn; since phase 11 also a come-up dialed on a custom turret
     scale with `turretSetting` / `turretAdjustment`). Only the far BDC is drawn.
     Rust: `crates/ballistic-calculator/examples/*.rs` (+ `common/mod.rs`; `cargo run -p
     ballistic-calculator --example <name> [out]`), the engine's typed API. JS: `examples/js/`
     — a separate npm project depending on `file:../../js` (`node/*.mjs`, `node/typescript.ts`
     run by Node's type stripping and checked by `tsc` with three `@ts-expect-error` lines,
     `browser/index.html`, served by `serve.mjs` — `npm run serve`: a `file://` page cannot load
     modules and WebAssembly; opened that way the page says how to start it). C: `examples/c/` (Makefile, `common.[ch]`, six `.c`; JSON with
     **cJSON 1.7.19 vendored** in `third_party/cjson/` — the user's choice, 2026-12-14; MIT).
     Inputs: `examples/data/` (copies of C# files, see its README); outputs: the folder given
     as argument, default `<temp>/ballistic-calculator-examples/<language>`.
   - **Identical output across the three APIs**: trajectory, ammunition, drag_table, tools and
     reticle print exactly `examples/expected/*.txt` (written from the Rust run) in Rust, JS and
     C, and write byte-identical `.ammox`, `.drg`, `.reticle` and three `.svg` files. The tables
     use one formatter per language (fixed decimals, never `-0`).
   - **`examples/check.sh`** (WSL): Rust examples; `js/build.sh`, `npm pack`, the `.tgz`
     installed into `examples/js` (the release form), the six samples + `typescript.ts` + `tsc`;
     the C library (`-p`), `make`, the six programs; the comparisons; coverage — every `bc_*`
     of the header in `examples/c/*.c`, every `export function` of the `.d.ts` in the JS
     samples, a list of Rust API items in the Rust samples. `UPDATE_EXPECTED=1` rewrites
     `expected/`. Checked that a changed expected line fails it.
   - **Browser page** checked in Chrome (2026-12-14): the table, the Mil-Dot with the load's BDC
     (250 / 360 / 455 / 540 yd, as the samples), metric units (m / cm / mrad, labels 235 / 330
     / 420 / 495 m), an error (`INVALID_MEASUREMENT` with the property path, the field marked
     `aria-invalid` and focused), a `.ammox` loaded through the file input; no console errors.
   - **Found and fixed on the way (C API, phase 7)**: `serde_json` in the ffi crate parsed
     numbers without `float_roundtrip`, so a number could come back 1 ulp off (a radar drag
     table written as `.drg` through the C API differed in the last digit from the JS one).
     Feature enabled; regression test `json_numbers_are_exact` (fails without it). Also: cJSON
     prints a double with 15 digits when it reads back within a relative tolerance, so in
     principle a number may come back one bit off; with the fix above, routing the tables
     through cJSON parse + print gave the same bytes (checked), so this is a precaution: the C
     drag_table sample passes the library's JSON text through (`cJSON_AddRawToObject`), noted
     in `examples/c/common.h` and the ffi README.
   - Checks (2026-12-14): `examples/check.sh` PASS; workspace clippy / fmt clean; 389 Rust
     tests.
9. ✅ (2026-12-14) **Documentation** (user, 2026-12-13/14): a docgen site — Gehtsoft's
   docgen **0.1.35** (MyGet), **hand-written, no auto-generation**, covering all three APIs; the
   built site is copied into **`docs/`** at the repository root (committed) for GitHub Pages
   ("Deploy from a branch", `main`, `/docs`). Decided at the start (user, 2026-12-14): the Rust
   reference is hand-written in docgen too (no rustdoc export into `docs/`). The measurements
   repo gets the same treatment next (after its missing parts are written).
   - `doc/`: `project.proj` (`MakeDoc` → `doc/dst/`; `PublishDoc` replaces `../docs/` and writes
     `.nojekyll` — not `Publish`, which collides with the .NET SDK target), `project.xml`,
     `NuGet.config` (the public MyGet feed, no env variable), `doc.bat`, `publish.bat`,
     `README.md` (build, sources, the `.ds` rules found). Builds on Windows with the .NET SDK
     (the Rust toolchain is not needed). `docs/** -text` in `.gitattributes`; the build is
     deterministic (two builds byte-identical).
   - Sources: `src/index.ds` (start page, license, risk, no-warranty), `src/guide/` (Getting
     started with the same first trajectory in three tabs — the programs were run and their real
     output is shown —, measurements and units, inputs, conventions, zeroing, the trajectory,
     drag tables, files, reticles, tools, errors with the JS / C / Rust codes, samples,
     differences from C#; **How We Calculate** = the C# documentation's four method articles
     (the mathematics is the same as in the method articles of the Ballistic Calculator 2 user guide,
     `docs/method/`; those add links to the app's own guide pages and the "Prefer to watch?" lines,
     taken over here; the C# "Selecting the historical scheme" example became Rust/JS/C tabs), C# `clink`s
     re-pointed to the Rust pages, a note on the C# names, the **video links** of the series
     *How Ballistic Calculator 2 Works* (playlist `PLT6PFXXzutKY`, episodes 1–4 per article),
     MathJax prolog), `src/rust/` (crate, measurements, ~40 types and module pages; written by a
     sub-agent from a throwaway generator, the `.ds` are now the source), `src/js/` (install,
     string/union types, the 23 functions, 50 interfaces), `src/c/` (build, calling convention,
     the 25 functions, `BcStatus`). Keys prefixed by language (`rust.`, `js.`, `c.`).
   - Checked (2026-12-14): 0 errors, no unknown links, 705 pages (`docs/`: 730 files, 6.5 MB);
     no duplicate keys, no raw `&`; every `bc_` function, every `export function` and
     `export interface` has a page; viewed in Chrome under a subpath (`/docs/`): navigation,
     the tabbed example, the MathJax formulas, the reference pages. `docs/index.html` opened as
     a file shows the pages, but the table of contents does not follow (frames on `file://`).
   - docgen quirks found (in `doc/README.md`): BBCode and `**` / `//` are parsed inside code;
     fences inside `@example`/`@tab` render empty (use `!` lines); an unknown class `@type`
     drops the class silently; declaration languages are `rust`, `typescript`, `cpp`.
   - Not documented: `init` of the `/web` build has no page of its own (it is not in the Node
     `.d.ts`; described in `js.install`); Rust `time` module, `DragTableNode`, `DragTablePoint`,
     `SvgPath`, `STANDARD_DENSITY` only mentioned. The app user-guide articles of Ballistic
     Calculator 2 (dialogs, tabs) are not copied: they describe the GUI.
10. **Publish** — **done 2026-12-14** (measurements 0.1.0 and calculator 0.1.0 released; see
   below). (The last step, user 2026-12-13): both repos become public once the port is
   done. Proper README for each repo and crate, rustdoc complete, `js/README.md` as the npm
   README; `Cargo.toml` metadata (`description`, `repository`, `readme`, `keywords`,
   `categories`, `rust-version`, `include`/`exclude` so `tests/data` stays out of the crate);
   `publish = false` on the wasm crate (note: `ballistic-calculator-ffi` depends on it — its pure
   layer — so publishing the C API crate means publishing the facade too, or moving the pure
   layer into its own crate; the ffi crate itself is a `cdylib` for C, `publish = false` too);
   `"private": true` dropped and `"files"` checked in `js/package.json`. Release order: measurements first (tag), then switch the calculator's
   path dependency to it, then tag the calculator. **Done for measurements (2026-12-14)**: measurements
   0.1.0 released (tag `v0.1.0`, GitHub Release, package metadata) and the calculator switched to
   the git dependency on that tag (`Cargo.lock` pinned to commit `2cb314b`); a local checkout is
   used through a git-ignored `.cargo/config.toml` `[patch]` (see `../CLAUDE.md`). Distribution starts with **GitHub
   Releases**: a git tag per crate (Rust users depend on `git` + `tag`) and the `npm pack`
   `.tgz` attached to the calculator release. crates.io / npmjs.com may follow later (they
   need the measurements crate published first; versions there are permanent). Decide before
   publishing: LGPL and Rust static linking (keep as is, add a static-linking exception, or
   another license).
   **Before the release, for the documentation (phase 9)**: the docs already describe it — the
   tag `v0.1.0` (`rust.install` uses git + tag for both crates, which works only after the
   calculator's `../measurements` path dependency is switched to the measurements repo), the
   `.tgz` on GitHub Releases (`js.install`), the public repository links (start page, README),
   the Pages URL `https://nikolaygekht.github.io/BallisticCalculator.Rust/` (README). Rebuild
   `docs/` (`doc/publish.bat`) after any API change. Enable Pages (Settings → Pages → `main`,
   `/docs`) once the repository is public (a private personal repository needs a paid plan for
   Pages, and a Pages site is public anyway).
   **The calculator release 0.1.0 (2026-12-14)**: `tools/release.sh` (WSL) builds the release
   files into `~/.cache/bsc-rust/release/<v>/` — the npm `.tgz` (`npm pack` of `js/`, with a
   copy of `LICENSE`), `ballistic-calculator-web-<v>.tar.gz` (`dist/web` alone),
   `ballistic-calculator-c-<v>-x86_64-linux-gnu.tar.gz` (header, `.so`, `.a`, LICENSE, README;
   the `.so` needs glibc 2.34), `SHA256SUMS` — and copies the browser build into
   `docs/web/<v>/`. Browsers cannot import release assets (GitHub serves them as
   `application/octet-stream`, `nosniff`, attachment, no CORS — checked), so the browser build
   is served by **GitHub Pages** (`Access-Control-Allow-Origin: *`, user's choice 2026-12-14);
   `doc/project.proj` `PublishDoc` keeps `docs/web/` and copies the browser sample to
   `docs/demo/`. The browser sample loads the released build by default (a classic script
   writes the import map; `?local` = `../node_modules`), so it also works opened as a file.
   No `.crate` assets: the crates depend on git sources (Rust users: git + tag). License kept
   as is (LGPL-2.1-or-later, user 2026-12-14). `"private"` dropped from `js/package.json`.
   Next release: bump the workspace version and `js/package.json` together, the version in
   the URL of `examples/js/browser/index.html` and the docs (`js.install`, `c.build`,
   README), run `tools/release.sh`, `doc/publish.bat`, commit, tag, attach the files.
   Also (from phase 8): the Rust examples read `../../examples/data` (outside the crate: fine for
   git dependencies, not for a crates.io package — move or embed the data then); the vendored
   cJSON (`examples/c/third_party/cjson`, MIT) keeps its `LICENSE` and needs a mention in the
   release notes / README of the repository.

11. ✅ (2026-12-19) **C# 1.1.14** (`18d59fc..a7d5764`; Gehtsoft.Measurements 1.1.19, ported
   into measurements at the same time). **Released 0.1.1** (2026-12-19, both repos, tag
   `v0.1.1`; a patch number despite the breaking changes, the user's decision). Ported:
   - **Turret scales** (C# `Data/TurretMark.cs`, `TurretScale.cs`, `TurretSetting.cs`):
     `src/turret.rs` — `TurretMark`, `TurretScale` (`find`, `mark_adjustment`,
     `to_adjustment`, `to_adjustment_by_name`, `to_setting`), `TurretSetting`; errors
     `UnknownTurretMark`, `InvalidTurretScale` (C# `ArgumentException` /
     `InvalidOperationException`); clicks rounded half away from zero as C#
     (`MidpointRounding.AwayFromZero`); a click count beyond `i32` saturates (C# casts
     unchecked). Tests: the C# `TurretScaleTest` + JSON (`tests/turret_scale.rs`).
   - **Reticle zeroing data** (C# `ReticleDefinition`): `description`, `sight_height`,
     `zero_distance`, `vertical_offset`, `ammunition`, `rifling`, `vertical_click`,
     `horizontal_click`, `vertical_scale`, `horizontal_scale`, all `Option`; `.reticle`
     read/write in the C# property order (the ammunition child reuses the ammunition BXml
     writer; a scale is `<vertical-scale data-type="turret-scale">` with `<marks>`, written
     even when empty). The C# `Clone_WithoutSizeAndZero` test is not ported: `size` is not
     optional here. Tests: the C# `ReticleZeroingDataTest` (`tests/reticle_zeroing.rs`); the
     C#-written `zeroing.reticle`, `zeroing-partial.reticle`, `zeroing-handwritten.reticle`
     read and written back byte for byte; the regenerated `mildot*.reticle` (8 BDC points).
   - **New deliberate difference**: C# reads the zero point when *any* attribute starts with
     `zero-`, so a reticle with `zero-distance` but no zero point (C# writes it,
     `zeroing-partial.reticle`) cannot be read back by C# 1.1.14 ("The value of the property
     ReticlePosition.X is not found", checked with a C# console). Here the zero point is read
     only when `zero-x` or `zero-y` is present (rustdoc of `read_reticle`, the test).
   - **BDC labels** (C# `CalculateBdc`): rows at distance ≤ 0 skipped, one label per crossed
     point with its distances joined by `/` (a repeated rounded distance once), labels in BDC
     point order. Checked byte for byte: `tests/data/csharp-written/bdc/` (C# 1.1.14 dumps of
     three trajectories as text and 12 SVGs, near/far × yd/m) → `tests/bdc_csharp_compat.rs`.
     `SvgCanvas` and the ammunition XML did not change in C#, so their 1.1.13 references stay.
   - **Mil-Dot**: C# 1.1.14 adds the upper BDC points (the former deliberate difference).
   - **Hit probability** (C# `HitProbability`): `HitProbabilityErrorMode { Percent, Absolute }`
     and the absolute errors `muzzle_velocity_deviation` (velocity), `distance_error`
     (distance), `wind_error` (velocity: an extra trajectory with a full 90° crosswind gives
     the drift per unit of wind error); validation checks only the active value; the random
     call order is unchanged. Tests: the six new C# tests.
   - **Facade / C API**: `turretAdjustment` / `turretSetting` (`bc_turret_adjustment`,
     `bc_turret_setting`: 27 functions), codes `UNKNOWN_TURRET_MARK` (17),
     `INVALID_TURRET_SCALE` (18); the reticle and hit probability inputs gained the new
     properties (`RiflingInput` shared with `RifleInput`); measurement kinds AreaDensity and
     Momentum (measurements 0.1.1). Samples: the reticle sample dials a come-up on a custom
     turret scale (same output in Rust, JS, C). Docs: `js/README.md`, `doc/src` (Rust, JS, C,
     guide), `docs/` rebuilt.
   - Breaking changes for users of 0.1.0: the measurements 0.1.1 API (`UnitInfo` alternative
     names, `TimeUnit` rewritten, `Rankin` → `Rankine`); `ReticleDefinition` and
     `HitProbabilityParameters` have new public fields (struct literals must add them or use
     `new` / `Default`); the BDC labels of a near BDC and of points crossed twice changed.
   - Totals: 428 Rust tests (engine 356 + 17 doctests, facade 29, C API 26), Node 33/33, the C
     reference test, `examples/check.sh` PASS.
   - **Release 0.1.1** (2026-12-19): measurements committed, tagged `v0.1.1`, pushed, GitHub
     Release with the `cargo package` `.crate`; the calculator switched to `tag = "v0.1.1"`
     (`Cargo.lock` pinned to `4a06d5a`; during the work the tag was kept at `v0.1.0`: cargo
     fetches the git source even under a `[patch]`, so a tag that does not exist yet breaks
     the build), `.cargo/config.toml` removed, checks run against the published tag,
     `tools/release.sh` (`docs/web/0.1.1/`, which `examples/js/browser` and `docs/demo` load),
     `doc/publish.bat`, commit, tag `v0.1.1`, push, GitHub Release with the release files.

## Decided at the start of phase 5 (user, 2026-12-13)

- **JSON field naming: camelCase** ("as is customary"; JS convention). No conflict with C#: the
  C# app exchanges only XML (`.ammo`/BXml, `.reticle`) and `.drg`; JSON appears in C# only in two
  round-trip tests.
- **Time** exists only in `TrajectoryPoint.time`. Written as a .NET `TimeSpan` string,
  `hh:mm:ss.fffffff` (the user: "hours:minutes:seconds.fraction"; 7 digits = ticks, C# reads
  it); reading also accepts a number of milliseconds (what C# BXml writes).
- **XML writing:** needed for ammunition files, **only the new BXml form**
  (`<ammunition-library-entry>`, the app's `.ammox`); the legacy `.ammo` (`<ammo-info-ex>`) is
  read-only. Rifle/atmosphere/trajectory/reticle XML: not requested (reticle XML was added
  with phase 6, read and write).

## Decided about the first release (user, 2026-12-14)

- First release: **JavaScript (npm package) and Linux (Rust crate, C library `.so` / `.a`)**,
  with full samples (phase 8) and the documentation (phase 9). Windows (the `.dll` / `.lib`,
  MSVC instructions, a C# P/Invoke check) and anything else come after that release.

## Decided about publishing (user, 2026-12-13)

- npm package name: **`@nikolaygekht/ballistic-calculator`** (scoped; applied to `js/` and its
  tests).
- Published first as **GitHub Releases** (tags + the npm `.tgz`), after the repos are made
  public at the end of the port (phase 10).
