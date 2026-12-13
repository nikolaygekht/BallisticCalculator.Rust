// Imported by package name: Vite resolves the "default" condition of the package "exports",
// i.e. dist/esm. No init() call — that entry initializes itself (top-level await).
import { convertDistance, version } from "ballistic-calculator";

const failures = [];
const check = (name, actual, expected) => {
  if (actual !== expected) failures.push(`${name}: expected ${expected}, got ${actual}`);
};
try {
  check("version", version(), "0.1.0");
  check("100yd → m", convertDistance({ distance: "100yd", to: "m" }).distance, "91.44m");
  try {
    convertDistance({ distance: "100xyz", to: "m" });
    failures.push("no error for 100xyz");
  } catch (e) {
    check("error code", e.code, "INVALID_MEASUREMENT");
  }
} catch (e) {
  failures.push(`exception: ${e}`);
}
const text = failures.length ? `FAIL\n${failures.join("\n")}` : "PASS";
document.getElementById("result").textContent = text;
document.title = text.split("\n")[0];
