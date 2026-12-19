// Node smoke test: the package resolves through its "exports" (self-reference by name), loads
// the wasm, calculates, and throws Errors with a code. Run: node --test test/node/
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import {
    ammunitionCalibers,
    ammunitionTypes,
    calculateTrajectory,
    calculateZero,
    convertBallisticCoefficient,
    convertMeasurement,
    drawReticleSvg,
    hitProbability,
    measurementValue,
    milDotReticle,
    movingTargetLead,
    pointBlankRange,
    readAmmunition,
    readDrg,
    readReticle,
    recommendTwist,
    turretAdjustment,
    turretSetting,
    version,
    writeAmmunition,
    writeDrg,
    writeReticle,
} from "@nikolaygekht/ballistic-calculator";

const DATA = new URL("../../../tests/data/", import.meta.url);

const ammunition = {
    weight: "220gr",
    ballisticCoefficient: "0.325G7",
    muzzleVelocity: "2600ft/s",
    bulletDiameter: "0.308in",
    bulletLength: "1.630in",
};
const rifle = {
    sight: { sightHeight: "1.5in" },
    zero: { distance: "100yd" },
    rifling: { riflingStep: "7in", direction: "right" },
};
const wind = [{ velocity: "10mph", direction: "90°" }];

/** The error thrown by `f`, as `{ code, message }`. */
function thrown(f) {
    try {
        f();
    } catch (e) {
        assert.ok(e instanceof Error, "an Error");
        return { code: e.code, message: e.message };
    }
    assert.fail("did not throw");
}

test("ESM import: version", () => {
    assert.equal(version(), "0.1.1");
});

test("zero + trajectory (the engine's crate example)", () => {
    const zero = calculateZero({ ammunition, rifle });
    assert.match(zero.zeroDropAdjustment, /rad$/);
    const trajectory = calculateTrajectory({
        ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "1000yd" },
        wind,
    });
    assert.equal(trajectory.length, 11);
    assert.ok(measurementValue(trajectory[10].drop, "in") < -300);
    assert.equal(measurementValue(trajectory[0].distance, "m"), 0);
    assert.ok(trajectory[10].gyroscopicStability > trajectory[0].gyroscopicStability);
    // windage is + left: a wind from the right blows the bullet to the left
    assert.ok(measurementValue(trajectory[10].windage, "in") > 0, "a wind from the right");
});

test("output units", () => {
    const zero = calculateZero({ ammunition, rifle, options: { outputUnits: { angle: "moa" } } });
    assert.match(zero.zeroDropAdjustment, /moa$/);
    const [, row] = calculateTrajectory({
        ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "100yd" },
        options: {
            integrator: "euler",
            maximumCalculationStepSize: "0.5m",
            outputUnits: {
                distance: "yd", drop: "in", windage: "cm", velocity: "m/s", energy: "ft-lb",
                angle: "mil", weight: "kg", time: "ms",
            },
        },
    });
    assert.ok(Math.abs(measurementValue(row.distance, "yd") - 100) < 1e-3, row.distance);
    for (const [field, unit] of [
        ["distance", "yd"], ["distanceFlat", "yd"], ["drop", "in"], ["dropFlat", "in"], ["windage", "cm"],
        ["velocity", "m/s"], ["energy", "ft·lb"] /* the primary name of the alias ft-lb */, ["dropAdjustment", "mil"], ["time", "ms"],
        ["lineOfSightElevation", "in"], ["optimalGameWeight", "kg"],
    ]) {
        assert.ok(row[field].endsWith(unit), `${field}: ${row[field]}`);
    }
    // a zeroed rifle hits the aim point at the zero distance
    assert.ok(Math.abs(measurementValue(row.drop, "in")) < 0.01);
});

test("tools", () => {
    const zero = calculateZero({ ammunition, rifle });
    const trajectory = calculateTrajectory({
        ammunition,
        rifle,
        shot: { ...zero, step: "10yd", maximumDistance: "600yd" },
    });
    const pbr = pointBlankRange({ trajectory, vitalZoneSize: "8in" });
    assert.ok(measurementValue(pbr.maximumRange, "yd") > 100);

    const g1 = convertBallisticCoefficient({
        ballisticCoefficient: "0.325G7",
        targetTable: "G1",
        referenceVelocity: "2500ft/s",
    });
    assert.equal(g1.table, "G1");
    assert.ok(Math.abs(g1.value - 0.65) < 0.65 * 0.025);

    const twist = recommendTwist({ ammunition });
    assert.ok(measurementValue(twist.minimumTwist, "in") > measurementValue(twist.optimalTwist, "in"));

    const lead = movingTargetLead({
        targetSpeed: "4m/s", movingDirection: "90°", timeOfFlight: "0.5s", range: "100m",
    });
    assert.ok(Math.abs(measurementValue(lead.lead, "m") - 2) < 1e-12);

    const hit = (seed) => hitProbability({
        ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "500yd" },
        parameters: { targetSize: "10in", groupSize: "1moa", distanceErrorPercent: 5, shots: 100, seed },
    });
    assert.deepEqual(hit(42), hit(42), "a seed makes a run reproducible");
    const unseeded = hit(undefined);
    assert.equal(unseeded.shots.length, 100);
    assert.notDeepEqual(unseeded, hit(undefined), "without a seed, every run is seeded anew");
    assert.ok(unseeded.hitProbability >= 0 && unseeded.hitProbability <= 1);
    // the absolute error modes: 5 % of 500 yd is 25 yd (the percent is then ignored)
    const absolute = hitProbability({
        ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "500yd" },
        parameters: {
            targetSize: "10in", groupSize: "1moa", distanceErrorMode: "absolute", distanceError: "25yd",
            distanceErrorPercent: 90, shots: 100, seed: 42,
        },
    });
    assert.equal(absolute.hitProbability, hit(42).hitProbability);

    const drg = readDrg("BRL, test, 0.01, 0.00782, 0.03\n0.2 0\n0.3 1\n0.25 2\n");
    assert.equal(drg.name, "test");
    assert.equal(drg.points.length, 3);
});

test("ammunition files: a legacy .ammo reads, writes as BXml and reads back", () => {
    // a real file of the old application, with its UTF-8 byte order mark
    const text = readFileSync(new URL("legacy-ammo/6.8 SPC 115gr Federal (G7).ammo", DATA), "utf8");
    assert.equal(text.charCodeAt(0), 0xfeff);
    const entry = readAmmunition(text);
    assert.equal(entry.name, "6.8 SPC 115gr Federal (G7)");
    assert.equal(entry.source, "Federal/Litz");
    assert.equal(entry.caliber, "6.8mm Remington SPC");
    assert.equal(entry.ammunitionType, "FMJ");
    assert.equal(entry.barrelLength, "16in");
    assert.deepEqual(entry.ammunition, {
        weight: "115gr",
        ballisticCoefficient: "0.162G7",
        muzzleVelocity: "2675ft/s",
        bulletDiameter: "0.277in",
        bulletLength: "0.959in",
    });

    // the entry's ammunition goes straight into the calculation
    const zero = calculateZero({ ammunition: entry.ammunition, rifle });
    const trajectory = calculateTrajectory({
        ammunition: entry.ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "300yd" },
    });
    assert.equal(trajectory.length, 4);

    const bxml = writeAmmunition({ ...entry, ammunition: { ...entry.ammunition, customTableFileName: "6.8.drg" } });
    assert.ok(bxml.startsWith('<ammunition-library-entry name="6.8 SPC 115gr Federal (G7)" source="Federal/Litz"'), bxml);
    assert.ok(bxml.includes(' custom-table="6.8.drg" />\r\n</ammunition-library-entry>'), bxml);
    const back = readAmmunition(bxml);
    assert.equal(back.ammunition.customTableFileName, "6.8.drg");
    delete back.ammunition.customTableFileName;
    assert.deepEqual(back, entry);
    assert.equal(writeAmmunition(back), writeAmmunition(entry));

    assert.equal(thrown(() => readAmmunition("<rifle />")).code, "INVALID_XML");
    assert.equal(thrown(() => readAmmunition("not xml at all")).code, "INVALID_XML");
    assert.match(thrown(() => readAmmunition('<ammo-info-ex name="x" />')).message, /table/);
    assert.equal(thrown(() => readAmmunition(123)).code, "INVALID_INPUT");
    assert.equal(thrown(() => writeAmmunition({ ...entry, barrelLength: "16 parsecs" })).code, "INVALID_MEASUREMENT");
    assert.equal(thrown(() => writeAmmunition({ name: "no ammunition" })).code, "INVALID_INPUT");
});

test("writeDrg → readDrg round trip", () => {
    const text = readFileSync(new URL("reference/sierra_168_brl.drg", DATA), "utf8");
    const table = readDrg(text);
    const written = writeDrg(table);
    assert.match(written, /^CFM,/);
    assert.ok(written.endsWith("\r\n"));
    assert.deepEqual(readDrg(written), table);
    assert.equal(writeDrg(readDrg(written)), written);

    const radar = readDrg("BRL, test, 0.01, 0.00782, 0.03, my source\n0.2 0\n0.25 1\n0.3 2\n");
    assert.equal(writeDrg(radar), "CFM,test,0.01,0.00782,0.03,my source\r\n0.2 0\r\n0.25 1\r\n0.3 2\r\n");
    assert.equal(
        thrown(() => writeDrg({ ...radar, points: [{ mach: 1, dragCoefficient: 0.3 }] })).code,
        "INVALID_DRAG_TABLE",
    );
});

test("caliber and ammunition type dictionaries", () => {
    const calibers = ammunitionCalibers();
    assert.ok(calibers.length > 100);
    const wcf = calibers.find((c) => c.name === ".32 WCF");
    assert.equal(wcf.typeOfAmmunition, "pistol");
    assert.ok(wcf.alternativeNames.includes(".32-20 Marlin"));
    assert.equal(calibers[0].name, "10ga");
    assert.equal(calibers[0].typeOfAmmunition, "shotgun");
    assert.ok(calibers.every((c) => measurementValue(c.bulletDiameter, "mm") > 0));
    assert.equal(calibers[0].bulletDiameter, "19.69mm");
    assert.equal(calibers[0].caliberGroup, undefined);

    const types = ammunitionTypes();
    assert.equal(types.length, 18);
    assert.equal(types[0].abbreviation, "AP");
    assert.deepEqual(types.find((t) => t.abbreviation === "FMJ"), { abbreviation: "FMJ", name: "Full Metal Jacket" });
});

test("measurement helpers", () => {
    assert.equal(convertMeasurement("100yd", "m"), "91.44m");
    assert.equal(measurementValue("100yd", "m"), 91.44);
    assert.equal(convertMeasurement("1mi", "ft"), "5280ft");
    assert.equal(convertMeasurement("7000gr", "lb"), "1lb");
    assert.equal(convertMeasurement("2s", "ms"), "2000ms");
    assert.equal(thrown(() => convertMeasurement("100xyz", "m")).code, "INVALID_MEASUREMENT");
    assert.equal(thrown(() => convertMeasurement("100yd", "kg")).code, "UNKNOWN_UNIT");
    assert.equal(thrown(() => convertMeasurement("100yd", "furlongs")).code, "UNKNOWN_UNIT");
    // non-strings are rejected by the facade, not by the generated glue
    assert.equal(thrown(() => convertMeasurement(null, "m")).code, "INVALID_INPUT");
    assert.equal(thrown(() => measurementValue("1m", undefined)).code, "INVALID_INPUT");
    assert.equal(thrown(() => readDrg(123)).code, "INVALID_INPUT");
    assert.equal(thrown(() => readDrg()).code, "INVALID_INPUT");
    assert.equal(convertMeasurement("1km", "m"), "1000m", "still working after the bad calls");
});

/**
 * A minimal XML well-formedness check for the SVG documents (Node has no DOMParser): one root,
 * tags properly nested and closed, attributes quoted, no `<` or bare `&` in text or values.
 */
function assertWellFormedXml(xml) {
    const tag = /<(\/?)([A-Za-z_][\w.:-]*)((?:\s+[A-Za-z_][\w.:-]*="[^"<]*")*)\s*(\/?)>/y;
    const entity = /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[0-9A-Fa-f]+);)/;
    const stack = [];
    let roots = 0;
    let i = 0;
    while (i < xml.length) {
        if (xml[i] === "<") {
            tag.lastIndex = i;
            const m = tag.exec(xml);
            assert.ok(m, `not a tag at ${i}: ${xml.slice(i, i + 40)}`);
            const [, close, name, attributes, empty] = m;
            assert.doesNotMatch(attributes, entity, `a bare & in ${m[0]}`);
            if (close) {
                assert.equal(stack.pop(), name, `</${name}> at ${i}`);
            } else {
                if (stack.length === 0) roots++;
                if (!empty) stack.push(name);
            }
            i = tag.lastIndex;
        } else {
            const next = xml.indexOf("<", i);
            const end = next < 0 ? xml.length : next;
            assert.ok(stack.length > 0, `text outside the root at ${i}`);
            assert.doesNotMatch(xml.slice(i, end), entity, `a bare & at ${i}`);
            i = end;
        }
    }
    assert.deepEqual(stack, [], "unclosed elements");
    assert.equal(roots, 1, "one root element");
}

/** The `<text>` elements of an SVG document: `{ y, fill, text }`. */
function svgTexts(svg) {
    return [...svg.matchAll(/<text x="(-?\d+)" y="(-?\d+)"[^>]* fill="([^"]*)"[^>]*>([^<]*)<\/text>/g)].map((m) => ({
        y: Number(m[2]),
        fill: m[3],
        text: m[4],
    }));
}

test("reticle files: read, write, read back", () => {
    const text = readFileSync(new URL("reticle/mildot.reticle", DATA), "utf8");
    const reticle = readReticle(text);
    assert.equal(reticle.name, "Mil-Dot Reticle");
    assert.deepEqual(reticle.size, { x: "12mrad", y: "12mrad" });
    assert.deepEqual(reticle.zero, { x: "6mrad", y: "6mrad" });
    assert.equal(reticle.elements[0].type, "circle");
    assert.equal(reticle.elements[1].type, "line");
    const written = writeReticle(reticle);
    assert.match(written, /^<reticle name="Mil-Dot Reticle"/);
    assert.ok(written.includes("\r\n"));
    assert.deepEqual(readReticle(written), reticle);

    // every sample reads and survives a write/read round trip; the C#-written files are
    // written back byte for byte
    for (const name of ["bdc", "chevron", "mildot", "segmented"]) {
        const r = readReticle(readFileSync(new URL(`reticle/${name}.reticle`, DATA), "utf8"));
        assert.deepEqual(readReticle(writeReticle(r)), r, name);
        const cs = readFileSync(new URL(`csharp-written/reticle/${name}.reticle`, DATA), "utf8");
        assert.equal(writeReticle(readReticle(cs)), cs, `csharp-written/${name}`);
    }
    // the zeroing and turret data (C# 1.1.14)
    for (const name of ["zeroing", "zeroing-partial", "zeroing-handwritten"]) {
        const cs = readFileSync(new URL(`csharp-written/reticle/${name}.reticle`, DATA), "utf8");
        assert.equal(writeReticle(readReticle(cs)), cs, `csharp-written/${name}`);
    }
    const zeroed = readReticle(readFileSync(new URL("csharp-written/reticle/zeroing.reticle", DATA), "utf8"));
    assert.equal(zeroed.description, 'PSO-1 style <grid> & "marks"\nsecond line');
    assert.equal(zeroed.sightHeight, "5.5cm");
    assert.equal(zeroed.zeroDistance, "100m");
    assert.equal(zeroed.verticalOffset, "-10cm");
    assert.deepEqual(zeroed.rifling, { riflingStep: "240mm", direction: "right" });
    assert.equal(zeroed.ammunition.customTableFileName, "custom.drg");
    assert.equal(zeroed.verticalClick, "0.1mrad");
    assert.equal(zeroed.horizontalClick, "0.05mrad");
    assert.deepEqual(zeroed.verticalScale.marks.map((m) => m.name), ["1", "2", "3", "4"]);
    assert.equal(zeroed.verticalScale.zeroMark, "3");
    assert.deepEqual(zeroed.horizontalScale, { marks: [{ name: "L1", angle: "1mrad" }] });
    assert.equal(milDotReticle().description, undefined, "unset data is left out");
    const chevron = readReticle(readFileSync(new URL("reticle/chevron.reticle", DATA), "utf8"));
    const path = chevron.elements.find((e) => e.type === "path");
    assert.ok(path, "the chevron has a path");
    assert.ok(path.elements.every((s) => ["moveTo", "lineTo", "arc"].includes(s.type)));
});

test("Mil-Dot reticle: 8 BDC points, above and below the center", () => {
    const reticle = milDotReticle();
    assert.equal(reticle.name, "Mil-Dot Reticle");
    assert.equal(reticle.elements.length, 23);
    assert.equal(reticle.elements.filter((e) => e.type === "circle").length, 17);
    assert.equal(reticle.bulletDropCompensator.length, 8);
    assert.deepEqual(
        reticle.bulletDropCompensator.map((p) => measurementValue(p.position.y, "mrad")),
        [-1, -2, -3, -4, 1, 2, 3, 4],
    );
    assert.ok(reticle.bulletDropCompensator.every((p) => p.textOffset === "1mrad" && p.textHeight === "0.3mrad"));
    assert.deepEqual(readReticle(writeReticle(reticle)), reticle);
});

test("drawReticleSvg: Mil-Dot with near and far BDC and a target", () => {
    // C# DEFECTS.md #1: .308 175 gr at 2600 ft/s, 3 in sight height, 300 yd zero
    const load = { weight: "175gr", ballisticCoefficient: "0.243G7", muzzleVelocity: "2600ft/s" };
    const longZero = { sight: { sightHeight: "3in" }, zero: { distance: "300yd" } };
    const zero = calculateZero({ ammunition: load, rifle: longZero });
    const shot = { ...zero, step: "5yd", maximumDistance: "1000yd" };
    const raw = calculateTrajectory({ ammunition: load, rifle: longZero, shot });
    const inUnits = calculateTrajectory({
        ammunition: load,
        rifle: longZero,
        shot,
        options: { outputUnits: { distance: "yd", drop: "in", windage: "in", angle: "moa" } },
    });
    const reticle = milDotReticle();
    const draw = (trajectory, near, extra = {}) =>
        drawReticleSvg(reticle, {
            title: "Mil-Dot",
            width: "5in",
            height: "5in",
            bdc: { trajectory, zero: "300yd", near, units: "yd" },
            targets: [{ trajectory, size: "18in", distance: "500yd" }],
            ...extra,
        });

    const far = draw(raw, false);
    assertWellFormedXml(far);
    assert.match(far, /^<svg xmlns="http:\/\/www.w3.org\/2000\/svg" version="1.1" width="5in" height="5in" viewBox="0 0 10000 10000"><title>Mil-Dot<\/title>/);
    assert.equal(draw(inUnits, false), far, "the trajectory's output units do not matter");
    assert.equal((far.match(/<circle /g) ?? []).length, 17);
    assert.equal((far.match(/<line /g) ?? []).length, 6);
    assert.equal((far.match(/<rect [^>]*stroke="red"/g) ?? []).length, 1, "the target, red by default");
    // the outline: 1/500 of the 12 mrad reticle by default (20 of 10000 units), or as given
    assert.match(far, /<rect [^>]*stroke="red" stroke-width="20"/);
    assert.match(
        draw(raw, false, { targets: [{ trajectory: raw, size: "18in", distance: "500yd", lineWidth: "0.12mrad" }] }),
        /<rect [^>]*stroke="red" stroke-width="100"/,
    );
    assert.ok(far.lastIndexOf("<rect ") > far.lastIndexOf("<text "), "the target is drawn last");
    // far: one label per point below the center, the deeper the farther
    const farTexts = svgTexts(far);
    assert.equal(farTexts.length, 4);
    assert.ok(farTexts.every((t) => t.y > 5000 && t.fill === "black"));
    const farDistances = farTexts.sort((a, b) => a.y - b.y).map((t) => Number(t.text));
    assert.ok(farDistances[0] > 300 && farDistances.every((d, i) => i === 0 || d > farDistances[i - 1]), String(farDistances));

    // near: the +1 mrad dot (above the center) gets one label with two distances, where the
    // bullet climbs through it and where it comes back down
    const near = draw(inUnits, true, { targets: undefined, bdc: { trajectory: inUnits, zero: "300yd", near: true, units: "yd", color: "green" } });
    assertWellFormedXml(near);
    const above = svgTexts(near).filter((t) => t.y < 5000);
    assert.equal(above.length, 1, near);
    assert.ok(above.every((t) => t.fill === "green"));
    const [climb, fall] = above[0].text.split("/").map(Number);
    assert.ok(climb >= 40 && climb <= 80, String(climb));
    assert.ok(fall >= 150 && fall <= 200, String(fall));
    // below the center: one crossing per point inside the near zero, none from the muzzle row
    const below = svgTexts(near).filter((t) => t.y > 5000).map((t) => Number(t.text));
    assert.equal(below.length, 4, String(below));
    assert.ok(below.every((d) => d > 5 && d < 30), String(below));

    // escaping: the title and the texts are XML-escaped
    const escaped = drawReticleSvg(
        { ...reticle, elements: [{ type: "text", position: { x: "0mrad", y: "0mrad" }, textHeight: "1mrad", text: "a < b & c" }] },
        { title: "<&>", width: "100px", height: "100px", viewBoxWidth: 1200, yToXRatio: 0.5 },
    );
    assertWellFormedXml(escaped);
    assert.ok(escaped.includes('viewBox="0 0 1200 600"'));
    assert.ok(escaped.includes("<title>&lt;&amp;&gt;</title>"));
    assert.ok(escaped.includes(">a &lt; b &amp; c</text>"));
});

test("turretAdjustment and turretSetting", () => {
    const scale = {
        name: "Range drum",
        zeroMark: "3",
        marks: [["1", 0], ["2", 0.9], ["3", 2.0], ["4", 3.4], ["5", 5.1]].map(([name, a]) => ({ name, angle: `${a}mrad` })),
    };
    const clickValue = "0.1mrad";
    const { adjustment } = turretAdjustment({ scale, mark: "4", clicks: 3, clickValue });
    assert.ok(Math.abs(measurementValue(adjustment, "mrad") - 1.7) < 1e-12, adjustment);
    assert.equal(turretAdjustment({ scale, mark: "4" }).adjustment, "1.4mrad");

    const setting = turretSetting({ scale, adjustment: "2.8mrad", clickValue });
    assert.deepEqual([setting.mark, setting.clicks], [{ name: "5", angle: "5.1mrad" }, -3]);
    const moa = turretSetting({ scale, adjustment: "5.5moa", clickValue });
    assert.equal(moa.mark.name, "4");
    assert.ok(moa.adjustment.endsWith("moa") && moa.remainder.endsWith("moa"));
    assert.equal(turretSetting({ scale, adjustment: "1.6mrad" }).clicks, 0);

    assert.equal(thrown(() => turretAdjustment({ scale, mark: "9" })).code, "UNKNOWN_TURRET_MARK");
    assert.equal(thrown(() => turretAdjustment({ scale, mark: "4", clicks: 1 })).code, "INVALID_ARGUMENT");
    assert.equal(thrown(() => turretAdjustment({ scale: { ...scale, zeroMark: "7" }, mark: "4" })).code, "INVALID_TURRET_SCALE");
    assert.equal(thrown(() => turretSetting({ scale: { marks: [] }, adjustment: "1mrad" })).code, "INVALID_TURRET_SCALE");
    const bad = thrown(() => turretSetting({ scale, adjustment: "1parsec" }));
    assert.equal(bad.code, "INVALID_MEASUREMENT");
    assert.match(bad.message, /^adjustment: /);
    assert.equal(thrown(() => turretSetting({ adjustment: "1mrad" })).code, "INVALID_INPUT");
});

test("reticle errors have codes", () => {
    const reticle = milDotReticle();
    const options = { width: "1in", height: "1in" };
    const readError = thrown(() => readReticle("<rifle />"));
    assert.equal(readError.code, "INVALID_XML");
    assert.match(readError.message, /^invalid XML: /);
    assert.equal(thrown(() => readReticle("not xml")).code, "INVALID_XML");
    assert.equal(thrown(() => readReticle(5)).code, "INVALID_INPUT");

    const badLine = { ...reticle, elements: [{ ...reticle.elements[1], start: { x: "1parsec", y: "0mrad" } }] };
    const measurement = thrown(() => writeReticle(badLine));
    assert.equal(measurement.code, "INVALID_MEASUREMENT");
    assert.match(measurement.message, /^elements\[0\]\.start\.x: /);
    assert.equal(thrown(() => drawReticleSvg(badLine, options)).code, "INVALID_MEASUREMENT");
    assert.equal(thrown(() => writeReticle({ ...reticle, elements: [{ type: "triangle" }] })).code, "INVALID_INPUT");
    assert.equal(thrown(() => writeReticle({ name: "no size", elements: [] })).code, "INVALID_INPUT");

    const unit = thrown(() => drawReticleSvg(reticle, { ...options, bdc: { trajectory: [], zero: "100yd", near: false, units: "mph" } }));
    assert.equal(unit.code, "UNKNOWN_UNIT");
    assert.match(unit.message, /^bdc\.units: /);
    assert.equal(thrown(() => drawReticleSvg(reticle, { ...options, viewBoxWidth: 0 })).code, "INVALID_ARGUMENT");
    assert.equal(thrown(() => drawReticleSvg(reticle, { ...options, viewBoxWidth: 1.5 })).code, "INVALID_INPUT");
    assert.equal(thrown(() => drawReticleSvg(reticle, { width: "1in" })).code, "INVALID_INPUT");
});

test("CommonJS require resolves to the same build", () => {
    const require = createRequire(import.meta.url);
    const cjs = require("@nikolaygekht/ballistic-calculator");
    assert.equal(cjs.convertMeasurement("1mi", "ft"), "5280ft");
    const zero = cjs.calculateZero({ ammunition, rifle });
    assert.deepEqual(zero, calculateZero({ ammunition, rifle }));
});

test("errors are thrown as Error with a code", () => {
    const bad = (patch) => thrown(() => calculateZero({ ammunition, rifle, ...patch }));

    const measurement = bad({ rifle: { ...rifle, zero: { distance: "100xyz" } } });
    assert.equal(measurement.code, "INVALID_MEASUREMENT");
    assert.match(measurement.message, /rifle\.zero\.distance/);
    assert.match(measurement.message, /100xyz/);

    const unit = bad({ options: { outputUnits: { angle: "furlongs" } } });
    assert.equal(unit.code, "UNKNOWN_UNIT");
    assert.match(unit.message, /options\.outputUnits\.angle/);

    assert.equal(bad({ ammunition: { ...ammunition, weight: 220 } }).code, "INVALID_INPUT");
    assert.equal(bad({ rifle: { sight: { sightHeight: "1.5in" } } }).code, "INVALID_INPUT");
    assert.equal(bad({ rifle: { ...rifle, rifling: { riflingStep: "7in", direction: "up" } } }).code, "INVALID_INPUT");
    assert.equal(thrown(() => calculateZero(null)).code, "INVALID_INPUT");

    assert.equal(bad({ ammunition: { ...ammunition, ballisticCoefficient: "0.3G9" } }).code, "INVALID_BALLISTIC_COEFFICIENT");
    assert.equal(bad({ ammunition: { ...ammunition, ballisticCoefficient: "0.3GC" } }).code, "CUSTOM_DRAG_TABLE_REQUIRED");
    assert.equal(bad({ ammunition: { ...ammunition, ballisticCoefficient: "0G7" } }).code, "UNUSABLE_BALLISTIC_COEFFICIENT");
    assert.equal(
        bad({ ammunition: { ...ammunition, ballisticCoefficient: "0.3GC" }, dragTable: { points: [{ mach: 1, dragCoefficient: 0.3 }] } }).code,
        "INVALID_DRAG_TABLE",
    );
    assert.equal(
        thrown(() => calculateTrajectory({ ammunition, rifle, shot: { step: "0m", maximumDistance: "100m" } })).code,
        "INVALID_ARGUMENT",
    );
    assert.equal(thrown(() => readDrg("")).code, "INVALID_DRG_FILE");
    assert.equal(thrown(() => pointBlankRange({ trajectory: [], vitalZoneSize: "8in" })).code, "NO_SOLUTION");
    assert.equal(
        thrown(() => convertBallisticCoefficient({ ballisticCoefficient: "0.3G7", targetTable: "G1" })).code,
        "INVALID_INPUT",
    );
});

test("extra properties are ignored, as usual in JS", () => {
    const zero = calculateZero({ ammunition: { ...ammunition, extra: 1 }, rifle, extra: true });
    assert.deepEqual(zero, calculateZero({ ammunition, rifle }));
});

test("bad input does not leak or break later calls", () => {
    for (let i = 0; i < 20000; i++) {
        try {
            calculateZero({ ammunition: { ...ammunition, weight: i }, rifle });
        } catch {
            // expected
        }
    }
    assert.equal(convertMeasurement("36in", "yd"), "1yd");
});
