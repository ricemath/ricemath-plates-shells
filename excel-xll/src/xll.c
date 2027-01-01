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
static XLOPER12 *result_n(int32_t status, const double *numbers, size_t count) {
    if (status != 0) { return error_result((status & 255) == RM_PLATESSHELLS_INVALID_INPUT ? xlerrNum : xlerrValue); }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = numbers[i]; }
    output.xltype = xltypeMulti; output.val.array.lparray = cells;
    output.val.array.rows = 1; output.val.array.columns = (int32_t)count; return &output;
}
static XLOPER12 *result(int32_t status, const RmPlatesshellsResult5 *value) {
    const double numbers[] = {value->w, value->slope, value->mr, value->mt, value->shear};
    return result_n(status, numbers, 5);
}
static int read_slice(XLOPER12 *argument, double *numbers, int32_t count) {
    if (argument == NULL) { return 0; }
    XLOPER12 coerced = {0}; const XLOPER12 *source = argument; int owned = 0;
    if (argument->xltype != xltypeMulti) {
        XLOPER12 kind = {.xltype = xltypeInt, .val.w = xltypeMulti}; XLOPER12 *args[] = {argument, &kind};
        if (excel == NULL || call_excel(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
        source = &coerced; owned = 1;
    }
    int ok = source->xltype == xltypeMulti && source->val.array.lparray != NULL
        && source->val.array.rows >= 1 && source->val.array.columns >= 1
        && (int64_t)source->val.array.rows * source->val.array.columns == count;
    for (int32_t i = 0; ok && i < count; ++i) {
        const XLOPER12 *cell = &source->val.array.lparray[i];
        if (cell->xltype != xltypeNum) { ok = 0; } else { numbers[i] = cell->val.num; }
    }
    if (owned) { XLOPER12 *args[] = {&coerced}; (void)call_excel(xlFree, NULL, 1, args); }
    return ok;
}
static int checked_count(double value, uint32_t *terms) {
    if (!(value >= 0 && value <= 4294967295.0) || (double)(uint32_t)value != value) { return 0; }
    *terms = (uint32_t)value; return 1;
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
#define PARAM_tri double a, double b, double c
#define PASS_tri a, b, c
#define PARAM_duo double a, double b
#define PASS_duo a, b
#define PARAM_four double a, double b, double c, double d
#define PASS_four a, b, c, d
#define PARAM_cyl double e, double h, double nu, double radius, XLOPER12 *loads, double x
#define PASS_cyl e, h, nu, radius, loads, x
#define PARAM_mom double e, double h, double nu, XLOPER12 *size, double q, XLOPER12 *at, double terms
#define PASS_mom e, h, nu, size, q, at, terms
#define PARAM_npatch double e, double h, double nu, XLOPER12 *size, double q, XLOPER12 *extra, XLOPER12 *at, double terms
#define PASS_npatch e, h, nu, size, q, extra, at, terms
#define PARAM_npoint PARAM_npatch
#define PASS_npoint PASS_npatch
typedef int32_t (*TriFunction)(double, double, double, RmPlatesshellsResult2 *, RmPlatesshellsErrorDetail *);
typedef int32_t (*DuoFunction)(double, double, RmPlatesshellsResult2 *, RmPlatesshellsErrorDetail *);
typedef int32_t (*FourFunction)(double, double, double, double, RmPlatesshellsResult2 *, RmPlatesshellsErrorDetail *);
typedef int32_t (*CylFunction)(const RmPlatesshellsPlate *, double, const double *, double, RmPlatesshellsResult4 *, RmPlatesshellsErrorDetail *);
typedef int32_t (*MomFunction)(const RmPlatesshellsPlate *, const double *, double, const double *, uint32_t, RmPlatesshellsResultMoments *, RmPlatesshellsErrorDetail *);
typedef int32_t (*PatchFunction)(const RmPlatesshellsPlate *, const double *, double, const double *, const double *, uint32_t, RmPlatesshellsResultMoments *, RmPlatesshellsErrorDetail *);
static XLOPER12 *result2(int32_t status, const RmPlatesshellsResult2 *value) {
    const double numbers[] = {value->n_meridian, value->n_hoop};
    return result_n(status, numbers, 2);
}
static XLOPER12 *invoke_tri(TriFunction function, PARAM_tri) {
    RmPlatesshellsResult2 value = {0};
    int32_t status = function(a, b, c, &value, NULL);
    return result2(status, &value);
}
static XLOPER12 *invoke_duo(DuoFunction function, PARAM_duo) {
    RmPlatesshellsResult2 value = {0};
    int32_t status = function(a, b, &value, NULL);
    return result2(status, &value);
}
static XLOPER12 *invoke_four(FourFunction function, PARAM_four) {
    RmPlatesshellsResult2 value = {0};
    int32_t status = function(a, b, c, d, &value, NULL);
    return result2(status, &value);
}
static XLOPER12 *invoke_cyl(CylFunction function, PARAM_cyl) {
    double values[2] = {0};
    if (!read_slice(loads, values, 2)) { return error_result(xlerrValue); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResult4 value = {0};
    int32_t status = function(&plate, radius, values, x, &value, NULL);
    const double numbers[] = {value.w, value.slope, value.mx, value.qx};
    return result_n(status, numbers, 4);
}
static XLOPER12 *moments(int32_t status, const RmPlatesshellsResultMoments *value) {
    const double numbers[] = {value->w, value->mx, value->my, value->mxy};
    return result_n(status, numbers, 4);
}
static XLOPER12 *invoke_mom(MomFunction function, PARAM_mom) {
    double sizes[2] = {0}; double points[2] = {0}; uint32_t count = 0;
    if (!read_slice(size, sizes, 2) || !read_slice(at, points, 2)) { return error_result(xlerrValue); }
    if (!checked_count(terms, &count)) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResultMoments value = {0};
    int32_t status = function(&plate, sizes, q, points, count, &value, NULL);
    return moments(status, &value);
}
static XLOPER12 *invoke_patch(PatchFunction function, int32_t length, PARAM_npatch) {
    double sizes[2] = {0}; double points[2] = {0}; double load[4] = {0}; uint32_t count = 0;
    if (!read_slice(size, sizes, 2) || !read_slice(extra, load, length) || !read_slice(at, points, 2)) { return error_result(xlerrValue); }
    if (!checked_count(terms, &count)) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResultMoments value = {0};
    int32_t status = function(&plate, sizes, q, load, points, count, &value, NULL);
    return moments(status, &value);
}
static XLOPER12 *invoke_npatch(PatchFunction function, PARAM_npatch) { return invoke_patch(function, 4, PASS_npatch); }
static XLOPER12 *invoke_npoint(PatchFunction function, PARAM_npatch) { return invoke_patch(function, 2, PASS_npatch); }
/* Expanded edge pairs use worksheet ranges, like the dimension and position pairs. */
static int read_edges(XLOPER12 *argument, int32_t edges[2], uint32_t maximum) {
    double values[2] = {0};
    if (!read_slice(argument, values, 2)) { return 0; }
    for (size_t i = 0; i < 2; ++i) {
        uint32_t edge = 0;
        if (!checked_count(values[i], &edge) || edge > maximum) { return 0; }
        edges[i] = (int32_t)edge;
    }
    return 1;
}
#define PARAM_aedge double e, double h, double nu, XLOPER12 *edges, double a, double b, double q, double r
#define PASS_aedge e, h, nu, edges, a, b, q, r
#define PARAM_aring double e, double h, double nu, XLOPER12 *edges, double a, double b, double p, double c, double r
#define PASS_aring e, h, nu, edges, a, b, p, c, r
#define PARAM_ledge double e, double h, double nu, XLOPER12 *edges, XLOPER12 *size, double q, XLOPER12 *at, double terms
#define PASS_ledge e, h, nu, edges, size, q, at, terms
#define PARAM_hledge double e, double h, double nu, XLOPER12 *edges, XLOPER12 *size, XLOPER12 *q, XLOPER12 *at, double terms
#define PASS_hledge e, h, nu, edges, size, q, at, terms
#define PARAM_pledge double e, double h, double nu, XLOPER12 *edges, XLOPER12 *size, double p, XLOPER12 *load, XLOPER12 *at, double terms
#define PASS_pledge e, h, nu, edges, size, p, load, at, terms
typedef int32_t (*aedgeFunction)(const RmPlatesshellsPlate *, const int32_t *, double, double, double, double, RmPlatesshellsResult5 *, RmPlatesshellsErrorDetail *);
static XLOPER12 *invoke_aedge(aedgeFunction function, PARAM_aedge) {
    int32_t pair[2] = {0};
    if (!read_edges(edges, pair, 3)) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResult5 value = {0};
    int32_t status = function(&plate, pair, a, b, q, r, &value, NULL);
    return result(status, &value);
}
typedef int32_t (*aringFunction)(const RmPlatesshellsPlate *, const int32_t *, double, double, double, double, double, RmPlatesshellsResult5 *, RmPlatesshellsErrorDetail *);
static XLOPER12 *invoke_aring(aringFunction function, PARAM_aring) {
    int32_t pair[2] = {0};
    if (!read_edges(edges, pair, 3)) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResult5 value = {0};
    int32_t status = function(&plate, pair, a, b, p, c, r, &value, NULL);
    return result(status, &value);
}
typedef int32_t (*ledgeFunction)(const RmPlatesshellsPlate *, const int32_t *, const double *, double, const double *, uint32_t, RmPlatesshellsResultMoments *, RmPlatesshellsErrorDetail *);
static XLOPER12 *invoke_ledge(ledgeFunction function, PARAM_ledge) {
    int32_t pair[2] = {0};
    if (!read_edges(edges, pair, 2)) { return error_result(xlerrNum); }
    double sizes[2] = {0}; double points[2] = {0}; uint32_t count = 0;
    if (!read_slice(size, sizes, 2) || !read_slice(at, points, 2)) { return error_result(xlerrValue); }
    if (!checked_count(terms, &count)) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResultMoments value = {0};
    int32_t status = function(&plate, pair, sizes, q, points, count, &value, NULL);
    return moments(status, &value);
}
typedef int32_t (*hledgeFunction)(const RmPlatesshellsPlate *, const int32_t *, const double *, const double *, const double *, uint32_t, RmPlatesshellsResultMoments *, RmPlatesshellsErrorDetail *);
static XLOPER12 *invoke_hledge(hledgeFunction function, PARAM_hledge) {
    int32_t pair[2] = {0};
    if (!read_edges(edges, pair, 2)) { return error_result(xlerrNum); }
    double sizes[2] = {0}; double points[2] = {0}; uint32_t count = 0;
    if (!read_slice(size, sizes, 2) || !read_slice(at, points, 2)) { return error_result(xlerrValue); }
    if (!checked_count(terms, &count)) { return error_result(xlerrNum); }
    double extra[2] = {0};
    if (!read_slice(q, extra, 2)) { return error_result(xlerrValue); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResultMoments value = {0};
    int32_t status = function(&plate, pair, sizes, extra, points, count, &value, NULL);
    return moments(status, &value);
}
typedef int32_t (*pledgeFunction)(const RmPlatesshellsPlate *, const int32_t *, const double *, double, const double *, const double *, uint32_t, RmPlatesshellsResultMoments *, RmPlatesshellsErrorDetail *);
static XLOPER12 *invoke_pledge(pledgeFunction function, PARAM_pledge) {
    int32_t pair[2] = {0};
    if (!read_edges(edges, pair, 2)) { return error_result(xlerrNum); }
    double sizes[2] = {0}; double points[2] = {0}; uint32_t count = 0;
    if (!read_slice(size, sizes, 2) || !read_slice(at, points, 2)) { return error_result(xlerrValue); }
    if (!checked_count(terms, &count)) { return error_result(xlerrNum); }
    double extra[2] = {0};
    if (!read_slice(load, extra, 2)) { return error_result(xlerrValue); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResultMoments value = {0};
    int32_t status = function(&plate, pair, sizes, p, extra, points, count, &value, NULL);
    return moments(status, &value);
}
#define PARAM_ooff double e, double h, double nu, double edge, double a, double p, double c, XLOPER12 *at, double terms
#define PASS_ooff e, h, nu, edge, a, p, c, at, terms
typedef int32_t (*ooffFunction)(const RmPlatesshellsPlate *, int32_t, double, double, double, const double *, uint32_t, RmPlatesshellsResultOffcentre *, RmPlatesshellsErrorDetail *);
static XLOPER12 *invoke_ooff(ooffFunction function, PARAM_ooff) {
    if (edge != 0 && edge != 1) { return error_result(xlerrNum); }
    double points[2] = {0}; uint32_t count = 0;
    if (!read_slice(at, points, 2)) { return error_result(xlerrValue); }
    if (!checked_count(terms, &count)) { return error_result(xlerrNum); }
    const RmPlatesshellsPlate plate = {e, h, nu}; RmPlatesshellsResultOffcentre value = {0};
    int32_t status = function(&plate, (int32_t)edge, a, p, c, points, count, &value, NULL);
    const double numbers[] = {value.w, value.mr, value.mt, value.mrt};
    return result_n(status, numbers, 4);
}
#define UDF(c, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##c(PARAM_##shape); \
    XLOPER12 *WINAPI xll_##c(PARAM_##shape) { return invoke_##shape(rm_platesshells_##c, PASS_##shape); }
#include "udf_list.h"
#undef UDF
#define N_aedge 8
#define N_aring 9
#define N_ledge 8
#define N_hledge 8
#define N_pledge 9
#define N_ooff 9
#define NAMES_CIRCULAR_OFFCENTRE "e,h,nu,edge,a,p,c,at,terms"
#define NAMES_ANNULAR_UNIFORM_EDGES "e,h,nu,edges,a,b,q,r"
#define NAMES_ANNULAR_RING "e,h,nu,edges,a,b,p,c,r"
#define NAMES_LEVY_EDGES_UNIFORM "e,h,nu,edges,size,q,at,terms"
#define NAMES_LEVY_EDGES_HYDROSTATIC NAMES_LEVY_EDGES_UNIFORM
#define NAMES_LEVY_EDGES_POINT "e,h,nu,edges,size,p,load,at,terms"
#define N_round 7
#define N_ring 8
#define N_tri 3
#define N_duo 2
#define N_four 4
#define N_cyl 6
#define N_mom 7
#define N_npatch 8
#define N_npoint 8
#define NAMES_CIRCULAR_PATCH "e,h,nu,edge,a,q,c,r"
#define NAMES_CYLINDER_EDGE "e,h,nu,radius,loads,x"
#define NAMES_SPHERICAL_DOME_WEIGHT "g,radius,phi"
#define NAMES_SPHERICAL_DOME_SNOW "s,radius,phi"
#define NAMES_CONICAL_ROOF_WEIGHT "g,alpha,s"
#define NAMES_LEVY_SIMPLY_SUPPORTED "e,h,nu,size,q,at,terms"
#define NAMES_LEVY_CLAMPED NAMES_LEVY_SIMPLY_SUPPORTED
#define NAMES_NAVIER_UNIFORM NAMES_LEVY_SIMPLY_SUPPORTED
#define NAMES_SPHERE_PRESSURE "p,radius"
#define NAMES_CYLINDER_PRESSURE "p,radius"
#define NAMES_CONE_PRESSURE "p,alpha,r0"
#define NAMES_ELLIPSOID_PRESSURE "p,a,b,phi"
#define NAMES_TORUS_PRESSURE "p,a,r0,phi"
#define NAMES_NAVIER_PATCH "e,h,nu,size,q,patch,at,terms"
#define NAMES_NAVIER_POINT "e,h,nu,size,p,load,at,terms"
#define NAMES_CIRCULAR "e,h,nu,edge,a,q,r"
#define NAMES_ANNULAR "e,h,nu,edge,a,b,q,r"
#define NAMES_ANNULAR_INNER_LOAD "e,h,nu,edge,a,b,p,r"
#define NAMES_CIRCULAR_LOAD "e,h,nu,edge,a,p,r"
#define SD_round "sd1,sd2,sd3,sd4,sd5,sd6"
#define SD_ring "sd1,sd2,sd3,sd4,sd5,sd6,sd7"
#define SD_tri "sd1,sd2,sd3"
#define SD_duo "sd1,sd2"
#define SD_four "sd1,sd2,sd3,sd4"
#include "xll_u.h"
_Static_assert(N_round_u == 13 && N_ring_u == 15, "argument counts of the _U functions");
typedef struct { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; int count; } RegistrationRow;
static const RegistrationRow rows[] = {
#define UDF(c, id, shape, help) {"xll_" #c, TYPE_##shape, "PLATESSHELLS." #id, NAMES_##id, help, N_##shape},
#include "udf_list.h"
#undef UDF
#define UDFU(c, id, shape, help) {"xll_" #c "_u", TYPE_##shape##_u, "PLATESSHELLS." #id "_U", NAMES_##id "," SD_##shape, help, N_##shape##_u},
#include "udf_u_list.h"
#undef UDFU
    {"xll_version", "Q$", "PLATESSHELLS.VERSION", "", "Library version as text. No arguments or units.", 0},
};
static int text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t n = strlen(source);
    if (n > 255) { return 0; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)source[i]; }
    buffer[0] = (XCHAR)n; value->xltype = xltypeStr; value->val.str = buffer; return 1;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
    static _Thread_local XCHAR buffer[256];
    if (!text(&output, buffer, rm_platesshells_version())) { return error_result(xlerrValue); }
    return &output;
}
static const char *argument_name(const char *list, size_t position, char *token) {
    size_t start = 0;
    for (size_t skipped = 0; skipped < position && list[start] != '\0'; ++start) { if (list[start] == ',') { ++skipped; } }
    size_t n = 0;
    while (list[start + n] != '\0' && list[start + n] != ',' && n < 60) { token[n] = list[start + n]; ++n; }
    static const char suffix[] = " (see help)";
    memcpy(token + n, suffix, sizeof(suffix)); return token;
}
static int register_row(size_t index, const XLOPER12 *module) {
    if (index >= sizeof(rows) / sizeof(rows[0])) { return 0; }
    const RegistrationRow row = rows[index];
    XLOPER12 values[26] = {0}; XLOPER12 *args[26] = {0}; XCHAR strings[26][256] = {0};
    const int ring = row.count == 8;
    const char *load = index < 2 ? "Pressure (force/area)" : "Total force (force)";
    const char *descriptions[] = {"Young modulus (force/area)", "Thickness (length)", "Poisson ratio (dimensionless)", "Edge: 0 simply supported, 1 clamped", "Outer radius (length)", ring ? "Inner radius (length)" : load, ring ? load : "Point radius (length)", "Point radius (length)"};
    char token[96] = {0};
    const char *fields[] = {"", row.procedure, row.type, row.name, row.arguments, "", "ricemath platesshells", "", "", row.help};
    for (size_t i = 0; i < 10U + (size_t)row.count; ++i) {
        if (i == 0) { values[i] = *module; }
        else if (i == 5) { values[i] = (XLOPER12){.xltype = xltypeNum, .val.num = 1}; }
        else {
            const char *source = NULL;
            if (i < 10) { source = fields[i]; }
            else if (index < 4) { source = descriptions[i - 10]; }
            else { source = argument_name(row.arguments, i - 10, token); }
            if (!text(&values[i], strings[i], source)) { return 0; }
        }
        args[i] = &values[i];
    }
    XLOPER12 answer = {0};
    return call_excel(xlfRegister, &answer, 10 + row.count, args) == xlretSuccess && answer.xltype == xltypeNum;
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
