// The C# reference trajectory tables (tests/data/reference/) run through the npm package (the
// wasm build) in Node: a port of the C# TableLoader and of the TrajectoryCalculatorTest
// comparisons, with exactly the tolerances of the C# tests and of their Rust port
// (crates/ballistic-calculator/tests/trajectory.rs, tests/common/mod.rs).
// Run: node --test test/node/
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
    calculateTrajectory,
    calculateZero,
    measurementValue,
    readDrg,
} from "@nikolaygekht/ballistic-calculator";

const DATA = new URL("../../../tests/data/reference/", import.meta.url);

/** The text of a reference file (UTF-8), without the byte order mark. */
function referenceText(name) {
    const text = readFileSync(new URL(name, DATA), "utf8");
    return text.startsWith("﻿") ? text.slice(1) : text;
}

/** .NET `double.Parse(text, InvariantCulture)` for the plain numbers of the tables. */
function dotnetNumber(text) {
    const value = Number(text.replaceAll(",", "").trim());
    assert.ok(Number.isFinite(value), `not a number: ${text}`);
    return value;
}

/** A reference trajectory table (C# `TableLoader`). */
function loadTemplate(name) {
    const text = referenceText(`${name}.txt`);
    let ammunition, rifle, atmosphere, wind, shot;
    const units = [];
    const trajectory = [];
    for (const line of text.split(/\r?\n/)) {
        const csv = line.split(";");
        if (csv[0] === "") continue;
        switch (csv[0]) {
            case "ammo":
                ammunition = {
                    ballisticCoefficient: csv[1],
                    weight: csv[2],
                    muzzleVelocity: csv[3],
                };
                if (csv.length >= 6) {
                    ammunition.bulletDiameter = csv[4];
                    ammunition.bulletLength = csv[5];
                }
                break;
            case "rifle":
                rifle = {
                    sight: { sightHeight: csv[1], verticalClick: "0rad", horizontalClick: "0rad" },
                    zero: { distance: csv[2] },
                };
                if (csv.length >= 5) {
                    rifle.rifling = {
                        riflingStep: csv[3],
                        direction: csv[4] === "left" ? "left" : "right",
                    };
                }
                break;
            case "wind":
                wind = { velocity: csv[1], direction: csv[2] };
                break;
            case "atmosphere":
                atmosphere = {
                    altitude: csv[4],
                    pressure: csv[3],
                    temperature: csv[1],
                    humidity: dotnetNumber(csv[2]) / 100,
                };
                break;
            case "shot": {
                const optional = (i) => (csv[i] !== undefined && csv[i].trim() !== "" ? csv[i] : undefined);
                shot = {
                    shotAngle: csv[1],
                    cantAngle: csv[2],
                    barrelAzimuth: optional(3),
                    latitude: optional(4),
                };
                break;
            }
            default:
                if (/^[0-9]/.test(csv[0])) {
                    assert.ok(units.length > 0, "the header with the unit names for the table is not found");
                    const withUnit = (i) => `${csv[i]}${units[i]}`;
                    trajectory.push({
                        distance: withUnit(0),
                        distanceUnit: units[0],
                        drop: withUnit(1),
                        windage: withUnit(3),
                        velocity: withUnit(5),
                        velocityUnit: units[5],
                        mach: dotnetNumber(csv[6]),
                        energy: withUnit(7),
                        time: dotnetNumber(csv[8]),
                    });
                } else {
                    units.push(...csv);
                }
        }
    }
    assert.ok(ammunition && rifle && atmosphere, `${name}: ammo, rifle and atmosphere`);
    return { ammunition, rifle, atmosphere, wind, shot, trajectory };
}

/** `actual` is within `tolerance` of `expected` (AwesomeAssertions `BeApproximately`). */
function approx(actual, expected, tolerance, because) {
    assert.ok(
        Math.abs(actual - expected) <= tolerance,
        `${because}: expected ${expected} ± ${tolerance}, got ${actual}`,
    );
}

/** MOA at `distance` in inches: C# `Convert(moa, MOA, InchesPer100Yards) * yards / 100`. */
function moaInInches(moa, distance) {
    return (measurementValue(`${moa}moa`, "in/100yd") * measurementValue(distance, "yd")) / 100;
}

/** Compares a calculated trajectory row by row with a reference table, as the C# tests do. */
function assertTrajectory(trajectory, template, t) {
    assert.equal(trajectory.length, template.trajectory.length, "row count");
    trajectory.forEach((point, i) => {
        const expected = template.trajectory[i];
        const at = `@${expected.distance}`;
        const distance = measurementValue(expected.distance, expected.distanceUnit);
        approx(
            measurementValue(point.distance, expected.distanceUnit),
            distance,
            distance * t.velocity,
            `distance ${at}`,
        );
        const velocity = measurementValue(expected.velocity, expected.velocityUnit);
        approx(
            measurementValue(point.velocity, expected.velocityUnit),
            velocity,
            velocity * t.velocity,
            `velocity ${at}`,
        );
        if (i === 0 && t.skipFirstRow) return;
        const dropTolerance = Math.max(moaInInches(t.dropMoa, expected.distance), t.minimumInch);
        approx(
            measurementValue(point.drop, "in"),
            measurementValue(expected.drop, "in"),
            dropTolerance,
            `drop ${at}`,
        );
        if (t.windageMoa !== undefined) {
            const windageTolerance = Math.max(moaInInches(t.windageMoa, expected.distance), t.minimumInch);
            approx(
                measurementValue(point.windage, "in"),
                measurementValue(expected.windage, "in"),
                windageTolerance,
                `windage ${at}`,
            );
        }
    });
}

/** The zero of a template with the defaults of the C# optional arguments (no shot, no wind). */
function zero(template, dragTable) {
    return calculateZero({
        ammunition: template.ammunition,
        rifle: template.rifle,
        atmosphere: template.atmosphere,
        dragTable,
    });
}

/** `run_template`: zeroes the template, then calculates it with its shot angle / cant. */
function runTemplate(template, maximumYards, coriolis, withWind) {
    const shot = {
        step: "50yd",
        maximumDistance: `${maximumYards}yd`,
        zeroDropAdjustment: zero(template).zeroDropAdjustment,
    };
    if (template.shot) {
        shot.shotAngle = template.shot.shotAngle;
        shot.cantAngle = template.shot.cantAngle;
        if (coriolis) {
            shot.barrelAzimuth = template.shot.barrelAzimuth;
            shot.latitude = template.shot.latitude;
        }
    }
    return calculateTrajectory({
        ammunition: template.ammunition,
        rifle: template.rifle,
        atmosphere: template.atmosphere,
        shot,
        wind: withWind && template.wind ? [template.wind] : [],
    });
}

// C# TrajectoryTest: (name, velocity accuracy, drop MOA, windage MOA) — see the C# comments on
// g1_nowind_up
for (const [name, velocity, dropMoa, windageMoa] of [
    ["g1_nowind", 0.0015, 0.1, 0.05],
    ["g1_nowind_up", 0.0015, 0.2, 0.05],
    ["g1_nowind_up_supersonic", 0.0015, 0.1, 0.05],
    ["g1_twist", 0.0015, 0.1, 0.015],
    ["g7_nowind", 0.0015, 0.1, 0.05],
    ["g1_wind", 0.0015, 0.1, 0.1],
    ["g1_wind_hot", 0.0015, 0.1, 0.1],
    ["g1_wind_cold", 0.0015, 0.1, 0.05],
]) {
    test(`trajectory ${name}`, () => {
        const template = loadTemplate(name);
        const trajectory = runTemplate(template, 1000, false, true);
        assertTrajectory(trajectory, template, {
            velocity,
            dropMoa,
            windageMoa,
            minimumInch: 0.001,
            skipFirstRow: false,
        });
    });
}

// C# CoriolisTrajectoryTest: Coriolis / Eötvös against Ballistic Explorer, to 2000 yd, no wind
for (const name of [
    "be_coriolis_off",
    "be_coriolis_north",
    "be_coriolis_east",
    "be_coriolis_west",
    "be_coriolis_pole",
    "be_coriolis_south",
]) {
    test(`coriolis ${name}`, () => {
        const template = loadTemplate(name);
        const trajectory = runTemplate(template, 2000, true, false);
        assertTrajectory(trajectory, template, {
            velocity: 0.005,
            dropMoa: 0.4,
            windageMoa: 0.05,
            minimumInch: 0.001,
            skipFirstRow: false,
        });
    });
}

// C# Custom2: the 120 mm mortar radar table (drg2.txt) read with readDrg
test("custom2: drg2.txt through readDrg", () => {
    const template = loadTemplate("custom2");
    const drg = readDrg(referenceText("drg2.txt"));
    const shot = {
        step: "100m",
        maximumDistance: "1500m",
        zeroDropAdjustment: zero(template, drg).zeroDropAdjustment,
    };
    if (template.shot) {
        shot.shotAngle = template.shot.shotAngle;
        shot.cantAngle = template.shot.cantAngle;
    }
    const trajectory = calculateTrajectory({
        ammunition: template.ammunition,
        rifle: template.rifle,
        atmosphere: template.atmosphere,
        shot,
        wind: template.wind ? [template.wind] : [],
        dragTable: drg,
    });
    assertTrajectory(trajectory, template, {
        velocity: 0.015,
        dropMoa: 0.25,
        windageMoa: undefined,
        minimumInch: 0,
        skipFirstRow: true,
    });
});

/** C# `RunTo1000Yards`. */
function runTo1000Yards(ammunition, dragTable) {
    const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };
    const zero = calculateZero({ ammunition, rifle, dragTable });
    return calculateTrajectory({
        ammunition,
        rifle,
        shot: { ...zero, step: "100yd", maximumDistance: "1000yd" },
        dragTable,
    });
}

// C# RealDrgFile_TrajectoryMatchesPublishedBc: the Sierra 168 gr MatchKing BRL radar table
// against its published G7 BC 0.218
test("sierra_168_brl.drg matches the published G7 BC", () => {
    const drg = readDrg(referenceText("sierra_168_brl.drg"));
    assert.equal(drg.ammunition.ballisticCoefficient, "F1GC");
    const fromFile = { ...drg.ammunition, muzzleVelocity: "2700ft/s" };
    const published = { ...fromFile, ballisticCoefficient: "0.218G7" };

    const radar = runTo1000Yards(fromFile, drg);
    const g7 = runTo1000Yards(published, undefined);

    assert.equal(radar.length, g7.length);
    radar.forEach((r, i) => {
        const g = g7[i];
        const expected = measurementValue(g.velocity, "ft/s");
        approx(measurementValue(r.velocity, "ft/s"), expected, expected * 0.0075, "velocity");
        const yards = measurementValue(g.distance, "yd");
        if (yards <= 0) return;
        approx(
            measurementValue(r.drop, "in"),
            measurementValue(g.drop, "in"),
            moaInInches(0.35, g.distance),
            `drop @${yards}`,
        );
    });
});
