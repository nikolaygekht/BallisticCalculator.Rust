/*
 * Custom drag tables: reads a .drg file (radar-measured drag of the Sierra 168 gr MatchKing)
 * and calculates with it, compares it with the published G7 coefficient, builds a table from
 * Doppler radar velocity readings, saves it as .drg and reads it back.
 *
 *   make -C examples/c && examples/c/build/drag_table [output folder]
 *
 * The same sample exists in Rust (crates/ballistic-calculator/examples/drag_table.rs) and in
 * JavaScript (examples/js/node/drag_table.mjs); all three print the same text and write the
 * same file.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "common.h"

/* Zeroes the rifle at 100 yd and calculates every 100 yd to 1000 yd; `drag_table` (the JSON
   text of a table as the library returned it) may be NULL: a standard table. */
static cJSON *trajectory(const cJSON *ammunition, const char *drag_table) {
    cJSON *rifle = cJSON_CreateObject();
    cJSON_AddItemToObject(rifle, "sight", strings("sightHeight", "1.5in", NULL));
    cJSON_AddItemToObject(rifle, "zero", strings("distance", "100yd", NULL));
    cJSON *input = cJSON_CreateObject();
    cJSON_AddItemReferenceToObject(input, "ammunition", (cJSON *)ammunition);
    cJSON_AddItemToObject(input, "rifle", rifle);
    /* the table itself is passed as the dragTable (its points are used), as raw JSON: cJSON
       may print a number one bit off (see common.h); the library's own JSON text keeps every
       number exact */
    if (drag_table) cJSON_AddRawToObject(input, "dragTable", drag_table);
    cJSON *zero = call(bc_calculate_zero, input);
    cJSON_AddItemToObject(input, "shot",
                          strings("step", "100yd", "maximumDistance", "1000yd",
                                  "zeroDropAdjustment", text_of(zero, "zeroDropAdjustment"), NULL));
    cJSON *result = call(bc_calculate_trajectory, input);
    cJSON_Delete(zero);
    cJSON_Delete(input);
    return result;
}

static const char *inches(const char *distance) {
    static char text[2][32];
    static int next = 0;
    if (!distance) return "-";
    next = !next;
    snprintf(text[next], sizeof text[0], "%s in", fixed(value(distance, "in"), 3));
    return text[next];
}

/* The DrgDragTable JSON: { name, source, ammunition, points: [{ mach, dragCoefficient }] } */
static void print_table(const char *file, const cJSON *drg) {
    const cJSON *a = cJSON_GetObjectItemCaseSensitive(drg, "ammunition");
    const cJSON *points = cJSON_GetObjectItemCaseSensitive(drg, "points");
    int count = cJSON_GetArraySize(points);
    const cJSON *first = cJSON_GetArrayItem(points, 0), *last = cJSON_GetArrayItem(points, count - 1);
    printf("%s:\n", file);
    printf("  name:   %s\n", text_of(drg, "name"));
    printf("  source: %s\n", or_dash(text_of(drg, "source")));
    printf("  bullet: %s gr, diameter %s, length %s\n", fixed(value(text_of(a, "weight"), "gr"), 1),
           inches(text_of(a, "bulletDiameter")), inches(text_of(a, "bulletLength")));
    printf("  %d points: Mach %s Cd %s ... Mach %s Cd %s\n", count,
           fixed(number_of(first, "mach", 0), 2), fixed(number_of(first, "dragCoefficient", 0), 4),
           fixed(number_of(last, "mach", 0), 2), fixed(number_of(last, "dragCoefficient", 0), 4));
}

/* A copy of the ammunition of a table with another muzzle velocity. */
static cJSON *with_velocity(const cJSON *drg, const char *velocity) {
    cJSON *a = cJSON_Duplicate(cJSON_GetObjectItemCaseSensitive(drg, "ammunition"), 1);
    cJSON_ReplaceItemInObjectCaseSensitive(a, "muzzleVelocity", cJSON_CreateString(velocity));
    return a;
}

int main(int argc, char **argv) {
    const char *out = output_dir(argc, argv);

    /* 1. a radar-measured drag table from a .drg file */
    char *file = read_data("sierra-168gr-smk.drg");
    char *drg_json = NULL;
    check(bc_read_drg(file, &drg_json), &drg_json, "bc_read_drg");
    free(file);
    cJSON *drg = cJSON_Parse(drg_json); /* to print it; passed on as the text */
    print_table("sierra-168gr-smk.drg", drg);

    /* the file has no muzzle velocity (500 m/s is a placeholder): set the real one; the
       coefficient is the form factor 1 of the custom table ("F1GC": the table is the bullet) */
    cJSON *custom = with_velocity(drg, "2650ft/s");
    printf("  ballistic coefficient: %s\n", text_of(custom, "ballisticCoefficient"));
    cJSON *with_table = trajectory(custom, drg_json);

    /* the same bullet with Sierra's published G7 coefficient */
    cJSON *g7 = cJSON_Duplicate(custom, 1);
    cJSON_ReplaceItemInObjectCaseSensitive(g7, "ballisticCoefficient", cJSON_CreateString("0.218G7"));
    cJSON *with_g7 = trajectory(g7, NULL);
    printf("\n");
    printf("2650 ft/s, zero 100 yd:   radar table    0.218 G7\n");
    printf(" Range  Drop (in)  Velocity  Drop (in)  Velocity\n");
    for (int i = 0; i < cJSON_GetArraySize(with_table); i++) {
        const cJSON *t = cJSON_GetArrayItem(with_table, i), *g = cJSON_GetArrayItem(with_g7, i);
        printf("%6s%11s%10s%11s%10s\n", fixed(value(text_of(t, "distance"), "yd"), 0),
               fixed(value(text_of(t, "drop"), "in"), 1),
               fixed(value(text_of(t, "velocity"), "ft/s"), 0),
               fixed(value(text_of(g, "drop"), "in"), 1),
               fixed(value(text_of(g, "velocity"), "ft/s"), 0));
    }
    printf("\n");

    /* 2. a drag table from Doppler radar readings: the velocity at a few distances */
    static const double readings[][2] = {{0, 808},   {100, 766}, {200, 725.5}, {300, 686},
                                         {400, 648}, {500, 611}, {600, 575.5}};
    cJSON *list = cJSON_CreateArray();
    for (size_t i = 0; i < sizeof readings / sizeof readings[0]; i++) {
        char distance[32], velocity[32];
        snprintf(distance, sizeof distance, "%gm", readings[i][0]);
        snprintf(velocity, sizeof velocity, "%gm/s", readings[i][1]);
        cJSON_AddItemToArray(list, strings("distance", distance, "velocity", velocity, NULL));
    }
    cJSON *radar_input = strings("bulletWeight", "175gr", "bulletDiameter", "0.308in", "name",
                                 "175gr SMK radar sample", "bulletLength", "1.24in", "source",
                                 "sample Doppler readings", NULL);
    cJSON_AddItemToObject(radar_input, "readings", list);
    char *radar = call_to_text(bc_radar_drag_table, radar_input); /* the JSON text */
    /* saved as a .drg file and read back */
    char *text = NULL;
    check(bc_write_drg(radar, &text), &text, "bc_write_drg");
    save(out, "radar-175gr.drg", text);
    char *back_json = NULL;
    check(bc_read_drg(text, &back_json), &back_json, "bc_read_drg");
    cJSON *back = cJSON_Parse(back_json);
    char title[64];
    snprintf(title, sizeof title, "radar-175gr.drg (%zu bytes)", strlen(text));
    print_table(title, back);
    cJSON *ammunition = with_velocity(back, "808m/s");
    cJSON *radar_trajectory = trajectory(ammunition, back_json);
    const cJSON *at500 = cJSON_GetArrayItem(radar_trajectory, 5);
    printf("  808 m/s, zero 100 yd: at 500 yd drop %s in, velocity %s ft/s\n",
           fixed(value(text_of(at500, "drop"), "in"), 1),
           fixed(value(text_of(at500, "velocity"), "ft/s"), 0));

    bc_free_string(text);
    cJSON_Delete(radar_trajectory);
    cJSON_Delete(ammunition);
    cJSON_Delete(back);
    bc_free_string(radar);
    bc_free_string(back_json);
    bc_free_string(drg_json);
    cJSON_Delete(radar_input);
    cJSON_Delete(with_g7);
    cJSON_Delete(g7);
    cJSON_Delete(with_table);
    cJSON_Delete(custom);
    cJSON_Delete(drg);
    return 0;
}
