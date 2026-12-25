/* Own interoperability declarations; 64-bit Windows only. No SDK header used. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The reference union needs 24 bytes (including reference variants not used here).
 * Its 8-byte alignment places xltype at 24; 4 trailing bytes give a 32-byte object. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel operand size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeMissing = 128, xltypeInt = 2048, xlbitDLLFree = 0x4000,
       xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *Excel12v)(int, XLOPER12 *, int, XLOPER12 **);
/* Excel engine callback order differs from the public Excel12v entry point. */
typedef int (WINAPI *Excel12Callback)(int, int, XLOPER12 **, XLOPER12 *);
#define TYPE_round "QBBBBBBB$"
#define TYPE_ring "QBBBBBBBB$"
#define TYPE_tri "QBBB$"
#define TYPE_duo "QBB$"
#define TYPE_four "QBBBB$"
#define TYPE_cyl "QBBBBQB$"
#define TYPE_mom "QBBBQBQB$"
#define TYPE_npatch "QBBBQBQQB$"
#define TYPE_npoint "QBBBQBQQB$"
#define TYPE_aedge "QBBBQBBBB$"
#define TYPE_aring "QBBBQBBBBB$"
#define TYPE_ledge "QBBBQQBQB$"
#define TYPE_hledge "QBBBQQQQB$"
#define TYPE_pledge "QBBBQQBQQB$"
#define TYPE_ooff "QBBBBBBBQB$"
#endif
