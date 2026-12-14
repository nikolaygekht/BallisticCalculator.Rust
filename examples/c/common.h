/*
 * Helpers shared by the C samples: calling the library with cJSON objects, the sample files,
 * the output folder, and the number format of the printed tables (the same in the Rust, JS
 * and C samples).
 */
#ifndef SAMPLES_COMMON_H
#define SAMPLES_COMMON_H

#include "ballistic_calculator.h"
#include "cJSON.h"

/* ---- calling the library ---------------------------------------------------------------- */

/* A C API function of one text argument: JSON (or the text of a file) in, text out. */
typedef BcStatus (*BcFunction)(const char *input, char **output);

/* Calls a JSON-in / JSON-out function: prints `input`, calls `f`, parses the result. On an
   error prints the code and the message and exits (a sample has nothing better to do; an
   application would report it). Free the result with cJSON_Delete. */
cJSON *call(BcFunction f, const cJSON *input);

/* Calls a JSON-in / text-out function (bc_write_*): the text, freed with bc_free_string. */
char *call_to_text(BcFunction f, const cJSON *input);

/* Calls a text-in / JSON-out function (bc_read_*). */
cJSON *call_with_text(BcFunction f, const char *text);

/* Checks the status of a call; on an error prints it with the message in `*output` and
   exits. Returns `*output`. (`output` is passed by address: C does not fix the order in which
   arguments are evaluated, so `check(f(&out), out, ...)` could read `out` before `f` runs.) */
char *check(BcStatus status, char **output, const char *what);

/* The number of a measurement in a unit (bc_measurement_value): value("100yd", "m") = 91.44. */
double value(const char *measurement, const char *unit);

/* ---- building and reading JSON ------------------------------------------------------------

   Note: cJSON prints a number with 15 significant digits when that reads back within a relative
   tolerance of DBL_EPSILON, so a number may come back one bit off after a round trip through
   cJSON (not seen with the numbers of these samples). The library's results print every number
   exactly; to pass one on untouched (a drag table's points), keep its JSON text and insert it
   with cJSON_AddRawToObject, as drag_table.c does. Measurements are strings: not affected. */

/* An object of string properties: strings("weight", "175gr", "muzzleVelocity", "2600ft/s",
   NULL). */
cJSON *strings(const char *name, ...);

/* The string property `name` of an object, or NULL when it is missing (or not a string). */
const char *text_of(const cJSON *object, const char *name);

/* The number property `name` of an object, or `fallback` when it is missing. */
double number_of(const cJSON *object, const char *name, double fallback);

/* ---- files -------------------------------------------------------------------------------- */

/* The text of a sample file of examples/data/ (DATA_DIR, set by the Makefile). Free it. */
char *read_data(const char *name);

/* The folder for the files a sample writes: argv[1], or $TMPDIR (or /tmp) +
   /ballistic-calculator-examples/c. Created if missing. */
const char *output_dir(int argc, char **argv);

/* Writes a text file into the output folder. */
void save(const char *dir, const char *name, const char *text);

/* ---- printing ----------------------------------------------------------------------------- */

/* `value` with `decimals` digits after the point, never "-0"; returns one of 16 rotating
   static buffers, so a printf may use up to 16 of them. */
const char *fixed(double value, int decimals);

/* `text`, or "-" when it is NULL or empty. */
const char *or_dash(const char *text);

#endif
