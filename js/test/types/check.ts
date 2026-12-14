// TypeScript check of the generated declarations: compiled with `tsc -p test/types` (no emit).
// The `@ts-expect-error` lines must fail to type-check, or tsc reports the directive as unused.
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
    writeAmmunition,
    writeDrg,
    writeReticle,
    type AmmunitionCaliber,
    type AmmunitionCaliberType,
    type AmmunitionLibraryEntry,
    type AmmunitionType,
    type AmmunitionInput,
    type AngleString,
    type AtmosphereInput,
    type BallisticCoefficientString,
    type BdcOverlay,
    type DistanceString,
    type DrawReticleSvgOptions,
    type DrgDragTable,
    type MeasurementString,
    type ReticleDefinition,
    type ReticleElement,
    type ReticleLineStyle,
    type ReticlePathElement,
    type RifleInput,
    type TextAnchor,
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

const milDot: ReticleDefinition = milDotReticle();
const fromFile: ReticleDefinition = readReticle("<reticle ... />");
const reticleXml: string = writeReticle(fromFile);
const bdcHeight: AngleString | undefined = milDot.bulletDropCompensator?.[0].position.y;
const dashed: ReticleLineStyle = "dashed";
const centered: TextAnchor = "center";
const custom: ReticleDefinition = {
    name: "custom",
    size: { x: "10mil", y: "10mil" },
    zero: { x: "5mil", y: "4mil" },
    elements: [
        { type: "line", start: { x: "-5mil", y: "0mil" }, end: { x: "5mil", y: "0mil" }, lineStyle: dashed },
        { type: "circle", center: { x: "0mil", y: "0mil" }, radius: "1moa", fill: true, color: "red" },
        { type: "rectangle", topLeft: { x: "-1mil", y: "1mil" }, size: { x: "2mil", y: "2mil" }, lineWidth: "0.1mil" },
        { type: "text", position: { x: "1mil", y: "-1mil" }, textHeight: "0.5mil", text: "1", anchor: centered },
        {
            type: "path",
            fill: true,
            elements: [
                { type: "moveTo", position: { x: "0mil", y: "0mil" } },
                { type: "lineTo", position: { x: "1mil", y: "0mil" } },
                { type: "arc", position: { x: "0mil", y: "0mil" }, radius: "1mil", clockwise: true, majorArc: false },
            ],
        },
    ],
};
const bdc: BdcOverlay = { trajectory, zero: "100yd", near: false, units: "yd", color: "black" };
const svgOptions: DrawReticleSvgOptions = {
    title: "Mil-Dot",
    width: "5in",
    height: "5in",
    viewBoxWidth: 10000,
    yToXRatio: 1,
    bdc,
    targets: [{ trajectory, size: "8in", distance: "500yd", color: "red" }],
};
const svg: string = drawReticleSvg(milDot, svgOptions);
const customSvg: string = drawReticleSvg(custom, { width: "100px", height: "100px" });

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
// @ts-expect-error — not an element type
const wrongElement: ReticleElement = { type: "triangle", center: { x: "0mil", y: "0mil" } };
// @ts-expect-error — an arc needs its radius
const noRadius: ReticlePathElement = { type: "arc", position: { x: "0mil", y: "0mil" }, clockwise: true, majorArc: false };
// @ts-expect-error — reticle coordinates are angles
const linearSize: ReticleDefinition = { name: "x", size: { x: "10in", y: "10in" }, elements: [] };
// @ts-expect-error — not a line style
const wrongStyle: ReticleLineStyle = "wavy";
// @ts-expect-error — the label unit is a distance unit
const wrongBdcUnits: BdcOverlay = { trajectory, zero: "100yd", near: true, units: "moa" };
// @ts-expect-error — the width and the height of the image are required
const noSize = drawReticleSvg(milDot, { title: "x" });

async function web(): Promise<string> {
    await init();
    return trajectoryOnWeb({ ammunition, rifle, shot })[0].velocity;
}

export {
    formFactor, elevation, stability, inches, converted, nearZero, g1, twist, lead, shotsFor90,
    withDrg, wrongUnit, noNumber, wrongKind, wrongTable, wrongOutputUnit, wrongDirection, noShot,
    caliberName, barrel, customTable, fromLibrary, bxml, drgText, caliberType, group, abbreviation,
    noAmmunition, wrongBarrel, wrongCaliberType, web,
    reticleXml, bdcHeight, svg, customSvg, wrongElement, noRadius, linearSize, wrongStyle,
    wrongBdcUnits, noSize,
};
