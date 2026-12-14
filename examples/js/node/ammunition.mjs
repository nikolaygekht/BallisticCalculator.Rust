// Ammunition files: reads a legacy .ammo and a current .ammox file of the C# application,
// looks the caliber and the bullet type up in the standard dictionaries, saves an entry as
// .ammox, and calculates with the ammunition read from the files.
//
//   node examples/js/node/ammunition.mjs [output folder]
//
// The same sample exists in Rust (crates/ballistic-calculator/examples/ammunition.rs) and in C
// (examples/c/ammunition.c); all three print the same text and write the same file.
import {
    ammunitionCalibers,
    ammunitionTypes,
    calculateTrajectory,
    calculateZero,
    measurementValue,
    readAmmunition,
    writeAmmunition,
} from "@nikolaygekht/ballistic-calculator";
import { bytes, fixed, orDash, outputDir, pad, readData, save } from "./common.mjs";

const calibers = ammunitionCalibers();
const types = ammunitionTypes();

function printEntry(file, entry) {
    const a = entry.ammunition;
    console.log(`${file}:`);
    console.log(`  name:            ${entry.name}`);
    console.log(`  source:          ${orDash(entry.source)}`);
    console.log(`  caliber:         ${orDash(entry.caliber)}`);
    console.log(`  bullet type:     ${orDash(entry.ammunitionType)}`);
    console.log(`  barrel length:   ${orDash(entry.barrelLength)}`);
    console.log(`  bullet weight:   ${a.weight}`);
    console.log(`  BC:              ${a.ballisticCoefficient}`);
    console.log(`  muzzle velocity: ${a.muzzleVelocity}`);
    console.log(`  bullet diameter: ${orDash(a.bulletDiameter)}`);
    console.log(`  bullet length:   ${orDash(a.bulletLength)}`);
}

/** Prints a caliber of the dictionary found by its name or one of its alternative names. */
function printCaliber(name) {
    const c = calibers.find((c) => c.name === name || c.alternativeNames.includes(name));
    if (!c) return false;
    console.log(
        `  caliber ${name}: ${c.typeOfAmmunition} ${c.name}, ` +
            `bullet diameter ${fixed(measurementValue(c.bulletDiameter, "in"), 3)} in, ` +
            `also known as: ${c.alternativeNames.length ? c.alternativeNames.join(", ") : "-"}`,
    );
    return true;
}

/** Prints what the dictionaries know about the caliber and the bullet type of an entry: the
 *  caliber by its name, or else the calibers with the same bullet diameter. */
function printDictionaryData(entry) {
    if (entry.caliber && !printCaliber(entry.caliber)) {
        console.log(`  caliber ${entry.caliber}: not in the dictionary`);
    }
    if (entry.ammunition.bulletDiameter) {
        const inches = measurementValue(entry.ammunition.bulletDiameter, "in");
        const same = calibers
            .filter((c) => c.typeOfAmmunition === "rifle")
            .filter((c) => Math.abs(measurementValue(c.bulletDiameter, "in") - inches) < 0.001)
            .map((c) => c.name);
        console.log(
            `  rifle calibers with a ${fixed(inches, 3)} in bullet: ${same.length} (${same.slice(0, 4).join(", ")}, ...)`,
        );
    }
    if (entry.ammunitionType) {
        const t = types.find((t) => t.abbreviation === entry.ammunitionType);
        console.log(
            t
                ? `  bullet type ${t.abbreviation}: ${t.name}`
                : `  bullet type ${entry.ammunitionType}: not in the dictionary`,
        );
    }
}

const out = outputDir();

// 1. the legacy <ammo-info-ex> form (read only); the functions take and return text
const legacy = readAmmunition(readData("308-amax-168gr.ammo"));
printEntry("308-amax-168gr.ammo", legacy);
printDictionaryData(legacy);

// 2. saved in the current <ammunition-library-entry> form, as the C# application writes it
const text = writeAmmunition(legacy);
save(out, "308-amax-168gr.ammox", text);
const back = readAmmunition(text);
console.log(
    `  saved as 308-amax-168gr.ammox (${bytes(text)} bytes), read back and written again: ` +
        (writeAmmunition(back) === text ? "identical" : "DIFFERENT"),
);
console.log();

// 3. the current form
const gp11 = readAmmunition(readData("gp11.ammox"));
printEntry("gp11.ammox", gp11);
printDictionaryData(gp11);
console.log();

// 4. the dictionaries
const count = (type) => calibers.filter((c) => c.typeOfAmmunition === type).length;
console.log(
    `Dictionaries: ${calibers.length} calibers (${count("rifle")} rifle, ${count("pistol")} pistol, ` +
        `${count("shotgun")} shotgun, ${count("cannon")} cannon), ${types.length} bullet types`,
);
printCaliber("7.62x51mm NATO");
console.log();

// 5. the ammunition of an entry goes straight into the calculation
const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };
const drops = [legacy, gp11].map((entry) => {
    const zero = calculateZero({ ammunition: entry.ammunition, rifle });
    return calculateTrajectory({
        ammunition: entry.ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "600yd" },
    });
});
console.log("Drop (in), zero 100 yd, sight height 1.5 in, standard atmosphere:");
console.log(" Range  .308 A-Max    GP11");
drops[0].forEach((a, i) => {
    const b = drops[1][i];
    console.log(
        pad(fixed(measurementValue(a.distance, "yd"), 0), 6) +
            pad(fixed(measurementValue(a.drop, "in"), 1), 12) +
            pad(fixed(measurementValue(b.drop, "in"), 1), 8),
    );
});
