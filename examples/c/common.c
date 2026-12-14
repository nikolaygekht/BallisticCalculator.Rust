/* Helpers shared by the C samples; see common.h. */
#include "common.h"

#include <errno.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

#ifndef DATA_DIR
#define DATA_DIR "examples/data"
#endif

/* ---- calling the library ---------------------------------------------------------------- */

char *check(BcStatus status, char **output, const char *what) {
    if (status != BC_STATUS_OK) {
        fprintf(stderr, "%s: %s: %s\n", what, bc_status_code(status), *output ? *output : "");
        bc_free_string(*output);
        exit(1);
    }
    return *output;
}

static cJSON *parse(char *text, const char *what) {
    cJSON *json = cJSON_Parse(text);
    bc_free_string(text);
    if (!json) {
        fprintf(stderr, "%s: the result is not JSON\n", what);
        exit(1);
    }
    return json;
}

char *call_to_text(BcFunction f, const cJSON *input) {
    char *json = cJSON_PrintUnformatted(input);
    char *output = NULL;
    BcStatus status = f(json, &output);
    cJSON_free(json);
    return check(status, &output, "call");
}

cJSON *call(BcFunction f, const cJSON *input) {
    return parse(call_to_text(f, input), "call");
}

cJSON *call_with_text(BcFunction f, const char *text) {
    char *output = NULL;
    return parse(check(f(text, &output), &output, "call"), "call");
}

double value(const char *measurement, const char *unit) {
    double result = 0;
    char *message = NULL;
    check(bc_measurement_value(measurement, unit, &result, &message), &message, measurement);
    return result;
}

/* ---- building and reading JSON ------------------------------------------------------------ */

cJSON *strings(const char *name, ...) {
    cJSON *object = cJSON_CreateObject();
    va_list args;
    va_start(args, name);
    for (; name; name = va_arg(args, const char *)) {
        cJSON_AddStringToObject(object, name, va_arg(args, const char *));
    }
    va_end(args);
    return object;
}

const char *text_of(const cJSON *object, const char *name) {
    const cJSON *item = cJSON_GetObjectItemCaseSensitive(object, name);
    return cJSON_IsString(item) ? item->valuestring : NULL;
}

double number_of(const cJSON *object, const char *name, double fallback) {
    const cJSON *item = cJSON_GetObjectItemCaseSensitive(object, name);
    return cJSON_IsNumber(item) ? item->valuedouble : fallback;
}

/* ---- files -------------------------------------------------------------------------------- */

static char *read_file(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        perror(path);
        exit(1);
    }
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    char *text = malloc((size_t)size + 1);
    if (!text || fread(text, 1, (size_t)size, f) != (size_t)size) {
        perror(path);
        exit(1);
    }
    text[size] = 0;
    fclose(f);
    return text;
}

char *read_data(const char *name) {
    char path[4096];
    snprintf(path, sizeof path, "%s/%s", DATA_DIR, name);
    return read_file(path);
}

/* mkdir -p */
static void make_dirs(const char *dir) {
    char path[4096];
    snprintf(path, sizeof path, "%s", dir);
    for (char *p = path + 1; *p; p++) {
        if (*p == '/') {
            *p = 0;
            mkdir(path, 0777);
            *p = '/';
        }
    }
    if (mkdir(path, 0777) != 0 && errno != EEXIST) {
        perror(path);
        exit(1);
    }
}

const char *output_dir(int argc, char **argv) {
    static char dir[4096];
    if (argc > 1) {
        snprintf(dir, sizeof dir, "%s", argv[1]);
    } else {
        const char *tmp = getenv("TMPDIR");
        snprintf(dir, sizeof dir, "%s/ballistic-calculator-examples/c", tmp && *tmp ? tmp : "/tmp");
    }
    make_dirs(dir);
    return dir;
}

void save(const char *dir, const char *name, const char *text) {
    char path[4096];
    snprintf(path, sizeof path, "%s/%s", dir, name);
    FILE *f = fopen(path, "wb");
    if (!f || fwrite(text, 1, strlen(text), f) != strlen(text) || fclose(f) != 0) {
        perror(path);
        exit(1);
    }
}

/* ---- printing ----------------------------------------------------------------------------- */

const char *fixed(double value, int decimals) {
    static char buffers[16][64];
    static int next = 0;
    char *text = buffers[next];
    next = (next + 1) % 16;
    snprintf(text, sizeof buffers[0], "%.*f", decimals, value);
    if (text[0] == '-' && strspn(text + 1, "0.") == strlen(text + 1)) {
        memmove(text, text + 1, strlen(text));
    }
    return text;
}

const char *or_dash(const char *text) {
    return text && *text ? text : "-";
}
