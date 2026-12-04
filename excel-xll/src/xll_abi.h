#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL supports 64-bit Windows only.
#endif
/* Own interoperability declarations, recalled from the public Excel C API reference.
 * No SDK file or documentation text used. Locator: missing; read: none.
 * The union occupies 24 bytes (including the flow-control variant); the 4-byte
 * type follows at 24. Eight-byte alignment rounds 28 bytes up to 32 on Win64. */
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
_Static_assert(sizeof(XLOPER12) == 32, "Win64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Win64 XLOPER12 type offset");
#define xltypeNum 0x0001u
#define xltypeStr 0x0002u
#define xltypeBool 0x0004u
#define xltypeErr 0x0010u
#define xltypeMulti 0x0040u
#define xltypeMissing 0x0080u
#define xltypeNil 0x0100u
#define xltypeInt 0x0800u
#define xlbitXLFree 0x1000u
#define xlbitDLLFree 0x4000u
#define xlerrValue 15
#define xlerrNum 36
#define xlretSuccess 0
#define xlSpecial 0x4000
#define xlFree (xlSpecial | 0)
#define xlCoerce (xlSpecial | 2)
#define xlGetName (xlSpecial | 9)
#define xlfRegister 149
/* MdCallBack12 has the vector before the result, unlike Excel12v. */
typedef int (WINAPI *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
