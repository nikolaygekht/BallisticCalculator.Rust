/* tslint:disable */
/* eslint-disable */
/**
 * A ballistic coefficient: the result of `convertBallisticCoefficient`.
 */
export interface BallisticCoefficientResult {
    /**
     * The text form, e.g. `"0.65G1"`.
     */
    ballisticCoefficient: BallisticCoefficientString;
    /**
     * The coefficient.
     */
    value: number;
    /**
     * The drag table.
     */
    table: DragTableName;
}

/**
 * A bullet drop compensator point: a mark labelled with the distance at which the trajectory
 * crosses it (see `drawReticleSvg`).
 */
export interface ReticleBulletDropCompensatorPoint {
    /**
     * The position of the mark.
     */
    position: ReticlePosition;
    /**
     * The horizontal offset of the label from the mark (positive = to the right).
     */
    textOffset: AngleString;
    /**
     * The height of the label.
     */
    textHeight: AngleString;
}

/**
 * A circle.
 */
export interface ReticleCircle {
    /**
     * The center.
     */
    center: ReticlePosition;
    /**
     * The radius.
     */
    radius: AngleString;
    /**
     * Whether the circle is filled; omitted = not filled.
     */
    fill?: boolean;
    /**
     * The line width; omitted = the thinnest line.
     */
    lineWidth?: AngleString;
    /**
     * The line and fill color; omitted = black.
     */
    color?: string;
    /**
     * The stroke style; omitted = solid.
     */
    lineStyle?: ReticleLineStyle;
}

/**
 * A custom (`GC`) drag table: at least two points in strictly ascending Mach order. The
 * result of `readDrg` / `radarDragTable` can be passed as is (its `points` are used).
 */
export interface DragTableInput {
    /**
     * The points of the curve.
     */
    points: DragTablePoint[];
}

/**
 * A custom drag table with the projectile it was measured for: the result of `readDrg` and
 * `radarDragTable` (engine `DrgDragTable`). Pass `ammunition` as the shot's ammunition (its
 * ballistic coefficient is the form factor `F1GC`) and the object itself as `dragTable`.
 */
export interface DrgDragTable {
    /**
     * The name of the projectile.
     */
    name: string;
    /**
     * Where the data comes from.
     */
    source?: string;
    /**
     * The projectile; its muzzle velocity is a placeholder (500 m/s) for a `.drg` file.
     */
    ammunition: AmmunitionInput;
    /**
     * The drag curve.
     */
    points: DragTablePoint[];
}

/**
 * A custom turret scale (engine `TurretScale`): labeled marks with their angles, used together
 * with the regular clicks. Adjustments are relative to the zeroing setting, the mark
 * `zeroMark`.
 */
export interface TurretScale {
    /**
     * The name of the scale.
     */
    name?: string;
    /**
     * The name of the mark the turret is set to when the weapon is zeroed; omitted = the
     * angles of the marks are the adjustments as they are.
     */
    zeroMark?: string;
    /**
     * The marks (may be omitted in an input; always present in a result).
     */
    marks?: TurretMark[];
}

/**
 * A downrange velocity measurement (Doppler radar output).
 */
export interface RadarReading {
    /**
     * The distance from the muzzle.
     */
    distance: DistanceString;
    /**
     * The velocity measured there.
     */
    velocity: VelocityString;
}

/**
 * A figure made of lines and arcs.
 */
export interface ReticlePath {
    /**
     * Whether the path is closed and filled; omitted = not filled.
     */
    fill?: boolean;
    /**
     * The line width; omitted = the thinnest line.
     */
    lineWidth?: AngleString;
    /**
     * The line and fill color; omitted = black.
     */
    color?: string;
    /**
     * The stroke style; omitted = solid.
     */
    lineStyle?: ReticleLineStyle;
    /**
     * The steps, in drawing order (may be omitted in an input).
     */
    elements?: ReticlePathElement[];
}

/**
 * A mark of a custom turret scale (engine `TurretMark`): the label printed on the turret and
 * its adjustment angle.
 */
export interface TurretMark {
    /**
     * The label as printed on the turret, e.g. `"3"`.
     */
    name: string;
    /**
     * The adjustment angle, measured from the same origin for all the marks of a scale.
     */
    angle: AngleString;
}

/**
 * A point (or a size) of a reticle in angles (engine `ReticlePosition`): `x` grows to the
 * right of the zero point, `y` upwards.
 */
export interface ReticlePosition {
    /**
     * The horizontal coordinate.
     */
    x: AngleString;
    /**
     * The vertical coordinate.
     */
    y: AngleString;
}

/**
 * A point of a drag curve: the drag coefficient at a Mach number (engine `DragTablePoint`).
 */
export interface DragTablePoint {
    /**
     * The Mach number.
     */
    mach: number;
    /**
     * The drag coefficient.
     */
    dragCoefficient: number;
}

/**
 * A recommended range of barrel twists (as steps: a slower twist is a longer step), the result
 * of `recommendTwist`: `minimumTwist >= optimalTwist >= maximumTwist`.
 */
export interface TwistRecommendation {
    /**
     * The slowest twist (longest step) that still reaches `minimumStability`.
     */
    minimumTwist: DistanceString;
    /**
     * The twist that reaches `optimalStability`: the recommended choice.
     */
    optimalTwist: DistanceString;
    /**
     * The fastest twist (shortest step), at `maximumStability`.
     */
    maximumTwist: DistanceString;
    /**
     * The stability targeted by `minimumTwist`.
     */
    minimumStability: number;
    /**
     * The stability targeted by `optimalTwist`.
     */
    optimalStability: number;
    /**
     * The stability targeted by `maximumTwist`.
     */
    maximumStability: number;
}

/**
 * A rectangle.
 */
export interface ReticleRectangle {
    /**
     * The top-left corner.
     */
    topLeft: ReticlePosition;
    /**
     * The width (`x`) and the height (`y`).
     */
    size: ReticlePosition;
    /**
     * Whether the rectangle is filled; omitted = not filled.
     */
    fill?: boolean;
    /**
     * The line width; omitted = the thinnest line.
     */
    lineWidth?: AngleString;
    /**
     * The line and fill color; omitted = black.
     */
    color?: string;
    /**
     * The stroke style; omitted = solid.
     */
    lineStyle?: ReticleLineStyle;
}

/**
 * A reticle (engine `ReticleDefinition`): elements in angles relative to the zero point, `x`
 * to the right, `y` upwards; optionally the scope's data (the setup it is zeroed for, its
 * click values, custom turret scales), all of them omitted when not set.
 */
export interface ReticleDefinition {
    /**
     * The name.
     */
    name: string;
    /**
     * The size: the width (`x`) and the height (`y`) of the field the reticle covers.
     */
    size: ReticlePosition;
    /**
     * The zero point, measured from the top-left corner (`x` to the right, `y` downwards);
     * omitted = the center.
     */
    zero?: ReticlePosition;
    /**
     * The description.
     */
    description?: string;
    /**
     * The sight height the reticle is zeroed with (informational, as the zero distance, the
     * ammunition and the rifling: the setup the reticle, e.g. its BDC, is made for).
     */
    sightHeight?: DistanceString;
    /**
     * The distance the reticle is zeroed at.
     */
    zeroDistance?: DistanceString;
    /**
     * The vertical offset of the zero impact from the aim point (+ up).
     */
    verticalOffset?: DistanceString;
    /**
     * The ammunition the reticle is zeroed with.
     */
    ammunition?: AmmunitionInput;
    /**
     * The rifling of the barrel the reticle is zeroed with.
     */
    rifling?: RiflingInput;
    /**
     * The vertical click value of the scope's turret; used instead of the sight's while the
     * reticle is selected, and the click value of `verticalScale`.
     */
    verticalClick?: AngleString;
    /**
     * The horizontal click value of the scope's turret.
     */
    horizontalClick?: AngleString;
    /**
     * The custom scale of the vertical turret.
     */
    verticalScale?: TurretScale;
    /**
     * The custom scale of the horizontal turret.
     */
    horizontalScale?: TurretScale;
    /**
     * The elements, in drawing order (may be omitted in an input, as in the engine's JSON).
     */
    elements?: ReticleElement[];
    /**
     * The bullet drop compensator points (may be omitted in an input; always present in a
     * result).
     */
    bulletDropCompensator?: ReticleBulletDropCompensatorPoint[];
}

/**
 * A simulated impact relative to the target center (+ left, + up).
 */
export interface ShotImpact {
    /**
     * The horizontal miss (+ left), in `outputUnits.windage` or meters.
     */
    horizontal: DistanceString;
    /**
     * The vertical miss (+ up), in `outputUnits.drop` or meters.
     */
    vertical: DistanceString;
}

/**
 * A step of a path.
 */
export type ReticlePathElement = { type: "moveTo"; position: ReticlePosition } | { type: "lineTo"; position: ReticlePosition } | { type: "arc"; position: ReticlePosition; radius: AngleString; clockwise: boolean; majorArc: boolean };

/**
 * A straight line.
 */
export interface ReticleLine {
    /**
     * The start.
     */
    start: ReticlePosition;
    /**
     * The end.
     */
    end: ReticlePosition;
    /**
     * The line width; omitted = the thinnest line.
     */
    lineWidth?: AngleString;
    /**
     * The color (an SVG/HTML color); omitted = black.
     */
    color?: string;
    /**
     * The stroke style; omitted = solid.
     */
    lineStyle?: ReticleLineStyle;
}

/**
 * A target of `drawReticleSvg`: a square drawn where the trajectory hits at `distance`.
 */
export interface TargetOverlay {
    /**
     * The trajectory from `calculateTrajectory`; it must extend past `distance`.
     */
    trajectory: Pick<TrajectoryPoint, "distance" | "dropAdjustment" | "windageAdjustment">[];
    /**
     * The size of a side of the target.
     */
    size: DistanceString;
    /**
     * The distance to the target.
     */
    distance: DistanceString;
    /**
     * The color of the target; default `"red"`.
     */
    color?: string;
    /**
     * The width of the target's outline; default 1/500 of the reticle's width (the C# library
     * uses one canvas unit, too thin to see).
     */
    lineWidth?: AngleString;
}

/**
 * A text label.
 */
export interface ReticleText {
    /**
     * The position: where `anchor` says horizontally, the bottom of the text vertically.
     */
    position: ReticlePosition;
    /**
     * The height of the text.
     */
    textHeight: AngleString;
    /**
     * The text.
     */
    text: string;
    /**
     * The anchor; omitted = left.
     */
    anchor?: TextAnchor;
    /**
     * The color; omitted = black.
     */
    color?: string;
}

/**
 * A wind (engine `Wind`). Direction: 0° blows toward the target (tailwind), 90° from the
 * right, 180° toward the shooter, 270° from the left.
 */
export interface WindInput {
    /**
     * The wind speed, e.g. `"10mph"`.
     */
    velocity: VelocityString;
    /**
     * The direction the wind blows from, e.g. `"90°"` (see the type documentation).
     */
    direction: AngleString;
    /**
     * The range up to which this wind applies; omitted for the rest of the trajectory. Several
     * winds apply one after another and must be sorted by this range.
     */
    maximumRange?: DistanceString;
}

/**
 * An ammunition (bullet) type, e.g. `FMJ` — "Full Metal Jacket" (engine
 * `dictionary::AmmunitionType`).
 */
export interface AmmunitionType {
    /**
     * The short name (the value for `AmmunitionLibraryEntry.ammunitionType`).
     */
    abbreviation: string;
    /**
     * The full name.
     */
    name: string;
}

/**
 * An ammunition caliber (engine `dictionary::AmmunitionCaliber`).
 */
export interface AmmunitionCaliber {
    /**
     * The type of ammunition.
     */
    typeOfAmmunition: AmmunitionCaliberType;
    /**
     * The caliber group, e.g. `"7mm"` for all cartridges between 7 and 8 mm.
     */
    caliberGroup?: DistanceString;
    /**
     * The bullet diameter.
     */
    bulletDiameter: DistanceString;
    /**
     * The name of the caliber (the value for `AmmunitionLibraryEntry.caliber`).
     */
    name: string;
    /**
     * The alternative names of the caliber.
     */
    alternativeNames: string[];
}

/**
 * An element of a reticle, tagged by `type`.
 */
export type ReticleElement = ({ type: "line" } & ReticleLine) | ({ type: "circle" } & ReticleCircle) | ({ type: "rectangle" } & ReticleRectangle) | ({ type: "text" } & ReticleText) | ({ type: "path" } & ReticlePath);

/**
 * An entry of an ammunition library: the ammunition with its descriptive data (engine
 * `AmmunitionLibraryEntry`). `ammunition` can be passed to the calculation as is.
 */
export interface AmmunitionLibraryEntry {
    /**
     * The name of the projectile, e.g. `"168 gr BTHP"`.
     */
    name: string;
    /**
     * Where the data comes from.
     */
    source?: string;
    /**
     * The caliber, e.g. `".308 Winchester"` (a name of `ammunitionCalibers()`, by convention).
     */
    caliber?: string;
    /**
     * The bullet type, e.g. `"BTHP"` (an abbreviation of `ammunitionTypes()`, by convention).
     */
    ammunitionType?: string;
    /**
     * The length of the barrel the muzzle velocity was measured with.
     */
    barrelLength?: DistanceString;
    /**
     * The projectile.
     */
    ammunition: AmmunitionInput;
}

/**
 * How an estimation error of `hitProbability` is given (engine `HitProbabilityErrorMode`).
 */
export type HitProbabilityErrorMode = "percent" | "absolute";

/**
 * How the rifle is zeroed (engine `ZeroingParameters`).
 */
export interface ZeroingInput {
    /**
     * The zero distance, e.g. `"100yd"`.
     */
    distance: DistanceString;
    /**
     * The ammunition the rifle was zeroed with, when it differs from the shot's.
     */
    ammunition?: AmmunitionInput;
    /**
     * The atmosphere the rifle was zeroed in, when it differs from the shot's.
     */
    atmosphere?: AtmosphereInput;
    /**
     * The vertical offset of the zero impact from the aim point (+ up).
     */
    verticalOffset?: DistanceString;
    /**
     * The horizontal offset of the zero impact from the aim point (+ left, − right).
     */
    horizontalOffset?: DistanceString;
}

/**
 * One row of a calculated trajectory (engine `TrajectoryPoint`). The measurements are in
 * `options.outputUnits`, or else in the engine's units (meters, the muzzle velocity's unit,
 * joules, radians, pounds, seconds).
 */
export interface TrajectoryPoint {
    /**
     * The time of flight (truncated to whole 100 ns ticks, like a .NET `TimeSpan`).
     */
    time: TimeString;
    /**
     * The distance along the line of sight.
     */
    distance: DistanceString;
    /**
     * The horizontal distance.
     */
    distanceFlat: DistanceString;
    /**
     * The velocity.
     */
    velocity: VelocityString;
    /**
     * The velocity as a Mach number.
     */
    mach: number;
    /**
     * The drop relative to the line of sight (−sight height at the muzzle).
     */
    drop: DistanceString;
    /**
     * The drop relative to the muzzle (vertical).
     */
    dropFlat: DistanceString;
    /**
     * The windage (left +, right −), including spin drift and Coriolis when they apply.
     */
    windage: DistanceString;
    /**
     * The kinetic energy.
     */
    energy: EnergyString;
    /**
     * The height of the line of sight above the muzzle.
     */
    lineOfSightElevation: DistanceString;
    /**
     * The height of the bore line (the trajectory without gravity) relative to the sight.
     */
    lineOfDepartureElevation: DistanceString;
    /**
     * The angular drop correction: `atan(drop / distance)`.
     */
    dropAdjustment: AngleString;
    /**
     * The angular windage correction: `atan(windage / distance)`.
     */
    windageAdjustment: AngleString;
    /**
     * The optimal game weight.
     */
    optimalGameWeight: WeightString;
    /**
     * The Miller gyroscopic stability at this point; absent without the rifling and the bullet
     * dimensions.
     */
    gyroscopicStability?: number;
}

/**
 * The aiming point within the vital zone.
 */
export type PointBlankAim = "center" | "bottom";

/**
 * The atmosphere (engine `Atmosphere`). Omitted: the engine default — sea level,
 * 29.95 inHg, 15 °C, 78 % humidity.
 */
export interface AtmosphereInput {
    /**
     * The altitude above sea level, e.g. `"0ft"`.
     */
    altitude: DistanceString;
    /**
     * The pressure, e.g. `"29.92inHg"`: the station pressure (measured at `altitude`), or the
     * pressure reduced to sea level when `pressureAtSeaLevel` is `true`.
     */
    pressure: PressureString;
    /**
     * The temperature, e.g. `"59°F"`.
     */
    temperature: TemperatureString;
    /**
     * The relative humidity as a fraction **0…1** (not percent).
     */
    humidity: number;
    /**
     * `true`: `pressure` is reduced to sea level (as weather reports give it); default
     * `false` (station pressure).
     */
    pressureAtSeaLevel?: boolean;
}

/**
 * The bullet drop compensator labels of `drawReticleSvg`.
 */
export interface BdcOverlay {
    /**
     * The trajectory from `calculateTrajectory` (as returned; any output units), calculated
     * with the zero of the sight, with a step of 25 yd or less.
     */
    trajectory: Pick<TrajectoryPoint, "distance" | "dropAdjustment" | "windageAdjustment">[];
    /**
     * The zero distance of the sight.
     */
    zero: DistanceString;
    /**
     * `true`: label the crossings before the zero (a near BDC); `false`: at and past it (a far
     * BDC).
     */
    near: boolean;
    /**
     * The unit of the label distances, e.g. `"yd"`.
     */
    units: DistanceUnitName;
    /**
     * The color of the labels; default `"black"`.
     */
    color?: string;
}

/**
 * The calculator settings and the units of the results.
 */
export interface CalculatorOptions {
    /**
     * The integration scheme; default `"midpointRK2"`.
     */
    integrator?: Integrator;
    /**
     * The largest integration step; default `"1m"`.
     */
    maximumCalculationStepSize?: DistanceString;
    /**
     * The units of the results; omitted: the engine's units.
     */
    outputUnits?: OutputUnits;
}

/**
 * The direction of the rifling twist.
 */
export type TwistDirection = "left" | "right";

/**
 * The input of `barrelTwistStability`.
 */
export interface BarrelTwistStabilityInput {
    /**
     * The projectile; the bullet diameter and length are required.
     */
    ammunition: AmmunitionInput;
    /**
     * The twist as a step (distance per turn), e.g. `"8in"`.
     */
    riflingStep: DistanceString;
    /**
     * The atmosphere of the temperature/pressure correction; omitted: none (ICAO standard).
     */
    atmosphere?: AtmosphereInput;
}

/**
 * The input of `calculateTrajectory`.
 */
export interface TrajectoryInput {
    /**
     * The ammunition.
     */
    ammunition: AmmunitionInput;
    /**
     * The rifle.
     */
    rifle: RifleInput;
    /**
     * The atmosphere; omitted: the engine default.
     */
    atmosphere?: AtmosphereInput;
    /**
     * The shot: the output rows and the barrel adjustments (spread the `calculateZero` result
     * into it).
     */
    shot: ShotInput;
    /**
     * The winds, sorted by `maximumRange`; omitted: no wind.
     */
    wind?: WindInput[];
    /**
     * The custom drag table; required for a `GC` ballistic coefficient.
     */
    dragTable?: DragTableInput;
    /**
     * The calculator settings and the units of the result.
     */
    options?: CalculatorOptions;
}

/**
 * The input of `calculateZero`.
 */
export interface ZeroInput {
    /**
     * The ammunition of the shot (`rifle.zero.ammunition` overrides it for the zero).
     */
    ammunition: AmmunitionInput;
    /**
     * The rifle; it is zeroed at `rifle.zero.distance`.
     */
    rifle: RifleInput;
    /**
     * The atmosphere (`rifle.zero.atmosphere` overrides it); omitted: the engine default.
     */
    atmosphere?: AtmosphereInput;
    /**
     * The shot geometry (shot angle, azimuth, latitude) the zero is calculated for.
     */
    shot?: ZeroShotInput;
    /**
     * The winds during the zeroing; omitted: no wind.
     */
    wind?: WindInput[];
    /**
     * The custom drag table; required for a `GC` ballistic coefficient.
     */
    dragTable?: DragTableInput;
    /**
     * The accuracy of the zero at the zero distance; default 0.1 mm.
     */
    accuracy?: DistanceString;
    /**
     * The calculator settings; `outputUnits.angle` sets the unit of the result.
     */
    options?: CalculatorOptions;
}

/**
 * The input of `convertBallisticCoefficient`: give exactly one of `referenceVelocity` and
 * `referenceMach`.
 */
export interface ConvertBallisticCoefficientInput {
    /**
     * The coefficient to convert, e.g. `"0.325G7"` (a coefficient, not a form factor, of a
     * standard table).
     */
    ballisticCoefficient: BallisticCoefficientString;
    /**
     * The standard table to convert to, e.g. `"G1"`.
     */
    targetTable: DragTableName;
    /**
     * The velocity the conversion is exact at (the drag curves differ in shape); its Mach
     * number is taken in `atmosphere`. A supersonic velocity of the intended range band works
     * best.
     */
    referenceVelocity?: VelocityString;
    /**
     * The Mach number the conversion is exact at, instead of `referenceVelocity`.
     */
    referenceMach?: number;
    /**
     * The atmosphere of `referenceVelocity`; omitted: the engine default.
     */
    atmosphere?: AtmosphereInput;
}

/**
 * The input of `hitProbability`: a calculation (the target is at `shot.maximumDistance`) and
 * the error budget.
 */
export interface HitProbabilityInput {
    /**
     * The ammunition.
     */
    ammunition: AmmunitionInput;
    /**
     * The rifle.
     */
    rifle: RifleInput;
    /**
     * The atmosphere; omitted: the engine default.
     */
    atmosphere?: AtmosphereInput;
    /**
     * The shot, zeroed; the target is at `maximumDistance`.
     */
    shot: ShotInput;
    /**
     * The true winds (the shooter estimates them with the wind error of the parameters).
     */
    wind?: WindInput[];
    /**
     * The custom drag table; required for a `GC` ballistic coefficient.
     */
    dragTable?: DragTableInput;
    /**
     * The calculator settings; `outputUnits.windage` / `outputUnits.drop` set the units of
     * the impacts.
     */
    options?: CalculatorOptions;
    /**
     * The shooter's error budget.
     */
    parameters: HitProbabilityParameters;
}

/**
 * The input of `movingTargetLead`. With a trajectory point: `timeOfFlight: point.time,
 * range: point.distance`.
 */
export interface MovingTargetLeadInput {
    /**
     * The target speed, e.g. `"5mph"`.
     */
    targetSpeed: VelocityString;
    /**
     * The direction of the target motion, like a wind direction: 0° along the line of sight
     * (no lead), 90° a full crossing from the right, 270° from the left.
     */
    movingDirection: AngleString;
    /**
     * The time of flight to the target.
     */
    timeOfFlight: TimeString;
    /**
     * The range to the target (for the angular lead).
     */
    range: DistanceString;
}

/**
 * The input of `pointBlankRange`.
 */
export interface PointBlankRangeInput {
    /**
     * The trajectory from `calculateTrajectory`, calculated with the intended zero, at the
     * resolution needed, and extending past the corridor.
     */
    trajectory: Pick<TrajectoryPoint, "distance" | "drop">[];
    /**
     * The vital zone size (the full target height), e.g. `"8in"`.
     */
    vitalZoneSize: DistanceString;
    /**
     * The aim; default `"center"`.
     */
    aim?: PointBlankAim;
}

/**
 * The input of `radarDragTable`.
 */
export interface RadarDragTableInput {
    /**
     * At least three readings, the velocity strictly decreasing with the distance (flat fire,
     * still air).
     */
    readings: RadarReading[];
    /**
     * The bullet weight.
     */
    bulletWeight: WeightString;
    /**
     * The bullet diameter.
     */
    bulletDiameter: DistanceString;
    /**
     * The atmosphere the data was measured in; omitted: the engine default.
     */
    atmosphere?: AtmosphereInput;
    /**
     * The name of the projectile; default `"radar"`.
     */
    name?: string;
    /**
     * The bullet length (not used by the drag curve; needed for spin drift and the
     * aerodynamic jump).
     */
    bulletLength?: DistanceString;
    /**
     * The origin of the data; default `"radar data"`.
     */
    source?: string;
}

/**
 * The input of `recommendTwist`.
 */
export interface RecommendTwistInput {
    /**
     * The projectile; the bullet diameter and length are required.
     */
    ammunition: AmmunitionInput;
    /**
     * The atmosphere of the temperature/pressure correction; omitted: none (ICAO standard).
     */
    atmosphere?: AtmosphereInput;
    /**
     * The stability of the slowest twist; default 1.5.
     */
    minimumStability?: number;
    /**
     * The stability of the recommended twist; default 2.0.
     */
    optimalStability?: number;
    /**
     * The stability of the fastest twist; default 3.0.
     */
    maximumStability?: number;
}

/**
 * The input of `recommendedTwist`.
 */
export interface RecommendedTwistInput {
    /**
     * The projectile; the bullet diameter and length are required.
     */
    ammunition: AmmunitionInput;
    /**
     * The gyroscopic stability factor to reach (> 0).
     */
    targetStability: number;
    /**
     * The atmosphere of the temperature/pressure correction; omitted: none (ICAO standard).
     */
    atmosphere?: AtmosphereInput;
}

/**
 * The input of `turretAdjustment`: a setting of a custom turret (a mark plus clicks).
 */
export interface TurretAdjustmentInput {
    /**
     * The scale (e.g. a reticle's `verticalScale`).
     */
    scale: TurretScale;
    /**
     * The name of the mark the turret is set to.
     */
    mark: string;
    /**
     * The clicks added to the mark (negative: taken off); default 0.
     */
    clicks?: number;
    /**
     * The value of one click (e.g. the reticle's `verticalClick`, else the sight's); needed
     * when `clicks` is not 0.
     */
    clickValue?: AngleString;
}

/**
 * The input of `turretSetting`: an adjustment to dial on a custom turret.
 */
export interface TurretSettingInput {
    /**
     * The scale (e.g. a reticle's `verticalScale`).
     */
    scale: TurretScale;
    /**
     * The adjustment relative to the zeroing setting, e.g. a trajectory row's
     * `dropAdjustment` with the sign inverted.
     */
    adjustment: AngleString;
    /**
     * The value of one click; omitted: only the nearest mark is chosen.
     */
    clickValue?: AngleString;
}

/**
 * The numerical integration scheme.
 */
export type Integrator = "euler" | "midpointRK2";

/**
 * The options of `drawReticleSvg`.
 */
export interface DrawReticleSvgOptions {
    /**
     * The `<title>` of the document; omitted or empty = none.
     */
    title?: string;
    /**
     * The width of the image in CSS units, e.g. `"5in"`, `"400px"`, `"100%"`.
     */
    width: string;
    /**
     * The height of the image in CSS units.
     */
    height: string;
    /**
     * The width of the view box (the drawing coordinates); a positive integer, default 10000.
     */
    viewBoxWidth?: number;
    /**
     * The height of the view box relative to its width; default 1 (the reticle is stretched
     * to the view box).
     */
    yToXRatio?: number;
    /**
     * Bullet drop compensator labels, drawn after the reticle.
     */
    bdc?: BdcOverlay;
    /**
     * Targets, drawn last, in order.
     */
    targets?: TargetOverlay[];
}

/**
 * The parameters of a shot (engine `ShotParameters`). The barrel elevation at launch is
 * `zeroDropAdjustment + shotDropAdjustment + shotAngle`.
 */
export interface ShotInput {
    /**
     * The distance between the output rows, e.g. `"100yd"`.
     */
    step: DistanceString;
    /**
     * The distance of the last output row, e.g. `"1000yd"`.
     */
    maximumDistance: DistanceString;
    /**
     * The vertical barrel elevation of the zero, from `calculateZero` (spread its result into
     * the shot: `{ ...zero, step, maximumDistance }`). **Omitted: 0** — the trajectory is
     * then not zeroed.
     */
    zeroDropAdjustment?: AngleString;
    /**
     * The horizontal adjustment of the zero (+ left), from `calculateZero`.
     */
    zeroWindageAdjustment?: AngleString;
    /**
     * Extra elevation dialed for this shot (+ up).
     */
    shotDropAdjustment?: AngleString;
    /**
     * Extra windage dialed for this shot (+ left).
     */
    shotWindageAdjustment?: AngleString;
    /**
     * The cant of the rifle.
     */
    cantAngle?: AngleString;
    /**
     * The incline of the line of sight (+ up, − down).
     */
    shotAngle?: AngleString;
    /**
     * The compass bearing of the barrel (0° = north, clockwise); orients the Coriolis terms.
     */
    barrelAzimuth?: AngleString;
    /**
     * The geographic latitude (north +, south −); omitted: no Earth rotation effects.
     */
    latitude?: AngleString;
}

/**
 * The point-blank range (danger space) of a trajectory, the result of `pointBlankRange`; all
 * in meters.
 */
export interface PointBlankRangeResult {
    /**
     * The near edge of the corridor.
     */
    minimumRange: DistanceString;
    /**
     * The far edge of the corridor: the maximum point-blank range.
     */
    maximumRange: DistanceString;
    /**
     * The length of the corridor.
     */
    dangerSpace: DistanceString;
    /**
     * The highest point of the path above the line of sight.
     */
    maximumOrdinate: DistanceString;
    /**
     * The range of the maximum ordinate.
     */
    maximumOrdinateRange: DistanceString;
    /**
     * The range where the rising path crosses the line of sight; absent when it never does.
     */
    nearZero?: DistanceString;
    /**
     * The range where the falling path crosses the line of sight; absent when it never does.
     */
    farZero?: DistanceString;
}

/**
 * The projectile (engine `Ammunition`). Also the form `readDrg` and `radarDragTable` return
 * it in, so their result can be passed back as is.
 */
export interface AmmunitionInput {
    /**
     * The bullet weight, e.g. `"168gr"`.
     */
    weight: WeightString;
    /**
     * The ballistic coefficient: a coefficient and the drag table, e.g. `"0.325G7"`, or a
     * form factor (prefix `F`), e.g. `"F1GC"` (a form factor needs `bulletDiameter`). `GC`
     * (custom) needs a `dragTable` in the calculation.
     */
    ballisticCoefficient: BallisticCoefficientString;
    /**
     * The muzzle velocity, e.g. `"2600ft/s"`. The trajectory velocities come out in its unit
     * (unless `outputUnits.velocity` says otherwise).
     */
    muzzleVelocity: VelocityString;
    /**
     * The bullet diameter; with `bulletLength` and the rifle's `rifling` it enables spin
     * drift, the gyroscopic stability and the aerodynamic jump.
     */
    bulletDiameter?: DistanceString;
    /**
     * The bullet length (see `bulletDiameter`).
     */
    bulletLength?: DistanceString;
    /**
     * The file name of the custom drag table the ammunition is used with, as ammunition files
     * store it (`readAmmunition` / `writeAmmunition`). The calculation ignores it: pass the
     * table itself as `dragTable`.
     */
    customTableFileName?: string;
}

/**
 * The result of `barrelTwistStability`.
 */
export interface BarrelTwistStabilityResult {
    /**
     * The Miller gyroscopic stability factor.
     */
    stability: number;
}

/**
 * The result of `calculateZero` (engine `ZeroCalculatedParameters`). Its properties have the
 * names of the `ShotInput` ones, so it can be spread into a shot:
 * `{ ...zero, step: "100yd", maximumDistance: "1000yd" }`.
 */
export interface ZeroResult {
    /**
     * The vertical barrel elevation (in `outputUnits.angle`, or radians).
     */
    zeroDropAdjustment: AngleString;
    /**
     * The horizontal barrel adjustment (+ left); absent when there is nothing to correct.
     */
    zeroWindageAdjustment?: AngleString;
}

/**
 * The result of `hitProbability`. The `shotsFor…` counts are the minimum numbers of shots to
 * hit at least once with that probability; absent when a hit is impossible.
 */
export interface HitProbabilityResult {
    /**
     * The simulated impacts.
     */
    shots: ShotImpact[];
    /**
     * The single-shot hit probability, 0…1.
     */
    hitProbability: number;
    /**
     * Shots for a 50 % chance of a hit.
     */
    shotsFor50Percent?: number;
    /**
     * Shots for a 75 % chance of a hit.
     */
    shotsFor75Percent?: number;
    /**
     * Shots for a 90 % chance of a hit.
     */
    shotsFor90Percent?: number;
    /**
     * Shots for a 95 % chance of a hit.
     */
    shotsFor95Percent?: number;
    /**
     * Shots for a 98 % chance of a hit.
     */
    shotsFor98Percent?: number;
}

/**
 * The result of `movingTargetLead`; the signs follow the windage (+ left, − right).
 */
export interface MovingTargetLeadResult {
    /**
     * The linear lead, in meters.
     */
    lead: DistanceString;
    /**
     * The angular lead (the hold-off), in radians.
     */
    leadAngle: AngleString;
}

/**
 * The result of `recommendedTwist`.
 */
export interface RecommendedTwistResult {
    /**
     * The twist as a step (distance per turn), in inches.
     */
    riflingStep: DistanceString;
}

/**
 * The result of `turretAdjustment`.
 */
export interface TurretAdjustmentResult {
    /**
     * The adjustment relative to the zeroing setting, in the unit of the mark's angle.
     */
    adjustment: AngleString;
}

/**
 * The result of `turretSetting` (engine `TurretSetting`).
 */
export interface TurretSetting {
    /**
     * The mark to set the turret to.
     */
    mark: TurretMark;
    /**
     * The clicks to add to the mark (negative: take off); 0 without a click value.
     */
    clicks: number;
    /**
     * The adjustment the setting gives, in the unit of the requested adjustment.
     */
    adjustment: AngleString;
    /**
     * The part of the requested adjustment the setting cannot give (requested − actual).
     */
    remainder: AngleString;
}

/**
 * The rifle (engine `Rifle`).
 */
export interface RifleInput {
    /**
     * The sight.
     */
    sight: SightInput;
    /**
     * The zeroing.
     */
    zero: ZeroingInput;
    /**
     * The rifling; needed (with the bullet diameter and length) for spin drift, the
     * gyroscopic stability and the aerodynamic jump.
     */
    rifling?: RiflingInput;
}

/**
 * The rifling of the barrel (engine `Rifling`).
 */
export interface RiflingInput {
    /**
     * The distance per one full turn, e.g. `"10in"` for 1:10″.
     */
    riflingStep: DistanceString;
    /**
     * The twist direction.
     */
    direction: TwistDirection;
}

/**
 * The shooter's error budget of `hitProbability` (engine `HitProbabilityParameters`).
 *
 * Each estimation error (muzzle velocity, distance, wind) is a percent or an absolute value:
 * its `…Mode` (default `"percent"`) selects which, the value of the other mode is ignored.
 */
export interface HitProbabilityParameters {
    /**
     * The target size: the diameter of a circular vital zone, e.g. `"10in"`.
     */
    targetSize: DistanceString;
    /**
     * Which muzzle velocity deviation is used: `"percent"` (default,
     * `muzzleVelocityDeviationPercent`) or `"absolute"` (`muzzleVelocityDeviation`).
     */
    muzzleVelocityDeviationMode?: HitProbabilityErrorMode;
    /**
     * The muzzle velocity standard deviation, in percent of the muzzle velocity; default 0.
     */
    muzzleVelocityDeviationPercent?: number;
    /**
     * The muzzle velocity standard deviation as a velocity, the SD of a chronograph string,
     * e.g. `"15ft/s"`; default 0.
     */
    muzzleVelocityDeviation?: VelocityString;
    /**
     * The shooter's group size, taken as the per-axis standard deviation of the aim (about
     * 4 MOA ordinary, 1 MOA precision); default 0.
     */
    groupSize?: AngleString;
    /**
     * Widens the horizontal aim scatter for the position (prone 2, kneeling 4, standing 5);
     * default 1 (supported).
     */
    horizontalPositionMultiplier?: number;
    /**
     * Widens the vertical aim scatter for the position (prone 2, kneeling 3, standing 4);
     * default 1 (supported).
     */
    verticalPositionMultiplier?: number;
    /**
     * Which distance estimation error is used: `"percent"` (default, `distanceErrorPercent`)
     * or `"absolute"` (`distanceError`).
     */
    distanceErrorMode?: HitProbabilityErrorMode;
    /**
     * The distance estimation error, one standard deviation in percent of the range;
     * default 0.
     */
    distanceErrorPercent?: number;
    /**
     * The distance estimation error, one standard deviation as a distance, e.g. `"25yd"`;
     * default 0.
     */
    distanceError?: DistanceString;
    /**
     * Which wind estimation error is used: `"percent"` (default, `windErrorPercent`) or
     * `"absolute"` (`windError`).
     */
    windErrorMode?: HitProbabilityErrorMode;
    /**
     * The wind estimation error, one standard deviation in percent of the wind's effect (no
     * error at all without wind); default 0.
     */
    windErrorPercent?: number;
    /**
     * The wind estimation error, one standard deviation as a crosswind speed, e.g. `"2mph"`,
     * applied as a full-value crosswind whatever the true wind is (it scatters the shots even
     * with no wind); default 0.
     */
    windError?: VelocityString;
    /**
     * The number of shots to simulate; default 1000.
     */
    shots?: number;
    /**
     * A seed (a non-negative safe integer) for a reproducible run; omitted: a random seed
     * from `Math.random()`.
     */
    seed?: number;
}

/**
 * The shot geometry used by `calculateZero`: of a shot only `shotAngle`, `barrelAzimuth` and
 * `latitude` affect the zero. Every property is optional, so a whole `ShotInput` can be passed;
 * the other properties are ignored.
 */
export interface ZeroShotInput {
    /**
     * Ignored by `calculateZero`.
     */
    step?: DistanceString;
    /**
     * Ignored by `calculateZero`.
     */
    maximumDistance?: DistanceString;
    /**
     * Ignored by `calculateZero`.
     */
    zeroDropAdjustment?: AngleString;
    /**
     * Ignored by `calculateZero`.
     */
    zeroWindageAdjustment?: AngleString;
    /**
     * Ignored by `calculateZero`.
     */
    shotDropAdjustment?: AngleString;
    /**
     * Ignored by `calculateZero`.
     */
    shotWindageAdjustment?: AngleString;
    /**
     * Ignored by `calculateZero`.
     */
    cantAngle?: AngleString;
    /**
     * The incline of the line of sight (+ up, − down).
     */
    shotAngle?: AngleString;
    /**
     * The compass bearing of the barrel (0° = north, clockwise).
     */
    barrelAzimuth?: AngleString;
    /**
     * The geographic latitude (north +, south −).
     */
    latitude?: AngleString;
}

/**
 * The sight (engine `Sight`).
 */
export interface SightInput {
    /**
     * The height of the line of sight above the bore axis, e.g. `"1.5in"`.
     */
    sightHeight: DistanceString;
    /**
     * The vertical click value, e.g. `"0.25moa"` (informational).
     */
    verticalClick?: AngleString;
    /**
     * The horizontal click value (informational).
     */
    horizontalClick?: AngleString;
}

/**
 * The stroke style of an element; omitted = `"solid"`.
 */
export type ReticleLineStyle = "solid" | "dashed" | "dotted";

/**
 * The type of an ammunition caliber.
 */
export type AmmunitionCaliberType = "pistol" | "rifle" | "shotgun" | "cannon";

/**
 * The units of the results; each omitted unit leaves the engine's unit (meters for
 * distances, the muzzle velocity's unit, joules, radians, pounds, seconds).
 */
export interface OutputUnits {
    /**
     * `distance`, `distanceFlat`; point-blank ranges.
     */
    distance?: DistanceUnitName;
    /**
     * `drop`, `dropFlat`, `lineOfSightElevation`, `lineOfDepartureElevation`; the vertical
     * impacts of `hitProbability`; the maximum ordinate of `pointBlankRange`.
     */
    drop?: DistanceUnitName;
    /**
     * `windage`; the horizontal impacts of `hitProbability`.
     */
    windage?: DistanceUnitName;
    /**
     * `velocity`.
     */
    velocity?: VelocityUnitName;
    /**
     * `energy`.
     */
    energy?: EnergyUnitName;
    /**
     * `dropAdjustment`, `windageAdjustment`; the zero adjustments of `calculateZero`.
     */
    angle?: AngleUnitName;
    /**
     * `optimalGameWeight`.
     */
    weight?: WeightUnitName;
    /**
     * `time`.
     */
    time?: TimeUnitName;
}

/**
 * Where the position of a text is relative to the text; omitted = `"left"`.
 */
export type TextAnchor = "left" | "right" | "center";

/** The name of a drag table: a standard one (`G1` … `RA4`) or `GC`, a custom table. */
export type DragTableName = "G1" | "G2" | "G5" | "G6" | "G7" | "G8" | "GI" | "GS" | "GC" | "RA4";
/**
 * A ballistic coefficient as text: a coefficient and the drag table (`"0.325G7"`), or a form
 * factor, prefixed with `F` (`"F1GC"`).
 */
export type BallisticCoefficientString = `${number}${DragTableName}` | `F${number}${DragTableName}`;
/** A measurement of any kind as text, e.g. `"100yd"`, `"2600ft/s"`, `"59°F"`. */
export type MeasurementString =
| AccelerationString | AngleString | AreaString | AreaDensityString | DensityString
| DistanceString | EnergyString | ForceString | GasConsumptionString | MomentumString
| PowerString | PressureString | RotationalSpeedString | SolidAngleString | TemperatureString
| TimeString | TorqueString | VelocityString | VolumeString | WeightString;
/** The name of a unit of any kind, e.g. `"m"`, `"ft/s"`, `"moa"`. */
export type UnitName =
| AccelerationUnitName | AngleUnitName | AreaUnitName | AreaDensityUnitName | DensityUnitName
| DistanceUnitName | EnergyUnitName | ForceUnitName | GasConsumptionUnitName
| MomentumUnitName | PowerUnitName | PressureUnitName | RotationalSpeedUnitName
| SolidAngleUnitName | TemperatureUnitName | TimeUnitName | TorqueUnitName | VelocityUnitName
| VolumeUnitName | WeightUnitName;


/** The name of a unit of `Acceleration` measurements (`AccelerationUnit` on the Rust side). */
export type AccelerationUnitName = "gal" | "cm/s²" | "ft/s²" | "ft/s2" | "m/s²" | "m/s2" | "g0" | "in/s²" | "in/s2";
/** A `Acceleration` measurement as text: a number followed by a unit name, e.g. `"100gal"`. */
export type AccelerationString = `${number}${AccelerationUnitName}`;

/** The name of a unit of `Angle` measurements (`AngularUnit` on the Rust side). */
export type AngleUnitName = "rad" | "°" | "deg" | "moa" | "arcmin" | "mil" | "mrad" | "ths" | "in/100yd" | "cm/100m" | "%" | "percent" | "turn" | "gon" | "ᵍ" | "arcsec" | "streck";
/** A `Angle` measurement as text: a number followed by a unit name, e.g. `"100rad"`. */
export type AngleString = `${number}${AngleUnitName}`;

/** The name of a unit of `Area` measurements (`AreaUnit` on the Rust side). */
export type AreaUnitName = "mm²" | "mm2" | "cm²" | "cm2" | "m²" | "m2" | "km²" | "km2" | "in²" | "in2" | "ft²" | "ft2" | "yd²" | "yd2" | "mi²" | "mi2" | "ac" | "ha" | "ar";
/** A `Area` measurement as text: a number followed by a unit name, e.g. `"100mm²"`. */
export type AreaString = `${number}${AreaUnitName}`;

/** The name of a unit of `AreaDensity` measurements (`AreaDensityUnit` on the Rust side). */
export type AreaDensityUnitName = "kg/m²" | "kg/m2" | "g/m²" | "g/m2" | "gsm" | "g/cm²" | "g/cm2" | "g/mm²" | "g/mm2" | "lb/in²" | "lb/in2" | "lb/ft²" | "lb/ft2" | "oz/yd²" | "oz/yd2";
/** A `AreaDensity` measurement as text: a number followed by a unit name, e.g. `"100kg/m²"`. */
export type AreaDensityString = `${number}${AreaDensityUnitName}`;

/** The name of a unit of `Density` measurements (`DensityUnit` on the Rust side). */
export type DensityUnitName = "g/cm³" | "g/cm3" | "kg/m³" | "kg/m3" | "lb/in³" | "lb/in3" | "lb/ft³" | "lb/ft3" | "gr/in³" | "gr/in3" | "kg/l" | "lb/gal" | "oz/in³" | "oz/in3" | "g/l";
/** A `Density` measurement as text: a number followed by a unit name, e.g. `"100kg/m³"`. */
export type DensityString = `${number}${DensityUnitName}`;

/** The name of a unit of `Distance` measurements (`DistanceUnit` on the Rust side). */
export type DistanceUnitName = "ln" | "'''" | "rln" | "in" | "\"" | "ft" | "'" | "yd" | "mi" | "nm" | "mm" | "cm" | "m" | "km" | "pt" | "p" | "µm" | "dm" | "thou" | "fur" | "ftm" | "hh";
/** A `Distance` measurement as text: a number followed by a unit name, e.g. `"100in"`. */
export type DistanceString = `${number}${DistanceUnitName}`;

/** The name of a unit of `Energy` measurements (`EnergyUnit` on the Rust side). */
export type EnergyUnitName = "ft·lb" | "ft-lb" | "J" | "BTU" | "hp·h" | "hp-h" | "w·h" | "wh" | "W·h" | "Wh" | "kw·h" | "kwh" | "kW·h" | "kWh" | "kJ" | "cal" | "kcal" | "erg" | "MJ" | "MW·h" | "MWh" | "MW-h" | "eV";
/** A `Energy` measurement as text: a number followed by a unit name, e.g. `"100J"`. */
export type EnergyString = `${number}${EnergyUnitName}`;

/** The name of a unit of `Force` measurements (`ForceUnit` on the Rust side). */
export type ForceUnitName = "N" | "kg·m/s²" | "dyn" | "kp" | "lbf" | "pdl" | "kN" | "ozf";
/** A `Force` measurement as text: a number followed by a unit name, e.g. `"100N"`. */
export type ForceString = `${number}${ForceUnitName}`;

/** The name of a unit of `GasConsumption` measurements (`GasConsumptionUnit` on the Rust side). */
export type GasConsumptionUnitName = "l/km" | "l/100km" | "mpg" | "mi/gal" | "km/l" | "imp.mpg" | "imp.mi/gal";
/** A `GasConsumption` measurement as text: a number followed by a unit name, e.g. `"100l/km"`. */
export type GasConsumptionString = `${number}${GasConsumptionUnitName}`;

/** The name of a unit of `Momentum` measurements (`MomentumUnit` on the Rust side). */
export type MomentumUnitName = "N·s" | "N-s" | "kg·m/s" | "kg-m/s" | "dyn·s" | "dyn-s" | "g·cm/s" | "g-cm/s" | "kgf·s" | "kgf-s" | "lbf·s" | "lbf-s" | "lb·ft/s" | "lb-ft/s";
/** A `Momentum` measurement as text: a number followed by a unit name, e.g. `"100N·s"`. */
export type MomentumString = `${number}${MomentumUnitName}`;

/** The name of a unit of `Power` measurements (`PowerUnit` on the Rust side). */
export type PowerUnitName = "w" | "W" | "ft⋅lbf" | "ft-lbf" | "ps" | "hp" | "kw" | "kW" | "Mw" | "MW" | "BTU/h";
/** A `Power` measurement as text: a number followed by a unit name, e.g. `"100w"`. */
export type PowerString = `${number}${PowerUnitName}`;

/** The name of a unit of `Pressure` measurements (`PressureUnit` on the Rust side). */
export type PressureUnitName = "pa" | "Pa" | "kPa" | "bar" | "mbar" | "atm" | "mmHg" | "inHg" | "psi" | "lbf/in2" | "mmH2O" | "at" | "hPa" | "MPa" | "torr" | "inH2O" | "psf" | "lbf/ft2" | "ksi" | "GPa";
/** A `Pressure` measurement as text: a number followed by a unit name, e.g. `"100pa"`. */
export type PressureString = `${number}${PressureUnitName}`;

/** The name of a unit of `RotationalSpeed` measurements (`RotationalSpeedUnit` on the Rust side). */
export type RotationalSpeedUnitName = "rad/s" | "rpm" | "Hz" | "rps" | "°/s" | "deg/s";
/** A `RotationalSpeed` measurement as text: a number followed by a unit name, e.g. `"100rad/s"`. */
export type RotationalSpeedString = `${number}${RotationalSpeedUnitName}`;

/** The name of a unit of `SolidAngle` measurements (`SolidAngularUnit` on the Rust side). */
export type SolidAngleUnitName = "sr" | "deg2" | "sqdeg" | "moa2" | "sqmoa";
/** A `SolidAngle` measurement as text: a number followed by a unit name, e.g. `"100sr"`. */
export type SolidAngleString = `${number}${SolidAngleUnitName}`;

/** The name of a unit of `Temperature` measurements (`TemperatureUnit` on the Rust side). */
export type TemperatureUnitName = "°F" | "F" | "°C" | "C" | "°K" | "K" | "°Re" | "Re" | "°De" | "De" | "°R" | "R";
/** A `Temperature` measurement as text: a number followed by a unit name, e.g. `"100°F"`. */
export type TemperatureString = `${number}${TemperatureUnitName}`;

/** The name of a unit of `Time` measurements (`TimeUnit` on the Rust side). */
export type TimeUnitName = "ns" | "µs" | "us" | "ms" | "s" | "sec" | "min" | "h" | "hr" | "d" | "day" | "wk" | "week";
/** A `Time` measurement as text: a number followed by a unit name, e.g. `"100ns"`. */
export type TimeString = `${number}${TimeUnitName}`;

/** The name of a unit of `Torque` measurements (`TorqueUnit` on the Rust side). */
export type TorqueUnitName = "N·m" | "N-m" | "kgf·m" | "kgf-m" | "ft·lbf" | "ft-lbf" | "in·lbf" | "in-lbf" | "kN·m" | "kN-m" | "N·cm" | "N-cm" | "ozf·in" | "ozf-in";
/** A `Torque` measurement as text: a number followed by a unit name, e.g. `"100N·m"`. */
export type TorqueString = `${number}${TorqueUnitName}`;

/** The name of a unit of `Velocity` measurements (`VelocityUnit` on the Rust side). */
export type VelocityUnitName = "m/s" | "mps" | "km/h" | "kmph" | "ft/s" | "fps" | "mi/h" | "mph" | "kt" | "in/s" | "cm/s" | "ft/min" | "km/s" | "m/min" | "mm/s";
/** A `Velocity` measurement as text: a number followed by a unit name, e.g. `"100m/s"`. */
export type VelocityString = `${number}${VelocityUnitName}`;

/** The name of a unit of `Volume` measurements (`VolumeUnit` on the Rust side). */
export type VolumeUnitName = "ml" | "l" | "m³" | "m3" | "in³" | "in3" | "ft³" | "ft3" | "yd³" | "yd3" | "imp.pt" | "imp.qt" | "imp.gal" | "oz" | "pt" | "qt" | "gal" | "cc" | "imp.oz" | "bbl" | "tsp" | "tbsp" | "cup" | "dl" | "cl" | "hl" | "mm³" | "mm3";
/** A `Volume` measurement as text: a number followed by a unit name, e.g. `"100ml"`. */
export type VolumeString = `${number}${VolumeUnitName}`;

/** The name of a unit of `Weight` measurements (`WeightUnit` on the Rust side). */
export type WeightUnitName = "gr" | "oz" | "g" | "lb" | "kg" | "dr" | "tr.oz" | "t" | "us.t" | "uk.t" | "N" | "mg" | "st" | "ct" | "slug" | "µg" | "ug" | "mcg" | "tr.lb" | "dwt" | "us.cwt" | "uk.cwt";
/** A `Weight` measurement as text: a number followed by a unit name, e.g. `"100gr"`. */
export type WeightString = `${number}${WeightUnitName}`;



/**
 * The standard ammunition calibers (the list of the C# application), in its order.
 */
export function ammunitionCalibers(): AmmunitionCaliber[];

/**
 * The standard ammunition (bullet) types, sorted by the abbreviation.
 */
export function ammunitionTypes(): AmmunitionType[];

/**
 * The gyroscopic (Miller) stability factor of the projectile fired from a barrel with the
 * given twist.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT` (no bullet diameter or length).
 */
export function barrelTwistStability(input: BarrelTwistStabilityInput): BarrelTwistStabilityResult;

/**
 * Calculates the trajectory: rows every `shot.step` from the muzzle up to
 * `shot.maximumDistance` (fewer when the bullet slows below 50 ft/s or drops below
 * 10000 ft first). The barrel is not zeroed automatically: pass the `calculateZero` result in
 * `shot`.
 *
 * Throws an `Error` with a `code`, like `calculateZero`.
 */
export function calculateTrajectory(input: TrajectoryInput): TrajectoryPoint[];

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
 */
export function calculateZero(input: ZeroInput): ZeroResult;

/**
 * Converts a ballistic coefficient to another standard drag table at a reference velocity or
 * Mach number: `BC_target = BC_source · Cd_target(M) / Cd_source(M)`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `UNKNOWN_DRAG_TABLE`, `INVALID_ARGUMENT` (a form factor, a
 * `GC` table, a non-positive reference).
 */
export function convertBallisticCoefficient(input: ConvertBallisticCoefficientInput): BallisticCoefficientResult;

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
 */
export function convertMeasurement(value: MeasurementString, unit: UnitName): MeasurementString;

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
 */
export function drawReticleSvg(reticle: ReticleDefinition, options: DrawReticleSvgOptions): string;

/**
 * The hit probability against a target at `shot.maximumDistance`, by Monte Carlo over the
 * shooter's error budget (muzzle velocity, range and wind estimation, aim). Without
 * `parameters.seed` the run is seeded from `Math.random()`; with it the run is reproducible
 * (within this library, not the C# one).
 *
 * Throws an `Error` with a `code`: those of `calculateTrajectory`, and `INVALID_ARGUMENT` (a
 * non-positive target size, zero shots, a negative error, a non-positive multiplier).
 */
export function hitProbability(input: HitProbabilityInput): HitProbabilityResult;

/**
 * The numeric value of a measurement string in a unit of its kind:
 * `measurementValue("100yd", "m")` → `91.44`. The kinds are tried as in `convertMeasurement`.
 *
 * Throws `INVALID_INPUT` (an argument is not a string), `INVALID_MEASUREMENT` (the value is
 * not a measurement) or `UNKNOWN_UNIT` (the unit is not of the value's kind).
 */
export function measurementValue(value: MeasurementString, unit: UnitName): number;

/**
 * The Mil-Dot reticle: 12 × 12 mrad, the zero in the center, dots every mrad from −4 to +4 on
 * both axes, and 8 bullet drop compensator points on the vertical dots (−1…−4 and +1…+4 mrad).
 */
export function milDotReticle(): ReticleDefinition;

/**
 * The aim-off lead for a moving target: the crossing speed times the time of flight, and the
 * matching angle at the range. Convert the results with `convertMeasurement`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`.
 */
export function movingTargetLead(input: MovingTargetLeadInput): MovingTargetLeadResult;

/**
 * The maximum point-blank range and the danger space of a trajectory against a vital zone,
 * at the trajectory's own resolution.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `INVALID_ARGUMENT`
 * (a non-positive zone), `NO_SOLUTION` (the path never enters or never leaves the corridor:
 * extend the trajectory or change the zone).
 */
export function pointBlankRange(input: PointBlankRangeInput): PointBlankRangeResult;

/**
 * A custom drag table from downrange velocity measurements (Doppler radar data), in the form
 * of a `.drg` file: pass `ammunition` and the table itself (as `dragTable`) to the
 * calculation.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`, `INVALID_ARGUMENT`
 * (too few readings, a velocity not decreasing, a non-positive weight or diameter),
 * `INVALID_DRAG_TABLE`.
 */
export function radarDragTable(input: RadarDragTableInput): DrgDragTable;

/**
 * Reads the text of an ammunition file: the XML of the C# application in its current form
 * (`<ammunition-library-entry>`, the `.ammox` files) or the legacy one (`<ammo-info-ex>`, the
 * old `.ammo` files). A byte order mark is ignored.
 *
 * Throws an `Error` with the `code` `INVALID_XML` (not well-formed, not an ammunition entry, a
 * required attribute missing, a value that cannot be read), or `INVALID_INPUT` when `text` is
 * not a string.
 */
export function readAmmunition(text: string): AmmunitionLibraryEntry;

/**
 * Reads the text of a `.drg` drag table file (a header line `CFM|BRL, name, weight (kg),
 * diameter (m)[, length (m)[, source]]`, then `"<Cd> <Mach>"` lines; a byte order mark is
 * ignored). Pass `ammunition` (form factor `F1GC`, muzzle velocity a 500 m/s placeholder: set
 * yours) and the table itself (as `dragTable`) to the calculation.
 *
 * Throws an `Error` with the `code` `INVALID_DRG_FILE`, or `INVALID_INPUT` when `text` is
 * not a string.
 */
export function readDrg(text: string): DrgDragTable;

/**
 * Reads the text of a `.reticle` file of the C# application (the BXml `<reticle>` XML). A
 * byte order mark is ignored.
 *
 * Throws an `Error` with the `code` `INVALID_XML` (not well-formed, not a reticle, a required
 * attribute missing, a value that cannot be read), or `INVALID_INPUT` when `text` is not a
 * string.
 */
export function readReticle(text: string): ReticleDefinition;

/**
 * The slowest, optimal and fastest barrel twists for the projectile, targeting the given
 * stability factors (defaults 1.5 / 2.0 / 3.0, Litz/Berger practice).
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT` (no bullet dimensions, targets not
 * ordered).
 */
export function recommendTwist(input: RecommendTwistInput): TwistRecommendation;

/**
 * The barrel twist (step, distance per turn) needed to reach a gyroscopic stability factor:
 * the inverse of `barrelTwistStability`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`, `INVALID_ARGUMENT`.
 */
export function recommendedTwist(input: RecommendedTwistInput): RecommendedTwistResult;

/**
 * The adjustment of a custom turret setting (engine `TurretScale::to_adjustment_by_name`): the
 * mark's angle minus the zero mark's, plus `clicks` × `clickValue`, in the unit of the mark's
 * angle. The result goes into `shot.shotDropAdjustment` / `shotWindageAdjustment`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `UNKNOWN_TURRET_MARK` (no mark `mark`), `INVALID_TURRET_SCALE` (the zero mark is not a mark
 * of the scale), `INVALID_ARGUMENT` (clicks without a click value).
 */
export function turretAdjustment(input: TurretAdjustmentInput): TurretAdjustmentResult;

/**
 * The setting of a custom turret for an adjustment (engine `TurretScale::to_setting`): the
 * nearest mark plus the clicks, rounded to whole clicks (half away from zero), that cover the
 * rest; without `clickValue` only the mark, the rest in `remainder`.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_TURRET_SCALE` (no marks, or the zero mark is not a mark of the scale).
 */
export function turretSetting(input: TurretSettingInput): TurretSetting;

/**
 * The version of the package.
 */
export function version(): string;

/**
 * Writes an ammunition library entry as the C# application writes it (the
 * `<ammunition-library-entry>` XML, `\r\n` line ends, no XML declaration): save the text as
 * UTF-8. The legacy `<ammo-info-ex>` form is read-only.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT`,
 * `INVALID_BALLISTIC_COEFFICIENT`.
 */
export function writeAmmunition(entry: AmmunitionLibraryEntry): string;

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
 */
export function writeDrg(table: DrgDragTable): string;

/**
 * Writes a reticle as the C# application writes a `.reticle` file (BXml, `\r\n` line ends, no
 * XML declaration): save the text as UTF-8.
 *
 * Throws an `Error` with a `code`: `INVALID_INPUT`, `INVALID_MEASUREMENT` (the message names
 * the property, e.g. `elements[3].start.x`).
 */
export function writeReticle(reticle: ReticleDefinition): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly ammunitionCalibers: () => [number, number, number, number];
    readonly ammunitionTypes: () => [number, number, number, number];
    readonly barrelTwistStability: (a: any) => [number, number, number];
    readonly calculateTrajectory: (a: any) => [number, number, number, number];
    readonly calculateZero: (a: any) => [number, number, number];
    readonly convertBallisticCoefficient: (a: any) => [number, number, number];
    readonly convertMeasurement: (a: any, b: any) => [number, number, number, number];
    readonly drawReticleSvg: (a: any, b: any) => [number, number, number, number];
    readonly hitProbability: (a: any) => [number, number, number];
    readonly measurementValue: (a: any, b: any) => [number, number, number];
    readonly milDotReticle: () => [number, number, number];
    readonly movingTargetLead: (a: any) => [number, number, number];
    readonly pointBlankRange: (a: any) => [number, number, number];
    readonly radarDragTable: (a: any) => [number, number, number];
    readonly readAmmunition: (a: any) => [number, number, number];
    readonly readDrg: (a: any) => [number, number, number];
    readonly readReticle: (a: any) => [number, number, number];
    readonly recommendTwist: (a: any) => [number, number, number];
    readonly recommendedTwist: (a: any) => [number, number, number];
    readonly turretAdjustment: (a: any) => [number, number, number];
    readonly turretSetting: (a: any) => [number, number, number];
    readonly version: () => [number, number];
    readonly writeAmmunition: (a: any) => [number, number, number, number];
    readonly writeDrg: (a: any) => [number, number, number, number];
    readonly writeReticle: (a: any) => [number, number, number, number];
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
