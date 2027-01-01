/* Registration and bit-preserving calls through the Windows loader. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_platesshells.h"
#include <errhandlingapi.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <stringapiset.h>
#include <windows.h>
#include <math.h>
#include <winnls.h>
#include "replay.h"
_Static_assert(xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002 && xlfRegister == 149, "engine function numbers");
int check_docs(HMODULE module);
int check_uncertain(HMODULE module);
static int failures;
static int reject_registration;
#define EXPECT_tri "QBBB$"
#define EXPECT_duo "QBB$"
#define EXPECT_four "QBBBB$"
#define EXPECT_cyl "QBBBBQB$"
#define EXPECT_mom "QBBBQBQB$"
#define EXPECT_npatch "QBBBQBQQB$"
#define EXPECT_npoint "QBBBQBQQB$"
#define EXPECT_round "QBBBBBBB$"
#define EXPECT_ring "QBBBBBBBB$"
#define EXPECT_aedge "QBBBQBBBB$"
#define EXPECT_aring "QBBBQBBBBB$"
#define EXPECT_ledge "QBBBQQBQB$"
#define EXPECT_hledge "QBBBQQQQB$"
#define EXPECT_pledge "QBBBQQBQQB$"
#define EXPECT_ooff "QBBBBBBBQB$"
#define EXPECT_round_u "QBBBBBBBBBBBBB$"
#define EXPECT_ring_u "QBBBBBBBBBBBBBBB$"
#define EXPECT_tri_u "QBBBBBB$"
#define EXPECT_duo_u "QBBBB$"
#define EXPECT_four_u "QBBBBBBBB$"
static const struct Registration { const char *procedure; const char *name; const char *type; const char *help; } expected_rows[] = {
#define UDF(c, id, shape, help) {"xll_" #c, "PLATESSHELLS." #id, EXPECT_##shape, help},
#include "udf_list.h"
#undef UDF
#define UDFU(c, id, shape, help) {"xll_" #c "_u", "PLATESSHELLS." #id "_U", EXPECT_##shape##_u, help},
#include "udf_u_list.h"
#undef UDFU
    {"xll_version", "PLATESSHELLS.VERSION", "Q$", "Library version as text. No arguments or units."},
};
static unsigned registrations[sizeof(expected_rows) / sizeof(expected_rows[0])];
static void check(int ok) { if (!ok) { ++failures; } }
static void valid(const char *name, int32_t status) { if (status != 0) { (void)fprintf(stderr, "sample input of %s gives status %d\n", name, (int)status); } check(status == 0); }
static int equals(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s);
    if (v == NULL || v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args != NULL) { *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || args == NULL || count < 10) { return 1; }
    if (reject_registration) { return 1; }
    for (size_t i = 0; i < sizeof(expected_rows) / sizeof(expected_rows[0]); ++i) {
        if (!equals(args[3], expected_rows[i].name)) { continue; }
        check(equals(args[0], "harness")); check(equals(args[1], expected_rows[i].procedure));
        check(equals(args[2], expected_rows[i].type)); check(equals(args[9], expected_rows[i].help));
        if (strcmp(expected_rows[i].procedure, "xll_version") == 0) { check(equals(args[4], "")); }
        check(equals(args[6], "ricemath platesshells"));
        check(count == (int)strlen(expected_rows[i].type) + 8);
        check(args[5]->xltype == xltypeNum); check(args[5]->val.num == 1);
        ++registrations[i]; out->xltype = xltypeNum; out->val.num = (double)i + 1;
        return xlretSuccess;
    }
    return 1;
}
/* Given the loaded XLL, VERSION returns the C library version on every call. */
static void test_version(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Version)(void);
    Version version = NULL;
    FARPROC address = GetProcAddress(module, "xll_version");
    memcpy((void *)&version, (const void *)&address, sizeof(version));
    check(version != NULL);
    if (version == NULL) { return; }
    const char *expected = rm_platesshells_version();
    check(expected != NULL);
    if (expected == NULL) { return; }
    check(expected[0] != '\0');
    check(equals(version(), expected));
    check(equals(version(), expected));
}
static void result(const XLOPER12 *v, const RmPlatesshellsResult5 *expected) {
    const double values[] = {expected->w, expected->slope, expected->mr, expected->mt, expected->shear};
    check(compare_result(v, 0, values, 5));
}
static void numeric_error(const XLOPER12 *v) { check(v != NULL && v->xltype == xltypeErr && v->val.err == xlerrNum); }
#define TEST_round(c, proc) do { \
    typedef XLOPER12 *(WINAPI *Call)(double, double, double, double, double, double, double); \
    Call call = NULL; FARPROC udf_address = (proc); memcpy((void *)&call, (const void *)&udf_address, sizeof(call)); \
    check(call != NULL); if (call == NULL) { break; } \
    RmPlatesshellsResult5 expected = {0}; \
    valid(#c, rm_platesshells_##c(&plate, 1, 2, 3, 1, &expected, NULL)); \
    result(call(plate.e, plate.h, plate.nu, 1, 2, 3, 1), &expected); \
    numeric_error(call(-1, plate.h, plate.nu, 1, 2, 3, 1)); \
    numeric_error(call(plate.e, plate.h, plate.nu, 0.5, 2, 3, 1)); \
    numeric_error(call(plate.e, plate.h, plate.nu, NAN, 2, 3, 1)); \
    numeric_error(call(plate.e, plate.h, plate.nu, 0x1p54, 2, 3, 1)); \
} while (0)
#define TEST_ring(c, proc) do { \
    typedef XLOPER12 *(WINAPI *Call)(double, double, double, double, double, double, double, double); \
    Call call = NULL; FARPROC udf_address = (proc); memcpy((void *)&call, (const void *)&udf_address, sizeof(call)); \
    check(call != NULL); if (call == NULL) { break; } \
    RmPlatesshellsResult5 expected = {0}; \
    valid(#c, rm_platesshells_##c(&plate, 1, 2, 0.5, 0.5, 1, &expected, NULL)); \
    result(call(plate.e, plate.h, plate.nu, 1, 2, 0.5, 0.5, 1), &expected); \
    numeric_error(call(-1, plate.h, plate.nu, 1, 2, 0.5, 0.5, 1)); \
    numeric_error(call(plate.e, plate.h, plate.nu, 2, 2, 0.5, 0.5, 1)); \
} while (0)
/* New shapes: the sample inputs are valid; the UDF must give the bits of the C call. */
static void compare_cells(const XLOPER12 *v, const double *want, size_t count) {
    check(compare_result(v, 0, want, (int)count));
}
#define TEST_tri(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2, 0.7, 0.7}; RmPlatesshellsResult2 r = {0}; \
    valid(#c, rm_platesshells_##c(s[0], s[1], s[2], &r, NULL)); const double w[] = {r.n_meridian, r.n_hoop}; \
    compare_cells(call_udf(SHAPE_tri, a, s), w, 2); \
    numeric_error(call_udf(SHAPE_tri, a, (const double[]){-1, -1, -1})); \
} while (0)
#define TEST_duo(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2, 3}; RmPlatesshellsResult2 r = {0}; \
    valid(#c, rm_platesshells_##c(s[0], s[1], &r, NULL)); const double w[] = {r.n_meridian, r.n_hoop}; \
    compare_cells(call_udf(SHAPE_duo, a, s), w, 2); \
    numeric_error(call_udf(SHAPE_duo, a, (const double[]){2, -3})); \
} while (0)
/* Shared ellipsoid/torus dimensions: both positive, with torus r0 > a. */
#define TEST_four(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2, 2.5, 3.0, 0.7}; RmPlatesshellsResult2 r = {0}; \
    valid(#c, rm_platesshells_##c(s[0], s[1], s[2], s[3], &r, NULL)); const double w[] = {r.n_meridian, r.n_hoop}; \
    compare_cells(call_udf(SHAPE_four, a, s), w, 2); \
    numeric_error(call_udf(SHAPE_four, a, (const double[]){2, -3, 2, 0.7})); \
} while (0)
#define TEST_cyl(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2e11, 0.02, 0.3, 2, 7, -3, 0.1}; RmPlatesshellsResult4 r = {0}; \
    valid(#c, rm_platesshells_##c(&plate, s[3], s + 4, s[6], &r, NULL)); const double w[] = {r.w, r.slope, r.mx, r.qx}; \
    compare_cells(call_udf(SHAPE_cyl, a, s), w, 4); \
    numeric_error(call_udf(SHAPE_cyl, a, (const double[]){-1, 0.02, 0.3, 2, 7, -3, 0.1})); \
} while (0)
#define TEST_mom(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2e11, 0.02, 0.3, 2, 3, 7, 0.8, 0.3, 5}; RmPlatesshellsResultMoments r = {0}; \
    valid(#c, rm_platesshells_##c(&plate, s + 3, s[5], s + 6, 5, &r, NULL)); const double w[] = {r.w, r.mx, r.my, r.mxy}; \
    compare_cells(call_udf(SHAPE_mom, a, s), w, 4); \
    numeric_error(call_udf(SHAPE_mom, a, (const double[]){-1, 0.02, 0.3, 2, 3, 7, 0.8, 0.3, 5})); \
    numeric_error(call_udf(SHAPE_mom, a, (const double[]){2e11, 0.02, 0.3, 2, 3, 7, 0.8, 0.3, 0.5})); \
    numeric_error(call_udf(SHAPE_mom, a, (const double[]){2e11, 0.02, 0.3, 2, 3, 7, 0.8, 0.3, 0x1p54})); \
} while (0)
#define TEST_npatch(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2e11, 0.02, 0.3, 2, 3, 7, 1.1, 1.2, 0.4, 0.6, 0.8, 0.3, 5}; RmPlatesshellsResultMoments r = {0}; \
    valid(#c, rm_platesshells_##c(&plate, s + 3, s[5], s + 6, s + 10, 5, &r, NULL)); const double w[] = {r.w, r.mx, r.my, r.mxy}; \
    compare_cells(call_udf(SHAPE_npatch, a, s), w, 4); \
    numeric_error(call_udf(SHAPE_npatch, a, (const double[]){-1, 0.02, 0.3, 2, 3, 7, 1.1, 1.2, 0.4, 0.6, 0.8, 0.3, 5})); \
} while (0)
#define TEST_npoint(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2e11, 0.02, 0.3, 2, 3, 5, 1, 1.5, 0.6, 1, 5}; RmPlatesshellsResultMoments r = {0}; \
    valid(#c, rm_platesshells_##c(&plate, s + 3, s[5], s + 6, s + 8, 5, &r, NULL)); const double w[] = {r.w, r.mx, r.my, r.mxy}; \
    compare_cells(call_udf(SHAPE_npoint, a, s), w, 4); \
    numeric_error(call_udf(SHAPE_npoint, a, (const double[]){-1, 0.02, 0.3, 2, 3, 5, 1, 1.5, 0.6, 1, 5})); \
} while (0)
#define TEST_ooff(c, proc) do { \
    FARPROC a = (proc); const double s[] = {2e11, 0.02, 0.3, 1, 1, 1, 0.5, 0.5, 1, 60}; RmPlatesshellsResultOffcentre r = {0}; \
    valid(#c, rm_platesshells_##c(&plate, 1, s[4], s[5], s[6], s + 7, 60, &r, NULL)); const double w[] = {r.w, r.mr, r.mt, r.mrt}; \
    compare_cells(call_udf(SHAPE_ooff, a, s), w, 4); \
    numeric_error(call_udf(SHAPE_ooff, a, (const double[]){-1, 0.02, 0.3, 1, 1, 1, 0.5, 0.5, 1, 60})); \
    numeric_error(call_udf(SHAPE_ooff, a, (const double[]){2e11, 0.02, 0.3, 1, 1, 1, 0.5, 0.5, 1, 0})); \
} while (0)
#define TEST_aedge(c, proc) check(test_plate_call(SHAPE_aedge, (proc)))
#define TEST_aring(c, proc) check(test_plate_call(SHAPE_aring, (proc)))
#define TEST_ledge(c, proc) check(test_plate_call(SHAPE_ledge, (proc)))
#define TEST_hledge(c, proc) check(test_plate_call(SHAPE_hledge, (proc)))
#define TEST_pledge(c, proc) check(test_plate_call(SHAPE_pledge, (proc)))
#define UDF(c, id, shape, help) \
    static void test_##c(HMODULE module) { \
        const RmPlatesshellsPlate plate = {2e11, 0.02, 0.3}; (void)plate; \
        TEST_##shape(c, GetProcAddress(module, "xll_" #c)); \
    }
#include "udf_list.h"
#undef UDF
static int export_without_udf(const char *name, size_t n) {
    /* The forms of this language come with its own task. */
    if ((n > 4 && strcmp(name + n - 4, "_f32") == 0) ||
        (n > 6 && strcmp(name + n - 6, "_ratio") == 0) ||
        (n > 4 && strcmp(name + n - 4, "_i64") == 0)) { return 1; }
    /* Error metadata is not a worksheet calculation. */
    if (strcmp(name, "error_kind") == 0) { return 1; }
    /* The series helpers take a C callback, which a worksheet cell cannot pass. */
    return strcmp(name, "series_sum_st") == 0 || strcmp(name, "series_sum_aitken") == 0;
}
/* Every other C export of the header needs a UDF row; a missing one is named. */
static void check_exports(void) {
    static const char *const names[] = {
#define UDF(c, id, shape, help) #c,
#include "udf_list.h"
#undef UDF
    };
    FILE *file = fopen("capi/include/ricemath_platesshells.h", "r");
    check(file != NULL);
    if (file == NULL) { return; }
    static char line[4096]; const char prefix[] = "int32_t rm_platesshells_";
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, prefix, sizeof(prefix) - 1) != 0) { continue; }
        char name[96] = {0}; size_t n = strcspn(line + sizeof(prefix) - 1, "(");
        if (n >= sizeof(name)) { continue; }
        memcpy(name, line + sizeof(prefix) - 1, n);
        if (export_without_udf(name, n)) { continue; }
        int found = 0;
        for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) { if (strcmp(names[i], name) == 0) { found = 1; } }
        if (!found) { (void)fprintf(stderr, "no UDF row for export %s\n", name); }
        check(found);
    }
    (void)fclose(file);
}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    wchar_t path[1024] = {0};
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    test_version(module);
    typedef int (WINAPI *Lifecycle)(void);
    Lifecycle open = NULL; Lifecycle close = NULL;
    FARPROC address = GetProcAddress(module, "xlAutoOpen"); memcpy((void *)&open, (const void *)&address, sizeof(open));
    address = GetProcAddress(module, "xlAutoClose"); memcpy((void *)&close, (const void *)&address, sizeof(close));
    check(open != NULL && close != NULL);
    if (open == NULL || close == NULL) { return 1; }
    check(open() == 1);
    for (size_t i = 0; i < sizeof(registrations) / sizeof(registrations[0]); ++i) { check(registrations[i] == 1); }
#define UDF(c, id, shape, help) test_##c(module);
#include "udf_list.h"
#undef UDF
    test_version(module);
    typedef XLOPER12 *(WINAPI *Info)(const XLOPER12 *);
    Info info = NULL; address = GetProcAddress(module, "xlAddInManagerInfo12");
    memcpy((void *)&info, (const void *)&address, sizeof(info)); check(info != NULL);
    if (info != NULL) {
        XLOPER12 action = {.xltype = xltypeInt, .val.w = 1};
        check(equals(info(&action), "ricemath platesshells"));
        action = (XLOPER12){.xltype = xltypeNum, .val.num = 1};
        check(equals(info(&action), "ricemath platesshells"));
        const XLOPER12 *bad = info(NULL); check(bad != NULL);
        if (bad != NULL) { check(bad->xltype == xltypeErr && bad->val.err == xlerrValue); }
    }
    failures += test_replay_parser();
    failures += replay_plate_cases(module);
    failures += replay_offcentre_cases(module);
    check_exports();
    check(check_docs(module));
    check(check_uncertain(module));
    check(argc > 2);
    if (argc > 2) { failures += run_replay(module, argv[2]); }
    reject_registration = 1; check(open() == 0);
    check(close() == 1); check(FreeLibrary(module) != 0);
    (void)printf("XLL: registrations, numeric bits, invalid inputs and replay: %d failures\n", failures);
    return failures != 0;
}
