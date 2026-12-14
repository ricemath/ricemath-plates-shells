/* Own declarations for the Excel C interface, Windows x64 only. No SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error Windows x64 is required
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t xbool;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest reference variant occupies 24 bytes; the tag follows at 24.
 * Eight-byte union alignment rounds 24 + 4 bytes up to 32. */
_Static_assert(sizeof(XCHAR) == 2, "Excel UTF-16 unit");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel tag offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel x64 operand size");
#define xltypeNum 0x0001u
#define xltypeStr 0x0002u
#define xltypeBool 0x0004u
#define xltypeErr 0x0010u
#define xltypeMulti 0x0040u
#define xltypeMissing 0x0080u
#define xltypeNil 0x0100u
#define xlbitDLLFree 0x4000u
#define xlerrValue 15
#define xlerrNum 36
#define xlretSuccess 0
#define xlSpecial 0x4000
#define xlFree (xlSpecial | 0)
#define xlCoerce (xlSpecial | 2)
#define xlGetName (xlSpecial | 9)
#define xlfRegister 149
#define xlfUnregister 201
/* The host callback uses count/arguments/result; Excel12v reorders them. */
typedef int (__stdcall *ExcelCallback12)(int, int, XLOPER12 **, XLOPER12 *);
int __stdcall Excel12v(int function, XLOPER12 *result, int count, XLOPER12 **args);
__declspec(dllexport) int __stdcall xlAutoOpen(void);
__declspec(dllexport) int __stdcall xlAutoClose(void);
__declspec(dllexport) XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action);
#endif
