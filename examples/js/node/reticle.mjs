// Reticles: draws the Mil-Dot reticle as SVG with the bullet drop compensator labels and a
// target, reads a .reticle file of the C# application and draws it, builds a reticle of every
// element kind in code, saves it as .reticle and draws it; dials a come-up on a custom turret
// scale.
//
//   node examples/js/node/reticle.mjs [output folder]
//
// The same sample exists in Rust (crates/ballistic-calculator/examples/reticle.rs) and in C
// (examples/c/reticle.c); all three print the same text and write the same files. Open the
// .svg files in a browser (or put the SVG text into a page, see examples/js/browser).
import {
    calculateTrajectory,
    calculateZero,
    drawReticleSvg,
    measurementValue,
    milDotReticle,
    readReticle,
    turretAdjustment,
    turretSetting,
    writeReticle,
} from "@nikolaygekht/ballistic-calculator";
import { bytes, fixed, outputDir, readData, save } from "./common.mjs";

/** The trajectory the BDC labels and the targets are drawn for: .308 Win 175 gr, zero 100 yd,
 *  a row every 5 yd (use 25 yd or less for the BDC) to 1000 yd. */
function trajectory() {
    const ammunition = { weight: "175gr", ballisticCoefficient: "0.243G7", muzzleVelocity: "2600ft/s" };
    const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };
    const zero = calculateZero({ ammunition, rifle });
    return calculateTrajectory({ ammunition, rifle, shot: { ...zero, step: "5yd", maximumDistance: "1000yd" } });
}

/** Draws a reticle as an SVG document 400 px wide: the reticle, the far BDC labels (in yards,
 *  zero 100 yd, blue), and the targets (`[size, distance]`, red by default). The trajectory
 *  is passed as calculateTrajectory returns it. */
function draw(reticle, title, trajectory, targets) {
    return drawReticleSvg(reticle, {
        title,
        width: "400px",
        height: "400px",
        bdc: reticle.bulletDropCompensator?.length
            ? { trajectory, zero: "100yd", near: false, units: "yd", color: "blue" }
            : undefined,
        targets: targets.map(([size, distance]) => ({ trajectory, size, distance })),
    });
}

/** The BDC labels of an SVG document: the texts drawn in blue. */
function labels(svg) {
    return svg
        .split("<text ")
        .slice(1)
        .filter((element) => element.includes('fill="blue"'))
        .map((element) => element.slice(element.indexOf(">") + 1, element.indexOf("</text>")))
        .join(", ");
}

/** An angular position in MOA. Coordinates are angles, `x` to the right and `y` up from the
 *  zero point. */
const moa = (x, y) => ({ x: `${x}moa`, y: `${y}moa` });

/** A reticle with every kind of element, defined in code (the JSON of the engine). */
function sampleReticle() {
    const line = (start, end, lineWidth) => ({ type: "line", start: moa(...start), end: moa(...end), lineWidth });
    return {
        name: "Sample duplex",
        size: moa(40, 40),
        zero: moa(20, 20), // from the top-left corner: the center
        elements: [
            // thick posts and a thin cross
            line([-20, 0], [-5, 0], "1moa"),
            line([20, 0], [5, 0], "1moa"),
            line([0, -20], [0, -5], "1moa"),
            line([0, 20], [0, 5], "1moa"),
            line([-5, 0], [5, 0], "0.1moa"),
            line([0, -5], [0, 5], "0.1moa"),
            // a center dot and a dashed range circle
            { type: "circle", center: moa(0, 0), radius: "0.25moa", fill: true },
            {
                type: "circle",
                center: moa(0, 0),
                radius: "10moa",
                lineWidth: "0.1moa",
                color: "gray",
                lineStyle: "dashed",
            },
            // a framed caption
            { type: "rectangle", topLeft: moa(-19, 19), size: moa(12, 3), lineWidth: "0.1moa" },
            {
                type: "text",
                position: moa(-18, 16.5),
                textHeight: "2moa",
                text: "SAMPLE",
                anchor: "left",
                color: "navy",
            },
            // a red chevron closed by an arc
            {
                type: "path",
                color: "red",
                lineWidth: "0.2moa",
                elements: [
                    { type: "moveTo", position: moa(-2, -9) },
                    { type: "lineTo", position: moa(0, -7) },
                    { type: "lineTo", position: moa(2, -9) },
                    { type: "arc", position: moa(-2, -9), radius: "2.5moa", clockwise: true, majorArc: false },
                ],
            },
        ],
        // bullet drop compensator points on the lower thin line
        bulletDropCompensator: [-2, -3.5, -5].map((y) => ({
            position: moa(0, y),
            textOffset: "2moa",
            textHeight: "1.2moa",
        })),
    };
}

const out = outputDir();
const points = trajectory();

// 1. the built-in Mil-Dot reticle with the far BDC and an 18 in target at 500 yd
const milDot = milDotReticle();
let svg = draw(milDot, "Mil-Dot", points, [["18in", "500yd"]]);
save(out, "mildot.svg", svg);
console.log(`${milDot.name}: ${milDot.elements.length} elements, ${milDot.bulletDropCompensator.length} BDC points`);
console.log(`  mildot.svg: ${bytes(svg)} bytes, BDC labels (yd): ${labels(svg)}`);

// 2. a .reticle file of the C# application
const bdc = readReticle(readData("bdc.reticle"));
console.log(
    `${bdc.name}: ${bdc.size.x} x ${bdc.size.y}, ${bdc.elements.length} elements, ` +
        `${bdc.bulletDropCompensator.length} BDC points`,
);
svg = draw(bdc, bdc.name, points, [
    ["10in", "300yd"],
    ["10in", "600yd"],
]);
save(out, "bdc.svg", svg);
console.log(`  bdc.svg: ${bytes(svg)} bytes, BDC labels (yd): ${labels(svg)}`);

// 3. a reticle defined in code, saved as .reticle, read back and drawn
const text = writeReticle(sampleReticle());
save(out, "sample.reticle", text);
const back = readReticle(text);
console.log(`${back.name}: ${back.elements.length} elements, ${back.bulletDropCompensator.length} BDC points`);
console.log(
    `  sample.reticle: ${bytes(text)} bytes, written again: ${writeReticle(back) === text ? "identical" : "DIFFERENT"}`,
);
svg = draw(back, back.name, points, []);
save(out, "sample.svg", svg);
console.log(`  sample.svg: ${bytes(svg)} bytes, BDC labels (yd): ${labels(svg)}`);

// 4. a custom turret scale (a reticle keeps it as its verticalScale): the turret setting for
//    the 500 yd come-up, and back from the setting to its adjustment
const scale = {
    name: "Range drum",
    zeroMark: "1", // zeroed (at 100 yd) on "1"
    marks: [
        ["1", 0],
        ["2", 0.8],
        ["3", 2.2],
        ["4", 3.9],
        ["5", 5.9],
    ].map(([name, angle]) => ({ name, angle: `${angle}mrad` })),
};
const clickValue = "0.1mrad";
// the row at 500 yd (a row every 5 yd from the muzzle); the come-up is the drop adjustment
// with the sign inverted
const comeUp = -measurementValue(points[100].dropAdjustment, "mrad");
const setting = turretSetting({ scale, adjustment: `${comeUp}mrad`, clickValue });
const clicks = `${setting.clicks >= 0 ? "+" : ""}${setting.clicks}`;
console.log(
    `Range drum: 500 yd needs ${fixed(comeUp, 2)} mrad: mark ${setting.mark.name} ${clicks} clicks = ` +
        `${fixed(measurementValue(setting.adjustment, "mrad"), 2)} mrad, ` +
        `${fixed(measurementValue(setting.remainder, "mrad"), 3)} mrad off`,
);
const { adjustment } = turretAdjustment({ scale, mark: setting.mark.name, clicks: setting.clicks, clickValue });
console.log(`  mark ${setting.mark.name} ${clicks} clicks: ${fixed(measurementValue(adjustment, "mrad"), 2)} mrad`);
