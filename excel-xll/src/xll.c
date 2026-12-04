#include <windows.h> // IWYU pragma: keep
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
typedef int32_t (*Estimate2)(double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
typedef int32_t (*Estimate3)(double, double, double, rm_htconv_estimate *, rm_htconv_error_detail *);
static XLOPER12 *estimate2(Estimate2 function, double a, double b) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, &estimate, NULL);
    return finish(status, &estimate);
}
static XLOPER12 *estimate3(Estimate3 function, double a, double b, double c) {
    rm_htconv_estimate estimate = {0};
    int32_t status = function(a, b, c, &estimate, NULL);
    return finish(status, &estimate);
}
#define E2(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); \
    XLOPER12 *WINAPI xll_##name(double a, double b) { return estimate2(rm_htconv_##name, a, b); }
#define E3(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
    XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return estimate3(rm_htconv_##name, a, b, c); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#undef E2
#undef E3
#define E2 "QBB$"
#define E3 "QBBB$"
#define UDF(name, id, shape, help) {"xll_" #name, shape, "HTCONV." #id, help},
static const struct { const char *procedure, *types, *name, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
#undef E2
#undef E3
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
