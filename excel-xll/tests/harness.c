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
/* The replay unit is part of this program. */
#include "replay.c" // NOLINT(bugprone-suspicious-include)
_Static_assert(xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002 && xlfRegister == 149, "engine function numbers");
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
static const struct Registration { const char *procedure; const char *name; const char *type; const char *help; } expected_rows[] = {
#define UDF(c, id, shape, help) {"xll_" #c, "PLATESSHELLS." #id, EXPECT_##shape, help},
#include "udf_list.h"
#undef UDF
};
static unsigned registrations[sizeof(expected_rows) / sizeof(expected_rows[0])];
static void check(int ok) { if (!ok) { ++failures; } }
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
    if (fn != xlfRegister || args == NULL || count < 11) { return 1; }
    if (reject_registration) { return 1; }
    for (size_t i = 0; i < sizeof(expected_rows) / sizeof(expected_rows[0]); ++i) {
        if (!equals(args[3], expected_rows[i].name)) { continue; }
        check(equals(args[0], "harness")); check(equals(args[1], expected_rows[i].procedure));
        check(equals(args[2], expected_rows[i].type)); check(equals(args[9], expected_rows[i].help));
        check(equals(args[6], "ricemath platesshells"));
        check(count == (int)strlen(expected_rows[i].type) + 8);
        check(args[5]->xltype == xltypeNum); check(args[5]->val.num == 1);
        ++registrations[i]; out->xltype = xltypeNum; out->val.num = (double)i + 1;
        return xlretSuccess;
    }
    return 1;
}
static void result(const XLOPER12 *v, const RmPlatesshellsResult5 *expected) {
    const double values[] = {expected->w, expected->slope, expected->mr, expected->mt, expected->shear};
    check(v != NULL);
    if (v == NULL) { return; }
    check(v->xltype == xltypeMulti && v->val.array.rows == 1 && v->val.array.columns == 5);
    if (v->xltype != xltypeMulti || v->val.array.lparray == NULL || v->val.array.columns != 5) { return; }
    for (size_t i = 0; i < 5; ++i) {
        check(v->val.array.lparray[i].xltype == xltypeNum);
        uint64_t got = 0; uint64_t want = 0;
        memcpy(&got, &v->val.array.lparray[i].val.num, sizeof(got));
        memcpy(&want, &values[i], sizeof(want)); check(got == want);
    }
}
static void numeric_error(const XLOPER12 *v) { check(v != NULL && v->xltype == xltypeErr && v->val.err == xlerrNum); }
#define TEST_round(c, proc) do { \
    typedef XLOPER12 *(WINAPI *Call)(double, double, double, double, double, double, double); \
    Call call = NULL; FARPROC udf_address = (proc); memcpy((void *)&call, (const void *)&udf_address, sizeof(call)); \
    check(call != NULL); if (call == NULL) { break; } \
    RmPlatesshellsResult5 expected = {0}; \
    check(rm_platesshells_##c(&plate, 1, 2, 3, 1, &expected, NULL) == 0); \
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
    check(rm_platesshells_##c(&plate, 1, 2, 0.5, 3, 1, &expected, NULL) == 0); \
    result(call(plate.e, plate.h, plate.nu, 1, 2, 0.5, 3, 1), &expected); \
    numeric_error(call(-1, plate.h, plate.nu, 1, 2, 0.5, 3, 1)); \
    numeric_error(call(plate.e, plate.h, plate.nu, 2, 2, 0.5, 3, 1)); \
} while (0)
#define UDF(c, id, shape, help) \
    static void test_##c(HMODULE module) { \
        const RmPlatesshellsPlate plate = {2e11, 0.02, 0.3}; \
        TEST_##shape(c, GetProcAddress(module, "xll_" #c)); \
    }
#include "udf_list.h"
#undef UDF
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    wchar_t path[1024] = {0};
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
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
    reject_registration = 1; check(open() == 0);
    check(close() == 1); check(FreeLibrary(module) != 0);
    (void)printf("XLL: four registrations, numeric bits and invalid inputs: %d failures\n", failures);
    return failures != 0;
}
