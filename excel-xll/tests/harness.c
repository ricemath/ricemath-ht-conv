#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <winnt.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>
#include <string.h>
#include <math.h>
#include <float.h>
#include "xll_abi.h"
#include "ricemath_htconv.h"

static unsigned failures, freed;
static void check(int condition, const char *message) {
    if (!condition) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int equal(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
#define TYPE_R0 "Q$"
#define TYPE_T0 "Q$"
#define TYPE_E1 "QB$"
#define TYPE_E2 "QBB$"
#define TYPE_E3 "QBBB$"
#define TYPE_E4 "QBBBB$"
#define TYPE_E9 "QBBBBBBBBB$"
#define TYPE_E10 "QBBBBBBBBBB$"
#define TYPE_E11 "QBBBBBBBBBBB$"
#define TYPE_D3 "QBBB$"
#define TYPE_M4 "QBBBB$"
#define TYPE_L5 "QBBBBB$"
#define TYPE_L3 "QBBB$"
#define TYPE_LR2 "QBB$"
#define TYPE_U2 "QBB$"
#define TYPE_U3 "QBBB$"
#define TYPE_U4 "QBBBB$"
#define TYPE_U5 "QBBBBB$"
#define TYPE_U6 "QBBBBBB$"
#define TYPE_U7 "QBBBBBBB$"
#define TYPE_U8 "QBBBBBBBB$"
#define TYPE_U9 "QBBBBBBBBB$"
#define UDF(name, id, shape, help) {"xll_" #name, "HTCONV." #id, TYPE_##shape, 0},
static struct { const char *procedure, *name, *shape; unsigned seen; } rows[] = {
#include "udf_list.h"
};
#undef UDF
/* Functions with measured inputs (suffix _U): arguments, then one standard deviation per input. */
#define UDFU(name, id, n, pre, post, total, names, help) {"xll_" #name "_u", "HTCONV." #id, TYPE_U##total, n, pre, post, 0},
static struct { const char *procedure, *name, *shape; size_t inputs, before, after; unsigned seen; } urows[] = {
#include "udf_u_list.h"
};
#undef UDFU
static unsigned useen[sizeof urows / sizeof urows[0]];
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args);
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree && count == 1 && args != NULL && args[0] != NULL) {
        ++freed; return xlretSuccess;
    }
    if (function == xlCoerce && count == 2 && result != NULL && args != NULL && args[0] != NULL) {
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count != 10 || args == NULL || result == NULL) { return 1; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (!equal(args[1], rows[i].procedure)) { continue; }
        ++rows[i].seen;
        check(equal(args[2], rows[i].shape), "type text");
        check(equal(args[3], rows[i].name), "Excel name");
        check(equal(args[6], "ricemath htconv"), "category");
        check(args[9] != NULL && args[9]->xltype == xltypeStr && args[9]->val.str != NULL && args[9]->val.str[0] > 0, "help");
        result->xltype = xltypeNum; result->val.num = (double)(i + 1); return xlretSuccess;
    }
    for (size_t i = 0; i < sizeof urows / sizeof urows[0]; ++i) {
        if (!equal(args[1], urows[i].procedure)) { continue; }
        ++urows[i].seen;
        check(equal(args[2], urows[i].shape), "type text of a measured function");
        check(equal(args[3], urows[i].name), "Excel name of a measured function");
        check(args[9] != NULL && args[9]->xltype == xltypeStr && args[9]->val.str != NULL && args[9]->val.str[0] > 0 && args[9]->val.str[0] <= 255, "help");
        const size_t number = i + 1 + sizeof rows / sizeof rows[0];
        result->xltype = xltypeNum; result->val.num = (double)number; return xlretSuccess;
    }
    check(0, "unknown registration"); return 1;
}
typedef XLOPER12 *(WINAPI *Call2)(double, double);
typedef XLOPER12 *(WINAPI *Call3)(double, double, double);
typedef int (WINAPI *Auto)(void);
typedef XLOPER12 *(WINAPI *Info)(XLOPER12 *);
static void numeric(const XLOPER12 *result, const rm_htconv_estimate *expected) {
    check(result != NULL && result->xltype == xltypeNum, "numeric result");
    if (result != NULL && result->xltype == xltypeNum) {
        uint64_t actual_bits; uint64_t expected_bits;
        memcpy((void *)&actual_bits, &result->val.num, sizeof actual_bits);
        memcpy((void *)&expected_bits, &expected->value, sizeof expected_bits);
        check(actual_bits == expected_bits, "C result bits");
    }
}
static void invalid(const XLOPER12 *result) {
    check(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrNum, "invalid input #NUM!");
}
/* Keep replay and the document test in this translation unit. */
#include <stdlib.h>
#include <errno.h>
#include <limits.h>

typedef XLOPER12 *(WINAPI *Call0)(void);
typedef XLOPER12 *(WINAPI *Call1)(double);
typedef XLOPER12 *(WINAPI *Call4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Call5)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call9)(double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call10)(double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call11)(double, double, double, double, double, double, double, double, double, double, double);
static XLOPER12 *invoke(FARPROC address, const double *source, size_t capacity, size_t count) {
    if (count == 0) {
        Call0 call; memcpy((void *)&call, (const void *)&address, sizeof call); return call();
    }
    if (source == NULL) { return NULL; }
    double a[11];
    if (count > capacity || count > 11) { return NULL; }
    for (size_t k = 0; k < 11; ++k) { a[k] = (k < count) ? source[k] : 0.0; }
#define INVOKE(n, args) case n: { Call##n call; memcpy((void *)&call, (const void *)&address, sizeof call); return call args; }
    switch (count) {
        INVOKE(1, (a[0]))
        INVOKE(2, (a[0], a[1]))
        INVOKE(3, (a[0], a[1], a[2]))
        INVOKE(4, (a[0], a[1], a[2], a[3]))
        INVOKE(5, (a[0], a[1], a[2], a[3], a[4]))
        INVOKE(9, (a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]))
        INVOKE(10, (a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]))
        INVOKE(11, (a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10]))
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
static size_t arguments(char *text, double values[11]) {
    size_t count = 0; char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        if (count == 11 || !hex_double(part, &values[count])) { return 0; }
        ++count;
    }
    return count;
}
static int replay_row(HMODULE library, char *fields[8]) {
    char procedure[256]; double args[11] = {0};
    (void)snprintf(procedure, sizeof procedure, "xll_%s", fields[2]);
    size_t arity = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (strcmp(rows[i].procedure, procedure) == 0) { arity = strlen(rows[i].shape) - 2; }
    }
    if (arity == 0) { return -1; }
    FARPROC address = GetProcAddress(library, procedure);
    if (address == NULL) { return 0; }
    size_t count = arguments(fields[4], args);
    if (count != arity) { return 0; }
    XLOPER12 *actual = invoke(address, args, 11, count);
    char *end; errno = 0; long long status = strtoll(fields[5], &end, 10);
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
    uint64_t expected_bits; uint64_t actual_bits;
    memcpy((void *)&expected_bits, &expected, sizeof expected_bits);
    memcpy((void *)&actual_bits, &actual->val.num, sizeof actual_bits);
    return expected_bits == actual_bits;
}
static int split_row(char *line, char *fields[8]) {
    char *context = NULL; size_t n = 0;
    for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL; part = strtok_s(NULL, "\t\r\n", &context)) {
        if (n == 8) { return 0; } fields[n++] = part;
    }
    return n == 8 && strcmp(fields[0], "R") == 0;
}
static unsigned parse_end(const char *text) {
    char *end; errno = 0; unsigned long long value = strtoull(text, &end, 10);
    check(errno == 0 && value <= UINT_MAX && end != text && strspn(end, "\r\n") == strlen(end), "END count");
    return (unsigned)value;
}
static void replay(HMODULE library, const char *filename) {
    FILE *file = fopen(filename, "r");
    check(file != NULL, "results file required"); if (file == NULL) { return; }
    char line[2048]; unsigned total = 0; unsigned replayed = 0; unsigned skipped = 0; unsigned single = 0; unsigned differences = 0;
    unsigned end_count = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) {
            check(!ended, "duplicate END"); end_count = parse_end(line + 4); ended = 1; continue;
        }
        check(!ended, "row after END");
        char *fields[8] = {0};
        if (!split_row(line, fields)) { check(0, "malformed results row"); continue; }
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

static int docs_example(HMODULE library, char output[4][256]) {
    static const struct {
        const char *procedure, *formula;
        double args[5];
        size_t count;
    } examples[] = {
        {"xll_colburn_nusselt", "HTCONV.COLBURN_NUSSELT(10000,0.7)", {10000, 0.7}, 2},
        {"xll_churchill_bernstein_cylinder_nusselt", "HTCONV.CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT(10000,0.7)", {10000, 0.7}, 2},
        {"xll_hollands_horizontal_enclosure_nusselt", "HTCONV.HOLLANDS_HORIZONTAL_ENCLOSURE_NUSSELT(10000)", {10000}, 1},
        {"xll_colburn_nusselt", "HTCONV.COLBURN_NUSSELT(-1,0.7)", {-1, 0.7}, 2},
    };
    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; ++i) {
        FARPROC address = GetProcAddress(library, examples[i].procedure);
        check(address != NULL, "document example export");
        if (address == NULL) { return 0; }
        const XLOPER12 *result = invoke(address, examples[i].args, 5, examples[i].count);
        int valid = result != NULL && (i == 3
            ? result->xltype == xltypeErr && result->val.err == xlerrNum
            : result->xltype == xltypeNum);
        check(valid, "document example result type");
        if (!valid) { return 0; }
        if (i == 3) {
            (void)snprintf(output[i], 256, "%s = #NUM!", examples[i].formula);
        } else {
            (void)snprintf(output[i], 256, "%s = %.12g", examples[i].formula, result->val.num);
        }
        (void)puts(output[i]);
    }
    return 1;
}
static void docs_function(const char *line, unsigned seen[]) {
    if (strncmp(line, "| `HTCONV.", 10) != 0) { return; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        char prefix[256]; char c_name[256];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", rows[i].name);
        if (strncmp(line, prefix, strlen(prefix)) != 0) { continue; }
        (void)snprintf(c_name, sizeof c_name, "`rm_htconv_%s`", rows[i].procedure + 4);
        check(strstr(line, c_name) != NULL, "document C function");
        check(rows[i].seen == 1, "document function registered");
        ++seen[i]; return;
    }
    for (size_t i = 0; i < sizeof urows / sizeof urows[0]; ++i) {
        char prefix[256]; char c_name[256];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", urows[i].name);
        if (strncmp(line, prefix, strlen(prefix)) != 0) { continue; }
        (void)snprintf(c_name, sizeof c_name, "`rm_ht_conv_%.*s_propagate`", (int)strlen(urows[i].procedure + 4) - 2, urows[i].procedure + 4);
        check(strstr(line, c_name) != NULL, "document C function of a measured function");
        check(urows[i].seen == 1, "document measured function registered");
        ++useen[i]; return;
    }
    (void)fprintf(stderr, "unknown document function: %s\n", line);
    check(0, "document function registered");
}
static void docs_difference(size_t index, const char *expected, const char *actual) {
    (void)fprintf(stderr, "document example line %u differs:\n  document: %s\n  harness:  %s\n",
                  (unsigned)(index + 1), expected, actual);
    check(0, "document example equality");
}
struct DocsBlock {
    size_t index;
    unsigned markers;
    int waiting, block, closed, differs;
};
static void docs_line(const char *line, char output[4][256], struct DocsBlock *state) {
    if (state->block) {
        if (strcmp(line, "```") == 0) { state->block = 0; state->closed = 1; return; }
        const char *actual = state->index < 4 ? output[state->index] : "<end of example>";
        if (!state->differs && strcmp(line, actual) != 0) {
            docs_difference(state->index, line, actual); state->differs = 1;
        }
        ++state->index; return;
    }
    if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
        ++state->markers; state->waiting = 1; return;
    }
    if (state->waiting && line[0] != '\0') {
        check(strcmp(line, "```text") == 0, "document example text fence");
        state->block = strcmp(line, "```text") == 0; state->waiting = 0;
    }
}
static void docs_check(HMODULE library) {
    char output[4][256] = {{0}};
    if (!docs_example(library, output)) { return; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    check(file != NULL, "docs/excel-xll.md required");
    if (file == NULL) { return; }
    unsigned seen[sizeof rows / sizeof rows[0]] = {0};
    char line[2048]; struct DocsBlock state = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        size_t len = strcspn(line, "\r\n");
        if (len < sizeof line) { line[len] = '\0'; }
        docs_function(line, seen); docs_line(line, output, &state);
    }
    if (!state.differs && state.index < 4) { docs_difference(state.index, "<end of example>", output[state.index]); }
    check(state.markers == 1 && state.closed && !state.block && state.index == 4, "complete document example block");
    check(!ferror(file), "read XLL document"); check(fclose(file) == 0, "close XLL document");
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (seen[i] != 1) { (void)fprintf(stderr, "document function count %u: %s\n", seen[i], rows[i].name); }
        check(seen[i] == 1, "document names each registered function once");
    }
    for (size_t i = 0; i < sizeof urows / sizeof urows[0]; ++i) {
        if (useen[i] != 1) { (void)fprintf(stderr, "document function count %u: %s\n", useen[i], urows[i].name); }
        check(useen[i] == 1, "document names each measured function once");
    }
}
#define TEST_R0(name) do { expected.value = rm_htconv_##name(); numeric(invoke(address, NULL, 0, 0), &expected); } while (0)
#define TEST_T0(name) do { (void)expected; check(equal(invoke(address, NULL, 0, 0), rm_htconv_##name()), "C text result"); } while (0)
#define TEST_E1(name) do { double a = strstr(#name, "unheated") != NULL || strstr(#name, "rectangular") != NULL ? 0.5 : 10000; Call1 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(a, &expected, NULL) == 0, "C success " #name); \
    numeric(call(a), &expected); invalid(call(-1)); } while (0)
#define TEST_E2(name) do { double a = strstr(#name, "annular_fin") != NULL ? 0.5 : 10000; double b = strstr(#name, "annular_fin") != NULL ? 1 : 0.7; Call2 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(a, b, &expected, NULL) == 0, "C success " #name); \
    numeric(call(a, b), &expected); invalid(call(-1, b)); } while (0)
#define TEST_E3(name) do { double a = 10000; double b = 0.7; double c = strstr(#name, "conductivity_ratio") != NULL ? 2 : 0.02; Call3 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    if (strstr(#name, "annular_fin") != NULL) { a = 0.5; b = 1; c = 0.125; } \
    if (strcmp(#name, "overall_surface_efficiency") == 0) { a = 0.5; b = 1; c = 2; } \
    check(rm_htconv_##name(a, b, c, &expected, NULL) == 0, "C success " #name); \
    numeric(call(a, b, c), &expected); invalid(call(-1, b, c)); } while (0)
#define TEST_E4(name) do { Call4 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(1000, 0.7, 0.1, 1, &expected, NULL) == 0, "C success " #name); \
    numeric(call(1000, 0.7, 0.1, 1), &expected); invalid(call(-1, 0.7, 0.1, 1)); } while (0)
#define TEST_D3(name) do { Call3 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(10000, 0.7, 0, &expected, NULL) == 0, "C success " #name); \
    numeric(call(10000, 0.7, 0), &expected); invalid(call(-1, 0.7, 0)); invalid(call(10000, 0.7, 0.5)); invalid(call(10000, 0.7, 2)); invalid(call(10000, 0.7, NAN)); invalid(call(10000, 0.7, INFINITY)); invalid(call(10000, 0.7, -INFINITY)); check(rm_htconv_##name(10000, 0.7, 1, &expected, NULL) == 0, "C alternate enum"); numeric(call(10000, 0.7, 1), &expected); } while (0)
#define TEST_M4(name) do { Call4 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(10, 5, 3, 1, &expected, NULL) == 0, "C success " #name); \
    numeric(call(10, 5, 3, 1), &expected); invalid(call(-1, 5, 3, 1)); invalid(call(10, 5, 3, 0.5)); invalid(call(10, 5, 3, 2)); invalid(call(10, 5, 3, NAN)); invalid(call(10, 5, 3, INFINITY)); invalid(call(10, 5, 3, -INFINITY)); check(rm_htconv_##name(10, 5, 3, 0, &expected, NULL) == 0, "C alternate enum"); numeric(call(10, 5, 3, 0), &expected); } while (0)
#define TEST_L5(name) do { Call5 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(0, 10000, 0.7, 0.7, 1, &expected, NULL) == 0, "C success " #name); \
    numeric(call(0, 10000, 0.7, 0.7, 1), &expected); invalid(call(-1, 10000, 0.7, 0.7, 1)); invalid(call(0.5, 10000, 0.7, 0.7, 1)); invalid(call(2, 10000, 0.7, 0.7, 1)); invalid(call(NAN, 10000, 0.7, 0.7, 1)); invalid(call(INFINITY, 10000, 0.7, 0.7, 1)); invalid(call(-INFINITY, 10000, 0.7, 0.7, 1)); check(rm_htconv_##name(1, 10000, 0.7, 0.7, 1, &expected, NULL) == 0, "C alternate enum"); numeric(call(1, 10000, 0.7, 0.7, 1), &expected); } while (0)
#define TEST_L3(name) do { Call3 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(0, 2, 2, &expected, NULL) == 0, "C success " #name); \
    numeric(call(0, 2, 2), &expected); invalid(call(-1, 2, 2)); invalid(call(0.5, 2, 2)); invalid(call(2, 2, 2)); invalid(call(NAN, 2, 2)); invalid(call(INFINITY, 2, 2)); invalid(call(-INFINITY, 2, 2)); check(rm_htconv_##name(1, 2, 2, &expected, NULL) == 0, "C alternate enum"); numeric(call(1, 2, 2), &expected); } while (0)
#define TEST_LR2(name) do { Call2 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(0, 5, &expected, NULL) == 0, "C success " #name); \
    numeric(call(0, 5), &expected); invalid(call(-1, 5)); invalid(call(0.5, 5)); invalid(call(2, 5)); invalid(call(0, -1)); invalid(call(0, 0)); invalid(call(0, 0.5)); invalid(call(0, 4294967296.0)); invalid(call(NAN, 5)); invalid(call(INFINITY, 5)); invalid(call(-INFINITY, 5)); invalid(call(0, NAN)); invalid(call(0, INFINITY)); invalid(call(0, -INFINITY)); check(rm_htconv_##name(1, 5, &expected, NULL) == 0, "C alternate enum"); numeric(call(1, 5), &expected); check(rm_htconv_##name(1, UINT32_MAX, &expected, NULL) == 0, "maximum rows"); numeric(call(1, UINT32_MAX), &expected); } while (0)
#define TEST_E9(name) do { const double v[9] = {960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131}; Call9 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], &expected, NULL) == 0, "C success " #name); \
    numeric(call(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]), &expected); \
    invalid(call(-1, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8])); } while (0)
#define TEST_E10(name) do { const double v[10] = {960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10}; Call10 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], &expected, NULL) == 0, "C success " #name); \
    numeric(call(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]), &expected); \
    invalid(call(-1, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9])); } while (0)
#define TEST_E11(name) do { const double v[11] = {960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.013, 1, 10}; Call11 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], &expected, NULL) == 0, "C success " #name); \
    numeric(call(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10]), &expected); \
    invalid(call(-1, v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10])); } while (0)
static void coverage(void) {
    static const char *const required[] = {
        "xll_dittus_boelter_nusselt",
        "xll_gnielinski_nusselt",
        "xll_petukhov_friction_factor",
        "xll_sieder_tate_turbulent_nusselt",
        "xll_colburn_nusselt",
        "xll_petukhov_nusselt",
        "xll_hausen_nusselt",
        "xll_sieder_tate_laminar_nusselt",
        "xll_flat_plate_laminar_local_nusselt",
        "xll_flat_plate_laminar_average_nusselt",
        "xll_flat_plate_turbulent_local_nusselt",
        "xll_flat_plate_mixed_average_nusselt",
        "xll_churchill_ozoe_flat_plate_local_nusselt",
        "xll_churchill_bernstein_cylinder_nusselt",
        "xll_zukauskas_cylinder_nusselt",
        "xll_whitaker_sphere_nusselt",
        "xll_churchill_chu_vertical_plate_nusselt",
        "xll_churchill_chu_vertical_plate_laminar_nusselt",
        "xll_churchill_chu_horizontal_cylinder_nusselt",
        "xll_churchill_sphere_natural_nusselt",
        "xll_horizontal_plate_upper_hot_nusselt",
        "xll_horizontal_plate_lower_hot_nusselt",
        "xll_hollands_horizontal_enclosure_nusselt",
        "xll_globe_dropkin_horizontal_enclosure_nusselt",
        "xll_catton_vertical_enclosure_nusselt",
        "xll_macgregor_emery_vertical_enclosure_nusselt",
        "xll_concentric_cylinders_conductivity_ratio",
        "xll_concentric_spheres_conductivity_ratio",
        "xll_zukauskas_tube_bank_nusselt",
        "xll_zukauskas_row_correction",
        "xll_tube_bank_max_velocity_ratio",
        "xll_fand_cylinder_nusselt",
        "xll_perkins_leppert_cylinder_nusselt",
        "xll_sanitjai_goldstein_cylinder_nusselt",
        "xll_flat_plate_laminar_heat_flux_local_nusselt",
        "xll_flat_plate_turbulent_heat_flux_local_nusselt",
        "xll_churchill_ozoe_heat_flux_local_nusselt",
        "xll_unheated_start_laminar_factor",
        "xll_unheated_start_turbulent_factor",
        "xll_seban_shimazaki_nusselt",
        "xll_skupinski_nusselt",
        "xll_lyon_nusselt",
        "xll_vdi_laminar_mean_nusselt_t",
        "xll_shah_entry_mean_nusselt_t",
        "xll_shah_london_rectangular_nusselt_t",
        "xll_shah_london_rectangular_nusselt_h1",
        "xll_rectangular_hydraulic_diameter",
        "xll_haaland_friction_factor",
        "xll_swamee_jain_friction_factor",
        "xll_colebrook_friction_factor",
        "xll_mixed_convection_nusselt",
        "xll_richardson_number",
        "xll_popiel_churchill_vertical_cylinder_nusselt",
        "xll_kuehn_goldstein_horizontal_cylinder_nusselt",
    };
    for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
        unsigned found = 0;
        for (size_t j = 0; j < sizeof rows / sizeof rows[0]; ++j) { found += (unsigned)(strcmp(required[i], rows[j].procedure) == 0); }
        if (found != 1) { (void)fprintf(stderr, "missing UDF row: rm_htconv_%s\n", required[i] + 4); }
        check(found == 1, "C export coverage");
    }
}
#define UDF(name, id, shape, help) static void test_##name(HMODULE library) { \
    FARPROC address = GetProcAddress(library, "xll_" #name); check(address != NULL, "export " #name); \
    if (address == NULL) { return; } rm_htconv_estimate expected = {0}; TEST_##shape(name); }
#include "udf_list.h"
#undef UDF
#define UDF(name, id, shape, help) test_##name,
static void (*const tests[])(HMODULE) = {
#include "udf_list.h"
};
#undef UDF
static void fin_reference(HMODULE library, const char *name, double args[5], double expected, double tolerance) {
    char procedure[128];
    (void)snprintf(procedure, sizeof procedure, "xll_%s", name);
    size_t arity = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (strcmp(rows[i].procedure, procedure) == 0) { arity = strlen(rows[i].shape) - 2; }
    }
    FARPROC address = GetProcAddress(library, procedure);
    check(address != NULL && arity > 0, "fin export exists");
    if (address == NULL || arity == 0) { return; }
    const XLOPER12 *result = invoke(address, args, 5, arity);
    check(result != NULL && result->xltype == xltypeNum &&
          fabs(result->val.num - expected) <= tolerance * fabs(expected), "fin reference tolerance");
    args[0] = -1;
    result = invoke(address, args, 5, arity);
    check(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrNum, "fin invalid input");
}
static void fin_examples(HMODULE library) {
    static const struct { const char *name; double args[5]; double expected; } examples[] = {
        {"straight_fin_efficiency_adiabatic_tip", {0.0}, 1.0},
        {"straight_fin_efficiency_convective_tip", {0.0, 0.0}, 1.0},
        {"pin_fin_efficiency_adiabatic_tip", {0.0}, 1.0},
        {"pin_fin_efficiency_convective_tip", {0.0, 0.0}, 1.0},
        {"corrected_fin_length", {1.0, 1.0}, 2.0},
        {"overall_surface_efficiency", {0.5, 1.0, 2.0}, 0.75},
        {"annular_fin_efficiency_adiabatic_tip", {1.0, 1.0}, 1.0},
        {"annular_fin_efficiency_convective_tip", {1.0, 1.0, 1.0}, 1.0},
    };
    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; ++i) {
        double args[5];
        memcpy(args, examples[i].args, sizeof args);
        fin_reference(library, examples[i].name, args, examples[i].expected, 0);
    }
}
static int fin_numbers(const char *text, double *values, size_t count) {
    const char *cursor = text;
    for (size_t i = 0; i < count; ++i) {
        char *end;
        errno = 0;
        values[i] = strtod(cursor, &end);
        if (end == cursor || errno != 0 || !(values[i] <= DBL_MAX && values[i] >= -DBL_MAX)) { return 0; }
        cursor = end;
    }
    return strspn(cursor, " \t\r\n") == strlen(cursor);
}
static void fin_replay(HMODULE library) {
    fin_examples(library);
    FILE *file = fopen("tests/data/fin/fin.tsv", "r");
    check(file != NULL, "fin references required");
    if (file == NULL) { return; }
    char line[1024]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        char *separator = strchr(line, '\t');
        check(separator != NULL, "fin reference columns");
        if (separator == NULL) { continue; }
        *separator = '\0';
        double numbers[5];
        const int parsed = fin_numbers(separator + 1, numbers, 5);
        check(parsed, "fin reference numbers");
        if (!parsed) { continue; }
        double a[5] = {numbers[0], numbers[1], numbers[2], 0, 0};
        fin_reference(library, line, a, numbers[3], numbers[4] * 0x1p-52); ++count;
    }
    (void)fclose(file);
    check(count > 200, "fin reference coverage");
    file = fopen("tests/data/fin/annular_fin.tsv", "r");
    check(file != NULL, "annular references required");
    if (file == NULL) { return; }
    count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "inner_mr", 8) == 0) { continue; }
        double numbers[4];
        const int parsed = fin_numbers(line, numbers, 4);
        check(parsed, "annular reference numbers");
        if (!parsed) { continue; }
        double a[5] = {numbers[0], numbers[1], numbers[2], 0, 0};
        fin_reference(library, "annular_fin_efficiency_convective_tip", a, numbers[3], 2e-11); ++count;
    }
    (void)fclose(file);
    check(count > 20, "annular reference coverage");
}

typedef XLOPER12 *(WINAPI *Call6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call7)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call9)(double, double, double, double, double, double, double, double, double);
static XLOPER12 *invoke_u(FARPROC address, const double a[9], size_t count) {
#define INVOKE_U(n, args) case n: { Call##n call; memcpy((void *)&call, (const void *)&address, sizeof call); return call args; }
    switch (count) {
        INVOKE_U(2, (a[0], a[1]))
        INVOKE_U(3, (a[0], a[1], a[2]))
        INVOKE_U(4, (a[0], a[1], a[2], a[3]))
        INVOKE_U(5, (a[0], a[1], a[2], a[3], a[4]))
        INVOKE_U(6, (a[0], a[1], a[2], a[3], a[4], a[5]))
        INVOKE_U(7, (a[0], a[1], a[2], a[3], a[4], a[5], a[6]))
        INVOKE_U(8, (a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]))
        INVOKE_U(9, (a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]))
        default: return NULL;
    }
#undef INVOKE_U
}
static int close_to(double actual, double expected) {
    return fabs(actual - expected) <= 1e-9 * fabs(expected) + 1e-300;
}
static size_t list_numbers(char *text, double *values, size_t limit) {
    size_t count = 0; char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL && count < limit; part = strtok_s(NULL, ",", &context)) {
        values[count++] = strtod(part, NULL);
    }
    return count;
}
static double fixed_choice(const char *head) {
    const char *label = strchr(head, ':');
    if (label == NULL) { return 0; }
    ++label;
    return strcmp(label, "staggered") == 0 || strcmp(label, "from_fluid") == 0 || strcmp(label, "assisting") == 0 ? 1 : 0;
}
static size_t find_urow(const char *head) {
    char procedure[256];
    (void)snprintf(procedure, sizeof procedure, "xll_%.*s_u", (int)strcspn(head, ":"), head);
    for (size_t i = 0; i < sizeof urows / sizeof urows[0]; ++i) { if (strcmp(urows[i].procedure, procedure) == 0) { return i; } }
    return sizeof urows / sizeof urows[0];
}
/* One reference row: the _U function gives value and std_dev as the reference table and the plain bits. */
static void measured_row(HMODULE library, const char *head, char *inputs, const char *value, char *gradient) {
    const double fixed = fixed_choice(head);
    const size_t index = find_urow(head);
    char procedure[256];
    (void)snprintf(procedure, sizeof procedure, "xll_%.*s_u", (int)strcspn(head, ":"), head);
    check(index < sizeof urows / sizeof urows[0], "reference row has a measured function");
    if (index >= sizeof urows / sizeof urows[0]) { return; }
    const size_t n = urows[index].inputs;
    const size_t before = urows[index].before;
    const size_t after = urows[index].after;
    double reals[8] = {0}; double slopes[8] = {0}; double plain[5] = {0}; double a[9] = {0};
    check(list_numbers(inputs, reals, 8) == n && list_numbers(gradient, slopes, 8) == n, "reference row sizes");
    if (before == 1) { plain[0] = fixed; a[0] = fixed; }
    double variance = 0;
    for (size_t i = 0; i < n; ++i) {
        const double sd = fabs(reals[i]) * 1e-4;
        plain[before + i] = reals[i]; a[before + i] = reals[i]; a[n + before + after + i] = sd;
        variance += slopes[i] * sd * slopes[i] * sd;
    }
    if (after == 1) { plain[n] = fixed; a[n] = fixed; }
    FARPROC measured = GetProcAddress(library, procedure);
    char plain_name[256];
    (void)snprintf(plain_name, sizeof plain_name, "xll_%.*s", (int)strcspn(head, ":"), head);
    FARPROC single = GetProcAddress(library, plain_name);
    check(measured != NULL && single != NULL, "measured and plain exports");
    if (measured == NULL || single == NULL) { return; }
    /* Both calls return the same static result object: read the plain one first. */
    const XLOPER12 *one = invoke(single, plain, 5, n + before + after);
    check(one != NULL && one->xltype == xltypeNum, "plain result is a number");
    if (one == NULL || one->xltype != xltypeNum) { return; }
    uint64_t right;
    memcpy(&right, &one->val.num, sizeof right);
    const XLOPER12 *row = invoke_u(measured, a, 2 * n + before + after);
    check(row != NULL && row->xltype == xltypeMulti && row->val.array.rows == 1 && row->val.array.columns == 3, "result is one row of three cells");
    if (row == NULL || row->xltype != xltypeMulti) { return; }
    const XLOPER12 *cells = row->val.array.lparray;
    check(cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum && cells[2].xltype == xltypeStr, "cell types");
    uint64_t left;
    memcpy(&left, &cells[0].val.num, sizeof left);
    check(left == right, "value has the bits of the plain call");
    check(close_to(cells[0].val.num, strtod(value, NULL)), "value equals the reference table");
    check(close_to(cells[1].val.num, sqrt(variance)), "std_dev equals the reference table");
}
static void measured_replay(HMODULE library) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    check(file != NULL, "uncertain reference required");
    if (file == NULL) { return; }
    char line[2048]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "function", 8) == 0) { continue; }
        char *fields[4] = {0}; char *context = NULL; size_t k = 0;
        for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && k < 4; part = strtok_s(NULL, "\t\r\n", &context)) { fields[k++] = part; }
        check(k == 4, "reference columns");
        if (k != 4) { continue; }
        measured_row(library, fields[0], fields[1], fields[2], fields[3]); ++count;
    }
    (void)fclose(file);
    check(count > 100, "reference coverage");
    FARPROC address = GetProcAddress(library, "xll_colburn_nusselt_u");
    check(address != NULL, "colburn measured export");
    if (address == NULL) { return; }
    const double near_limit[9] = {10000, 0.7, 5, 0};
    const XLOPER12 *row = invoke_u(address, near_limit, 4);
    check(row != NULL && row->xltype == xltypeMulti && equal(&row->val.array.lparray[2], "near_limit: re"), "near_limit note names the input");
    const double distant[9] = {100000, 0.7, 5, 0};
    row = invoke_u(address, distant, 4);
    check(row != NULL && row->xltype == xltypeMulti && equal(&row->val.array.lparray[2], ""), "empty note");
    const double exact[9] = {100000, 0.7, 0, 0};
    row = invoke_u(address, exact, 4);
    check(row != NULL && row->xltype == xltypeMulti && row->val.array.lparray[1].val.num == 0, "exact inputs give std_dev 0");
    const double bad[3][9] = {{10000, 0.7, -1, 0}, {10000, 0.7, INFINITY, 0}, {10000, 0.7, NAN, 0}};
    for (size_t i = 0; i < 3; ++i) { invalid(invoke_u(address, bad[i], 4)); }
}

#include "scalars.c"

int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    coverage();
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 2; }
    FARPROC address = GetProcAddress(library, "xlAutoOpen"); Auto open_addin;
    if (address == NULL) { return 2; }
    memcpy((void *)&open_addin, (const void *)&address, sizeof open_addin); check(open_addin() == 1, "xlAutoOpen");
    check(freed == 1, "module name released");
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1, "registered once"); }
    for (size_t i = 0; i < sizeof urows / sizeof urows[0]; ++i) { check(urows[i].seen == 1, "measured function registered once"); }
    for (size_t i = 0; i < sizeof tests / sizeof tests[0]; ++i) { tests[i](library); }
    scalar_replay(library);
    docs_check(library);
    fin_replay(library);
    measured_replay(library);
    replay(library, argv[2]);
    address = GetProcAddress(library, "xlAddInManagerInfo12"); Info info;
    if (address == NULL) { return 2; }
    memcpy((void *)&info, (const void *)&address, sizeof info); XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(equal(info(&action), "ricemath htconv"), "manager info");
    action.val.num = 0; check(info(&action)->xltype == xltypeErr, "manager invalid action");
    address = GetProcAddress(library, "xlAutoClose"); Auto close_addin;
    if (address == NULL) { return 2; }
    memcpy((void *)&close_addin, (const void *)&address, sizeof close_addin); check(close_addin() == 1, "xlAutoClose");
    check(FreeLibrary(library) != 0, "FreeLibrary");
    (void)printf("XLL: %u registrations and UDFs checked; %u failures\n", (unsigned)(sizeof rows / sizeof rows[0] + sizeof urows / sizeof urows[0]), failures);
    return failures == 0 ? 0 : 1;
}
