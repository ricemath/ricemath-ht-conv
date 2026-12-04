#include <windows.h> // IWYU pragma: keep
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
#define UDF(name, id, shape, help) {"xll_" #name, "HTCONV." #id, #shape, 0},
static struct { const char *procedure, *name, *shape; unsigned seen; } rows[] = {
#include "udf_list.h"
};
#undef UDF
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
        check(equal(args[2], strcmp(rows[i].shape, "E2") == 0 ? "QBB$" : "QBBB$"), "type text");
        check(equal(args[3], rows[i].name), "Excel name");
        check(equal(args[6], "ricemath htconv"), "category");
        check(args[9] != NULL && args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0, "help");
        result->xltype = xltypeNum; result->val.num = (double)(i + 1); return xlretSuccess;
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
#define TEST_E2(name) do { Call2 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(10000, 0.7, &expected, NULL) == 0, "C success"); \
    numeric(call(10000, 0.7), &expected); invalid(call(-1, 0.7)); invalid(call(10000, 0)); } while (0)
#define TEST_E3(name) do { Call3 call; memcpy((void *)&call, (const void *)&address, sizeof call); \
    check(rm_htconv_##name(10000, 0.7, 2, &expected, NULL) == 0, "C success"); \
    numeric(call(10000, 0.7, 2), &expected); invalid(call(-1, 0.7, 2)); invalid(call(10000, 0.7, 0)); } while (0)
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 2; }
    FARPROC address = GetProcAddress(library, "xlAutoOpen"); Auto open_addin;
    if (address == NULL) { return 2; }
    memcpy((void *)&open_addin, (const void *)&address, sizeof open_addin); check(open_addin() == 1, "xlAutoOpen");
    check(freed == 1, "module name released");
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1, "registered once"); }
#define UDF(name, id, shape, help) address = GetProcAddress(library, "xll_" #name); \
    check(address != NULL, "export " #name); if (address != NULL) { rm_htconv_estimate expected; TEST_##shape(name); }
#include "udf_list.h"
#undef UDF
    address = GetProcAddress(library, "xlAddInManagerInfo12"); Info info;
    if (address == NULL) { return 2; }
    memcpy((void *)&info, (const void *)&address, sizeof info); XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(equal(info(&action), "ricemath htconv"), "manager info");
    action.val.num = 0; check(info(&action)->xltype == xltypeErr, "manager invalid action");
    address = GetProcAddress(library, "xlAutoClose"); Auto close_addin;
    if (address == NULL) { return 2; }
    memcpy((void *)&close_addin, (const void *)&address, sizeof close_addin); check(close_addin() == 1, "xlAutoClose");
    check(FreeLibrary(library) != 0, "FreeLibrary");
    (void)printf("XLL: %u registrations and UDFs checked; %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
