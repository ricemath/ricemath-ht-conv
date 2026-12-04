/* Included by harness.c because the gate builds a single harness translation unit. */
#include <stdlib.h>
#include <errno.h>
#include <inttypes.h>

typedef XLOPER12 *(WINAPI *Call1)(double);
typedef XLOPER12 *(WINAPI *Call4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Call5)(double, double, double, double, double);
static XLOPER12 *invoke(FARPROC address, const double a[5], size_t count) {
#define INVOKE(n, args) case n: { Call##n call; memcpy((void *)&call, (const void *)&address, sizeof call); return call args; }
    switch (count) {
        INVOKE(1, (a[0]))
        INVOKE(2, (a[0], a[1]))
        INVOKE(3, (a[0], a[1], a[2]))
        INVOKE(4, (a[0], a[1], a[2], a[3]))
        INVOKE(5, (a[0], a[1], a[2], a[3], a[4]))
        default: return NULL;
    }
#undef INVOKE
}
static int hex_double(const char *text, double *value) {
    if (strlen(text) != 16 || strspn(text, "0123456789abcdefABCDEF") != 16) { return 0; }
    char *end; errno = 0;
    uint64_t bits = strtoull(text, &end, 16);
    if (errno != 0 || *end != '\0') { return 0; }
    memcpy(value, (const void *)&bits, sizeof bits); return 1;
}
static size_t arguments(char *text, double values[5]) {
    size_t count = 0; char *context = NULL;
    for (char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        if (count == 5 || !hex_double(part, &values[count])) { return 0; }
        ++count;
    }
    return count;
}
static int replay_row(HMODULE library, char *fields[8]) {
    char procedure[256]; double args[5] = {0};
    (void)snprintf(procedure, sizeof procedure, "xll_%s", fields[2]);
    FARPROC address = GetProcAddress(library, procedure);
    if (address == NULL) { return -1; }
    size_t count = arguments(fields[4], args);
    XLOPER12 *actual = invoke(address, args, count);
    char *end; errno = 0; long status = strtol(fields[5], &end, 10);
    if (errno != 0 || *end != '\0' || status < 0 || status > INT32_MAX || actual == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = rm_htconv_error_kind((int32_t)status);
        int32_t error = kind == RM_HTCONV_INVALID_INPUT || kind == RM_HTCONV_NO_VALUE ? xlerrNum : xlerrValue;
        return strcmp(fields[6], "-") == 0 && actual->xltype == xltypeErr && actual->val.err == error;
    }
    char *comma = strchr(fields[6], ',');
    if (comma == NULL) { return 0; }
    *comma = '\0'; double expected;
    if (!hex_double(fields[6], &expected) || actual->xltype != xltypeNum) { return 0; }
    uint64_t expected_bits, actual_bits;
    memcpy((void *)&expected_bits, &expected, sizeof expected_bits);
    memcpy((void *)&actual_bits, &actual->val.num, sizeof actual_bits);
    return expected_bits == actual_bits;
}
static void replay(HMODULE library, const char *filename) {
    FILE *file = fopen(filename, "r");
    check(file != NULL, "results file required"); if (file == NULL) { return; }
    char line[2048]; unsigned total = 0, replayed = 0, skipped = 0, single = 0, differences = 0;
    unsigned end_count = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) {
            check(!ended && sscanf(line + 4, "%u", &end_count) == 1, "END record"); ended = 1; continue;
        }
        check(!ended, "row after END");
        char *fields[8] = {0}; char *context = NULL; size_t n = 0;
        for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && n < 8; part = strtok_s(NULL, "\t\r\n", &context)) { fields[n++] = part; }
        if (n != 8 || strcmp(fields[0], "R") != 0) { check(0, "malformed results row"); continue; }
        ++total;
        if (strcmp(fields[1], "f32") == 0) { ++single; continue; }
        if (strcmp(fields[1], "f64") != 0) { check(0, "unknown precision"); continue; }
        int result = replay_row(library, fields);
        if (result < 0) { ++skipped; continue; }
        ++replayed;
        if (result == 0 && differences++ < 10) { (void)fprintf(stderr, "replay difference: %s %s\n", fields[2], fields[3]); }
    }
    check(!ferror(file), "read results"); check(fclose(file) == 0, "close results");
    check(ended && total == end_count && replayed > 0, "complete results stream");
    check(differences == 0, "fixture replay equality");
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u f32 skipped, %u differences\n", replayed, skipped, single, differences);
}
