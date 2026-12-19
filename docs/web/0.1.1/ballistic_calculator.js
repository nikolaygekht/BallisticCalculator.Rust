/* @ts-self-types="./ballistic_calculator.d.ts" */

/**
 * The standard ammunition calibers (the list of the C# application), in its order.
 * @returns {AmmunitionCaliber[]}
 */
export function ammunitionCalibers() {
    const ret = wasm.ammunitionCalibers();
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}

/**
 * The standard ammunition (bullet) types, sorted by the abbreviation.
 * @returns {AmmunitionType[]}
 */
export function ammunitionTypes() {
    const ret = wasm.ammunitionTypes();
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}

/**
 * The gyroscopic (Miller) stability factor of the projectile fired from a barrel with the
 * given twist.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT` (no bullet diameter or length).
 * @param {BarrelTwistStabilityInput} input
 * @returns {BarrelTwistStabilityResult}
 */
export function barrelTwistStability(input) {
    const ret = wasm.barrelTwistStability(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Calculates the trajectory: rows every `shot.step` from the muzzle up to
 * `shot.maximumDistance` (fewer when the bullet slows below 50 ft/s or drops below
 * 10000 ft first). The barrel is not zeroed automatically: pass the `calculateZero` result in
 * `shot`.
 *
 * Throws an `Error` with a `code`, like `calculateZero`.
 * @param {TrajectoryInput} input
 * @returns {TrajectoryPoint[]}
 */
export function calculateTrajectory(input) {
    const ret = wasm.calculateTrajectory(input);
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}

/**
 * Calculates the barrel adjustments that zero the rifle at `rifle.zero.distance`: the impact
 * lands on the aim point (offset by the zero offsets) with spin drift, Coriolis, the wind and
 * the aerodynamic jump all included.
 *
 * ```js
 * const zero = calculateZero({ ammunition, rifle, atmosphere });
 * const trajectory = calculateTrajectory({
 *   ammunition, rifle, atmosphere,
 *   shot: { ...zero, step: "100yd", maximumDistance: "1000yd" },
 * });
 * ```
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `UNKNOWN_UNIT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `CUSTOM_DRAG_TABLE_REQUIRED`, `INVALID_DRAG_TABLE`,
 * `INVALID_ARGUMENT`, `UNUSABLE_BALLISTIC_COEFFICIENT`, `TRAJECTORY_CANNOT_BE_CALCULATED`,
 * `ZERO_RANGE_CANNOT_BE_REACHED`.
 * @param {ZeroInput} input
 * @returns {ZeroResult}
 */
export function calculateZero(input) {
    const ret = wasm.calculateZero(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Converts a ballistic coefficient to another standard drag table at a reference velocity or
 * Mach number: `BC_target = BC_source · Cd_target(M) / Cd_source(M)`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `UNKNOWN_DRAG_TABLE`, `INVALID_ARGUMENT` (a form factor, a
 * `GC` table, a non-positive reference).
 * @param {ConvertBallisticCoefficientInput} input
 * @returns {BallisticCoefficientResult}
 */
export function convertBallisticCoefficient(input) {
    const ret = wasm.convertBallisticCoefficient(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Converts a measurement string to another unit of the same kind:
 * `convertMeasurement("100yd", "m")` → `"91.44m"`. Works for every kind of measurement;
 * since some unit names belong to several kinds (`N`, …) the kinds are tried in a fixed order
 * (distance, velocity, angle, weight, energy, pressure, temperature, time, density,
 * acceleration, area, force, gas consumption, power, rotational speed, solid angle, torque,
 * volume) and the first one that reads the value and has the unit wins.
 *
 * The result has full precision: it reads back as exactly the same value.
 *
 * Throws `INVALID_INPUT` (an argument is not a string), `INVALID_MEASUREMENT` (the value is
 * not a measurement) or `UNKNOWN_UNIT` (the unit is not of the value's kind).
 * @param {MeasurementString} value
 * @param {UnitName} unit
 * @returns {MeasurementString}
 */
export function convertMeasurement(value, unit) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.convertMeasurement(value, unit);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * Draws a reticle as an SVG document (the text of an `.svg` file, or the markup to put into
 * an HTML page), optionally with bullet drop compensator labels and targets.
 *
 * The reticle fills the view box (`viewBoxWidth` × `viewBoxWidth · yToXRatio` drawing units,
 * `0 0` at the top-left; coordinates are written as integers), shown `width` × `height` big.
 * Draw order: the reticle, then the BDC labels, then the targets.
 *
 * - `bdc`: labels each bullet drop compensator point of the reticle with the distance (in
 *   `units`, rounded) of the first trajectory row after the trajectory crosses the point's
 *   height; `near: false` looks at the rows from `zero` on, `near: true` at the rows before
 *   `zero` (where the bullet is still rising to the line of sight). A point crossed more than
 *   once gets one label with the distances separated by `/` (`"65/163"`: an upper dot of a
 *   near BDC with a long zero, passed while the bullet climbs and while it falls). Rows at a
 *   distance of 0 or less (the muzzle row) are skipped. Use a step of 25 yd or less.
 * - `targets`: a square `size` wide (its angular size at `distance`), centered where the
 *   trajectory is at `distance` (the last row not past it; nothing is drawn when no row is
 *   past it), not filled.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `UNKNOWN_UNIT`
 * (`bdc.units`), `INVALID_ARGUMENT` (a view box that is not at least 1 × 1).
 * @param {ReticleDefinition} reticle
 * @param {DrawReticleSvgOptions} options
 * @returns {string}
 */
export function drawReticleSvg(reticle, options) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.drawReticleSvg(reticle, options);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * The hit probability against a target at `shot.maximumDistance`, by Monte Carlo over the
 * shooter's error budget (muzzle velocity, range and wind estimation, aim). Without
 * `parameters.seed` the run is seeded from `Math.random()`; with it the run is reproducible
 * (within this library, not the C# one).
 *
 * Throws an `Error` with a `code`: those of `calculateTrajectory`, and `INVALID_ARGUMENT` (a
 * non-positive target size, zero shots, a negative error, a non-positive multiplier).
 * @param {HitProbabilityInput} input
 * @returns {HitProbabilityResult}
 */
export function hitProbability(input) {
    const ret = wasm.hitProbability(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The numeric value of a measurement string in a unit of its kind:
 * `measurementValue("100yd", "m")` → `91.44`. The kinds are tried as in `convertMeasurement`.
 *
 * Throws `INVALID_INPUT` (an argument is not a string), `INVALID_MEASUREMENT` (the value is
 * not a measurement) or `UNKNOWN_UNIT` (the unit is not of the value's kind).
 * @param {MeasurementString} value
 * @param {UnitName} unit
 * @returns {number}
 */
export function measurementValue(value, unit) {
    const ret = wasm.measurementValue(value, unit);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return ret[0];
}

/**
 * The Mil-Dot reticle: 12 × 12 mrad, the zero in the center, dots every mrad from −4 to +4 on
 * both axes, and 8 bullet drop compensator points on the vertical dots (−1…−4 and +1…+4 mrad).
 * @returns {ReticleDefinition}
 */
export function milDotReticle() {
    const ret = wasm.milDotReticle();
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The aim-off lead for a moving target: the crossing speed times the time of flight, and the
 * matching angle at the range. Convert the results with `convertMeasurement`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`.
 * @param {MovingTargetLeadInput} input
 * @returns {MovingTargetLeadResult}
 */
export function movingTargetLead(input) {
    const ret = wasm.movingTargetLead(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The maximum point-blank range and the danger space of a trajectory against a vital zone,
 * at the trajectory's own resolution.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `INVALID_ARGUMENT`
 * (a non-positive zone), `NO_SOLUTION` (the path never enters or never leaves the corridor:
 * extend the trajectory or change the zone).
 * @param {PointBlankRangeInput} input
 * @returns {PointBlankRangeResult}
 */
export function pointBlankRange(input) {
    const ret = wasm.pointBlankRange(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * A custom drag table from downrange velocity measurements (Doppler radar data), in the form
 * of a `.drg` file: pass `ammunition` and the table itself (as `dragTable`) to the
 * calculation.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `INVALID_ARGUMENT`
 * (too few readings, a velocity not decreasing, a non-positive weight or diameter),
 * `INVALID_DRAG_TABLE`.
 * @param {RadarDragTableInput} input
 * @returns {DrgDragTable}
 */
export function radarDragTable(input) {
    const ret = wasm.radarDragTable(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Reads the text of an ammunition file: the XML of the C# application in its current form
 * (`<ammunition-library-entry>`, the `.ammox` files) or the legacy one (`<ammo-info-ex>`, the
 * old `.ammo` files). A byte order mark is ignored.
 *
 * Throws an `Error` with the `code` `INVALID_XML` (not well-formed, not an ammunition entry, a
 * required attribute missing, a value that cannot be read), or `INVALID_INPUT` when `text` is
 * not a string.
 * @param {string} text
 * @returns {AmmunitionLibraryEntry}
 */
export function readAmmunition(text) {
    const ret = wasm.readAmmunition(text);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Reads the text of a `.drg` drag table file (a header line `CFM|BRL, name, weight (kg),
 * diameter (m)[, length (m)[, source]]`, then `"<Cd> <Mach>"` lines; a byte order mark is
 * ignored). Pass `ammunition` (form factor `F1GC`, muzzle velocity a 500 m/s placeholder: set
 * yours) and the table itself (as `dragTable`) to the calculation.
 *
 * Throws an `Error` with the `code` `INVALID_DRG_FILE`, or `INVALID_INPUT` when `text` is
 * not a string.
 * @param {string} text
 * @returns {DrgDragTable}
 */
export function readDrg(text) {
    const ret = wasm.readDrg(text);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Reads the text of a `.reticle` file of the C# application (the BXml `<reticle>` XML). A
 * byte order mark is ignored.
 *
 * Throws an `Error` with the `code` `INVALID_XML` (not well-formed, not a reticle, a required
 * attribute missing, a value that cannot be read), or `INVALID_INPUT` when `text` is not a
 * string.
 * @param {string} text
 * @returns {ReticleDefinition}
 */
export function readReticle(text) {
    const ret = wasm.readReticle(text);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The slowest, optimal and fastest barrel twists for the projectile, targeting the given
 * stability factors (defaults 1.5 / 2.0 / 3.0, Litz/Berger practice).
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT` (no bullet dimensions, targets not
 * ordered).
 * @param {RecommendTwistInput} input
 * @returns {TwistRecommendation}
 */
export function recommendTwist(input) {
    const ret = wasm.recommendTwist(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The barrel twist (step, distance per turn) needed to reach a gyroscopic stability factor:
 * the inverse of `barrelTwistStability`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT`.
 * @param {RecommendedTwistInput} input
 * @returns {RecommendedTwistResult}
 */
export function recommendedTwist(input) {
    const ret = wasm.recommendedTwist(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The adjustment of a custom turret setting (engine `TurretScale::to_adjustment_by_name`): the
 * mark's angle minus the zero mark's, plus `clicks` × `clickValue`, in the unit of the mark's
 * angle. The result goes into `shot.shotDropAdjustment` / `shotWindageAdjustment`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `UNKNOWN_TURRET_MARK` (no mark `mark`), `INVALID_TURRET_SCALE` (the zero mark is not a mark
 * of the scale), `INVALID_ARGUMENT` (clicks without a click value).
 * @param {TurretAdjustmentInput} input
 * @returns {TurretAdjustmentResult}
 */
export function turretAdjustment(input) {
    const ret = wasm.turretAdjustment(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The setting of a custom turret for an adjustment (engine `TurretScale::to_setting`): the
 * nearest mark plus the clicks, rounded to whole clicks (half away from zero), that cover the
 * rest; without `clickValue` only the mark, the rest in `remainder`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_TURRET_SCALE` (no marks, or the zero mark is not a mark of the scale).
 * @param {TurretSettingInput} input
 * @returns {TurretSetting}
 */
export function turretSetting(input) {
    const ret = wasm.turretSetting(input);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * The version of the package.
 * @returns {string}
 */
export function version() {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.version();
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * Writes an ammunition library entry as the C# application writes it (the
 * `<ammunition-library-entry>` XML, `\r\n` line ends, no XML declaration): save the text as
 * UTF-8. The legacy `<ammo-info-ex>` form is read-only.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`.
 * @param {AmmunitionLibraryEntry} entry
 * @returns {string}
 */
export function writeAmmunition(entry) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.writeAmmunition(entry);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * Writes a drag table as the text of a `.drg` file, as the C# application saves it: the
 * header `CFM,<name>,<weight kg>,<diameter m>,<length m>,<source>` (of the projectile only
 * `name`, `source`, `ammunition.weight`, `ammunition.bulletDiameter` and
 * `ammunition.bulletLength` are written; a missing diameter or length is `0`), then one
 * `"<Cd> <Mach>"` line per point, every line ending with `\r\n`. The numbers are written in
 * the shortest form that reads back exactly. The C# application saves the file as ASCII
 * (non-ASCII characters become `?`); the text here keeps them.
 *
 * Takes the `DrgDragTable` of `readDrg` / `radarDragTable`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_DRAG_TABLE` (fewer than 2 points, Mach not strictly
 * ascending).
 * @param {DrgDragTable} table
 * @returns {string}
 */
export function writeDrg(table) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.writeDrg(table);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * Writes a reticle as the C# application writes a `.reticle` file (BXml, `\r\n` line ends, no
 * XML declaration): save the text as UTF-8.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT` (the message names
 * the property, e.g. `elements[3].start.x`).
 * @param {ReticleDefinition} reticle
 * @returns {string}
 */
export function writeReticle(reticle) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.writeReticle(reticle);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_Error_208446807d0d1e30: function(arg0, arg1) {
            const ret = Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_Number_ff192a72a0dcdf6d: function(arg0) {
            const ret = Number(arg0);
            return ret;
        },
        __wbg_String_8564e559799eccda: function(arg0, arg1) {
            const ret = String(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_bigint_get_as_i64_11da4b52cd0aedef: function(arg0, arg1) {
            const v = arg1;
            const ret = typeof(v) === 'bigint' ? v : undefined;
            getDataViewMemory0().setBigInt64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? BigInt(0) : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_boolean_get_4f1baf9a00be3c74: function(arg0) {
            const v = arg0;
            const ret = typeof(v) === 'boolean' ? v : undefined;
            return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;
        },
        __wbg___wbindgen_debug_string_f249a2a76caa9a55: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_in_3f58a9d3b3a7eed2: function(arg0, arg1) {
            const ret = arg0 in arg1;
            return ret;
        },
        __wbg___wbindgen_is_bigint_5fa10641e039d3ef: function(arg0) {
            const ret = typeof(arg0) === 'bigint';
            return ret;
        },
        __wbg___wbindgen_is_function_741ff2bb612836f5: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_object_8b968c3ab8e96595: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_string_fc456fee5d3317de: function(arg0) {
            const ret = typeof(arg0) === 'string';
            return ret;
        },
        __wbg___wbindgen_is_undefined_be5b34249ff1fc15: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jsval_eq_38d7bfbe4cc84039: function(arg0, arg1) {
            const ret = arg0 === arg1;
            return ret;
        },
        __wbg___wbindgen_jsval_loose_eq_b2f214e2e4b30e36: function(arg0, arg1) {
            const ret = arg0 == arg1;
            return ret;
        },
        __wbg___wbindgen_number_get_934b640d0889af78: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_string_get_7ce8eee7fd327545: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_call_40b008ba32f73991: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.call(arg1);
            return ret;
        }, arguments); },
        __wbg_done_57e08d0be6e30c02: function(arg0) {
            const ret = arg0.done;
            return ret;
        },
        __wbg_entries_7bb1459bd9b5c2b9: function(arg0) {
            const ret = Object.entries(arg0);
            return ret;
        },
        __wbg_get_635eea311fa1a291: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_get_d7176cfb76d71114: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_unchecked_e6325ad374eff861: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_with_ref_key_fc601247060b7204: function(arg0, arg1) {
            const ret = arg0[arg1];
            return ret;
        },
        __wbg_instanceof_ArrayBuffer_12cdaa4161423e6b: function(arg0) {
            let result;
            try {
                result = arg0 instanceof ArrayBuffer;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Map_0b4fc8b62e73f163: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Map;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Uint8Array_d7aeb0dcb3108fea: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Uint8Array;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_isArray_bcf1376d0d732d08: function(arg0) {
            const ret = Array.isArray(arg0);
            return ret;
        },
        __wbg_isSafeInteger_1a35ba4d31e71d38: function(arg0) {
            const ret = Number.isSafeInteger(arg0);
            return ret;
        },
        __wbg_iterator_e4c5e8f68ada7b58: function() {
            const ret = Symbol.iterator;
            return ret;
        },
        __wbg_length_186163212ffe79c3: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_b03a0fabb109b1e9: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_new_13de428334042d26: function(arg0) {
            const ret = new Uint8Array(arg0);
            return ret;
        },
        __wbg_new_37eb45aaf5eeb820: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_new_787b9fb330d55d78: function(arg0, arg1) {
            const ret = new Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_cd4348290afae586: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_next_178c1651c11432b3: function(arg0) {
            const ret = arg0.next;
            return ret;
        },
        __wbg_next_af5ac6a08bb0a717: function() { return handleError(function (arg0) {
            const ret = arg0.next();
            return ret;
        }, arguments); },
        __wbg_prototypesetcall_13162965d1fe7aa3: function(arg0, arg1, arg2) {
            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
        },
        __wbg_random_df36b90cd78a7d54: function() {
            const ret = Math.random();
            return ret;
        },
        __wbg_set_2793479888329cb6: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_d2d33b52458e984a: function(arg0, arg1, arg2) {
            arg0[arg1 >>> 0] = arg2;
        },
        __wbg_set_e4b9a833d288759a: function(arg0, arg1, arg2) {
            arg0[arg1] = arg2;
        },
        __wbg_value_e0f328965e184931: function(arg0) {
            const ret = arg0.value;
            return ret;
        },
        __wbindgen_generic_0000000000000001: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000002: function(arg0) {
            // Cast intrinsic for `I64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000003: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000004: function(arg0) {
            // Cast intrinsic for `U64 -> Externref`.
            const ret = BigInt.asUintN(64, arg0);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./ballistic_calculator_bg.js": import0,
    };
}

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function debugString(val) {
    switch (typeof val) {
        // primitive types
        case 'number':
        case 'boolean':
        case 'undefined':
        return `${val}`;
        case 'string':
        return JSON.stringify(val);
        case 'bigint':
        return `${val}n`;
        case 'symbol':
        return val.description !== undefined
            ? `Symbol(${val.description})`
            : 'Symbol';
        case 'function':
        return typeof val.name === 'string' && val.name !== ''
            ? `Function(${val.name})`
            : 'Function';
        case 'object': {
            if (val === null) {
                return 'null';
            }
            // objects
            if (Array.isArray(val)) {
                return '[' + Array.from(val, debugString).join(', ') + ']';
            }
            // errors
            if (val instanceof Error) {
                return `${val.name}: ${val.message}\n${val.stack}`;
            }

            const toStringOutput = toString.call(val);
            // Test for built-in
            const className = /\[object ([^\]]+)\]/.exec(toStringOutput)?.[1];

            // Failed to match the standard '[object ClassName]'
            if (className === undefined) {
                return toStringOutput;
            }
            if (className === 'Object') {
                // we're a user defined class or Object
                // JSON.stringify avoids problems with cycles, and is generally much
                // easier than looping through ownProperties of `val`.
                try {
                    return 'Object(' + JSON.stringify(val) + ')';
                } catch (_) {
                    return 'Object';
                }
            }
            // TODO we could test for more things here, like `Set`s and `Map`s.
            return className;
        }
        // Per MDN: 'This list of values is exhaustive.'
        // https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/typeof#description
    }
}

function getArrayJsValueFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(wasm.__wbindgen_externrefs.get(mem.getUint32(i, true)));
    }
    wasm.__externref_drop_slice(ptr, len);
    return result;
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('ballistic_calculator_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
