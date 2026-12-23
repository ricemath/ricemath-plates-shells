/* The _U functions of the XLL against tests/data/uncertain_reference.tsv, and their error and note cells. */
#include "xll_abi.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <minwindef.h>
#include <libloaderapi.h>

int check_uncertain(HMODULE module);

typedef XLOPER12 *(WINAPI *U2)(double, double);
typedef XLOPER12 *(WINAPI *U3)(double, double, double);
typedef XLOPER12 *(WINAPI *U4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *U7)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U13)(double, double, double, double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U15)(double, double, double, double, double, double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U6)(double, double, double, double, double, double);
#define V6 v[0], v[1], v[2], v[3], v[4], v[5]
#define V8 V6, v[6], v[7]
static XLOPER12 *call_count(FARPROC address, size_t count, const double *v) {
    union { FARPROC address; U2 f2; U3 f3; U4 f4; U6 f6; U7 f7; U8 f8; U13 f13; U15 f15; } u;
    u.address = address;
    switch (count) {
    case 2: return u.f2(v[0], v[1]);
    case 3: return u.f3(v[0], v[1], v[2]);
    case 4: return u.f4(v[0], v[1], v[2], v[3]);
    case 6: return u.f6(V6);
    case 7: return u.f7(V6, v[6]);
    case 8: return u.f8(V8);
    case 13: return u.f13(V8, v[8], v[9], v[10], v[11], v[12]);
    case 15: return u.f15(V8, v[8], v[9], v[10], v[11], v[12], v[13], v[14]);
    default: return NULL;
    }
}
static int is_plate(const char *name) {
    static const char *const plates[] = {"circular_uniform", "annular_uniform", "annular_inner_load", "circular_point", "circular_patch"};
    for (size_t i = 0; i < sizeof(plates) / sizeof(plates[0]); ++i) { if (strcmp(plates[i], name) == 0) { return 1; } }
    return 0;
}
static size_t parse_list(const char *text, double *out, size_t capacity) {
    size_t n = 0; const char *p = text;
    while (*p != '\0' && n < capacity) {
        char *end = NULL; out[n++] = strtod(p, &end);
        if (end == p) { return 0; }
        p = *end == ',' ? end + 1 : end;
    }
    return n;
}
static int close_to(double got, double want) { return fabs(got - want) <= 1e-9 * fabs(want) + 1e-15; }
static int same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0;
    memcpy(&x, &a, sizeof(x)); memcpy(&y, &b, sizeof(y));
    return x == y;
}
static int note_is(const XLOPER12 *cell, const char *want) {
    size_t n = strlen(want);
    if (cell->xltype != xltypeStr || cell->val.str == NULL || cell->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (cell->val.str[i + 1U] != (unsigned char)want[i]) { return 0; } }
    return 1;
}
static FARPROC symbol(HMODULE module, const char *name, int unc) {
    char full[128] = {0};
    (void)snprintf(full, sizeof(full), "xll_%s%s", name, unc ? "_u" : "");
    return GetProcAddress(module, full);
}
/* One reference row: the plain call and the _U call, value bits and std_dev. */
static int one_row(HMODULE module, char *fields[8]) {
    double v[32] = {0}; double s[16] = {0}; double plain[16] = {0}; double all[32] = {0};
    size_t nv = parse_list(fields[2], v, 16); size_t ns = parse_list(fields[3], s, 16);
    if (nv == 0 || nv != ns) { return 0; }
    size_t shift = 0;
    if (is_plate(fields[0])) {
        for (size_t i = 0; i < nv; ++i) { plain[i < 3 ? i : i + 1U] = v[i]; }
        plain[3] = strcmp(fields[1], "clamped") == 0 ? 1 : 0; shift = 1;
    } else { memcpy(plain, v, nv * sizeof(double)); }
    memcpy(all, plain, (nv + shift) * sizeof(double)); memcpy(all + nv + shift, s, ns * sizeof(double));
    const XLOPER12 *plain_result = call_count(symbol(module, fields[0], 0), nv + shift, plain);
    /* Both calls answer in the same output operand: keep the plain values first. */
    double plain_cells[5] = {0};
    if (plain_result == NULL || plain_result->xltype != xltypeMulti || plain_result->val.array.columns > 5) { return 0; }
    for (int32_t i = 0; i < plain_result->val.array.columns; ++i) { plain_cells[i] = plain_result->val.array.lparray[i].val.num; }
    const XLOPER12 *got = call_count(symbol(module, fields[0], 1), nv + shift + ns, all);
    const size_t index = (size_t)strtoul(fields[4], NULL, 10);
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.columns != 3 || index >= 5 || (size_t)got->val.array.rows <= index) { return 0; }
    const XLOPER12 *row = got->val.array.lparray + 3U * index;
    return row[0].xltype == xltypeNum && row[1].xltype == xltypeNum && row[2].xltype == xltypeStr
        && same_bits(row[0].val.num, plain_cells[index])
        && close_to(row[1].val.num, strtod(fields[7], NULL));
}
static int reference(HMODULE module) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { (void)fprintf(stderr, "missing tests/data/uncertain_reference.tsv\n"); return 1; }
    static char line[4096]; int failures = 0; int rows = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        char *fields[8] = {0}; size_t n = 0; char *p = line;
        const size_t cut = strcspn(line, "\r\n");
        if (cut < sizeof(line)) { line[cut] = '\0'; }
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0 || strncmp(line, "plate\t", 6) == 0) { continue; }
        while (n < 8) { fields[n++] = p; p = strchr(p, '\t'); if (p == NULL) { break; } *p++ = '\0'; }
        if (n != 8) { ++failures; continue; }
        if (symbol(module, fields[0], 1) == NULL) { continue; }
        ++rows;
        if (!one_row(module, fields)) { (void)fprintf(stderr, "uncertain reference row failed: %s %s index %s\n", fields[0], fields[1], fields[4]); ++failures; }
    }
    (void)fclose(file);
    if (rows < 40) { (void)fprintf(stderr, "only %d uncertain reference rows used\n", rows); ++failures; }
    return failures;
}
/* Given the _U calls with unusual cells, then the note, the error and the exact cases hold. */
static int edge_cases(HMODULE module) {
    int failures = 0;
    FARPROC sphere = symbol(module, "sphere_pressure", 1); FARPROC dome = symbol(module, "spherical_dome_weight", 1);
    FARPROC circular = symbol(module, "circular_uniform", 1);
    if (sphere == NULL || dome == NULL || circular == NULL) { return 1; }
    const double exact[] = {7.1, 2.3, 0, 0};
    const XLOPER12 *r = call_count(sphere, 4, exact);
    failures += !(r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 2 && r->val.array.columns == 3
        && r->val.array.lparray[1].val.num == 0 && note_is(&r->val.array.lparray[2], ""));
    const double negative[] = {7.1, 2.3, -1, 0};
    r = call_count(sphere, 4, negative);
    failures += !(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
    const double near_limit[] = {7.1, 2.3, 0.001, 0, 0, 0.01};
    r = call_count(dome, 6, near_limit);
    failures += !(r != NULL && r->xltype == xltypeMulti && note_is(&r->val.array.lparray[2], "near_limit: phi"));
    const double bad_edge[] = {2e11, 0.02, 0.3, 2, 1, 1e4, 0, 0, 0, 0, 0, 0, 0};
    r = call_count(circular, 13, bad_edge);
    failures += !(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
    return failures;
}
int check_uncertain(HMODULE module) {
    int failures = reference(module) + edge_cases(module);
    (void)printf("XLL _U: reference table, notes and errors: %d failures\n", failures);
    return failures == 0;
}
