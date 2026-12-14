// The analysis tools: ballistic coefficient conversion between drag tables, barrel twist and
// gyroscopic stability, the lead for a moving target, the point-blank range, and the hit
// probability by Monte Carlo over the shooter's errors.
//
//   node examples/js/node/tools.mjs
//
// The same sample exists in Rust (crates/ballistic-calculator/examples/tools.rs) and in C
// (examples/c/tools.c); all three print the same text.
import {
    barrelTwistStability,
    calculateTrajectory,
    calculateZero,
    convertBallisticCoefficient,
    hitProbability,
    measurementValue,
    movingTargetLead,
    pointBlankRange,
    recommendTwist,
    recommendedTwist,
} from "@nikolaygekht/ballistic-calculator";
import { fixed } from "./common.mjs";

// .308 Win, 175 gr Sierra MatchKing (as in the trajectory sample)
const ammunition = {
    weight: "175gr",
    ballisticCoefficient: "0.243G7",
    muzzleVelocity: "2600ft/s",
    bulletDiameter: "0.308in",
    bulletLength: "1.24in",
};

/** A rifle zeroed at `zero`, and its zeroed shot every `step` to `maximumDistance`. */
function zeroed(zero, step, maximumDistance) {
    const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: zero } };
    const zeroResult = calculateZero({ ammunition, rifle });
    return { ammunition, rifle, shot: { ...zeroResult, step, maximumDistance } };
}

const twist = (step) => `1:${fixed(measurementValue(step, "in"), 1)} in`;
const yd = (d) => fixed(measurementValue(d, "yd"), 0);

// 1. a ballistic coefficient for another drag table, at a reference velocity or Mach
console.log("Ballistic coefficient conversion:");
const atVelocity = convertBallisticCoefficient({
    ballisticCoefficient: "0.243G7",
    targetTable: "G1",
    referenceVelocity: "2600ft/s",
});
console.log(`  0.243 G7 at 2600 ft/s = ${fixed(atVelocity.value, 3)} ${atVelocity.table}`);
const atMach = convertBallisticCoefficient({ ballisticCoefficient: "0.243G7", targetTable: "G1", referenceMach: 1.5 });
console.log(`  0.243 G7 at Mach 1.5  = ${fixed(atMach.value, 3)} ${atMach.table}`);
console.log();

// 2. barrel twist: the Miller stability factor and the twist for a stability
console.log("Barrel twist, 175 gr, 0.308 in x 1.24 in, standard atmosphere:");
const { stability } = barrelTwistStability({ ammunition, riflingStep: "10in" });
console.log(`  stability in a 1:10 in barrel: ${fixed(stability, 2)}`);
const { riflingStep } = recommendedTwist({ ammunition, targetStability: 1.5 });
console.log(`  the slowest twist for stability 1.5: ${twist(riflingStep)}`);
const r = recommendTwist({ ammunition });
console.log(
    `  recommended: ${twist(r.minimumTwist)} (SG ${fixed(r.minimumStability, 1)}) to ` +
        `${twist(r.maximumTwist)} (SG ${fixed(r.maximumStability, 1)}), ` +
        `optimal ${twist(r.optimalTwist)} (SG ${fixed(r.optimalStability, 1)})`,
);
console.log();

// 3. the lead for a moving target, with the time of flight from a trajectory
console.log("Moving target lead (zero 100 yd):");
let points = calculateTrajectory(zeroed("100yd", "100yd", "600yd"));
for (const [index, speed, direction] of [
    [4, 5, 90],
    [4, 3, 45],
    [6, 5, 90],
]) {
    const p = points[index];
    const lead = movingTargetLead({
        targetSpeed: `${speed}mph`,
        movingDirection: `${direction}°`,
        timeOfFlight: p.time,
        range: p.distance,
    });
    console.log(
        `  ${yd(p.distance)} yd, flight ${fixed(measurementValue(p.time, "s"), 3)} s, ` +
            `${speed} mph at ${direction}°: lead ${fixed(measurementValue(lead.lead, "in"), 1)} in = ` +
            `${fixed(measurementValue(lead.leadAngle, "moa"), 2)} MOA`,
    );
}
console.log();

// 4. the point-blank range: where the bullet stays within a vital zone (the trajectory rows
//    are passed as calculateTrajectory returns them)
points = calculateTrajectory(zeroed("200yd", "5yd", "500yd"));
const pbr = pointBlankRange({ trajectory: points, vitalZoneSize: "8in", aim: "center" });
console.log("Point-blank range, zero 200 yd, 8 in vital zone, aim at the center:");
console.log(
    `  from ${yd(pbr.minimumRange)} yd to ${yd(pbr.maximumRange)} yd (danger space ${yd(pbr.dangerSpace)} yd)`,
);
console.log(
    `  highest ${fixed(measurementValue(pbr.maximumOrdinate, "in"), 1)} in at ${yd(pbr.maximumOrdinateRange)} yd; ` +
        `crosses the line of sight at ${pbr.nearZero ? yd(pbr.nearZero) : "-"} and ` +
        `${pbr.farZero ? yd(pbr.farZero) : "-"} yd`,
);
console.log();

// 5. the hit probability at the shot's maximum distance
const hit = hitProbability({
    ...zeroed("100yd", "100yd", "600yd"),
    wind: [{ velocity: "10mph", direction: "90°" }],
    parameters: {
        targetSize: "12in",
        muzzleVelocityDeviationPercent: 1,
        groupSize: "1moa",
        distanceErrorPercent: 5,
        windErrorPercent: 20,
        shots: 1000,
        seed: 12345, // without a seed every run differs
    },
});
const shots = (n) => (n === undefined || n === null ? "-" : String(n));
console.log("Hit probability, 12 in target at 600 yd, 10 mph crosswind:");
console.log("  errors: velocity 1 %, group 1 MOA, range 5 %, wind 20 %; 1000 shots, seed 12345");
console.log(`  probability ${fixed(hit.hitProbability * 100, 1)} %`);
console.log(
    `  shots needed: ${shots(hit.shotsFor50Percent)} for 50 %, ${shots(hit.shotsFor90Percent)} for 90 %, ` +
        `${shots(hit.shotsFor95Percent)} for 95 %`,
);
const first = hit.shots[0];
console.log(
    `  first shot: ${fixed(-measurementValue(first.horizontal, "in"), 1)} in right, ` +
        `${fixed(measurementValue(first.vertical, "in"), 1)} in up`,
);
