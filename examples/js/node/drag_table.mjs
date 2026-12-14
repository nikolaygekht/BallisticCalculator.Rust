// Custom drag tables: reads a .drg file (radar-measured drag of the Sierra 168 gr MatchKing)
// and calculates with it, compares it with the published G7 coefficient, builds a table from
// Doppler radar velocity readings, saves it as .drg and reads it back.
//
//   node examples/js/node/drag_table.mjs [output folder]
//
// The same sample exists in Rust (crates/ballistic-calculator/examples/drag_table.rs) and in C
// (examples/c/drag_table.c); all three print the same text and write the same file.
import {
    calculateTrajectory,
    calculateZero,
    measurementValue,
    radarDragTable,
    readDrg,
    writeDrg,
} from "@nikolaygekht/ballistic-calculator";
import { bytes, fixed, orDash, outputDir, pad, readData, save } from "./common.mjs";

/** Zeroes the rifle at 100 yd and calculates every 100 yd to 1000 yd. */
function trajectory(ammunition, dragTable) {
    const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };
    const zero = calculateZero({ ammunition, rifle, dragTable });
    return calculateTrajectory({
        ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "1000yd" },
        dragTable,
    });
}

function printTable(file, drg) {
    const a = drg.ammunition;
    const inches = (d) => (d ? `${fixed(measurementValue(d, "in"), 3)} in` : "-");
    const first = drg.points[0];
    const last = drg.points[drg.points.length - 1];
    console.log(`${file}:`);
    console.log(`  name:   ${drg.name}`);
    console.log(`  source: ${orDash(drg.source)}`);
    console.log(
        `  bullet: ${fixed(measurementValue(a.weight, "gr"), 1)} gr, diameter ${inches(a.bulletDiameter)}, ` +
            `length ${inches(a.bulletLength)}`,
    );
    console.log(
        `  ${drg.points.length} points: Mach ${fixed(first.mach, 2)} Cd ${fixed(first.dragCoefficient, 4)} ... ` +
            `Mach ${fixed(last.mach, 2)} Cd ${fixed(last.dragCoefficient, 4)}`,
    );
}

const out = outputDir();

// 1. a radar-measured drag table from a .drg file: { name, source, ammunition, points }
const drg = readDrg(readData("sierra-168gr-smk.drg"));
printTable("sierra-168gr-smk.drg", drg);

// the file has no muzzle velocity (500 m/s is a placeholder): set the real one; the
// coefficient is the form factor 1 of the custom table ("F1GC": the table is the bullet)
const custom = { ...drg.ammunition, muzzleVelocity: "2650ft/s" };
console.log(`  ballistic coefficient: ${custom.ballisticCoefficient}`);
// the table itself is passed as the dragTable (its points are used)
const withTable = trajectory(custom, drg);

// the same bullet with Sierra's published G7 coefficient
const withG7 = trajectory({ ...custom, ballisticCoefficient: "0.218G7" });
console.log();
console.log("2650 ft/s, zero 100 yd:   radar table    0.218 G7");
console.log(" Range  Drop (in)  Velocity  Drop (in)  Velocity");
withTable.forEach((t, i) => {
    const g = withG7[i];
    console.log(
        pad(fixed(measurementValue(t.distance, "yd"), 0), 6) +
            pad(fixed(measurementValue(t.drop, "in"), 1), 11) +
            pad(fixed(measurementValue(t.velocity, "ft/s"), 0), 10) +
            pad(fixed(measurementValue(g.drop, "in"), 1), 11) +
            pad(fixed(measurementValue(g.velocity, "ft/s"), 0), 10),
    );
});
console.log();

// 2. a drag table from Doppler radar readings: the velocity at a few distances
const readings = [
    [0, 808],
    [100, 766],
    [200, 725.5],
    [300, 686],
    [400, 648],
    [500, 611],
    [600, 575.5],
].map(([distance, velocity]) => ({ distance: `${distance}m`, velocity: `${velocity}m/s` }));
const radar = radarDragTable({
    readings,
    bulletWeight: "175gr",
    bulletDiameter: "0.308in",
    name: "175gr SMK radar sample",
    bulletLength: "1.24in",
    source: "sample Doppler readings",
});
// saved as a .drg file and read back
const text = writeDrg(radar);
save(out, "radar-175gr.drg", text);
const back = readDrg(text);
printTable(`radar-175gr.drg (${bytes(text)} bytes)`, back);
const radarTrajectory = trajectory({ ...back.ammunition, muzzleVelocity: "808m/s" }, back);
const at500 = radarTrajectory[5];
console.log(
    `  808 m/s, zero 100 yd: at 500 yd drop ${fixed(measurementValue(at500.drop, "in"), 1)} in, ` +
        `velocity ${fixed(measurementValue(at500.velocity, "ft/s"), 0)} ft/s`,
);
