// Node smoke test: the package resolves through its "exports" (self-reference by name), loads
// the wasm, converts, and throws Errors with a code. Run: node --test test/node/
import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { convertDistance, version } from "ballistic-calculator";

test("ESM import: converts a distance", () => {
    assert.equal(version(), "0.1.0");
    const result = convertDistance({ distance: "100yd", to: "m" });
    assert.equal(result.distance, "91.44m");
    assert.equal(result.value, 91.44);
});

test("CommonJS require resolves to the same build", () => {
    const require = createRequire(import.meta.url);
    const cjs = require("ballistic-calculator");
    assert.equal(cjs.convertDistance({ distance: "1mi", to: "ft" }).distance, "5280ft");
});

test("errors are thrown as Error with a code", () => {
    const thrown = (input) => {
        try {
            convertDistance(input);
        } catch (e) {
            assert.ok(e instanceof Error, "an Error");
            return { code: e.code, message: e.message };
        }
        assert.fail("did not throw");
    };
    assert.deepEqual(thrown({ distance: "100xyz", to: "m" }).code, "INVALID_MEASUREMENT");
    assert.deepEqual(thrown({ distance: "100yd", to: "furlongs" }).code, "UNKNOWN_UNIT");
    assert.equal(thrown({ distance: 100, to: "m" }).code, "INVALID_INPUT");
    assert.equal(thrown({ distance: "100yd" }).code, "INVALID_INPUT");
    assert.equal(thrown(null).code, "INVALID_INPUT");
    assert.match(thrown({ distance: "100xyz", to: "m" }).message, /100xyz/);
});

test("extra properties are ignored, as usual in JS", () => {
    assert.equal(convertDistance({ distance: "100yd", to: "m", extra: 1 }).distance, "91.44m");
});

test("bad input does not leak or break later calls", () => {
    for (let i = 0; i < 20000; i++) {
        try {
            convertDistance({ distance: i, to: "m" });
        } catch {
            // expected
        }
    }
    assert.equal(convertDistance({ distance: "36in", to: "yd" }).distance, "1yd");
});
