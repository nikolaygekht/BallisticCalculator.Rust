// TypeScript: the package declares every input and result, and types each measurement string
// by its kind, so a wrong unit, kind or drag table is a compile error.
//
//   node examples/js/node/typescript.ts      (Node runs TypeScript by stripping the types)
//   npx tsc -p examples/js                   (the type check)
import {
    calculateTrajectory,
    calculateZero,
    measurementValue,
    type AmmunitionInput,
    type DistanceString,
    type RifleInput,
    type TrajectoryInput,
    type TrajectoryPoint,
    type WeightString,
} from "@nikolaygekht/ballistic-calculator";

// `${number}${unit}`: "175gr", "11.34g"; the unit names come from the unit tables
const ammunition: AmmunitionInput = {
    weight: "175gr",
    ballisticCoefficient: "0.243G7", // `${number}${DragTableName}`, or "F1GC" for a form factor
    muzzleVelocity: "2600ft/s",
};
const rifle: RifleInput = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };

// @ts-expect-error: "yds" is not a distance unit
const misspelled: DistanceString = "100yds";
// @ts-expect-error: a velocity is not a distance
const wrongKind: DistanceString = "2600ft/s";
// @ts-expect-error: there is no G9 drag table
const wrongTable: AmmunitionInput = { ...ammunition, ballisticCoefficient: "0.243G9" };
void [misspelled, wrongKind, wrongTable];

const zero = calculateZero({ ammunition, rifle });
const input: TrajectoryInput = {
    ammunition,
    rifle,
    shot: { ...zero, step: "100yd", maximumDistance: "500yd" },
    options: { outputUnits: { distance: "yd", drop: "in" } },
};
const trajectory: TrajectoryPoint[] = calculateTrajectory(input);
for (const point of trajectory) {
    const drop = measurementValue(point.drop, "in").toFixed(1).replace(/^-(0\.0)$/, "$1"); // no "-0.0"
    console.log(`${measurementValue(point.distance, "yd").toFixed(0)} yd: ${drop} in`);
}

// a value from outside (a form, a file) is only a string: the API checks it at run time and
// throws an Error with a code
const fromUser = "175 grains";
try {
    calculateZero({ ammunition: { ...ammunition, weight: fromUser as WeightString }, rifle });
} catch (e) {
    const error = e as Error & { code: string };
    console.log(`${error.code}: ${error.message}`);
}
