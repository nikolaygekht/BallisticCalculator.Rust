/*
 * The analysis tools: ballistic coefficient conversion between drag tables, barrel twist and
 * gyroscopic stability, the lead for a moving target, the point-blank range, and the hit
 * probability by Monte Carlo over the shooter's errors.
 *
 *   make -C examples/c && examples/c/build/tools
 *
 * The same sample exists in Rust (crates/ballistic-calculator/examples/tools.rs) and in
 * JavaScript (examples/js/node/tools.mjs); all three print the same text.
 */
#include <stdio.h>

#include "common.h"

/* .308 Win, 175 gr Sierra MatchKing (as in the trajectory sample) */
static cJSON *ammunition(void) {
    return strings("weight", "175gr", "ballisticCoefficient", "0.243G7", "muzzleVelocity",
                   "2600ft/s", "bulletDiameter", "0.308in", "bulletLength", "1.24in", NULL);
}

/* { ammunition, rifle, shot }: a rifle zeroed at `zero` and its zeroed shot every `step` to
   `maximum`: a trajectory input. */
static cJSON *zeroed(const char *zero, const char *step, const char *maximum) {
    cJSON *rifle = cJSON_CreateObject();
    cJSON_AddItemToObject(rifle, "sight", strings("sightHeight", "1.5in", NULL));
    cJSON_AddItemToObject(rifle, "zero", strings("distance", zero, NULL));
    cJSON *input = cJSON_CreateObject();
    cJSON_AddItemToObject(input, "ammunition", ammunition());
    cJSON_AddItemToObject(input, "rifle", rifle);
    cJSON *result = call(bc_calculate_zero, input);
    cJSON_AddItemToObject(input, "shot",
                          strings("step", step, "maximumDistance", maximum, "zeroDropAdjustment",
                                  text_of(result, "zeroDropAdjustment"), NULL));
    cJSON_Delete(result);
    return input;
}

static const char *twist(const char *step) {
    static char text[4][32];
    static int next = 0;
    next = (next + 1) % 4;
    snprintf(text[next], sizeof text[0], "1:%s in", fixed(value(step, "in"), 1));
    return text[next];
}

static const char *yd(const char *distance) {
    return distance ? fixed(value(distance, "yd"), 0) : "-";
}

static const char *shots(const cJSON *result, const char *name) {
    static char text[3][16];
    static int next = 0;
    const cJSON *item = cJSON_GetObjectItemCaseSensitive(result, name);
    if (!cJSON_IsNumber(item)) return "-";
    next = (next + 1) % 3;
    snprintf(text[next], sizeof text[0], "%d", item->valueint);
    return text[next];
}

int main(void) {
    cJSON *bullet = ammunition();

    /* 1. a ballistic coefficient for another drag table, at a reference velocity or Mach */
    printf("Ballistic coefficient conversion:\n");
    cJSON *input = strings("ballisticCoefficient", "0.243G7", "targetTable", "G1",
                           "referenceVelocity", "2600ft/s", NULL);
    cJSON *result = call(bc_convert_ballistic_coefficient, input);
    printf("  0.243 G7 at 2600 ft/s = %s %s\n", fixed(number_of(result, "value", 0), 3),
           text_of(result, "table"));
    cJSON_Delete(result);
    cJSON_Delete(input);
    input = strings("ballisticCoefficient", "0.243G7", "targetTable", "G1", NULL);
    cJSON_AddNumberToObject(input, "referenceMach", 1.5);
    result = call(bc_convert_ballistic_coefficient, input);
    printf("  0.243 G7 at Mach 1.5  = %s %s\n", fixed(number_of(result, "value", 0), 3),
           text_of(result, "table"));
    cJSON_Delete(result);
    cJSON_Delete(input);
    printf("\n");

    /* 2. barrel twist: the Miller stability factor and the twist for a stability */
    printf("Barrel twist, 175 gr, 0.308 in x 1.24 in, standard atmosphere:\n");
    input = strings("riflingStep", "10in", NULL);
    cJSON_AddItemReferenceToObject(input, "ammunition", bullet);
    result = call(bc_barrel_twist_stability, input);
    printf("  stability in a 1:10 in barrel: %s\n", fixed(number_of(result, "stability", 0), 2));
    cJSON_Delete(result);
    cJSON_Delete(input);
    input = cJSON_CreateObject();
    cJSON_AddItemReferenceToObject(input, "ammunition", bullet);
    cJSON_AddNumberToObject(input, "targetStability", 1.5);
    result = call(bc_recommended_twist, input);
    printf("  the slowest twist for stability 1.5: %s\n", twist(text_of(result, "riflingStep")));
    cJSON_Delete(result);
    cJSON_Delete(input);
    input = cJSON_CreateObject();
    cJSON_AddItemReferenceToObject(input, "ammunition", bullet);
    result = call(bc_recommend_twist, input);
    printf("  recommended: %s (SG %s) to %s (SG %s), optimal %s (SG %s)\n",
           twist(text_of(result, "minimumTwist")), fixed(number_of(result, "minimumStability", 0), 1),
           twist(text_of(result, "maximumTwist")), fixed(number_of(result, "maximumStability", 0), 1),
           twist(text_of(result, "optimalTwist")), fixed(number_of(result, "optimalStability", 0), 1));
    cJSON_Delete(result);
    cJSON_Delete(input);
    printf("\n");

    /* 3. the lead for a moving target, with the time of flight from a trajectory */
    printf("Moving target lead (zero 100 yd):\n");
    cJSON *shot = zeroed("100yd", "100yd", "600yd");
    cJSON *points = call(bc_calculate_trajectory, shot);
    static const struct { int index, speed, direction; } targets[] = {{4, 5, 90}, {4, 3, 45}, {6, 5, 90}};
    for (int i = 0; i < 3; i++) {
        const cJSON *p = cJSON_GetArrayItem(points, targets[i].index);
        char speed[16], direction[16];
        snprintf(speed, sizeof speed, "%dmph", targets[i].speed);
        snprintf(direction, sizeof direction, "%d°", targets[i].direction);
        input = strings("targetSpeed", speed, "movingDirection", direction, "timeOfFlight",
                        text_of(p, "time"), "range", text_of(p, "distance"), NULL);
        result = call(bc_moving_target_lead, input);
        printf("  %s yd, flight %s s, %d mph at %d°: lead %s in = %s MOA\n", yd(text_of(p, "distance")),
               fixed(value(text_of(p, "time"), "s"), 3), targets[i].speed, targets[i].direction,
               fixed(value(text_of(result, "lead"), "in"), 1),
               fixed(value(text_of(result, "leadAngle"), "moa"), 2));
        cJSON_Delete(result);
        cJSON_Delete(input);
    }
    cJSON_Delete(points);
    printf("\n");

    /* 4. the point-blank range: where the bullet stays within a vital zone (the trajectory
          rows are passed as bc_calculate_trajectory returns them) */
    cJSON *pbr_shot = zeroed("200yd", "5yd", "500yd");
    input = strings("vitalZoneSize", "8in", "aim", "center", NULL);
    cJSON_AddItemToObject(input, "trajectory", call(bc_calculate_trajectory, pbr_shot));
    result = call(bc_point_blank_range, input);
    printf("Point-blank range, zero 200 yd, 8 in vital zone, aim at the center:\n");
    printf("  from %s yd to %s yd (danger space %s yd)\n", yd(text_of(result, "minimumRange")),
           yd(text_of(result, "maximumRange")), yd(text_of(result, "dangerSpace")));
    printf("  highest %s in at %s yd; crosses the line of sight at %s and %s yd\n",
           fixed(value(text_of(result, "maximumOrdinate"), "in"), 1),
           yd(text_of(result, "maximumOrdinateRange")), yd(text_of(result, "nearZero")),
           yd(text_of(result, "farZero")));
    cJSON_Delete(result);
    cJSON_Delete(input);
    cJSON_Delete(pbr_shot);
    printf("\n");

    /* 5. the hit probability at the shot's maximum distance: a trajectory input + parameters */
    cJSON *wind = cJSON_CreateArray();
    cJSON_AddItemToArray(wind, strings("velocity", "10mph", "direction", "90°", NULL));
    cJSON_AddItemToObject(shot, "wind", wind);
    cJSON *parameters = strings("targetSize", "12in", "groupSize", "1moa", NULL);
    cJSON_AddNumberToObject(parameters, "muzzleVelocityDeviationPercent", 1);
    cJSON_AddNumberToObject(parameters, "distanceErrorPercent", 5);
    cJSON_AddNumberToObject(parameters, "windErrorPercent", 20);
    cJSON_AddNumberToObject(parameters, "shots", 1000);
    cJSON_AddNumberToObject(parameters, "seed", 12345); /* without a seed every run differs */
    cJSON_AddItemToObject(shot, "parameters", parameters);
    result = call(bc_hit_probability, shot);
    printf("Hit probability, 12 in target at 600 yd, 10 mph crosswind:\n");
    printf("  errors: velocity 1 %%, group 1 MOA, range 5 %%, wind 20 %%; 1000 shots, seed 12345\n");
    printf("  probability %s %%\n", fixed(number_of(result, "hitProbability", 0) * 100, 1));
    printf("  shots needed: %s for 50 %%, %s for 90 %%, %s for 95 %%\n",
           shots(result, "shotsFor50Percent"), shots(result, "shotsFor90Percent"),
           shots(result, "shotsFor95Percent"));
    const cJSON *first = cJSON_GetArrayItem(cJSON_GetObjectItemCaseSensitive(result, "shots"), 0);
    printf("  first shot: %s in right, %s in up\n", fixed(-value(text_of(first, "horizontal"), "in"), 1),
           fixed(value(text_of(first, "vertical"), "in"), 1));
    cJSON_Delete(result);
    cJSON_Delete(shot);
    cJSON_Delete(bullet);
    return 0;
}
