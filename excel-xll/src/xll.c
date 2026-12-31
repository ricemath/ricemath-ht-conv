#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain.h"
#include "ricemath_ht_conv_uncertain_calls.h" // NOLINT(misc-include-cleaner): the _propagate functions are named only by token pasting in the UDFU macros (clang-tidy cannot see that use); kept, no direct use exists

typedef int (WINAPI *Excel12v)(int, XLOPER12 *, int, XLOPER12 **);
static Excel12v excel;
static _Thread_local XLOPER12 output;
static XLOPER12 *finish(int32_t status, const rm_htconv_estimate *estimate) {
    int32_t kind = rm_htconv_error_kind(status);
    output.xltype = status == RM_HTCONV_OK ? xltypeNum : xltypeErr;
    if (status == RM_HTCONV_OK) { output.val.num = estimate->value; }
    else { output.val.err = kind == RM_HTCONV_INVALID_INPUT || kind == RM_HTCONV_NO_VALUE || kind == RM_HT_CONV_BAD_STD_DEV ? xlerrNum : xlerrValue; }
    return &output;
}
static int enum_value(double value) { return value == 0 || value == 1; }
static int row_value(double value) {
    return value >= 1 && value <= UINT32_MAX && (double)(uint32_t)value == value;
}
typedef int32_t (*EstimateE1)(double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateE1(EstimateE1 function, double a) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateE2)(double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateE2(EstimateE2 function, double a, double b) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateE3)(double, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateE3(EstimateE3 function, double a, double b, double c) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateE4)(double, double, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateE4(EstimateE4 function, double a, double b, double c, double d) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, d, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateE9)(double, double, double, double, double, double, double, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateE9(EstimateE9 function, double a, double b, double c, double d, double e, double f, double g, double h, double i) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, d, e, f, g, h, i, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateE10)(double, double, double, double, double, double, double, double, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateE10(EstimateE10 function, double a, double b, double c, double d, double e, double f, double g, double h, double i, double j) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, d, e, f, g, h, i, j, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateE11)(double, double, double, double, double, double, double, double, double, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateE11(EstimateE11 function, double a, double b, double c, double d, double e, double f, double g, double h, double i, double j, double k) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, d, e, f, g, h, i, j, k, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateD3)(double, double, int32_t, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateD3(EstimateD3 function, double a, double b, int32_t c) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateM4)(double, double, double, int32_t, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateM4(EstimateM4 function, double a, double b, double c, int32_t d) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, d, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateL5)(int32_t, double, double, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateL5(EstimateL5 function, int32_t a, double b, double c, double d, double e) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, d, e, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateL3)(int32_t, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateL3(EstimateL3 function, int32_t a, double b, double c) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, &estimate, NULL);
    return finish(status, &estimate);
}
typedef int32_t (*EstimateLR2)(int32_t, uint32_t, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimateLR2(EstimateLR2 function, int32_t a, uint32_t b) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, &estimate, NULL);
    return finish(status, &estimate);
}
static XLOPER12 *raw0(double (*function)(void)) {
    output.xltype = xltypeNum; output.val.num = function();
    return &output;
}
static void text(XLOPER12 *value, XCHAR buffer[256], const char *source);
static XLOPER12 *text0(const char *(*function)(void)) {
    static _Thread_local XCHAR buffer[256];
    text(&output, buffer, function());
    return &output;
}
#define DEFINE(name, params, expression) __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
    XLOPER12 *WINAPI xll_##name params { return (expression); }
#define R0(name) DEFINE(name, (void), raw0(rm_htconv_##name))
#define T0(name) DEFINE(name, (void), text0(rm_htconv_##name))
#define E1(name) DEFINE(name, (double a), estimateE1(rm_htconv_##name, a))
#define E2(name) DEFINE(name, (double a, double b), estimateE2(rm_htconv_##name, a, b))
#define E3(name) DEFINE(name, (double a, double b, double c), estimateE3(rm_htconv_##name, a, b, c))
#define E4(name) DEFINE(name, (double a, double b, double c, double d), estimateE4(rm_htconv_##name, a, b, c, d))
#define E9(name) DEFINE(name, (double a, double b, double c, double d, double e, double f, double g, double h, double i), estimateE9(rm_htconv_##name, a, b, c, d, e, f, g, h, i))
#define E10(name) DEFINE(name, (double a, double b, double c, double d, double e, double f, double g, double h, double i, double j), estimateE10(rm_htconv_##name, a, b, c, d, e, f, g, h, i, j))
#define E11(name) DEFINE(name, (double a, double b, double c, double d, double e, double f, double g, double h, double i, double j, double k), estimateE11(rm_htconv_##name, a, b, c, d, e, f, g, h, i, j, k))
#define D3(name) DEFINE(name, (double a, double b, double c), enum_value(c) ? estimateD3(rm_htconv_##name, a, b, (int32_t)c) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define M4(name) DEFINE(name, (double a, double b, double c, double d), enum_value(d) ? estimateM4(rm_htconv_##name, a, b, c, (int32_t)d) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define L5(name) DEFINE(name, (double a, double b, double c, double d, double e), enum_value(a) ? estimateL5(rm_htconv_##name, (int32_t)a, b, c, d, e) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define L3(name) DEFINE(name, (double a, double b, double c), enum_value(a) ? estimateL3(rm_htconv_##name, (int32_t)a, b, c) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define LR2(name) DEFINE(name, (double a, double b), enum_value(a) && row_value(b) ? estimateLR2(rm_htconv_##name, (int32_t)a, (uint32_t)b) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#undef DEFINE
#undef R0
#undef T0
#undef E1
#undef E2
#undef E3
#undef E4
#undef E9
#undef R0
#undef T0
#undef E10
#undef R0
#undef T0
#undef E11
#undef D3
#undef M4
#undef L5
#undef L3
#undef LR2
#define R0 "Q$"
#define T0 "Q$"
#define E1 "QB$"
#define E2 "QBB$"
#define E3 "QBBB$"
#define E4 "QBBBB$"
#define E9 "QBBBBBBBBB$"
#define E10 "QBBBBBBBBBB$"
#define E11 "QBBBBBBBBBBB$"
#define D3 "QBBB$"
#define M4 "QBBBB$"
#define L5 "QBBBBB$"
#define L3 "QBBB$"
#define LR2 "QBB$"
#define UTYPE2 "QBB$"
#define UTYPE3 "QBBB$"
#define UTYPE4 "QBBBB$"
#define UTYPE5 "QBBBBB$"
#define UTYPE6 "QBBBBBB$"
#define UTYPE7 "QBBBBBBB$"
#define UTYPE8 "QBBBBBBBB$"
#define UTYPE9 "QBBBBBBBBB$"
#define UDF(name, id, shape, help) {"xll_" #name, shape, "HTCONV." #id, help},
#define UDFU(name, id, n, pre, post, total, names, help) {"xll_" #name "_u", UTYPE##total, "HTCONV." #id, help},
static const struct { const char *procedure, *types, *name, *help; } rows[] = {
#include "udf_list.h"
#include "udf_u_list.h"
};
#undef UDF
#undef UDFU
#undef R0
#undef T0
#undef E1
#undef E2
#undef E3
#undef E4
#undef E9
#undef R0
#undef T0
#undef E10
#undef R0
#undef T0
#undef E11
#undef D3
#undef M4
#undef L5
#undef L3
#undef LR2
static void text(XLOPER12 *value, XCHAR buffer[256], const char *source) {
    size_t length = strlen(source);
    if (length > 255) { length = 255; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)source[i]; }
    buffer[0] = (XCHAR)length; value->xltype = xltypeStr; value->val.str = buffer;
}

/* Measured inputs: arguments are the plain inputs in order, then one standard deviation for each real
 * input. The result is one row: value, std_dev, note. An empty standard deviation cell is 0 (type B). */
static _Thread_local XLOPER12 cells[3];
static _Thread_local XCHAR note_cell[256];
static void input_name(const char *names, int32_t position, char out[32]) {
    out[0] = '\0';
    if (position < 0) { return; }
    const char *start = names;
    for (int32_t i = 0; i < position && start != NULL; ++i) {
        start = strchr(start, ',');
        if (start != NULL) { ++start; }
    }
    if (start == NULL) { return; }
    size_t length = strcspn(start, ",");
    if (length > 31) { length = 31; }
    memcpy(out, start, length);
    out[length] = '\0';
}
static XLOPER12 *finish_u(int32_t status, const double result[2], int32_t note, const char *names) {
    if (status != RM_HTCONV_OK) { return finish(status, NULL); }
    char buffer[256] = "";
    const int32_t kind = note & 255;
    for (size_t i = 0; i < 2; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = result[i]; }
    if (kind == RM_HT_CONV_NOTE_UNAVAILABLE) {
        for (size_t i = 0; i < 2; ++i) { cells[i].xltype = xltypeErr; cells[i].val.err = xlerrNA; }
        (void)snprintf(buffer, sizeof buffer, "%s", rm_ht_conv_note_text(note));
    } else if (kind == RM_HT_CONV_NOTE_NEAR_LIMIT) {
        char name[32];
        input_name(names, (note >> 8) - 1, name);
        (void)snprintf(buffer, sizeof buffer, "near_limit%s%s", name[0] != '\0' ? ": " : "", name);
    }
    text(&cells[2], note_cell, buffer);
    output.xltype = xltypeMulti; output.val.array.lparray = cells;
    output.val.array.rows = 1; output.val.array.columns = 3;
    return &output;
}
#define PCALL_0_0(name) rm_ht_conv_##name##_propagate(values, sds, NULL, &out[0], &out[1], &note, grad, NULL)
#define PCALL_1_0(name) rm_ht_conv_##name##_propagate(choice, values, sds, NULL, &out[0], &out[1], &note, grad, NULL)
#define PCALL_0_1(name) rm_ht_conv_##name##_propagate(values, sds, NULL, &out[0], &out[1], &note, grad, choice, NULL)
#define PCALL(name, pre, post) PCALL_##pre##_##post(name)
#define UNPAREN(...) __VA_ARGS__
#define UFUNC(name, n, pre, post, names, params, list) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u params; \
    XLOPER12 *WINAPI xll_##name##_u params { \
        const double a[] = {UNPAREN list}; \
        double values[n]; double sds[n]; double grad[8]; double out[2] = {0, 0}; int32_t note = 0; int32_t choice = 0; \
        for (size_t i = 0; i < (n); ++i) { values[i] = a[(pre) + i]; sds[i] = a[(n) + (pre) + (post) + i]; } \
        if ((pre) == 1 || (post) == 1) { \
            const double fixed = (pre) == 1 ? a[0] : a[n]; \
            if (!enum_value(fixed)) { return finish(RM_HTCONV_INVALID_INPUT, NULL); } \
            choice = (int32_t)fixed; \
        } \
        (void)choice; \
        const int32_t status = PCALL(name, pre, post); \
        return finish_u(status, out, note, names); \
    }
#define UD2(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1), (a0, a1))
#define UD3(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1, double a2), (a0, a1, a2))
#define UD4(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1, double a2, double a3), (a0, a1, a2, a3))
#define UD5(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1, double a2, double a3, double a4), (a0, a1, a2, a3, a4))
#define UD6(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1, double a2, double a3, double a4, double a5), (a0, a1, a2, a3, a4, a5))
#define UD7(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1, double a2, double a3, double a4, double a5, double a6), (a0, a1, a2, a3, a4, a5, a6))
#define UD8(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7), (a0, a1, a2, a3, a4, a5, a6, a7))
#define UD9(name, n, pre, post, names) UFUNC(name, n, pre, post, names, (double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8), (a0, a1, a2, a3, a4, a5, a6, a7, a8))
#define UDFU(name, id, n, pre, post, total, names, help) UD##total(name, n, pre, post, names)
#include "udf_u_list.h"
#undef UDFU
static int register_row(size_t index, XLOPER12 *module) {
    XLOPER12 values[10] = {0}; XLOPER12 result = {0}; XLOPER12 *args[10];
    XCHAR buffers[10][256];
    const char *strings[] = {"", rows[index].procedure, rows[index].types, rows[index].name,
                            "", "", "ricemath htconv", "", "", rows[index].help};
    for (size_t i = 0; i < 10; ++i) { text(&values[i], buffers[i], strings[i]); args[i] = &values[i]; }
    values[5].xltype = xltypeNum; values[5].val.num = 1;
    args[0] = module; args[5] = &values[5];
    return excel(xlfRegister, &result, 10, args) == xlretSuccess && result.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address == NULL) { return 0; }
    _Static_assert(sizeof excel == sizeof address, "callback pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = module.xltype == xltypeStr;
    for (size_t i = 0; success && i < sizeof rows / sizeof rows[0]; ++i) { success = register_row(i, &module); }
    XLOPER12 *args[] = {&module};
    (void)excel(xlFree, NULL, 1, args);
    return success;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1) ||
                          (action->xltype == xltypeInt && action->val.w == 1))) {
        text(&output, name, "ricemath htconv");
    } else { output.xltype = xltypeErr; output.val.err = xlerrValue; }
    return &output;
}
