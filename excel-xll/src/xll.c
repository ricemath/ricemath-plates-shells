/* Native Excel entry points; all mechanics are delegated to the C library. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_platesshells.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
static Excel12Callback excel;
static int call_excel(int fn, XLOPER12 *value, int count, XLOPER12 **args) {
    return excel(fn, count, args, value);
}
static _Thread_local XLOPER12 output;
static _Thread_local XLOPER12 cells[5];
static XLOPER12 *error_result(int error) {
    output.xltype = xltypeErr; output.val.err = error; return &output;
}
static XLOPER12 *result(int32_t status, const RmPlatesshellsResult5 *value) {
    if (status != 0) { return error_result((status & 255) == RM_PLATESSHELLS_INVALID_INPUT ? xlerrNum : xlerrValue); }
    const double numbers[] = {value->w, value->slope, value->mr, value->mt, value->shear};
    for (size_t i = 0; i < 5; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = numbers[i]; }
    output.xltype = xltypeMulti; output.val.array.lparray = cells;
    output.val.array.rows = 1; output.val.array.columns = 5; return &output;
}
#define PARAM_round double e, double h, double nu, double edge, double a, double q, double r
#define PARAM_ring double e, double h, double nu, double edge, double a, double b, double q, double r
#define PASS_round e, h, nu, edge, a, q, r
#define PASS_ring e, h, nu, edge, a, b, q, r
typedef int32_t (*RoundFunction)(const RmPlatesshellsPlate *, int32_t, double, double, double, RmPlatesshellsResult5 *, RmPlatesshellsErrorDetail *);
typedef int32_t (*RingFunction)(const RmPlatesshellsPlate *, int32_t, double, double, double, double, RmPlatesshellsResult5 *, RmPlatesshellsErrorDetail *);
static XLOPER12 *invoke_round(RoundFunction function, PARAM_round) {
    if (edge != 0 && edge != 1) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResult5 value = {0};
    int32_t status = function(&plate, (int32_t)edge, a, q, r, &value, NULL);
    return result(status, &value);
}
static XLOPER12 *invoke_ring(RingFunction function, PARAM_ring) {
    if (edge != 0 && edge != 1) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResult5 value = {0};
    int32_t status = function(&plate, (int32_t)edge, a, b, q, r, &value, NULL);
    return result(status, &value);
}
#define UDF(c, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##c(PARAM_##shape); \
    XLOPER12 *WINAPI xll_##c(PARAM_##shape) { return invoke_##shape(rm_platesshells_##c, PASS_##shape); }
#include "udf_list.h"
#undef UDF
#define N_round 7
#define N_ring 8
#define NAMES_CIRCULAR "e,h,nu,edge,a,q,r"
#define NAMES_ANNULAR "e,h,nu,edge,a,b,q,r"
#define NAMES_ANNULAR_INNER_LOAD "e,h,nu,edge,a,b,p,r"
#define NAMES_CIRCULAR_LOAD "e,h,nu,edge,a,p,r"
static const struct { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; int count; } rows[] = {
#define UDF(c, id, shape, help) {"xll_" #c, TYPE_##shape, "PLATESSHELLS." #id, NAMES_##id, help, N_##shape},
#include "udf_list.h"
#undef UDF
};
static int text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t n = 0;
    while (n < 255 && source[n] != '\0') { buffer[n + 1] = (unsigned char)source[n]; ++n; }
    if (n == 255 && source[n] != '\0') { return 0; }
    buffer[0] = (XCHAR)n; value->xltype = xltypeStr; value->val.str = buffer; return 1;
}
static int register_row(size_t index, const XLOPER12 *module) {
    if (index >= sizeof(rows) / sizeof(rows[0])) { return 0; }
    XLOPER12 values[18] = {0}; XLOPER12 *args[18] = {0}; XCHAR strings[18][256] = {0};
    const int ring = rows[index].count == 8;
    const char *load = index < 2 ? "Pressure (force/area)" : "Total force (force)";
    const char *descriptions[] = {"Young modulus (force/area)", "Thickness (length)", "Poisson ratio (dimensionless)", "Edge: 0 simply supported, 1 clamped", "Outer radius (length)", ring ? "Inner radius (length)" : load, ring ? load : "Point radius (length)", "Point radius (length)"};
    const char *fields[] = {"", rows[index].procedure, rows[index].type, rows[index].name, rows[index].arguments, "", "ricemath platesshells", "", "", rows[index].help};
    for (size_t i = 0; i < 18; ++i) {
        if (i == 0) { values[i] = *module; }
        else if (i == 5) { values[i] = (XLOPER12){.xltype = xltypeNum, .val.num = 1}; }
        else {
            const char *source = i < 10 ? fields[i] : descriptions[i - 10];
            if (!text(&values[i], strings[i], source)) { return 0; }
        }
        args[i] = &values[i];
    }
    XLOPER12 answer = {0};
    return call_excel(xlfRegister, &answer, 10 + rows[index].count, args) == xlretSuccess && answer.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&excel, (const void *)&address, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (call_excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { if (!register_row(i, &module)) { ok = 0; } }
    XLOPER12 *args[] = {&module};
    if (call_excel(xlFree, NULL, 1, args) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {21, 'r','i','c','e','m','a','t','h',' ','p','l','a','t','e','s','s','h','e','l','l','s'};
    if (action == NULL) { return error_result(xlerrValue); }
    int show = (action->xltype == xltypeNum && action->val.num == 1)
        || (action->xltype == xltypeInt && action->val.w == 1);
    if (!show) { return error_result(xlerrValue); }
    output.xltype = xltypeStr; output.val.str = name; return &output;
}
