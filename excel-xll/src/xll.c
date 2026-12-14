/* Native Excel functions; all numerical work belongs to the C library. */
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include <stddef.h>
#include <stdint.h>
#include "ricemath_platesshells.h"
#include <string.h>

static ExcelCallback12 excel;
int WINAPI Excel12v(int function, XLOPER12 *result, int count, XLOPER12 **args) {
    return excel == NULL ? 32 : excel(function, count, args, result);
}
static _Thread_local XLOPER12 output;
static _Thread_local XLOPER12 cells[5];
static XLOPER12 *error_result(int32_t error) {
    output.xltype = xltypeErr; output.val.err = error; return &output;
}
static XLOPER12 *result5(int32_t status, const RmPlatesshellsResult5 *value) {
    if (status != RM_PLATESSHELLS_OK) {
        return error_result((status & 255) == RM_PLATESSHELLS_INVALID_INPUT ? xlerrNum : xlerrValue);
    }
    const double values[] = {value->w, value->slope, value->mr, value->mt, value->shear};
    for (size_t i = 0; i < 5; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    output.xltype = xltypeMulti; output.val.array.lparray = cells;
    output.val.array.rows = 1; output.val.array.columns = 5; return &output;
}
typedef int32_t (*RoundCore)(const RmPlatesshellsPlate *, int32_t, double, double, double, RmPlatesshellsResult5 *, RmPlatesshellsErrorDetail *);
typedef int32_t (*RingCore)(const RmPlatesshellsPlate *, int32_t, double, double, double, double, RmPlatesshellsResult5 *, RmPlatesshellsErrorDetail *);
#define ROUND_ARGS double e, double h, double nu, double edge, double a, double load, double r
#define RING_ARGS double e, double h, double nu, double edge, double a, double b, double load, double r
static XLOPER12 *round_call(RoundCore core, ROUND_ARGS) {
    if (edge != 0 && edge != 1) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResult5 value = {0};
    int32_t status = core(&plate, (int32_t)edge, a, load, r, &value, NULL);
    return result5(status, &value);
}
static XLOPER12 *ring_call(RingCore core, RING_ARGS) {
    if (edge != 0 && edge != 1) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResult5 value = {0};
    int32_t status = core(&plate, (int32_t)edge, a, b, load, r, &value, NULL);
    return result5(status, &value);
}
#define Round(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(ROUND_ARGS); \
    XLOPER12 *WINAPI xll_##name(ROUND_ARGS) { return round_call(rm_platesshells_##name, e, h, nu, edge, a, load, r); }
#define Ring(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(RING_ARGS); \
    XLOPER12 *WINAPI xll_##name(RING_ARGS) { return ring_call(rm_platesshells_##name, e, h, nu, edge, a, b, load, r); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define Round_TYPE "QBBBBBBB$"
#define Ring_TYPE "QBBBBBBBB$"
#define Round_NAMES "e,h,nu,edge,a,q_or_p,r"
#define Ring_NAMES "e,h,nu,edge,a,b,q_or_p,r"
static const struct { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape##_TYPE, "PLATESSHELLS." #id, shape##_NAMES, help},
#include "udf_list.h"
#undef UDF
};
static void text_operand(XLOPER12 *operand, XCHAR *buffer, const char *text) {
    size_t length = strlen(text);
    if (length > 255) { length = 255; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)text[i]; }
    buffer[0] = (XCHAR)length; operand->xltype = xltypeStr; operand->val.str = buffer;
}
int WINAPI xlAutoOpen(void) {
    HMODULE host = GetModuleHandleW(NULL);
    if (host == NULL) { return 0; }
    FARPROC callback = GetProcAddress(host, "MdCallBack12");
    _Static_assert(sizeof(callback) == sizeof(excel), "Windows function pointer size");
    memcpy((void *)&excel, (const void *)&callback, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        const char *texts[] = {rows[i].procedure, rows[i].type, rows[i].name, rows[i].arguments, "1", "ricemath platesshells", "", "", rows[i].help};
        XCHAR buffers[9][256] = {{0}}; XLOPER12 operands[9] = {0}; XLOPER12 *args[10] = {&module};
        for (size_t j = 0; j < 9; ++j) { text_operand(&operands[j], buffers[j], texts[j]); args[j + 1] = &operands[j]; }
        XLOPER12 function_type = {.val.num = 1, .xltype = xltypeNum}; args[5] = &function_type;
        XLOPER12 registered = {0};
        if (Excel12v(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype == xltypeErr) { ok = 0; break; }
    }
    XLOPER12 *release[] = {&module};
    if (Excel12v(xlFree, NULL, 1, release) != xlretSuccess) { ok = 0; }
    return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error_result(xlerrValue); }
    text_operand(&output, name, "ricemath platesshells"); return &output;
}
