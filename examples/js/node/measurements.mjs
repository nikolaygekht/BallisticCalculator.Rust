// Measurements: in the JS API every measurement is a string, a number and a unit ("100yd",
// "2600ft/s", "68°F"). convertMeasurement converts it to another unit of its kind,
// measurementValue gives the number in a unit; errors carry a code.
//
//   node examples/js/node/measurements.mjs
//
// Rust has typed measurements instead (crates/ballistic-calculator/examples/measurements.rs);
// C uses the same strings (examples/c/measurements.c).
import { convertMeasurement, measurementValue, version } from "@nikolaygekht/ballistic-calculator";
import { fixed } from "./common.mjs";

console.log(`ballistic-calculator ${version()}`);

// 1. convert: the result is a measurement string again, in full precision
console.log(`600yd = ${convertMeasurement("600yd", "m")}`);
console.log(`600yd = ${measurementValue("600yd", "m")} m`);

// 2. the angular units of the shooter: MOA, mrad, NATO mil, inches per 100 yards
for (const unit of ["mrad", "mil", "in/100yd"]) {
    console.log(`0.25 MOA = ${fixed(measurementValue("0.25moa", unit), 4)} ${unit}`);
}
// the size an angle covers at a distance: tan(angle) · distance
const click = Math.tan(measurementValue("0.25moa", "rad")) * measurementValue("600yd", "in");
console.log(`one click at 600 yd: ${fixed(click, 3)} in`);

// 3. other kinds the calculator uses; a unit may have several names ("ft-lb" = "ft·lb")
console.log(`2600ft/s = ${fixed(measurementValue("2600ft/s", "m/s"), 1)} m/s`);
console.log(`68°F = ${convertMeasurement("68°F", "°C")}`);
console.log(`29.92inHg = ${fixed(measurementValue("29.92inHg", "hPa"), 2)} hPa`);
console.log(`175gr = ${fixed(measurementValue("175gr", "g"), 3)} g`);
console.log(`2626ft-lb = ${fixed(measurementValue("2626ft-lb", "J"), 0)} J`);

// 4. the text form follows the .NET invariant grammar: group separators, exponents
console.log(`1,000.5yd = ${convertMeasurement("1,000.5yd", "yd")}`);
console.log(`1.5mrad is ${measurementValue("1.5mrad", "moa")} MOA`);

// 5. errors: an Error with a code
for (const [value, unit] of [["100xyz", "m"], ["100yd", "kg"]]) {
    try {
        convertMeasurement(value, unit);
    } catch (e) {
        console.log(`error ${e.code}: ${e.message}`);
    }
}
