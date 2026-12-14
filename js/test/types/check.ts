// TypeScript check of the generated declarations: compiled with `tsc -p test/types` (no emit).
// The `@ts-expect-error` lines must fail to type-check, or tsc reports the directive as unused.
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
    writeAmmunition,
    writeDrg,
    type AmmunitionCaliber,
    type AmmunitionCaliberType,
    type AmmunitionLibraryEntry,
    type AmmunitionType,
    type AmmunitionInput,
    type AngleString,
    type AtmosphereInput,
    type BallisticCoefficientString,
    type DistanceString,
    type DrgDragTable,
    type MeasurementString,
    type RifleInput,
    type ShotInput,
    type TrajectoryPoint,
    type ZeroResult,
} from "@nikolaygekht/ballistic-calculator";
import init, { calculateTrajectory as trajectoryOnWeb } from "@nikolaygekht/ballistic-calculator/web";

const ammunition: AmmunitionInput = {
    weight: "168gr",
    ballisticCoefficient: "0.223G7",
    muzzleVelocity: "2700ft/s",
    bulletDiameter: "0.308in",
    bulletLength: "1.215in",
};
const formFactor: BallisticCoefficientString = "F1GC";
const rifle: RifleInput = {
    sight: { sightHeight: "1.5in", verticalClick: "0.25moa" },
    zero: { distance: "100yd", verticalOffset: "-1in" },
    rifling: { riflingStep: "10in", direction: "right" },
};
const atmosphere: AtmosphereInput = {
    altitude: "1500ft",
    pressure: "29.92inHg",
    temperature: "59°F",
    humidity: 0.5,
    pressureAtSeaLevel: true,
};

const zero: ZeroResult = calculateZero({ ammunition, rifle, atmosphere, accuracy: "0.1mm" });
const elevation: AngleString = zero.zeroDropAdjustment;
const shot: ShotInput = { ...zero, step: "100yd", maximumDistance: "1000yd", shotAngle: "5°" };
const trajectory: TrajectoryPoint[] = calculateTrajectory({
    ammunition,
    rifle,
    atmosphere,
    shot,
    wind: [{ velocity: "10mph", direction: "90°", maximumRange: "500yd" }, { velocity: "5mph", direction: "270°" }],
    options: { integrator: "midpointRK2", outputUnits: { distance: "yd", drop: "in", angle: "moa" } },
});
const drop: DistanceString = trajectory[1].drop;
const stability: number | undefined = trajectory[1].gyroscopicStability;
const inches: number = measurementValue(drop, "in");
const converted: MeasurementString = convertMeasurement(drop, "cm");

const pbr = pointBlankRange({ trajectory, vitalZoneSize: "8in", aim: "bottom" });
const nearZero: DistanceString | undefined = pbr.nearZero;
const g1 = convertBallisticCoefficient({ ballisticCoefficient: "0.223G7", targetTable: "G1", referenceMach: 2 });
const twist = recommendTwist({ ammunition, optimalStability: 2.2 });
const lead = movingTargetLead({
    targetSpeed: "5mph",
    movingDirection: "90°",
    timeOfFlight: trajectory[5].time,
    range: trajectory[5].distance,
});
const hits = hitProbability({ ammunition, rifle, shot, parameters: { targetSize: "10in", seed: 1 } });
const shotsFor90: number | undefined = hits.shotsFor90Percent;
const drg: DrgDragTable = readDrg("...");
const withDrg = calculateTrajectory({ ammunition: drg.ammunition, rifle, shot, dragTable: drg });

const entry: AmmunitionLibraryEntry = readAmmunition("<ammo-info-ex ... />");
const caliberName: string | undefined = entry.caliber;
const barrel: DistanceString | undefined = entry.barrelLength;
const customTable: string | undefined = entry.ammunition.customTableFileName;
const fromLibrary = calculateTrajectory({ ammunition: entry.ammunition, rifle, shot });
const bxml: string = writeAmmunition({ ...entry, barrelLength: "24in" });
const drgText: string = writeDrg(drg);
const calibers: AmmunitionCaliber[] = ammunitionCalibers();
const caliberType: AmmunitionCaliberType = calibers[0].typeOfAmmunition;
const group: DistanceString | undefined = calibers[0].caliberGroup;
const types: AmmunitionType[] = ammunitionTypes();
const abbreviation: string = types[0].abbreviation;

// @ts-expect-error — not a distance unit
const wrongUnit: RifleInput = { sight: { sightHeight: "1.5kg" }, zero: { distance: "100yd" } };
// @ts-expect-error — no number
const noNumber: DistanceString = "yd";
// @ts-expect-error — a velocity where a weight belongs
const wrongKind: AmmunitionInput = { weight: "2700ft/s", ballisticCoefficient: "0.2G7", muzzleVelocity: "2700ft/s" };
// @ts-expect-error — not a drag table
const wrongTable: BallisticCoefficientString = "0.3G9";
// @ts-expect-error — not a unit name
const wrongOutputUnit = calculateZero({ ammunition, rifle, options: { outputUnits: { angle: "degrees" } } });
// @ts-expect-error — not a twist direction
const wrongDirection: RifleInput = { ...rifle, rifling: { riflingStep: "10in", direction: "up" } };
// @ts-expect-error — the shot is required
const noShot = calculateTrajectory({ ammunition, rifle });
// @ts-expect-error — an entry needs its ammunition
const noAmmunition = writeAmmunition({ name: "x" });
// @ts-expect-error — the barrel length is a distance
const wrongBarrel = writeAmmunition({ ...entry, barrelLength: "24kg" });
// @ts-expect-error — not a caliber type
const wrongCaliberType: AmmunitionCaliberType = "artillery";

async function web(): Promise<string> {
    await init();
    return trajectoryOnWeb({ ammunition, rifle, shot })[0].velocity;
}

export {
    formFactor, elevation, stability, inches, converted, nearZero, g1, twist, lead, shotsFor90,
    withDrg, wrongUnit, noNumber, wrongKind, wrongTable, wrongOutputUnit, wrongDirection, noShot,
    caliberName, barrel, customTable, fromLibrary, bxml, drgText, caliberType, group, abbreviation,
    noAmmunition, wrongBarrel, wrongCaliberType, web,
};
