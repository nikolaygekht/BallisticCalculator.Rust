/*
 * Ammunition files: reads a legacy .ammo and a current .ammox file of the C# application,
 * looks the caliber and the bullet type up in the standard dictionaries, saves an entry as
 * .ammox, and calculates with the ammunition read from the files.
 *
 *   make -C examples/c && examples/c/build/ammunition [output folder]
 *
 * The same sample exists in Rust (crates/ballistic-calculator/examples/ammunition.rs) and in
 * JavaScript (examples/js/node/ammunition.mjs); all three print the same text and write the
 * same file.
 */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "common.h"

static cJSON *calibers; /* bc_ammunition_calibers: [{ typeOfAmmunition, bulletDiameter, name, alternativeNames }] */
static cJSON *types;    /* bc_ammunition_types: [{ abbreviation, name }] */

static void print_entry(const char *file, const cJSON *entry) {
    const cJSON *a = cJSON_GetObjectItemCaseSensitive(entry, "ammunition");
    printf("%s:\n", file);
    printf("  name:            %s\n", text_of(entry, "name"));
    printf("  source:          %s\n", or_dash(text_of(entry, "source")));
    printf("  caliber:         %s\n", or_dash(text_of(entry, "caliber")));
    printf("  bullet type:     %s\n", or_dash(text_of(entry, "ammunitionType")));
    printf("  barrel length:   %s\n", or_dash(text_of(entry, "barrelLength")));
    printf("  bullet weight:   %s\n", text_of(a, "weight"));
    printf("  BC:              %s\n", text_of(a, "ballisticCoefficient"));
    printf("  muzzle velocity: %s\n", text_of(a, "muzzleVelocity"));
    printf("  bullet diameter: %s\n", or_dash(text_of(a, "bulletDiameter")));
    printf("  bullet length:   %s\n", or_dash(text_of(a, "bulletLength")));
}

/* Whether a caliber has the name or the alternative name. */
static int caliber_is(const cJSON *caliber, const char *name) {
    if (strcmp(text_of(caliber, "name"), name) == 0) return 1;
    const cJSON *alternative;
    cJSON_ArrayForEach(alternative, cJSON_GetObjectItemCaseSensitive(caliber, "alternativeNames")) {
        if (strcmp(alternative->valuestring, name) == 0) return 1;
    }
    return 0;
}

/* Prints a caliber of the dictionary found by its name or one of its alternative names. */
static int print_caliber(const char *name) {
    const cJSON *c;
    cJSON_ArrayForEach(c, calibers) {
        if (!caliber_is(c, name)) continue;
        printf("  caliber %s: %s %s, bullet diameter %s in, also known as: ", name,
               text_of(c, "typeOfAmmunition"), text_of(c, "name"),
               fixed(value(text_of(c, "bulletDiameter"), "in"), 3));
        const cJSON *alternatives = cJSON_GetObjectItemCaseSensitive(c, "alternativeNames");
        if (cJSON_GetArraySize(alternatives) == 0) printf("-");
        const cJSON *alternative;
        int first = 1;
        cJSON_ArrayForEach(alternative, alternatives) {
            printf("%s%s", first ? "" : ", ", alternative->valuestring);
            first = 0;
        }
        printf("\n");
        return 1;
    }
    return 0;
}

/* Prints what the dictionaries know about the caliber and the bullet type of an entry: the
   caliber by its name, or else the calibers with the same bullet diameter. */
static void print_dictionary_data(const cJSON *entry) {
    const char *caliber = text_of(entry, "caliber");
    if (caliber && !print_caliber(caliber)) printf("  caliber %s: not in the dictionary\n", caliber);
    const char *diameter = text_of(cJSON_GetObjectItemCaseSensitive(entry, "ammunition"), "bulletDiameter");
    if (diameter) {
        double inches = value(diameter, "in");
        int count = 0;
        char names[1024] = "";
        const cJSON *c;
        cJSON_ArrayForEach(c, calibers) {
            if (strcmp(text_of(c, "typeOfAmmunition"), "rifle") != 0) continue;
            if (fabs(value(text_of(c, "bulletDiameter"), "in") - inches) >= 0.001) continue;
            if (count < 4) {
                if (count) strcat(names, ", ");
                strncat(names, text_of(c, "name"), sizeof names - strlen(names) - 1);
            }
            count++;
        }
        printf("  rifle calibers with a %s in bullet: %d (%s, ...)\n", fixed(inches, 3), count, names);
    }
    const char *type = text_of(entry, "ammunitionType");
    if (type) {
        const cJSON *t;
        cJSON_ArrayForEach(t, types) {
            if (strcmp(text_of(t, "abbreviation"), type) == 0) {
                printf("  bullet type %s: %s\n", type, text_of(t, "name"));
                return;
            }
        }
        printf("  bullet type %s: not in the dictionary\n", type);
    }
}

static int count_type(const char *type) {
    int count = 0;
    const cJSON *c;
    cJSON_ArrayForEach(c, calibers) count += strcmp(text_of(c, "typeOfAmmunition"), type) == 0;
    return count;
}

/* Zeroes a rifle at 100 yd and calculates every 100 yd to 600 yd. */
static cJSON *trajectory(const cJSON *ammunition) {
    cJSON *rifle = cJSON_CreateObject();
    cJSON_AddItemToObject(rifle, "sight", strings("sightHeight", "1.5in", NULL));
    cJSON_AddItemToObject(rifle, "zero", strings("distance", "100yd", NULL));
    cJSON *input = cJSON_CreateObject();
    cJSON_AddItemReferenceToObject(input, "ammunition", (cJSON *)ammunition);
    cJSON_AddItemToObject(input, "rifle", rifle);
    cJSON *zero = call(bc_calculate_zero, input);
    cJSON_AddItemToObject(input, "shot",
                          strings("step", "100yd", "maximumDistance", "600yd", "zeroDropAdjustment",
                                  text_of(zero, "zeroDropAdjustment"), NULL));
    cJSON *result = call(bc_calculate_trajectory, input);
    cJSON_Delete(zero);
    cJSON_Delete(input);
    return result;
}

int main(int argc, char **argv) {
    const char *out = output_dir(argc, argv);
    char *output = NULL;
    calibers = cJSON_Parse(check(bc_ammunition_calibers(&output), &output, "calibers"));
    bc_free_string(output);
    types = cJSON_Parse(check(bc_ammunition_types(&output), &output, "types"));
    bc_free_string(output);

    /* 1. the legacy <ammo-info-ex> form (read only); the functions take and return text */
    char *file = read_data("308-amax-168gr.ammo");
    cJSON *legacy = call_with_text(bc_read_ammunition, file);
    free(file);
    print_entry("308-amax-168gr.ammo", legacy);
    print_dictionary_data(legacy);

    /* 2. saved in the current <ammunition-library-entry> form, as the C# application writes it */
    char *text = call_to_text(bc_write_ammunition, legacy);
    save(out, "308-amax-168gr.ammox", text);
    cJSON *back = call_with_text(bc_read_ammunition, text);
    char *again = call_to_text(bc_write_ammunition, back);
    printf("  saved as 308-amax-168gr.ammox (%zu bytes), read back and written again: %s\n",
           strlen(text), strcmp(again, text) == 0 ? "identical" : "DIFFERENT");
    bc_free_string(again);
    bc_free_string(text);
    cJSON_Delete(back);
    printf("\n");

    /* 3. the current form */
    file = read_data("gp11.ammox");
    cJSON *gp11 = call_with_text(bc_read_ammunition, file);
    free(file);
    print_entry("gp11.ammox", gp11);
    print_dictionary_data(gp11);
    printf("\n");

    /* 4. the dictionaries */
    printf("Dictionaries: %d calibers (%d rifle, %d pistol, %d shotgun, %d cannon), %d bullet types\n",
           cJSON_GetArraySize(calibers), count_type("rifle"), count_type("pistol"),
           count_type("shotgun"), count_type("cannon"), cJSON_GetArraySize(types));
    print_caliber("7.62x51mm NATO");
    printf("\n");

    /* 5. the ammunition of an entry goes straight into the calculation */
    cJSON *a = trajectory(cJSON_GetObjectItemCaseSensitive(legacy, "ammunition"));
    cJSON *b = trajectory(cJSON_GetObjectItemCaseSensitive(gp11, "ammunition"));
    printf("Drop (in), zero 100 yd, sight height 1.5 in, standard atmosphere:\n");
    printf(" Range  .308 A-Max    GP11\n");
    for (int i = 0; i < cJSON_GetArraySize(a); i++) {
        const cJSON *pa = cJSON_GetArrayItem(a, i), *pb = cJSON_GetArrayItem(b, i);
        printf("%6s%12s%8s\n", fixed(value(text_of(pa, "distance"), "yd"), 0),
               fixed(value(text_of(pa, "drop"), "in"), 1),
               fixed(value(text_of(pb, "drop"), "in"), 1));
    }

    cJSON_Delete(a);
    cJSON_Delete(b);
    cJSON_Delete(legacy);
    cJSON_Delete(gp11);
    cJSON_Delete(calibers);
    cJSON_Delete(types);
    return 0;
}
