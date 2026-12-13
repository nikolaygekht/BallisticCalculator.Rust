# npm package `ballistic-calculator`

The wasm facade (`crates/ballistic-calculator-wasm`) packaged for JavaScript and TypeScript.
Private for now (`"private": true`); the package name is a placeholder.

## Layout of the package

`build.sh` (run in WSL) fills `dist/`:

| Folder | Built by | Used for | Entry |
|---|---|---|---|
| `dist/node` | `wasm-pack --target nodejs` (CommonJS, reads the `.wasm` from disk) | Node | `"."`, `node` condition |
| `dist/esm` | a 3-line wrapper over `dist/web`: top-level `await init()` | bundlers (Vite, webpack 5, …) | `"."`, `default` condition |
| `dist/web` | `wasm-pack --target web` (ESM, `init()` fetches the `.wasm` by URL) | plain browsers, `<script type="module">` | `"./web"` |

```js
import { calculateTrajectory } from "ballistic-calculator";          // Node, bundlers: ready on import
import init, { calculateTrajectory } from "ballistic-calculator/web"; // plain browser: await init() first
```

No bundler configuration is needed: Vite and webpack 5 understand
`new URL("….wasm", import.meta.url)` and top-level await by themselves. wasm-pack's own
`--target bundler` is not used because it imports the `.wasm` as an ES module, which Vite
rejects without `vite-plugin-wasm` (checked with Vite 7.3).

## API

Every function takes one object and returns a plain object or array (`readDrg` and the
measurement helpers take strings). Property names are camelCase. Every measurement is a string,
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
| `convertMeasurement` | `(value: MeasurementString, unit: UnitName)` | `MeasurementString` |
| `measurementValue` | `(value: MeasurementString, unit: UnitName)` | `number` |
| `version` | — | `string` |

- The inputs mirror the engine: `AmmunitionInput { weight, ballisticCoefficient ("0.325G7",
  "F1GC"), muzzleVelocity, bulletDiameter?, bulletLength? }`, `AtmosphereInput { altitude,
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
- `hitProbability` without `parameters.seed` is seeded from `Math.random()`.
- `convertMeasurement` / `measurementValue` work for every kind; unit names that belong to
  several kinds (`N`, …) are resolved by trying the kinds in a fixed order (distance, velocity,
  angle, weight, energy, pressure, temperature, time, density, acceleration, area, force, gas
  consumption, power, rotational speed, solid angle, torque, volume): the first kind that reads
  the value and has the unit wins.

Errors are thrown as `Error` objects with a `code` property:

| Code | When |
|---|---|
| `INVALID_INPUT` | not an object of the declared shape (missing property, wrong type, bad enum value) |
| `INVALID_MEASUREMENT` | a measurement string cannot be read; the message names the property (`rifle.zero.distance: …`) |
| `UNKNOWN_UNIT` | a unit name is not a unit of the required kind |
| `INVALID_BALLISTIC_COEFFICIENT`, `UNKNOWN_DRAG_TABLE` | bad `"0.325G7"` text / table name |
| `CUSTOM_DRAG_TABLE_REQUIRED` | a `GC` coefficient without `dragTable` |
| `INVALID_DRAG_TABLE`, `INVALID_DRG_FILE` | fewer than 2 points / Mach not ascending; an unreadable `.drg` |
| `INVALID_ARGUMENT` | an unusable argument (a form factor without the diameter, a zero step, …) |
| `UNUSABLE_BALLISTIC_COEFFICIENT` | a coefficient that is not a positive finite number |
| `TRAJECTORY_CANNOT_BE_CALCULATED`, `ZERO_RANGE_CANNOT_BE_REACHED` | the engine's calculation failures |
| `NO_SOLUTION` | valid input without an answer (the path never enters/leaves the point-blank corridor) |
| `INTERNAL` | a result could not be converted to JS (a bug) |

Known limitation: `readDrg` accepts a `.drg` whose Mach numbers are not strictly ascending (as
the C# reader does), but such points are rejected as `dragTable` (`INVALID_DRAG_TABLE`): the
engine builds a table from points only through its checked constructor.

## Tests

All from `js/` in WSL, after `bash build.sh` and `npm install`:

- **Node**: `node --test test/node/` —
  - `package.test.mjs`: ESM import and CommonJS `require` through the package `exports`, zero +
    trajectory, output units, every tool, the measurement helpers, the error codes, 20 000
    failing calls without a leak;
  - `reference.test.mjs`: the C# reference tables (`../tests/data/reference/`) through the
    package — a JS port of the C# `TableLoader` and the `TrajectoryCalculatorTest` comparisons
    with the same tolerances: the 8 tables of `TrajectoryTest`, the 6 `be_coriolis_*` tables,
    `Custom2` (`drg2.txt` through `readDrg`) and the Sierra `.drg` vs its published G7 BC.
- **TypeScript**: `npx tsc -p test/types` — the declarations compile, and the
  `@ts-expect-error` lines prove the types reject wrong units, kinds, drag tables, enum values
  and missing properties.
- **Plain browser**: `python3 -m http.server 8765` in `js/`, open
  `http://127.0.0.1:8765/test/browser/` — a short zero + trajectory; shows `PASS` and the rows.
- **Vite**: in `test/vite/`: `npm install`, `npx vite build`,
  `npx vite preview --port 8766 --host 127.0.0.1`, open `http://127.0.0.1:8766/` — the same zero
  + trajectory; shows `PASS` and the rows.

Last run 2026-12-13 (wasm-bindgen 0.2.130, wasm-pack 0.15.1, tsify 0.5.8, Node 26.14,
TypeScript 5, Vite 7.3.8): Node 25/25 (16 reference tables) pass, `tsc` clean, `vite build`
succeeds; the plain-browser and Vite pages show PASS in Chrome (identical rows). The
reference trajectories of the wasm build are bit-identical to the native ones (430 rows compared
as full-precision text).
