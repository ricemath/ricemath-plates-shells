/* Windows host: registration contract and bitwise C ABI equivalence. */
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include "xll_abi.h"
#include <stddef.h>
#include <stdint.h>
#include "ricemath_platesshells.h"
#include <stdio.h>
#include <string.h>
#include <wchar.h>

_Static_assert(xlGetName == 0x4009 && xlFree == 0x4000 && xlCoerce == 0x4002, "Excel special function numbers");
static unsigned registrations[4];
static int failures;
static const char *const ids[] = {"CIRCULAR", "ANNULAR", "ANNULAR_INNER_LOAD", "CIRCULAR_LOAD"};
static void check(int ok) { if (!ok) { ++failures; } }
static int equal_text(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && result != NULL) { result->xltype = xltypeStr; result->val.str = name; return xlretSuccess; }
    if (function == xlFree) { return xlretSuccess; }
    if (function == xlCoerce && result != NULL && count > 0 && args != NULL && args[0] != NULL) { *result = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count < 10 || args == NULL) { ++failures; return 1; }
    int found = 0;
    for (size_t i = 0; i < 4; ++i) {
        char name_text[64];
        (void)snprintf(name_text, sizeof(name_text), "PLATESSHELLS.%s", ids[i]);
        if (equal_text(args[3], name_text)) {
            ++registrations[i]; found = 1;
            check(equal_text(args[2], (i == 1 || i == 2) ? "QBBBBBBBB$" : "QBBBBBBB$"));
            check(equal_text(args[6], "ricemath platesshells"));
            check(args[9] != NULL && args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        }
    }
    check(found);
    if (result != NULL) { result->xltype = xltypeNum; result->val.num = 1; }
    return xlretSuccess;
}
typedef XLOPER12 *(WINAPI *Round)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Ring)(double, double, double, double, double, double, double, double);
static void compare(const XLOPER12 *result, const RmPlatesshellsResult5 *expected) {
    const double values[] = {expected->w, expected->slope, expected->mr, expected->mt, expected->shear};
    if (result == NULL || result->xltype != xltypeMulti || result->val.array.rows != 1 || result->val.array.columns != 5 || result->val.array.lparray == NULL) { check(0); return; }
    for (size_t i = 0; i < 5; ++i) {
        check(result->val.array.lparray[i].xltype == xltypeNum);
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &result->val.array.lparray[i].val.num, sizeof(actual_bits));
        memcpy(&expected_bits, &values[i], sizeof(expected_bits)); check(actual_bits == expected_bits);
    }
}
static void invalid_edges(size_t index, Round round, Ring ring) {
    const double edges[] = {-1, 0.5, 2, 9007199254740994.0};
    for (size_t i = 0; i < sizeof(edges) / sizeof(edges[0]); ++i) {
        const XLOPER12 *value = (index == 0 || index == 3) ? round(2e11, 0.01, 0.3, edges[i], 1, 50, 0.6) : ring(2e11, 0.01, 0.3, edges[i], 1, 0.3, 50, 0.6);
        check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
    }
}
static void exercise(size_t i, FARPROC proc) {
    const RmPlatesshellsPlate plate = {2e11, 0.01, 0.3};
    Round round = NULL; Ring ring = NULL;
        memcpy((void *)&round, (const void *)&proc, sizeof(round)); memcpy((void *)&ring, (const void *)&proc, sizeof(ring));
        invalid_edges(i, round, ring);
        for (int edge = 0; edge < 2; ++edge) {
            RmPlatesshellsResult5 expected = {0};
            const XLOPER12 *result;
            if (i == 0 || i == 3) {
                int32_t status = i == 0 ? rm_platesshells_circular_uniform(&plate, edge, 1, 50, 0.6, &expected, NULL) : rm_platesshells_circular_point(&plate, edge, 1, 50, 0.6, &expected, NULL);
                check(status == 0); result = round(plate.e, plate.h, plate.nu, edge, 1, 50, 0.6); compare(result, &expected);
                result = round(plate.e, plate.h, plate.nu, 0.5, 1, 50, 0.6);
            } else {
                int32_t status = i == 1 ? rm_platesshells_annular_uniform(&plate, edge, 1, 0.3, 50, 0.6, &expected, NULL) : rm_platesshells_annular_inner_load(&plate, edge, 1, 0.3, 50, 0.6, &expected, NULL);
                check(status == 0); result = ring(plate.e, plate.h, plate.nu, edge, 1, 0.3, 50, 0.6); compare(result, &expected);
                result = ring(-1, plate.h, plate.nu, edge, 1, 0.3, 50, 0.6);
            }
            check(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrNum);
        }
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    wchar_t path[32768];
    if (MultiByteToWideChar(65001, 8, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_addin)(void) = NULL;
    int (WINAPI *close_addin)(void) = NULL;
    FARPROC open_proc = GetProcAddress(module, "xlAutoOpen");
    FARPROC close_proc = GetProcAddress(module, "xlAutoClose");
    memcpy((void *)&open_addin, (const void *)&open_proc, sizeof(open_addin)); memcpy((void *)&close_addin, (const void *)&close_proc, sizeof(close_addin));
    if (open_addin == NULL || close_addin == NULL) { return 1; }
    check(open_addin() == 1);
    const char *const exports[] = {"xll_circular_uniform", "xll_annular_uniform", "xll_annular_inner_load", "xll_circular_point"};
    for (size_t i = 0; i < 4; ++i) {
        FARPROC proc = GetProcAddress(module, exports[i]);
        check(registrations[i] == 1 && proc != NULL);
        if (proc == NULL) { continue; }
        exercise(i, proc);
    }
    check(close_addin() == 1);
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: 4 registrations, bitwise results and invalid inputs: %d failures\n", failures);
    return failures == 0 ? 0 : 1;
}
