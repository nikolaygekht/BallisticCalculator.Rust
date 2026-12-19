# npm package `@nikolaygekht/ballistic-calculator`

The wasm facade (`crates/ballistic-calculator-wasm`) packaged for JavaScript and TypeScript.
Released as a `.tgz` attached to the GitHub releases of the repository (not on npmjs.com yet):

```sh
npm install https://github.com/nikolaygekht/BallisticCalculator.Rust/releases/download/v0.1.1/nikolaygekht-ballistic-calculator-0.1.1.tgz
```

The browser build of each release is also served by the documentation site, for pages without
npm: `https://nikolaygekht.github.io/BallisticCalculator.Rust/web/<version>/ballistic_calculator.js`.
Documentation: <https://nikolaygekht.github.io/BallisticCalculator.Rust/>.

## Layout of the package

`build.sh` (run in WSL) fills `dist/`:

| Folder | Built by | Used for | Entry |
|---|---|---|---|
| `dist/node` | `wasm-pack --target nodejs` (CommonJS, reads the `.wasm` from disk) | Node | `"."`, `node` condition |
| `dist/esm` | a 3-line wrapper over `dist/web`: top-level `await init()` | bundlers (Vite, webpack 5, …) | `"."`, `default` condition |
| `dist/web` | `wasm-pack --target web` (ESM, `init()` fetches the `.wasm` by URL) | plain browsers, `<script type="module">` | `"./web"` |

```js
import { calculateTrajectory } from "@nikolaygekht/ballistic-calculator";          // Node, bundlers: ready on import
import init, { calculateTrajectory } from "@nikolaygekht/ballistic-calculator/web"; // plain browser: await init() first
```

No bundler configuration is needed: Vite and webpack 5 understand
`new URL("….wasm", import.meta.url)` and top-level await by themselves. wasm-pack's own
`--target bundler` is not used because it imports the `.wasm` as an ES module, which Vite
rejects without `vite-plugin-wasm` (checked with Vite 7.3).

## API

Every function takes one object and returns a plain object or array (`readDrg`,
`readAmmunition`, `readReticle` and the measurement helpers take strings; the dictionaries and
`milDotReticle` take nothing; `drawReticleSvg` takes a reticle and its options). Property names are camelCase. Every measurement is a string,
`"<number><unit>"` (`"100yd"`, `"2600ft/s"`, `"59°F"`), typed by template-literal types generated
from the Rust unit tables (`DistanceString = \`${number}${DistanceUnitName}\``, …), so a wrong
unit is a compile error in TypeScript. Results are full-precision strings (they read back as
exactly the same value). Optional properties may be omitted or `null`; extra properties are
ignored.

```js
const ammunition = { weight: "168gr", ballisticCoefficient: "0.223G7", muzzleVelocity: "2700ft/s" };
const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };
const zero = calculateZero({ ammunition, rifle });              // { zeroDropAdjustment: "…rad" }
const trajectory = calculateTrajectory({
  ammunition, rifle,
  shot: { ...zero, step: "100yd", maximumDistance: "1000yd" },  // not zeroed without the spread
  wind: [{ velocity: "10mph", direction: "90°" }],
  options: { outputUnits: { distance: "yd", drop: "in", windage: "in" } },
});
measurementValue(trajectory[5].drop, "in");                     // → a number of inches
```

| Function | Input | Result |
|---|---|---|
| `calculateZero` | `ZeroInput { ammunition, rifle, atmosphere?, shot?: ZeroShotInput, wind?: WindInput[], dragTable?, accuracy?, options? }` | `ZeroResult { zeroDropAdjustment, zeroWindageAdjustment? }` |
| `calculateTrajectory` | `TrajectoryInput { ammunition, rifle, atmosphere?, shot: ShotInput, wind?, dragTable?, options? }` | `TrajectoryPoint[]` |
| `convertBallisticCoefficient` | `ConvertBallisticCoefficientInput { ballisticCoefficient, targetTable, referenceVelocity? \| referenceMach?, atmosphere? }` | `BallisticCoefficientResult { ballisticCoefficient, value, table }` |
| `barrelTwistStability` | `BarrelTwistStabilityInput { ammunition, riflingStep, atmosphere? }` | `{ stability }` |
| `recommendedTwist` | `RecommendedTwistInput { ammunition, targetStability, atmosphere? }` | `{ riflingStep }` |
| `recommendTwist` | `RecommendTwistInput { ammunition, atmosphere?, minimumStability?, optimalStability?, maximumStability? }` | `TwistRecommendation` |
| `movingTargetLead` | `MovingTargetLeadInput { targetSpeed, movingDirection, timeOfFlight, range }` | `{ lead, leadAngle }` |
| `pointBlankRange` | `PointBlankRangeInput { trajectory, vitalZoneSize, aim?: "center" \| "bottom" }` | `PointBlankRangeResult` |
| `hitProbability` | `HitProbabilityInput { …a trajectory input, parameters: { targetSize, …, seed? } }` | `HitProbabilityResult` |
| `radarDragTable` | `RadarDragTableInput { readings, bulletWeight, bulletDiameter, … }` | `DrgDragTable` |
| `readDrg` | the text of a `.drg` file | `DrgDragTable { name, source?, ammunition, points }` |
| `writeDrg` | `DrgDragTable` (as `readDrg` / `radarDragTable` return it) | the text of a `.drg` file |
| `readAmmunition` | the text of an ammunition file (`<ammunition-library-entry>` or legacy `<ammo-info-ex>`) | `AmmunitionLibraryEntry { name, source?, caliber?, ammunitionType?, barrelLength?, ammunition }` |
| `writeAmmunition` | `AmmunitionLibraryEntry` | the text of an `<ammunition-library-entry>` file |
| `ammunitionCalibers` | — | `AmmunitionCaliber[] { typeOfAmmunition, caliberGroup?, bulletDiameter, name, alternativeNames }` |
| `ammunitionTypes` | — | `AmmunitionType[] { abbreviation, name }` |
| `readReticle` | the text of a `.reticle` file | `ReticleDefinition { name, size, zero?, …zeroing data?, elements, bulletDropCompensator? }` |
| `writeReticle` | `ReticleDefinition` | the text of a `.reticle` file |
| `milDotReticle` | — | `ReticleDefinition` (the Mil-Dot reticle) |
| `turretAdjustment` | `TurretAdjustmentInput { scale: TurretScale, mark, clicks?, clickValue? }` | `{ adjustment }` |
| `turretSetting` | `TurretSettingInput { scale: TurretScale, adjustment, clickValue? }` | `TurretSetting { mark, clicks, adjustment, remainder }` |
| `drawReticleSvg` | `(reticle: ReticleDefinition, options: DrawReticleSvgOptions { width, height, title?, viewBoxWidth?, yToXRatio?, bdc?: BdcOverlay, targets?: TargetOverlay[] })` | the text of an SVG document |
| `convertMeasurement` | `(value: MeasurementString, unit: UnitName)` | `MeasurementString` |
| `measurementValue` | `(value: MeasurementString, unit: UnitName)` | `number` |
| `version` | — | `string` |

- The inputs mirror the engine: `AmmunitionInput { weight, ballisticCoefficient ("0.325G7",
  "F1GC"), muzzleVelocity, bulletDiameter?, bulletLength?, customTableFileName? }` (the file
  name is kept for the ammunition files; the calculation ignores it), `AtmosphereInput { altitude,
  pressure, temperature, humidity (0…1), pressureAtSeaLevel? }` (omitted: the engine default),
  `RifleInput { sight, zero, rifling? }`, `WindInput { velocity, direction, maximumRange? }`,
  `ShotInput { step, maximumDistance, zeroDropAdjustment?, … }`, `DragTableInput { points }` (a
  custom `GC` curve; a `DrgDragTable` can be passed as is), `CalculatorOptions { integrator?,
  maximumCalculationStepSize?, outputUnits? }`.
- Without `outputUnits` the results are in the engine's units: meters, the muzzle velocity's
  unit, joules, radians, pounds, seconds. The tools answer in the engine's
  units; convert with `convertMeasurement`.
- `calculateZero` uses only `shotAngle`, `barrelAzimuth` and `latitude` of its `shot` (every
  property is optional, so a whole `ShotInput` can be passed).
- `hitProbability` without `parameters.seed` is seeded from `Math.random()`. Each of its three
  errors is a percentage by default (`muzzleVelocityDeviationPercent`, `distanceErrorPercent`,
  `windErrorPercent`); with `muzzleVelocityDeviationMode`, `distanceErrorMode` or
  `windErrorMode` set to `"absolute"` the matching measurement is used instead
  (`muzzleVelocityDeviation`, a velocity; `distanceError`, a distance; `windError`, a
  velocity, the error of a crosswind) and the percentage is ignored.
- Files: the functions take and return **text**; reading and saving the file is the caller's
  business. `readAmmunition` reads both XML forms of the C# application (a byte order mark is
  ignored); `writeAmmunition` writes only the current `<ammunition-library-entry>` form, exactly
  as the C# application does (`\r\n` line ends, no XML declaration; save it as UTF-8) — the
  legacy `<ammo-info-ex>` form is read-only. The `ammunition` of an entry is an
  `AmmunitionInput` and goes straight into `calculateTrajectory`. `writeDrg` writes the text the
  C# `DrgDragTable.Save` writes (`CFM` header with `name`, `source` and the projectile's weight,
  diameter and length; `\r\n` line ends; numbers in their shortest exact form); C# saves it as
  ASCII, so non-ASCII characters become `?` there, while the text here keeps them.
- `ammunitionCalibers()` / `ammunitionTypes()`: the standard dictionaries of the C# application
  (the caliber `name` and the type `abbreviation` are the values of
  `AmmunitionLibraryEntry.caliber` / `.ammunitionType`).
- Reticles: a `ReticleDefinition` is `{ name, size: { x, y }, zero?: { x, y }, elements,
  bulletDropCompensator? }`; every coordinate and size is an angle (`AngleString`, e.g.
  `"1mil"`, `"0.5moa"`), `x` to the right and `y` up from the zero point (`zero` itself is
  measured from the top-left corner, `y` down; omitted = the center). `elements` are tagged by
  `type`: `{ type: "line", start, end }`, `{ type: "circle", center, radius, fill? }`,
  `{ type: "rectangle", topLeft, size, fill? }`, `{ type: "text", position, textHeight, text,
  anchor?: "left" | "right" | "center" }`, `{ type: "path", fill?, elements }` with the steps
  `{ type: "moveTo" | "lineTo", position }` and `{ type: "arc", position, radius, clockwise,
  majorArc }`; every element but the text also has `lineWidth?`, `color?` (an SVG color,
  default black) and `lineStyle?: "solid" | "dashed" | "dotted"`, the text `color?`.
  `bulletDropCompensator` points are `{ position, textOffset, textHeight }`. A reticle may also
  carry the data it was zeroed with, every property optional: `description`, `sightHeight`,
  `zeroDistance`, `verticalOffset` (distances), `ammunition` (an `AmmunitionInput`), `rifling`
  (`{ riflingStep, direction: "left" | "right" }`), `verticalClick`, `horizontalClick`
  (angles; an application uses them instead of the sight's clicks), and `verticalScale`,
  `horizontalScale`: a `TurretScale { name?, zeroMark?, marks: [{ name, angle }] }`, the marked
  turret drum of a scope such as the PSO-1 (each mark's angle measured from the start of the
  scale; the zero mark, the first mark when omitted, is where the rifle is zeroed). The shape is
  the engine's JSON. `readReticle` / `writeReticle` read and write the `.reticle` XML of the C#
  application (byte-compatible with it; `\r\n` line ends, save as UTF-8). `milDotReticle()`
  has 8 BDC points, at the dots −1…−4 **and** +1…+4 mrad, as the C# library since 1.1.14.
- `turretAdjustment({ scale, mark, clicks?, clickValue? })` is the adjustment a turret setting
  gives, from the zero mark: the mark's angle less the zero mark's, plus `clicks` (a signed
  number) of `clickValue`; `clickValue` is required when `clicks` is not 0.
  `turretSetting({ scale, adjustment, clickValue? })` is the reverse: the mark nearest to the
  `adjustment` (the first of equally near marks), the clicks from it (rounded; 0 without
  `clickValue`), the `adjustment` that setting actually gives and the `remainder` the clicks
  cannot reach; the angles are in the unit of the given `adjustment`.
- `drawReticleSvg(reticle, options)` returns an SVG document (put it into a page as inline SVG,
  an `<img src="data:image/svg+xml,…">`, or save it): the reticle fills the view box
  (`viewBoxWidth`, default 10000, × `viewBoxWidth · yToXRatio`, default 1) shown `width` ×
  `height` big (CSS sizes: `"5in"`, `"400px"`). Draw order: the reticle, the BDC labels, the
  targets. `bdc: { trajectory, zero, near, units, color? }` labels each BDC point with the
  distance (in `units`, rounded) of the first trajectory row after the trajectory crosses the
  point's height — `near: false` looks at the rows from `zero` on, `near: true` at the rows
  before it (rows at distance 0 or less are skipped); a point crossed more than once (an upper
  dot of a near BDC, on the way up and down) gets one label with every distance, `"65/163"`;
  use a step of 25 yd or less; labels are black by default. Each of `targets: [{
  trajectory, size, distance, color?, lineWidth? }]` is a square `size` wide drawn where the
  trajectory is at `distance` (red by default; outline `lineWidth` wide, an angle, by default
  1/500 of the reticle's width — the C# library draws one canvas unit, too thin to see; nothing
  is drawn when the trajectory does not extend past `distance`). `trajectory` is the array `calculateTrajectory` returns, as is (any
  `outputUnits`; only `distance`, `dropAdjustment`, `windageAdjustment` are read).
- `convertMeasurement` / `measurementValue` work for every kind; unit names that belong to
  several kinds (`N`, …) are resolved by trying the kinds in a fixed order (distance, velocity,
  angle, weight, energy, pressure, temperature, time, density, acceleration, area, force, gas
  consumption, power, rotational speed, solid angle, torque, volume, area density, momentum): the
  first kind that reads the value and has the unit wins.

Errors are thrown as `Error` objects with a `code` property:

| Code | When |
|---|---|
| `INVALID_INPUT` | not an object of the declared shape (missing property, wrong type, bad enum value) |
| `INVALID_MEASUREMENT` | a measurement string cannot be read; the message names the property (`rifle.zero.distance: …`) |
| `UNKNOWN_UNIT` | a unit name is not a unit of the required kind |
| `INVALID_BALLISTIC_COEFFICIENT`, `UNKNOWN_DRAG_TABLE` | bad `"0.325G7"` text / table name |
| `CUSTOM_DRAG_TABLE_REQUIRED` | a `GC` coefficient without `dragTable` |
| `INVALID_DRAG_TABLE`, `INVALID_DRG_FILE` | fewer than 2 points / Mach not ascending; an unreadable `.drg` |
| `INVALID_ARGUMENT` | an unusable argument (a form factor without the diameter, a zero step, a view box smaller than 1 × 1, …) |
| `UNUSABLE_BALLISTIC_COEFFICIENT` | a coefficient that is not a positive finite number |
| `TRAJECTORY_CANNOT_BE_CALCULATED`, `ZERO_RANGE_CANNOT_BE_REACHED` | the engine's calculation failures |
| `NO_SOLUTION` | valid input without an answer (the path never enters/leaves the point-blank corridor) |
| `INVALID_XML` | an ammunition or reticle file that is not well-formed XML or not an ammunition entry / a reticle (another root, a required attribute missing, a value that cannot be read); the message (`invalid XML: …`) says which |
| `INVALID_DATA` | an invalid line of a data list (the engine's caliber list reader; the standard dictionaries returned here never fail) |
| `UNKNOWN_TURRET_MARK` | `turretAdjustment`: the scale has no mark of that name |
| `INVALID_TURRET_SCALE` | a turret scale without marks, or whose zero mark is not one of its marks |
| `INTERNAL` | a result could not be converted to JS (a bug) |

Known limitation: `readDrg` accepts a `.drg` whose Mach numbers are not strictly ascending (as
the C# reader does), but such points are rejected as `dragTable` and by `writeDrg`
(`INVALID_DRAG_TABLE`): the engine builds a table from points only through its checked
constructor.

## Samples

[`../examples/`](../examples/README.md): six Node samples (`examples/js/node/*.mjs`: trajectory,
measurements, ammunition files, drag tables, tools, reticles), a TypeScript sample, and a
calculator page for a plain browser (`examples/js/browser/`, import map, file input, inline
SVG). `examples/js` is a separate project that installs this package; `bash examples/check.sh`
runs the samples against the packed `.tgz`.

## Tests

All from `js/` in WSL, after `bash build.sh` and `npm install`:

- **Node**: `node --test test/node/` —
  - `package.test.mjs`: ESM import and CommonJS `require` through the package `exports`, zero +
    trajectory, output units, every tool, the measurement helpers, the files (a real legacy
    `.ammo` from `../tests/data/legacy-ammo/` read, calculated with, written as BXml and read
    back; `writeDrg` → `readDrg` round trips), the dictionaries, the reticles (the sample
    `.reticle` files read, written and read back, the C#-written ones written back byte for
    byte; Mil-Dot; `drawReticleSvg` with a real trajectory passed as returned: far and near BDC
    labels, a target, a well-formedness check of the SVG, escaping), the error codes, 20 000
    failing calls without a leak;
  - `reference.test.mjs`: the C# reference tables (`../tests/data/reference/`) through the
    package — a JS port of the C# `TableLoader` and the `TrajectoryCalculatorTest` comparisons
    with the same tolerances: the 8 tables of `TrajectoryTest`, the 6 `be_coriolis_*` tables,
    `Custom2` (`drg2.txt` through `readDrg`) and the Sierra `.drg` vs its published G7 BC.
- **TypeScript**: `npx tsc -p test/types` — the declarations compile, and the
  `@ts-expect-error` lines prove the types reject wrong units, kinds, drag tables, enum values
  and missing properties.
- **Plain browser**: `python3 -m http.server 8765` in `js/`, open
  `http://127.0.0.1:8765/test/browser/` — a short zero + trajectory, and the Mil-Dot reticle
  with a far BDC and a target drawn into the page as inline SVG (parsed with `DOMParser`);
  shows `PASS` and the rows.
- **Vite**: in `test/vite/`: `npm install`, `npx vite build`,
  `npx vite preview --port 8766 --host 127.0.0.1`, open `http://127.0.0.1:8766/` — the same zero
  + trajectory; shows `PASS` and the rows.

Last run 2026-12-13 (wasm-bindgen 0.2.130, wasm-pack 0.15.1, tsify 0.5.8, Node 26.14,
TypeScript 5, Vite 7.3.8): Node 25/25 (16 reference tables) pass, `tsc` clean, `vite build`
succeeds; the plain-browser and Vite pages show PASS in Chrome (identical rows). The
reference trajectories of the wasm build are bit-identical to the native ones (430 rows compared
as full-precision text). After the phase 5 file functions (2026-12-13): Node 28/28, `tsc` clean
(10 `@ts-expect-error` negatives), `vite build` succeeds (the browser pages were not re-checked).
After the phase 6 reticle functions (2026-12-13): Node 32/32, `tsc` clean (16
`@ts-expect-error` negatives), `vite build` succeeds; the plain-browser page now also draws the
Mil-Dot reticle (not yet opened in a browser).
