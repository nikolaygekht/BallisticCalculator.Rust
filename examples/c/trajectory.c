/*
 * Zeroes a rifle and prints a trajectory table: atmosphere, two wind zones, Coriolis, spin
 * drift, and the results in shooter's units.
 *
 *   make -C examples/c && examples/c/build/trajectory
 *
 * The same sample exists in Rust (crates/ballistic-calculator/examples/trajectory.rs) and in
 * JavaScript (examples/js/node/trajectory.mjs); all three print the same text.
 *
 * The C API takes and returns JSON: the objects of the JS API (see js/README.md). The sample
 * builds them with cJSON.
 */
#include <math.h>
#include <stdio.h>

#include "common.h"

int main(void) {
    /* .308 Win, 175 gr Sierra MatchKing: the bullet diameter and length enable the spin drift
       and the stability factor. Every measurement is a string: a number and a unit. */
    cJSON *ammunition = strings("weight", "175gr", "ballisticCoefficient", "0.243G7",
                                "muzzleVelocity", "2600ft/s", "bulletDiameter", "0.308in",
                                "bulletLength", "1.24in", NULL);
    cJSON *rifle = cJSON_CreateObject();
    cJSON_AddItemToObject(rifle, "sight",
                          strings("sightHeight", "1.6in", "verticalClick", "0.25moa",
                                  "horizontalClick", "0.25moa", NULL));
    cJSON_AddItemToObject(rifle, "zero", strings("distance", "100yd", NULL));
    cJSON_AddItemToObject(rifle, "rifling",
                          strings("riflingStep", "10in", "direction", "right", NULL));
    /* the station pressure (as a shooter's weather meter shows it), humidity as a fraction */
    cJSON *atmosphere = strings("altitude", "1500ft", "pressure", "29.53inHg", "temperature",
                                "68°F", NULL);
    cJSON_AddNumberToObject(atmosphere, "humidity", 0.5);

    /* 1. the barrel elevation that puts the bullet on the line of sight at the zero distance */
    cJSON *zero_input = cJSON_CreateObject();
    cJSON_AddItemReferenceToObject(zero_input, "ammunition", ammunition);
    cJSON_AddItemReferenceToObject(zero_input, "rifle", rifle);
    cJSON_AddItemReferenceToObject(zero_input, "atmosphere", atmosphere);
    cJSON *zero = call(bc_calculate_zero, zero_input);

    /* 2. the shot: every 100 yd to 1000 yd with the zero; Coriolis needs the azimuth of the
          barrel and the latitude; the wind zones in the order of their maximum ranges */
    cJSON *shot = strings("step", "100yd", "maximumDistance", "1000yd", "zeroDropAdjustment",
                          text_of(zero, "zeroDropAdjustment"), "barrelAzimuth", "270°",
                          "latitude", "45°", NULL);
    if (text_of(zero, "zeroWindageAdjustment"))
        cJSON_AddStringToObject(shot, "zeroWindageAdjustment",
                                text_of(zero, "zeroWindageAdjustment"));
    cJSON *wind = cJSON_CreateArray();
    cJSON_AddItemToArray(wind, strings("velocity", "10mph", "direction", "90°", "maximumRange",
                                       "500yd", NULL));
    cJSON_AddItemToArray(wind, strings("velocity", "15mph", "direction", "60°", NULL));
    /* the results in these units (without: meters, radians, joules, ...) */
    cJSON *options = cJSON_CreateObject();
    cJSON_AddItemToObject(options, "outputUnits",
                          strings("distance", "yd", "drop", "in", "windage", "in", "velocity",
                                  "ft/s", "energy", "ft-lb", "angle", "moa", "time", "s", NULL));
    cJSON *input = cJSON_CreateObject();
    cJSON_AddItemReferenceToObject(input, "ammunition", ammunition);
    cJSON_AddItemReferenceToObject(input, "rifle", rifle);
    cJSON_AddItemReferenceToObject(input, "atmosphere", atmosphere);
    cJSON_AddItemToObject(input, "shot", shot);
    cJSON_AddItemToObject(input, "wind", wind);
    cJSON_AddItemToObject(input, "options", options);
    cJSON *trajectory = call(bc_calculate_trajectory, input);

    printf("Trajectory: .308 Win, 175 gr Sierra MatchKing, BC 0.243 G7, 2600 ft/s\n");
    printf("Atmosphere: 1500 ft, 29.53 inHg, 68 °F, 50 %% humidity\n");
    printf("Zero at 100 yd: elevation %s MOA\n",
           fixed(value(text_of(zero, "zeroDropAdjustment"), "moa"), 2));
    printf("Wind: 10 mph from 90° up to 500 yd, then 15 mph from 60°; latitude 45°, azimuth 270°\n");
    printf("Wind > 0: the bullet is to the left of the aim point\n");
    printf("The zero is made without wind: the aerodynamic jump of the crosswind lifts the bullet (see 100 yd)\n");
    printf("\n");
    printf(" Range   Drop   Drop   Wind   Wind Velocity  Energy   Time\n");
    printf("  (yd)   (in)  (MOA)   (in)  (MOA)   (ft/s) (ft-lb)    (s)\n");
    const cJSON *point;
    cJSON_ArrayForEach(point, trajectory) {
        printf("%6s%7s%7s%7s%7s%9s%8s%7s\n",
               fixed(value(text_of(point, "distance"), "yd"), 0),
               fixed(value(text_of(point, "drop"), "in"), 1),
               fixed(value(text_of(point, "dropAdjustment"), "moa"), 2),
               fixed(value(text_of(point, "windage"), "in"), 1),
               fixed(value(text_of(point, "windageAdjustment"), "moa"), 2),
               fixed(value(text_of(point, "velocity"), "ft/s"), 0),
               fixed(value(text_of(point, "energy"), "ft-lb"), 0),
               fixed(value(text_of(point, "time"), "s"), 3));
    }
    printf("\n");
    /* the clicks to dial at 600 yd: against the deviation (the drop is negative: dial up; the
       windage is positive to the left: dial right) */
    const cJSON *at600 = cJSON_GetArrayItem(trajectory, 6);
    double windage600 = value(text_of(at600, "windageAdjustment"), "moa");
    printf("At 600 yd dial %s clicks up and %s clicks %s\n",
           fixed(-value(text_of(at600, "dropAdjustment"), "moa") / 0.25, 0),
           fixed(fabs(windage600) / 0.25, 0), windage600 < 0 ? "left" : "right");
    printf("Gyroscopic stability at the muzzle: %s\n",
           fixed(number_of(cJSON_GetArrayItem(trajectory, 0), "gyroscopicStability", 0), 2));
    printf("Mach at 1000 yd: %s\n",
           fixed(number_of(cJSON_GetArrayItem(trajectory, 10), "mach", 0), 2));

    cJSON_Delete(trajectory);
    cJSON_Delete(input);
    cJSON_Delete(zero);
    cJSON_Delete(zero_input);
    cJSON_Delete(ammunition);
    cJSON_Delete(rifle);
    cJSON_Delete(atmosphere);
    return 0;
}
