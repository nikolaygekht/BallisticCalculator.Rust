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
