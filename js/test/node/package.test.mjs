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
    hitProbability,
    measurementValue,
    movingTargetLead,
    pointBlankRange,
    readAmmunition,
    readDrg,
    recommendTwist,
    version,
    writeAmmunition,
    writeDrg,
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
    assert.equal(version(), "0.1.0");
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
