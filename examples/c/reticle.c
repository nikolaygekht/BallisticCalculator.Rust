/*
 * Reticles: draws the Mil-Dot reticle as SVG with the bullet drop compensator labels and a
 * target, reads a .reticle file of the C# application and draws it, builds a reticle of every
 * element kind in code, saves it as .reticle and draws it; dials a come-up on a custom turret
 * scale.
 *
 *   make -C examples/c && examples/c/build/reticle [output folder]
 *
 * The same sample exists in Rust (crates/ballistic-calculator/examples/reticle.rs) and in
 * JavaScript (examples/js/node/reticle.mjs); all three print the same text and write the same
 * files. Open the .svg files in a browser.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "common.h"

/* The trajectory the BDC labels and the targets are drawn for: .308 Win 175 gr, zero 100 yd,
   a row every 5 yd (use 25 yd or less for the BDC) to 1000 yd. */
static cJSON *trajectory(void) {
    cJSON *rifle = cJSON_CreateObject();
    cJSON_AddItemToObject(rifle, "sight", strings("sightHeight", "1.5in", NULL));
    cJSON_AddItemToObject(rifle, "zero", strings("distance", "100yd", NULL));
    cJSON *input = cJSON_CreateObject();
    cJSON_AddItemToObject(input, "ammunition",
                          strings("weight", "175gr", "ballisticCoefficient", "0.243G7",
                                  "muzzleVelocity", "2600ft/s", NULL));
    cJSON_AddItemToObject(input, "rifle", rifle);
    cJSON *zero = call(bc_calculate_zero, input);
    cJSON_AddItemToObject(input, "shot",
                          strings("step", "5yd", "maximumDistance", "1000yd", "zeroDropAdjustment",
                                  text_of(zero, "zeroDropAdjustment"), NULL));
    cJSON *result = call(bc_calculate_trajectory, input);
    cJSON_Delete(zero);
    cJSON_Delete(input);
    return result;
}

/* Draws a reticle as an SVG document 400 px wide: the reticle, the far BDC labels (in yards,
   zero 100 yd, blue), and the targets (pairs of size and distance, red by default). The
   trajectory is passed as bc_calculate_trajectory returns it. Free the result with
   bc_free_string. */
static char *draw(const cJSON *reticle, const char *title, const cJSON *points,
                  const char *const *targets, int target_count) {
    cJSON *options = strings("title", title, "width", "400px", "height", "400px", NULL);
    if (cJSON_GetArraySize(cJSON_GetObjectItemCaseSensitive(reticle, "bulletDropCompensator")) > 0) {
        cJSON *bdc = strings("zero", "100yd", "units", "yd", "color", "blue", NULL);
        cJSON_AddFalseToObject(bdc, "near");
        cJSON_AddItemReferenceToObject(bdc, "trajectory", (cJSON *)points);
        cJSON_AddItemToObject(options, "bdc", bdc);
    }
    cJSON *list = cJSON_AddArrayToObject(options, "targets");
    for (int i = 0; i < target_count; i++) {
        cJSON *target = strings("size", targets[2 * i], "distance", targets[2 * i + 1], NULL);
        cJSON_AddItemReferenceToObject(target, "trajectory", (cJSON *)points);
        cJSON_AddItemToArray(list, target);
    }
    /* two JSON arguments: the reticle and the options */
    char *reticle_json = cJSON_PrintUnformatted(reticle);
    char *options_json = cJSON_PrintUnformatted(options);
    char *svg = NULL;
    check(bc_draw_reticle_svg(reticle_json, options_json, &svg), &svg, "bc_draw_reticle_svg");
    cJSON_free(reticle_json);
    cJSON_free(options_json);
    cJSON_Delete(options);
    return svg;
}

/* Prints the BDC labels of an SVG document: the texts drawn in blue. */
static void print_labels(const char *svg) {
    const char *separator = "";
    for (const char *p = strstr(svg, "<text "); p; p = strstr(p + 1, "<text ")) {
        const char *start = strchr(p, '>'), *end = strstr(p, "</text>");
        const char *blue = strstr(p, "fill=\"blue\"");
        if (!start || !end || !blue || blue > start) continue;
        printf("%s%.*s", separator, (int)(end - start - 1), start + 1);
        separator = ", ";
    }
    printf("\n");
}

/* An angular position in MOA. Coordinates are angles, x to the right and y up from the zero
   point. */
static cJSON *moa(double x, double y) {
    char tx[32], ty[32];
    snprintf(tx, sizeof tx, "%gmoa", x);
    snprintf(ty, sizeof ty, "%gmoa", y);
    return strings("x", tx, "y", ty, NULL);
}

static cJSON *line(double x0, double y0, double x1, double y1, const char *width) {
    cJSON *l = strings("type", "line", NULL);
    cJSON_AddItemToObject(l, "start", moa(x0, y0));
    cJSON_AddItemToObject(l, "end", moa(x1, y1));
    cJSON_AddStringToObject(l, "lineWidth", width);
    return l;
}

static cJSON *step(const char *type, double x, double y) {
    cJSON *s = strings("type", type, NULL);
    cJSON_AddItemToObject(s, "position", moa(x, y));
    return s;
}

/* A reticle with every kind of element, defined in code (the JSON of the engine). */
static cJSON *sample_reticle(void) {
    cJSON *reticle = strings("name", "Sample duplex", NULL);
    cJSON_AddItemToObject(reticle, "size", moa(40, 40));
    cJSON_AddItemToObject(reticle, "zero", moa(20, 20)); /* from the top-left corner: the center */
    cJSON *elements = cJSON_AddArrayToObject(reticle, "elements");
    /* thick posts and a thin cross */
    cJSON_AddItemToArray(elements, line(-20, 0, -5, 0, "1moa"));
    cJSON_AddItemToArray(elements, line(20, 0, 5, 0, "1moa"));
    cJSON_AddItemToArray(elements, line(0, -20, 0, -5, "1moa"));
    cJSON_AddItemToArray(elements, line(0, 20, 0, 5, "1moa"));
    cJSON_AddItemToArray(elements, line(-5, 0, 5, 0, "0.1moa"));
    cJSON_AddItemToArray(elements, line(0, -5, 0, 5, "0.1moa"));
    /* a center dot and a dashed range circle */
    cJSON *dot = strings("type", "circle", "radius", "0.25moa", NULL);
    cJSON_AddItemToObject(dot, "center", moa(0, 0));
    cJSON_AddTrueToObject(dot, "fill");
    cJSON_AddItemToArray(elements, dot);
    cJSON *ring = strings("type", "circle", "radius", "10moa", "lineWidth", "0.1moa", "color",
                          "gray", "lineStyle", "dashed", NULL);
    cJSON_AddItemToObject(ring, "center", moa(0, 0));
    cJSON_AddItemToArray(elements, ring);
    /* a framed caption */
    cJSON *frame = strings("type", "rectangle", "lineWidth", "0.1moa", NULL);
    cJSON_AddItemToObject(frame, "topLeft", moa(-19, 19));
    cJSON_AddItemToObject(frame, "size", moa(12, 3));
    cJSON_AddItemToArray(elements, frame);
    cJSON *caption = strings("type", "text", "textHeight", "2moa", "text", "SAMPLE", "anchor",
                             "left", "color", "navy", NULL);
    cJSON_AddItemToObject(caption, "position", moa(-18, 16.5));
    cJSON_AddItemToArray(elements, caption);
    /* a red chevron closed by an arc */
    cJSON *chevron = strings("type", "path", "color", "red", "lineWidth", "0.2moa", NULL);
    cJSON *path = cJSON_AddArrayToObject(chevron, "elements");
    cJSON_AddItemToArray(path, step("moveTo", -2, -9));
    cJSON_AddItemToArray(path, step("lineTo", 0, -7));
    cJSON_AddItemToArray(path, step("lineTo", 2, -9));
    cJSON *arc = step("arc", -2, -9);
    cJSON_AddStringToObject(arc, "radius", "2.5moa");
    cJSON_AddTrueToObject(arc, "clockwise");
    cJSON_AddFalseToObject(arc, "majorArc");
    cJSON_AddItemToArray(path, arc);
    cJSON_AddItemToArray(elements, chevron);
    /* bullet drop compensator points on the lower thin line */
    cJSON *bdc = cJSON_AddArrayToObject(reticle, "bulletDropCompensator");
    const double ys[] = {-2, -3.5, -5};
    for (int i = 0; i < 3; i++) {
        cJSON *point = strings("textOffset", "2moa", "textHeight", "1.2moa", NULL);
        cJSON_AddItemToObject(point, "position", moa(0, ys[i]));
        cJSON_AddItemToArray(bdc, point);
    }
    return reticle;
}

/* A custom turret scale (a reticle keeps it as its verticalScale), zeroed (at 100 yd) on "1". */
static cJSON *turret_scale(void) {
    cJSON *scale = strings("name", "Range drum", "zeroMark", "1", NULL);
    cJSON *marks = cJSON_AddArrayToObject(scale, "marks");
    const char *names[] = {"1", "2", "3", "4", "5"};
    const char *angles[] = {"0mrad", "0.8mrad", "2.2mrad", "3.9mrad", "5.9mrad"};
    for (int i = 0; i < 5; i++)
        cJSON_AddItemToArray(marks, strings("name", names[i], "angle", angles[i], NULL));
    return scale;
}

static int count(const cJSON *reticle, const char *name) {
    return cJSON_GetArraySize(cJSON_GetObjectItemCaseSensitive(reticle, name));
}

int main(int argc, char **argv) {
    const char *out = output_dir(argc, argv);
    cJSON *points = trajectory();

    /* 1. the built-in Mil-Dot reticle with the far BDC and an 18 in target at 500 yd */
    char *output = NULL;
    cJSON *mil_dot = cJSON_Parse(check(bc_mil_dot_reticle(&output), &output, "bc_mil_dot_reticle"));
    bc_free_string(output);
    const char *mil_dot_targets[] = {"18in", "500yd"};
    char *svg = draw(mil_dot, "Mil-Dot", points, mil_dot_targets, 1);
    save(out, "mildot.svg", svg);
    printf("%s: %d elements, %d BDC points\n", text_of(mil_dot, "name"), count(mil_dot, "elements"),
           count(mil_dot, "bulletDropCompensator"));
    printf("  mildot.svg: %zu bytes, BDC labels (yd): ", strlen(svg));
    print_labels(svg);
    bc_free_string(svg);

    /* 2. a .reticle file of the C# application */
    char *file = read_data("bdc.reticle");
    cJSON *bdc = call_with_text(bc_read_reticle, file);
    free(file);
    const cJSON *size = cJSON_GetObjectItemCaseSensitive(bdc, "size");
    printf("%s: %s x %s, %d elements, %d BDC points\n", text_of(bdc, "name"), text_of(size, "x"),
           text_of(size, "y"), count(bdc, "elements"), count(bdc, "bulletDropCompensator"));
    const char *bdc_targets[] = {"10in", "300yd", "10in", "600yd"};
    svg = draw(bdc, text_of(bdc, "name"), points, bdc_targets, 2);
    save(out, "bdc.svg", svg);
    printf("  bdc.svg: %zu bytes, BDC labels (yd): ", strlen(svg));
    print_labels(svg);
    bc_free_string(svg);

    /* 3. a reticle defined in code, saved as .reticle, read back and drawn */
    cJSON *sample = sample_reticle();
    char *text = call_to_text(bc_write_reticle, sample);
    save(out, "sample.reticle", text);
    cJSON *back = call_with_text(bc_read_reticle, text);
    char *again = call_to_text(bc_write_reticle, back);
    printf("%s: %d elements, %d BDC points\n", text_of(back, "name"), count(back, "elements"),
           count(back, "bulletDropCompensator"));
    printf("  sample.reticle: %zu bytes, written again: %s\n", strlen(text),
           strcmp(again, text) == 0 ? "identical" : "DIFFERENT");
    svg = draw(back, text_of(back, "name"), points, NULL, 0);
    save(out, "sample.svg", svg);
    printf("  sample.svg: %zu bytes, BDC labels (yd): ", strlen(svg));
    print_labels(svg);

    /* 4. the turret setting for the 500 yd come-up on a custom turret scale, and back from the
          setting to its adjustment */
    cJSON *scale = turret_scale();
    /* the row at 500 yd (a row every 5 yd from the muzzle); the come-up is the drop adjustment
       with the sign inverted */
    double come_up =
        -value(text_of(cJSON_GetArrayItem(points, 100), "dropAdjustment"), "mrad");
    char adjustment[64];
    snprintf(adjustment, sizeof adjustment, "%.17gmrad", come_up);
    cJSON *input = strings("adjustment", adjustment, "clickValue", "0.1mrad", NULL);
    cJSON_AddItemReferenceToObject(input, "scale", scale);
    cJSON *setting = call(bc_turret_setting, input);
    const char *mark = text_of(cJSON_GetObjectItemCaseSensitive(setting, "mark"), "name");
    int clicks = (int)number_of(setting, "clicks", 0);
    printf("Range drum: 500 yd needs %s mrad: mark %s %+d clicks = %s mrad, %s mrad off\n",
           fixed(come_up, 2), mark, clicks,
           fixed(value(text_of(setting, "adjustment"), "mrad"), 2),
           fixed(value(text_of(setting, "remainder"), "mrad"), 3));
    cJSON *back_input = strings("mark", mark, "clickValue", "0.1mrad", NULL);
    cJSON_AddNumberToObject(back_input, "clicks", clicks);
    cJSON_AddItemReferenceToObject(back_input, "scale", scale);
    cJSON *back_adjustment = call(bc_turret_adjustment, back_input);
    printf("  mark %s %+d clicks: %s mrad\n", mark, clicks,
           fixed(value(text_of(back_adjustment, "adjustment"), "mrad"), 2));
    cJSON_Delete(back_adjustment);
    cJSON_Delete(back_input);
    cJSON_Delete(setting);
    cJSON_Delete(input);
    cJSON_Delete(scale);

    bc_free_string(svg);
    bc_free_string(again);
    bc_free_string(text);
    cJSON_Delete(back);
    cJSON_Delete(sample);
    cJSON_Delete(bdc);
    cJSON_Delete(mil_dot);
    cJSON_Delete(points);
    return 0;
}
