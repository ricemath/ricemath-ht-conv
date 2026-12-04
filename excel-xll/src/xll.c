#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_htconv.h"

typedef int (WINAPI *Excel12v)(int, XLOPER12 *, int, XLOPER12 **);
static Excel12v excel;
static _Thread_local XLOPER12 output;
static XLOPER12 *finish(int32_t status, const rm_htconv_estimate *estimate) {
    int32_t kind = rm_htconv_error_kind(status);
    output.xltype = status == RM_HTCONV_OK ? xltypeNum : xltypeErr;
    if (status == RM_HTCONV_OK) { output.val.num = estimate->value; }
    else { output.val.err = kind == RM_HTCONV_INVALID_INPUT || kind == RM_HTCONV_NO_VALUE ? xlerrNum : xlerrValue; }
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
#define DEFINE(name, params, expression) __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
    XLOPER12 *WINAPI xll_##name params { return (expression); }
#define E1(name) DEFINE(name, (double a), estimateE1(rm_htconv_##name, a))
#define E2(name) DEFINE(name, (double a, double b), estimateE2(rm_htconv_##name, a, b))
#define E3(name) DEFINE(name, (double a, double b, double c), estimateE3(rm_htconv_##name, a, b, c))
#define E4(name) DEFINE(name, (double a, double b, double c, double d), estimateE4(rm_htconv_##name, a, b, c, d))
#define D3(name) DEFINE(name, (double a, double b, double c), enum_value(c) ? estimateD3(rm_htconv_##name, a, b, (int32_t)c) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define M4(name) DEFINE(name, (double a, double b, double c, double d), enum_value(d) ? estimateM4(rm_htconv_##name, a, b, c, (int32_t)d) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define L5(name) DEFINE(name, (double a, double b, double c, double d, double e), enum_value(a) ? estimateL5(rm_htconv_##name, (int32_t)a, b, c, d, e) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define L3(name) DEFINE(name, (double a, double b, double c), enum_value(a) ? estimateL3(rm_htconv_##name, (int32_t)a, b, c) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define LR2(name) DEFINE(name, (double a, double b), enum_value(a) && row_value(b) ? estimateLR2(rm_htconv_##name, (int32_t)a, (uint32_t)b) : finish(RM_HTCONV_INVALID_INPUT, NULL))
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#undef DEFINE
#undef E1
#undef E2
#undef E3
#undef E4
#undef D3
#undef M4
#undef L5
#undef L3
#undef LR2
#define E1 "QB$"
#define E2 "QBB$"
#define E3 "QBBB$"
#define E4 "QBBBB$"
#define D3 "QBBB$"
#define M4 "QBBBB$"
#define L5 "QBBBBB$"
#define L3 "QBBB$"
#define LR2 "QBB$"
#define UDF(name, id, shape, help) {"xll_" #name, shape, "HTCONV." #id, help},
static const struct { const char *procedure, *types, *name, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
#undef E1
#undef E2
#undef E3
#undef E4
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
