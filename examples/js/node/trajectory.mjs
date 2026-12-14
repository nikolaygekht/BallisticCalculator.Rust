// Zeroes a rifle and prints a trajectory table: atmosphere, two wind zones, Coriolis, spin
// drift, and the results in shooter's units.
//
//   node examples/js/node/trajectory.mjs
//
// The same sample exists in Rust (crates/ballistic-calculator/examples/trajectory.rs) and in C
// (examples/c/trajectory.c); all three print the same text.
import { calculateTrajectory, calculateZero, measurementValue } from "@nikolaygekht/ballistic-calculator";
import { fixed, pad } from "./common.mjs";

// .308 Win, 175 gr Sierra MatchKing: the bullet diameter and length enable the spin drift and
// the stability factor. Every measurement is a string: a number and a unit.
const ammunition = {
    weight: "175gr",
    ballisticCoefficient: "0.243G7",
    muzzleVelocity: "2600ft/s",
    bulletDiameter: "0.308in",
    bulletLength: "1.24in",
};
const rifle = {
    sight: { sightHeight: "1.6in", verticalClick: "0.25moa", horizontalClick: "0.25moa" },
    zero: { distance: "100yd" },
    rifling: { riflingStep: "10in", direction: "right" },
};
// the station pressure (as a shooter's weather meter shows it), humidity as a fraction
const atmosphere = { altitude: "1500ft", pressure: "29.53inHg", temperature: "68°F", humidity: 0.5 };

// 1. the barrel elevation that puts the bullet on the line of sight at the zero distance
const zero = calculateZero({ ammunition, rifle, atmosphere });

// 2. the shot: every 100 yd to 1000 yd with the zero spread in; Coriolis needs the azimuth of
//    the barrel and the latitude; the wind zones in the order of their maximum ranges
const trajectory = calculateTrajectory({
    ammunition,
    rifle,
    atmosphere,
    shot: { ...zero, step: "100yd", maximumDistance: "1000yd", barrelAzimuth: "270°", latitude: "45°" },
    wind: [
        { velocity: "10mph", direction: "90°", maximumRange: "500yd" },
        { velocity: "15mph", direction: "60°" },
    ],
    // the results in these units (without: meters, radians, joules, ...)
    options: {
        outputUnits: {
            distance: "yd",
            drop: "in",
            windage: "in",
            velocity: "ft/s",
            energy: "ft-lb",
            angle: "moa",
            time: "s",
        },
    },
});

console.log("Trajectory: .308 Win, 175 gr Sierra MatchKing, BC 0.243 G7, 2600 ft/s");
console.log("Atmosphere: 1500 ft, 29.53 inHg, 68 °F, 50 % humidity");
console.log(`Zero at 100 yd: elevation ${fixed(measurementValue(zero.zeroDropAdjustment, "moa"), 2)} MOA`);
console.log("Wind: 10 mph from 90° up to 500 yd, then 15 mph from 60°; latitude 45°, azimuth 270°");
console.log("Wind > 0: the bullet is to the left of the aim point");
console.log("The zero is made without wind: the aerodynamic jump of the crosswind lifts the bullet (see 100 yd)");
console.log();
console.log(" Range   Drop   Drop   Wind   Wind Velocity  Energy   Time");
console.log("  (yd)   (in)  (MOA)   (in)  (MOA)   (ft/s) (ft-lb)    (s)");
for (const point of trajectory) {
    console.log(
        pad(fixed(measurementValue(point.distance, "yd"), 0), 6) +
            pad(fixed(measurementValue(point.drop, "in"), 1), 7) +
            pad(fixed(measurementValue(point.dropAdjustment, "moa"), 2), 7) +
            pad(fixed(measurementValue(point.windage, "in"), 1), 7) +
            pad(fixed(measurementValue(point.windageAdjustment, "moa"), 2), 7) +
            pad(fixed(measurementValue(point.velocity, "ft/s"), 0), 9) +
            pad(fixed(measurementValue(point.energy, "ft-lb"), 0), 8) +
            pad(fixed(measurementValue(point.time, "s"), 3), 7),
    );
}
console.log();
// the clicks to dial at 600 yd: against the deviation (the drop is negative: dial up; the
// windage is positive to the left: dial right)
const at600 = trajectory[6];
const windage600 = measurementValue(at600.windageAdjustment, "moa");
console.log(
    `At 600 yd dial ${fixed(-measurementValue(at600.dropAdjustment, "moa") / 0.25, 0)} clicks up ` +
        `and ${fixed(Math.abs(windage600) / 0.25, 0)} clicks ${windage600 < 0 ? "left" : "right"}`,
);
console.log(`Gyroscopic stability at the muzzle: ${fixed(trajectory[0].gyroscopicStability ?? 0, 2)}`);
console.log(`Mach at 1000 yd: ${fixed(trajectory[10].mach, 2)}`);
