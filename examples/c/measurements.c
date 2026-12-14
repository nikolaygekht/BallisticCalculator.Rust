/*
 * Measurements: in the C API every measurement is a string, a number and a unit ("100yd",
 * "2600ft/s", "68°F"). bc_convert_measurement converts it to another unit of its kind,
 * bc_measurement_value gives the number in a unit; every function returns a status, and the
 * message of an error comes through the output string. Also the version and the status codes.
 *
 *   make -C examples/c && examples/c/build/measurements
 *
 * Rust has typed measurements instead (crates/ballistic-calculator/examples/measurements.rs);
 * JavaScript uses the same strings (examples/js/node/measurements.mjs).
 */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "common.h"

/* Converts and prints; returns the status. */
static BcStatus convert(const char *measurement, const char *unit) {
    char *output = NULL;
    BcStatus status = bc_convert_measurement(measurement, unit, &output);
    if (status == BC_STATUS_OK)
        printf("%s = %s\n", measurement, output);
    else
        printf("error %s (%d): %s\n", bc_status_code(status), (int)status, output);
    bc_free_string(output); /* the result or the message: always free it (NULL is fine) */
    return status;
}

int main(void) {
    printf("ballistic-calculator %s\n", bc_version()); /* a static string: not freed */

    /* 1. convert: the result is a measurement string again, in full precision */
    convert("600yd", "m");
    printf("600yd = %s m\n", fixed(value("600yd", "m"), 2));

    /* 2. the angular units of the shooter: MOA, mrad, NATO mil, inches per 100 yards */
    const char *units[] = {"mrad", "mil", "in/100yd"};
    for (int i = 0; i < 3; i++)
        printf("0.25 MOA = %s %s\n", fixed(value("0.25moa", units[i]), 4), units[i]);
    /* the size an angle covers at a distance: tan(angle) · distance */
    printf("one click at 600 yd: %s in\n",
           fixed(tan(value("0.25moa", "rad")) * value("600yd", "in"), 3));

    /* 3. other kinds the calculator uses; a unit may have several names ("ft-lb" = "ft·lb") */
    printf("2600ft/s = %s m/s\n", fixed(value("2600ft/s", "m/s"), 1));
    convert("68°F", "°C");
    printf("29.92inHg = %s hPa\n", fixed(value("29.92inHg", "hPa"), 2));
    printf("175gr = %s g\n", fixed(value("175gr", "g"), 3));
    printf("2626ft-lb = %s J\n", fixed(value("2626ft-lb", "J"), 0));

    /* 4. the text form follows the .NET invariant grammar: group separators, exponents */
    convert("1,000.5yd", "yd");
    printf("1.5mrad is %.15g MOA\n", value("1.5mrad", "moa"));

    /* 5. errors: a status and a message */
    convert("100xyz", "m");
    convert("100yd", "kg");
    double result = 0;
    char *message = NULL;
    BcStatus status = bc_measurement_value("100yd", "kg", &result, &message);
    printf("bc_measurement_value: %s: %s\n", bc_status_code(status), message);
    bc_free_string(message);

    /* every status code */
    printf("status codes:");
    for (int code = 0; code < 100; code++) {
        const char *name = bc_status_code(code);
        if (strcmp(name, "UNKNOWN_STATUS") != 0)
            printf(" %d=%s", code, name);
    }
    printf("\n");
    return 0;
}
