// Helpers shared by the samples: where the sample files are, where the output goes, and the
// number format of the printed tables (the same in the Rust, JS and C samples).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** The text of a sample file of `examples/data/`. */
export function readData(name) {
    return readFileSync(fileURLToPath(new URL(`../../data/${name}`, import.meta.url)), "utf8");
}

/** The folder for the files a sample writes: the first argument, or
 *  `<temp>/ballistic-calculator-examples/js`. Created if missing. */
export function outputDir() {
    const dir = process.argv[2] ?? join(tmpdir(), "ballistic-calculator-examples", "js");
    mkdirSync(dir, { recursive: true });
    return dir;
}

/** Writes a text file (UTF-8) into the output folder. */
export function save(dir, name, text) {
    writeFileSync(join(dir, name), text, "utf8");
}

/** The size of a text in bytes (UTF-8). */
export function bytes(text) {
    return Buffer.byteLength(text, "utf8");
}

/** `value` with `decimals` digits after the point; never `-0`. */
export function fixed(value, decimals) {
    const text = value.toFixed(decimals);
    return /^-[0.]+$/.test(text) ? text.slice(1) : text;
}

/** `text`, or `-` when it is missing or empty. */
export function orDash(text) {
    return text ? text : "-";
}

/** A right-aligned column. */
export function pad(text, width) {
    return String(text).padStart(width);
}
