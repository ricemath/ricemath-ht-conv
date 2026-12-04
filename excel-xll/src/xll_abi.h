#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#if !defined(_WIN64) || !defined(__x86_64__)
#error This XLL supports 64-bit x86 Windows only.
#endif
/* Own minimal interface declarations; no Excel SDK header is used.
 * Microsoft Learn: data-types-used-by-excel, excel4v-excel12v,
 * calling-into-excel-from-the-dll-or-xll, xlfregister-form-1.
 * 64-bit layout: the largest union member (flow: 8 + 4 + 4 + 1,
 * rounded to 8-byte alignment) occupies 24 bytes. The 4-byte type
 * follows at 24; rounding the complete object to 8 gives 32 bytes. */
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err, w, xbool;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XCHAR) == 2, "XCHAR width");
_Static_assert(sizeof(XLOPER12) == 32, "64-bit XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "64-bit XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeRef = 8,
       xltypeErr = 16, xltypeMulti = 64, xltypeMissing = 128,
       xltypeNil = 256, xltypeSRef = 1024, xltypeInt = 2048,
       xlbitXLFree = 4096, xlbitDLLFree = 16384 };
enum { xlerrNull = 0, xlerrDiv0 = 7, xlerrValue = 15, xlerrRef = 23,
       xlerrName = 29, xlerrNum = 36, xlerrNA = 42 };
enum { xlretSuccess = 0, xlSpecial = 0x4000, xlFree = xlSpecial,
       xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
#endif
