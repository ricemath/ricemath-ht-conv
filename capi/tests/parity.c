/* Exact shared-corpus comparison. No numerical tolerance is used. */
#define _POSIX_C_SOURCE 200809L
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain_calls.h"
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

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
static int range_code(const char *name) {
    static const char *names[] = {"", "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"};
    for (int i = 0; i < 10; ++i) {
        if (!strcmp(name, names[i])) { return i; }
    }
    return 255;
}
static int compare(char *name, int width, char *cell) {
    char *fields[5], *rest = cell;
    double a[16] = {0};
    for (int i = 0; i < 5; ++i) {
        fields[i] = rest;
        char *end = strchr(rest, '|');
        if (end) { *end = '\0'; rest = end + 1; }
        else if (i != 4) { return 1; }
    }
    char *save = NULL;
    int n = 0;
    for (char *p = strtok_r(fields[0], ",", &save); p; p = strtok_r(NULL, ",", &save)) {
        uint64_t u = strtoull(p, NULL, 16);
        if (n >= 16) { return 1; }
        memcpy(&a[n++], &u, sizeof u);
    }
    rm_htconv_error_detail d = {0};
    uint64_t value = 0, sd_bits = 0;
    int32_t note = 0;
    int32_t code = -1, flag = 0;
    const char *arg_names = "";
#include "parity_dispatch.h"
    int kind = !strcmp(fields[2], "ok") ? 0 : !strcmp(fields[2], "invalid") ? 1 : 2;
    char detail[200] = {0};
    if (d.field[0]) { (void)snprintf(detail, sizeof detail, "%s: %s", d.field, d.reason); }
    else { (void)snprintf(detail, sizeof detail, "%s", d.reason); }
    int bad = (code & 255) != kind || d.code != code || strcmp(fields[3], detail) || d.set || d.expected || d.found || d.index || bits64(d.expected_value) || bits64(d.found_value);
    if (!kind) { bad |= value != strtoull(fields[1], NULL, 16) || sd_bits != strtoull(strchr(fields[1], ',')+1, NULL, 16);
        if ((!strcmp(name+strlen(name)-2,"_u")) || strstr(name,"_propagate")) {
            if (!strncmp(fields[4], "near_limit:", 11)) {
                int expected_note=1;
                char key[64];
                (void)snprintf(key,sizeof key,"|%s|",fields[4]+11);
                const char *found=strstr(arg_names,key);
                if (found) { for (const char *p=arg_names;p<=found;++p) {if (*p=='|') {expected_note+=256;}} }
                bad |= note!=expected_note;
            } else { bad |= note != 0 || fields[4][0] != 0; }
        } else { bad |= flag != range_code(fields[4]); } }
    if (bad) { (void)fprintf(stderr, "%s/%d: exact result mismatch (%d, %llx)\n", name, width, code, (unsigned long long)value); }
    return bad;
}
int main(int argc, char **argv) {
    if (argc != 2) { return 2; }
    FILE *f = fopen(argv[1], "r");
    if (!f) { return 2; }
    char *line = NULL;
    size_t capacity = 0;
    static const char *names[] = {
#include "parity_names.h"
    };
    unsigned seen[sizeof names / sizeof names[0]][2] = {{0}};
    unsigned groups = 0, cases = 0;
    int failed = 0;
    while (getline(&line, &capacity, f) >= 0) {
        if (line[0] == '#') { continue; }
        line[strcspn(line, "\r\n")] = '\0';
        char *save = NULL;
        char *name = strtok_r(line, "\t", &save);
        if (!name) { failed = 1; break; }
        char *slash = strchr(name, '/');
        if (!slash) { failed = 1; break; }
        *slash = '\0';
        int width = atoi(slash + 1);
        ++groups;
        for (size_t i=0;i<sizeof names/sizeof names[0];++i) {
            if (!strcmp(name,names[i])) { ++seen[i][width==32]; }
        }
        for (char *p = strtok_r(NULL, "\t", &save); p; p = strtok_r(NULL, "\t", &save)) {
            failed |= compare(name, width, p);
            ++cases;
        }
    }
    for (size_t i=0;i<sizeof names/sizeof names[0];++i) {
        if (seen[i][0]!=1 || seen[i][1]!=1) {
            (void)fprintf(stderr,"missing or duplicate function %s\n",names[i]); failed=1;
        }
    }
    free(line);
    (void)fclose(f);
    if (!groups || !cases) { return 1; }
    (void)printf("C exact parity: %u function/type groups, %u cases\n", groups, cases);
    return failed;
}
