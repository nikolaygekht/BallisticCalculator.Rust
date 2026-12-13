// TypeScript check of the generated declarations: compiled with `tsc -p test/types` (no emit).
// The `@ts-expect-error` lines must fail to type-check, or tsc reports the directive as unused.
import { convertDistance, type ConvertDistanceInput, type DistanceString } from "ballistic-calculator";
import init, { convertDistance as convertOnWeb } from "ballistic-calculator/web";

const ok: ConvertDistanceInput = { distance: "100yd", to: "m" };
const result = convertDistance(ok);
const back: DistanceString = result.distance;
const value: number = result.value;

const alternativeName: DistanceString = "12\"";
const exponent: DistanceString = "1e3m";

// @ts-expect-error — not a distance unit
const wrongUnit: ConvertDistanceInput = { distance: "100kg", to: "m" };
// @ts-expect-error — no number
const noNumber: DistanceString = "yd";
// @ts-expect-error — not a unit name
const wrongTarget: ConvertDistanceInput = { distance: "100yd", to: "meters" };

async function web(): Promise<string> {
    await init();
    return convertOnWeb({ distance: "1km", to: "m" }).distance;
}

export { back, value, alternativeName, exponent, wrongUnit, noNumber, wrongTarget, web };
