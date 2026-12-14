/*
 * The C# reference trajectory tables (tests/data/reference/) run through the C API: a port of
 * the C# TableLoader and of the TrajectoryTest / CoriolisTrajectoryTest comparisons, with the
 * tolerances of the C# tests (as js/test/node/reference.test.mjs does for the npm package).
 * Also a few calling-convention checks from C.
 *
 * Usage: reference <tests/data/reference directory>
 * Built and run by run.sh (against the shared and the static library).
 */
#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ballistic_calculator.h"

static int failures = 0;

#define CHECK(condition, ...)                                                                  \
    do {                                                                                       \
        if (!(condition)) {                                                                    \
            failures++;                                                                        \
            fprintf(stderr, "FAIL %s:%d: ", __FILE__, __LINE__);                               \
            fprintf(stderr, __VA_ARGS__);                                                      \
            fputc('\n', stderr);                                                               \
        }                                                                                      \
    } while (0)

/* ---- a growable string ---------------------------------------------------------------- */

typedef struct {
    char *text;
    size_t length, capacity;
} Buffer;

static void append(Buffer *b, const char *format, ...) {
    for (;;) {
        va_list args;
        va_start(args, format);
        size_t room = b->capacity - b->length;
        int n = vsnprintf(b->text ? b->text + b->length : NULL, room, format, args);
        va_end(args);
        if (n < 0) abort();
        if ((size_t)n < room) {
            b->length += (size_t)n;
            return;
        }
        b->capacity = (b->capacity + (size_t)n + 1) * 2;
        b->text = realloc(b->text, b->capacity);
        if (!b->text) abort();
    }
}

/* ---- the C API -------------------------------------------------------------------------- */

/* The number of a measurement in a unit; aborts the program on an error (a test bug). */
static double value(const char *measurement, const char *unit) {
    double result = 0;
    char *message = NULL;
    BcStatus status = bc_measurement_value(measurement, unit, &result, &message);
    if (status != BC_STATUS_OK) {
        fprintf(stderr, "bc_measurement_value(%s, %s): %s %s\n", measurement, unit,
                bc_status_code(status), message);
        exit(2);
    }
    return result;
}

/* Calls a JSON function; returns the output (free it with bc_free_string) or NULL. */
static char *call(BcStatus (*f)(const char *, char **), const char *name, const char *input) {
    char *output = NULL;
    BcStatus status = f(input, &output);
    if (status != BC_STATUS_OK) {
        CHECK(0, "%s: %s: %s", name, bc_status_code(status), output);
        bc_free_string(output);
        return NULL;
    }
    return output;
}

/* The string value of "key":"..." at or after `from` and before `end` (NULL: to the end),
   copied into `out`; 0 when not found. */
static int string_property(const char *from, const char *end, const char *key, char *out,
                           size_t size) {
    char pattern[64];
    snprintf(pattern, sizeof pattern, "\"%s\":\"", key);
    const char *p = strstr(from, pattern);
    if (!p || (end && p >= end)) return 0;
    p += strlen(pattern);
    const char *q = strchr(p, '"');
    if (!q || (size_t)(q - p) >= size) return 0;
    memcpy(out, p, (size_t)(q - p));
    out[q - p] = 0;
    return 1;
}

/* ---- the reference tables (C# TableLoader) ---------------------------------------------- */

#define MAX_FIELDS 16
#define MAX_ROWS 128
#define FIELD 64

typedef struct {
    char distance[FIELD], distance_unit[FIELD], drop[FIELD], windage[FIELD], velocity[FIELD],
        velocity_unit[FIELD];
} Row;

typedef struct {
    char ammunition[512], rifle[512], atmosphere[512], wind[256];
    int has_shot;
    char shot_angle[FIELD], cant_angle[FIELD], azimuth[FIELD], latitude[FIELD];
    Row rows[MAX_ROWS];
    int row_count;
} Template;

static char *read_file(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        perror(path);
        exit(2);
    }
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    char *text = malloc((size_t)size + 1);
    if (!text || fread(text, 1, (size_t)size, f) != (size_t)size) abort();
    text[size] = 0;
    fclose(f);
    return text;
}

/* Splits a line at ';' in place. */
static int split(char *line, char **fields) {
    int n = 0;
    fields[n++] = line;
    for (char *p = line; *p && n < MAX_FIELDS; p++) {
        if (*p == ';') {
            *p = 0;
            fields[n++] = p + 1;
        }
    }
    return n;
}

/* .NET double.Parse of the plain numbers of the tables (no thousands separators here). */
static double number(const char *text) {
    char clean[FIELD];
    size_t j = 0;
    for (size_t i = 0; text[i] && j + 1 < sizeof clean; i++)
        if (text[i] != ',') clean[j++] = text[i];
    clean[j] = 0;
    return strtod(clean, NULL);
}

static void load(const char *directory, const char *name, Template *t) {
    char path[1024];
    snprintf(path, sizeof path, "%s/%s.txt", directory, name);
    char *text = read_file(path);
    char *line = text;
    if (strncmp(line, "\xEF\xBB\xBF", 3) == 0) line += 3; /* the byte order mark */
    memset(t, 0, sizeof *t);
    char units[MAX_FIELDS][FIELD];
    int unit_count = 0;
    while (line && *line) {
        char *next = strchr(line, '\n');
        if (next) *next++ = 0;
        size_t length = strlen(line);
        if (length && line[length - 1] == '\r') line[length - 1] = 0;
        char *csv[MAX_FIELDS];
        int n = split(line, csv);
        if (csv[0][0] == 0) {
            /* an empty line */
        } else if (strcmp(csv[0], "ammo") == 0) {
            int k = snprintf(t->ammunition, sizeof t->ammunition,
                             "{\"ballisticCoefficient\":\"%s\",\"weight\":\"%s\","
                             "\"muzzleVelocity\":\"%s\"",
                             csv[1], csv[2], csv[3]);
            if (n >= 6)
                k += snprintf(t->ammunition + k, sizeof t->ammunition - (size_t)k,
                              ",\"bulletDiameter\":\"%s\",\"bulletLength\":\"%s\"", csv[4],
                              csv[5]);
            snprintf(t->ammunition + k, sizeof t->ammunition - (size_t)k, "}");
        } else if (strcmp(csv[0], "rifle") == 0) {
            int k = snprintf(t->rifle, sizeof t->rifle,
                             "{\"sight\":{\"sightHeight\":\"%s\",\"verticalClick\":\"0rad\","
                             "\"horizontalClick\":\"0rad\"},\"zero\":{\"distance\":\"%s\"}",
                             csv[1], csv[2]);
            if (n >= 5)
                k += snprintf(t->rifle + k, sizeof t->rifle - (size_t)k,
                              ",\"rifling\":{\"riflingStep\":\"%s\",\"direction\":\"%s\"}", csv[3],
                              strcmp(csv[4], "left") == 0 ? "left" : "right");
            snprintf(t->rifle + k, sizeof t->rifle - (size_t)k, "}");
        } else if (strcmp(csv[0], "wind") == 0) {
            snprintf(t->wind, sizeof t->wind, "{\"velocity\":\"%s\",\"direction\":\"%s\"}", csv[1],
                     csv[2]);
        } else if (strcmp(csv[0], "atmosphere") == 0) {
            snprintf(t->atmosphere, sizeof t->atmosphere,
                     "{\"altitude\":\"%s\",\"pressure\":\"%s\",\"temperature\":\"%s\","
                     "\"humidity\":%.17g}",
                     csv[4], csv[3], csv[1], number(csv[2]) / 100);
        } else if (strcmp(csv[0], "shot") == 0) {
            t->has_shot = 1;
            snprintf(t->shot_angle, FIELD, "%s", csv[1]);
            snprintf(t->cant_angle, FIELD, "%s", csv[2]);
            if (n > 3) snprintf(t->azimuth, FIELD, "%s", csv[3]);
            if (n > 4) snprintf(t->latitude, FIELD, "%s", csv[4]);
        } else if (csv[0][0] >= '0' && csv[0][0] <= '9') {
            if (unit_count == 0 || t->row_count == MAX_ROWS) {
                fprintf(stderr, "%s: no unit header or too many rows\n", name);
                exit(2);
            }
            Row *r = &t->rows[t->row_count++];
            snprintf(r->distance, FIELD, "%s%s", csv[0], units[0]);
            snprintf(r->distance_unit, FIELD, "%s", units[0]);
            snprintf(r->drop, FIELD, "%s%s", csv[1], units[1]);
            snprintf(r->windage, FIELD, "%s%s", csv[3], units[3]);
            snprintf(r->velocity, FIELD, "%s%s", csv[5], units[5]);
            snprintf(r->velocity_unit, FIELD, "%s", units[5]);
        } else {
            for (int i = 0; i < n && unit_count < MAX_FIELDS; i++)
                snprintf(units[unit_count++], FIELD, "%s", csv[i]);
        }
        line = next;
    }
    free(text);
    if (!t->ammunition[0] || !t->rifle[0] || !t->atmosphere[0]) {
        fprintf(stderr, "%s: ammo, rifle and atmosphere are required\n", name);
        exit(2);
    }
}

/* ---- the comparison ---------------------------------------------------------------------- */

typedef struct {
    double velocity, drop_moa, windage_moa, minimum_inch;
} Tolerance;

/* MOA at `distance` in inches: C# Convert(moa, MOA, InchesPer100Yards) * yards / 100. */
static double moa_in_inches(double moa, const char *distance) {
    char text[FIELD];
    snprintf(text, sizeof text, "%.17gmoa", moa);
    return value(text, "in/100yd") * value(distance, "yd") / 100;
}

static int near(double actual, double expected, double tolerance) {
    return fabs(actual - expected) <= tolerance;
}

/* Zeroes the template, calculates it to `maximum_yards` and compares it with its table. */
static void run_template(const char *directory, const char *name, int maximum_yards,
                         int coriolis, int with_wind, Tolerance tolerance) {
    Template *t = malloc(sizeof *t);
    if (!t) abort();
    load(directory, name, t);
    int failures_before = failures;

    Buffer input = {0};
    append(&input, "{\"ammunition\":%s,\"rifle\":%s,\"atmosphere\":%s}", t->ammunition, t->rifle,
           t->atmosphere);
    char *zero = call(bc_calculate_zero, "bc_calculate_zero", input.text);
    char zero_drop[FIELD];
    if (!zero || !string_property(zero, NULL, "zeroDropAdjustment", zero_drop, sizeof zero_drop)) {
        CHECK(0, "%s: no zero", name);
        bc_free_string(zero);
        free(input.text);
        free(t);
        return;
    }
    bc_free_string(zero);

    input.length = 0;
    append(&input,
           "{\"ammunition\":%s,\"rifle\":%s,\"atmosphere\":%s,\"shot\":{\"step\":\"50yd\","
           "\"maximumDistance\":\"%dyd\",\"zeroDropAdjustment\":\"%s\"",
           t->ammunition, t->rifle, t->atmosphere, maximum_yards, zero_drop);
    if (t->has_shot) {
        append(&input, ",\"shotAngle\":\"%s\",\"cantAngle\":\"%s\"", t->shot_angle,
               t->cant_angle);
        if (coriolis && t->azimuth[0]) append(&input, ",\"barrelAzimuth\":\"%s\"", t->azimuth);
        if (coriolis && t->latitude[0]) append(&input, ",\"latitude\":\"%s\"", t->latitude);
    }
    append(&input, "},\"wind\":[%s]}", with_wind && t->wind[0] ? t->wind : "");
    char *trajectory = call(bc_calculate_trajectory, "bc_calculate_trajectory", input.text);
    free(input.text);
    if (!trajectory) {
        free(t);
        return;
    }

    /* the rows: one object per "distance" property */
    int count = 0;
    const char *point = strstr(trajectory, "\"distance\":\"");
    while (point) {
        const char *next = strstr(point + 1, "\"distance\":\"");
        if (count < t->row_count) {
            const Row *e = &t->rows[count];
            char distance[FIELD], drop[FIELD], windage[FIELD], velocity[FIELD];
            if (!string_property(point, next, "distance", distance, FIELD) ||
                !string_property(point, next, "drop", drop, FIELD) ||
                !string_property(point, next, "windage", windage, FIELD) ||
                !string_property(point, next, "velocity", velocity, FIELD)) {
                CHECK(0, "%s: row %d is incomplete", name, count);
            } else {
                double d = value(e->distance, e->distance_unit);
                CHECK(near(value(distance, e->distance_unit), d, d * tolerance.velocity),
                      "%s: distance @%s: got %s", name, e->distance, distance);
                double v = value(e->velocity, e->velocity_unit);
                CHECK(near(value(velocity, e->velocity_unit), v, v * tolerance.velocity),
                      "%s: velocity @%s: expected %s, got %s", name, e->distance, e->velocity,
                      velocity);
                double drop_tolerance =
                    fmax(moa_in_inches(tolerance.drop_moa, e->distance), tolerance.minimum_inch);
                CHECK(near(value(drop, "in"), value(e->drop, "in"), drop_tolerance),
                      "%s: drop @%s: expected %s ± %gin, got %s", name, e->distance, e->drop,
                      drop_tolerance, drop);
                double windage_tolerance = fmax(
                    moa_in_inches(tolerance.windage_moa, e->distance), tolerance.minimum_inch);
                CHECK(near(value(windage, "in"), value(e->windage, "in"), windage_tolerance),
                      "%s: windage @%s: expected %s ± %gin, got %s", name, e->distance,
                      e->windage, windage_tolerance, windage);
            }
        }
        count++;
        point = next;
    }
    CHECK(count == t->row_count, "%s: %d rows, expected %d", name, count, t->row_count);
    bc_free_string(trajectory);
    printf("%-26s %3d rows  %s\n", name, count, failures == failures_before ? "ok" : "FAILED");
    free(t);
}

/* ---- the calling convention from C --------------------------------------------------------- */

static void calling_convention(void) {
    CHECK(strlen(bc_version()) > 0, "version");
    CHECK(strcmp(bc_status_code(BC_STATUS_OK), "OK") == 0, "OK");
    CHECK(strcmp(bc_status_code(BC_STATUS_INVALID_MEASUREMENT), "INVALID_MEASUREMENT") == 0,
          "INVALID_MEASUREMENT");
    CHECK(strcmp(bc_status_code(12345), "UNKNOWN_STATUS") == 0, "unknown status");

    char *output = NULL;
    BcStatus status = bc_convert_measurement("100yd", "m", &output);
    CHECK(status == BC_STATUS_OK && strcmp(output, "91.44m") == 0, "convert: %s", output);
    bc_free_string(output);

    output = NULL;
    status = bc_calculate_zero("{\"ammunition\":{}}", &output);
    CHECK(status == BC_STATUS_INVALID_INPUT && output && strncmp(output, "input: ", 7) == 0,
          "bad JSON: %s %s", bc_status_code(status), output);
    bc_free_string(output);

    output = NULL;
    status = bc_calculate_zero(NULL, &output);
    CHECK(status == BC_STATUS_INVALID_INPUT, "NULL input");
    bc_free_string(output);
    CHECK(bc_calculate_zero("{}", NULL) == BC_STATUS_INVALID_INPUT, "NULL output");
    bc_free_string(NULL);

    output = NULL;
    status = bc_mil_dot_reticle(&output);
    char *svg = NULL;
    BcStatus svg_status = bc_draw_reticle_svg(output, "{\"width\":\"100px\",\"height\":\"100px\"}",
                                              &svg);
    CHECK(status == BC_STATUS_OK && svg_status == BC_STATUS_OK && strstr(svg, "<svg"),
          "Mil-Dot SVG: %s", svg);
    bc_free_string(output);
    bc_free_string(svg);
    printf("%-26s           %s\n", "calling convention", failures ? "FAILED" : "ok");
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "usage: %s <tests/data/reference directory>\n", argv[0]);
        return 2;
    }
    const char *directory = argv[1];
    printf("ballistic-calculator %s\n", bc_version());
    calling_convention();

    /* C# TrajectoryTest: (name, velocity accuracy, drop MOA, windage MOA), to 1000 yd */
    static const struct {
        const char *name;
        double velocity, drop_moa, windage_moa;
    } trajectory_tests[] = {
        {"g1_nowind", 0.0015, 0.1, 0.05},  {"g1_nowind_up", 0.0015, 0.2, 0.05},
        {"g1_nowind_up_supersonic", 0.0015, 0.1, 0.05},
        {"g1_twist", 0.0015, 0.1, 0.015},  {"g7_nowind", 0.0015, 0.1, 0.05},
        {"g1_wind", 0.0015, 0.1, 0.1},     {"g1_wind_hot", 0.0015, 0.1, 0.1},
        {"g1_wind_cold", 0.0015, 0.1, 0.05},
    };
    for (size_t i = 0; i < sizeof trajectory_tests / sizeof trajectory_tests[0]; i++) {
        Tolerance tolerance = {trajectory_tests[i].velocity, trajectory_tests[i].drop_moa,
                               trajectory_tests[i].windage_moa, 0.001};
        run_template(directory, trajectory_tests[i].name, 1000, 0, 1, tolerance);
    }

    /* C# CoriolisTrajectoryTest: against Ballistic Explorer, to 2000 yd, no wind */
    static const char *coriolis_tests[] = {"be_coriolis_off",  "be_coriolis_north",
                                           "be_coriolis_east", "be_coriolis_west",
                                           "be_coriolis_pole", "be_coriolis_south"};
    for (size_t i = 0; i < sizeof coriolis_tests / sizeof coriolis_tests[0]; i++) {
        Tolerance tolerance = {0.005, 0.4, 0.05, 0.001};
        run_template(directory, coriolis_tests[i], 2000, 1, 0, tolerance);
    }

    if (failures) {
        printf("FAILED: %d check(s)\n", failures);
        return 1;
    }
    printf("PASS\n");
    return 0;
}
