/* Exact shared-corpus comparison, including uncertainty and error details. */
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain_calls.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    rm_htconv_error_detail d;
    uint64_t value;
    uint64_t sd_bits;
    int32_t code;
    int32_t flag;
    int32_t note;
    const char *arg_names;
} parity_result;
typedef struct {
    const char *name;
    int width;
    parity_result (*call)(const double *);
} parity_entry;
static uint64_t bits64(double x) {
    uint64_t u;
    memcpy(&u, &x, sizeof u);
    return u;
}
static uint64_t bits32(float x) {
    uint32_t u;
    memcpy(&u, &x, sizeof u);
    return u;
}
#include "parity_dispatch.h"
static char *split(char **rest, int delimiter) {
    char *token = *rest;
    if (!token) { return NULL; }
    char *end = strchr(token, delimiter);
    if (end) { *end = '\0'; *rest = end + 1; }
    else { *rest = NULL; }
    return token;
}
static int range_code(const char *name) {
    static const char *names[] = {"", "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"};
    for (int i = 0; i < 10; ++i) {
        if (!strcmp(name, names[i])) { return i; }
    }
    return 255;
}
static int note_code(const char *name, const char *args) {
    if (!name[0]) { return 0; }
    if (strncmp(name, "near_limit:", 11) != 0) { return -1; }
    char key[64];
    (void)snprintf(key, sizeof key, "|%s|", name + 11);
    const char *found = strstr(args, key);
    int expected = 1;
    if (found) {
        for (const char *p = args; p <= found; ++p) {
            if (*p == '|') { expected += 256; }
        }
    }
    return expected;
}
static int status_code(parity_result o, int kind, const char *flag) {
    if (!o.d.field[0]) { return kind; }
    char note[64];
    const char *field = kind == 7 ? flag + 4 : o.d.field;
    (void)snprintf(note, sizeof note, "near_limit:%s", field);
    return kind + note_code(note, o.arg_names) - 1;
}
static int output_diff(parity_result o, char **fields, const char *name) {
    int kind = 2;
    if (!strcmp(fields[2], "ok")) { kind = 0; }
    if (!strcmp(fields[2], "invalid")) { kind = 1; }
    if (!strcmp(fields[2], "bad_std_dev")) { kind = 7; }
    if (!strcmp(fields[2], "bad_correlation")) { kind = 8; }
    char detail[200];
    if (o.d.field[0]) { (void)snprintf(detail, sizeof detail, "%s: %s", o.d.field, o.d.reason); }
    else { (void)snprintf(detail, sizeof detail, "%s", o.d.reason); }
    if (o.code != status_code(o, kind, fields[4]) || o.d.code != o.code || strcmp(fields[3], detail) != 0) { return 1; }
    if (o.d.set || o.d.expected || o.d.found || o.d.index || bits64(o.d.expected_value) || bits64(o.d.found_value)) { return 1; }
    if (kind) { return 0; }
    const char *comma = strchr(fields[1], ',');
    if (!comma) { return 1; }
    if (o.value != strtoull(fields[1], NULL, 16) || o.sd_bits != strtoull(comma + 1, NULL, 16)) { return 1; }
    if (!strcmp(name + strlen(name) - 2, "_u") || strstr(name, "_propagate")) {
        return o.note != note_code(fields[4], o.arg_names);
    }
    return o.flag != range_code(fields[4]);
}
static int compare(const parity_entry *entry, char *cell) {
    char *fields[5];
    char *rest = cell;
    double a[16] = {0};
    for (int i = 0; i < 5; ++i) {
        fields[i] = split(&rest, '|');
        if (!fields[i]) { return 1; }
    }
    rest = fields[0];
    for (int i = 0; rest && i < 16; ++i) {
        const char *p = split(&rest, ',');
        if (!p) { return 1; }
        uint64_t u = strtoull(p, NULL, 16);
        memcpy(&a[i], &u, sizeof u);
    }
    if (rest) { return 1; }
    const int bad = output_diff(entry->call(a), fields, entry->name);
    if (bad) { (void)fprintf(stderr, "%s/%d: exact result mismatch\n", entry->name, entry->width); }
    return bad;
}
static int group(char *line, unsigned *seen, unsigned *cases) {
    char *rest = line;
    char *name = split(&rest, '\t');
    if (!name) { return 1; }
    char *slash = strchr(name, '/');
    if (!slash) { return 1; }
    *slash = '\0';
    const int width = !strcmp(slash + 1, "32") ? 32 : 64;
    if (width == 64 && strcmp(slash + 1, "64") != 0) { return 1; }
    for (size_t i = 0; i < sizeof entries / sizeof entries[0]; ++i) {
        if (strcmp(name, entries[i].name) != 0 || width != entries[i].width) { continue; }
        ++seen[i];
        int failed = 0;
        while (rest) {
            failed |= compare(&entries[i], split(&rest, '\t'));
            ++*cases;
        }
        return failed;
    }
    return strcmp(name,"flat_plate_laminar_local_nusselt_batch") != 0
        && strcmp(name,"petukhov_nusselt_batch") != 0
        && strcmp(name,"richardson_number_batch") != 0;
}
int main(int argc, char **argv) {
    if (argc != 2) { return 2; }
    FILE *f = fopen(argv[1], "r");
    if (!f) { return 2; }
    static char line[4 * 1024 * 1024];
    unsigned seen[sizeof entries / sizeof entries[0]] = {0};
    unsigned cases = 0;
    int failed = 0;
    while (fgets(line, sizeof line, f)) {
        if (line[0] == '#') { continue; }
        char *newline = strchr(line, '\n');
        if (newline) { *newline = '\0'; }
        failed |= group(line, seen, &cases);
    }
    if (ferror(f)) { failed = 1; }
    if (fclose(f)) { failed = 1; }
    for (size_t i = 0; i < sizeof entries / sizeof entries[0]; ++i) {
        if (seen[i] != 1) {
            (void)fprintf(stderr, "missing or duplicate function %s\n", entries[i].name);
            failed = 1;
        }
    }
    (void)printf("C exact parity: %zu function/type groups, %u cases\n", sizeof entries / sizeof entries[0], cases);
    return failed;
}
