// Imported by package name: Vite resolves the "default" condition of the package "exports",
// i.e. dist/esm. No init() call — that entry initializes itself (top-level await).
import { calculateTrajectory, calculateZero, convertMeasurement, measurementValue, version } from "@nikolaygekht/ballistic-calculator";

const failures = [];
const check = (name, actual, expected) => {
  if (actual !== expected) failures.push(`${name}: expected ${expected}, got ${actual}`);
};
const lines = [];
try {
  check("version", version(), "0.1.0");
  check("100yd → m", convertMeasurement("100yd", "m"), "91.44m");

  const ammunition = { weight: "168gr", ballisticCoefficient: "0.223G7", muzzleVelocity: "2700ft/s" };
  const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };
  const zero = calculateZero({ ammunition, rifle });
  const trajectory = calculateTrajectory({
    ammunition, rifle,
    shot: { ...zero, step: "100yd", maximumDistance: "500yd" },
    wind: [{ velocity: "10mph", direction: "90°" }],
    options: { outputUnits: { distance: "yd", drop: "in", windage: "in" } },
  });
  check("rows", trajectory.length, 6);
  check("zeroed at 100yd", Math.abs(measurementValue(trajectory[1].drop, "in")) < 0.01, true);
  check("drops at 500yd", measurementValue(trajectory[5].drop, "in") < -40, true);
  for (const p of trajectory) {
    lines.push(`${p.distance}\t${p.drop}\t${p.windage}\t${p.velocity}`);
  }
  try {
    calculateZero({ ammunition, rifle: { ...rifle, zero: { distance: "100xyz" } } });
    failures.push("no error for 100xyz");
  } catch (e) {
    check("error code", e.code, "INVALID_MEASUREMENT");
  }
} catch (e) {
  failures.push(`exception: ${e}`);
}
const text = failures.length ? `FAIL\n${failures.join("\n")}` : "PASS";
document.getElementById("result").textContent = `${text}\n\n${lines.join("\n")}`;
document.title = text.split("\n")[0];
