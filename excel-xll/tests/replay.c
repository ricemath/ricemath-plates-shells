/* Replay of the native fixture results through the registered UDFs (a separate unit of the harness). */
#include "replay.h"
#include "xll_abi.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <math.h>
#include <float.h>
#include "ricemath_platesshells.h"
#include <libloaderapi.h>
#include <minwindef.h>
typedef struct { XLOPER12 operand; XLOPER12 cells[4]; } Slice;
static void fill_slice(Slice *slice, const double *values, int32_t count) {
    for (int32_t i = 0; i < count; ++i) { slice->cells[i].xltype = xltypeNum; slice->cells[i].val.num = values[i]; }
    slice->operand.xltype = xltypeMulti; slice->operand.val.array.lparray = slice->cells;
    slice->operand.val.array.rows = 1; slice->operand.val.array.columns = count;
}
typedef XLOPER12 *(WINAPI *F3)(double, double, double);
typedef XLOPER12 *(WINAPI *F2)(double, double);
typedef XLOPER12 *(WINAPI *F4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *F7)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *F8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Fcyl)(double, double, double, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fmom)(double, double, double, XLOPER12 *, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fnav)(double, double, double, XLOPER12 *, double, XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Faedge)(double, double, double, XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(WINAPI *Faring)(double, double, double, XLOPER12 *, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Fledge)(double, double, double, XLOPER12 *, XLOPER12 *, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fhledge)(double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fooff)(double, double, double, double, double, double, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fpledge)(double, double, double, XLOPER12 *, XLOPER12 *, double, XLOPER12 *, XLOPER12 *, double);
/* One typed call per shape: the Windows x64 ABI needs the exact signature. */
#define CALL(type, ...) (((type)(void (*)(void))address)(__VA_ARGS__))
XLOPER12 *call_udf(int shape, FARPROC address, const double *v) {
    Slice first = {0}; Slice second = {0}; Slice third = {0}; Slice fourth = {0};
    switch (shape) {
    case SHAPE_aedge:
        fill_slice(&first, v + 3, 2);
        return CALL(Faedge, v[0], v[1], v[2], &first.operand, v[5], v[6], v[7], v[8]);
    case SHAPE_aring:
        fill_slice(&first, v + 3, 2);
        return CALL(Faring, v[0], v[1], v[2], &first.operand, v[5], v[6], v[7], v[8], v[9]);
    case SHAPE_ledge:
        fill_slice(&first, v + 3, 2); fill_slice(&second, v + 5, 2); fill_slice(&third, v + 8, 2);
        return CALL(Fledge, v[0], v[1], v[2], &first.operand, &second.operand, v[7], &third.operand, v[10]);
    case SHAPE_hledge:
        fill_slice(&first, v + 3, 2); fill_slice(&second, v + 5, 2); fill_slice(&third, v + 7, 2); fill_slice(&fourth, v + 9, 2);
        return CALL(Fhledge, v[0], v[1], v[2], &first.operand, &second.operand, &third.operand, &fourth.operand, v[11]);
    case SHAPE_pledge:
        fill_slice(&first, v + 3, 2); fill_slice(&second, v + 5, 2); fill_slice(&third, v + 8, 2); fill_slice(&fourth, v + 10, 2);
        return CALL(Fpledge, v[0], v[1], v[2], &first.operand, &second.operand, v[7], &third.operand, &fourth.operand, v[12]);
    case SHAPE_ooff:
        fill_slice(&first, v + 7, 2);
        return CALL(Fooff, v[0], v[1], v[2], v[3], v[4], v[5], v[6], &first.operand, v[9]);
    case SHAPE_round: return CALL(F7, v[0], v[1], v[2], v[3], v[4], v[5], v[6]);
    case SHAPE_ring: return CALL(F8, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]);
    case SHAPE_tri: return CALL(F3, v[0], v[1], v[2]);
    case SHAPE_duo: return CALL(F2, v[0], v[1]);
    case SHAPE_four: return CALL(F4, v[0], v[1], v[2], v[3]);
    case SHAPE_cyl: fill_slice(&first, v + 4, 2); return CALL(Fcyl, v[0], v[1], v[2], v[3], &first.operand, v[6]);
    case SHAPE_mom:
        fill_slice(&first, v + 3, 2); fill_slice(&second, v + 6, 2);
        return CALL(Fmom, v[0], v[1], v[2], &first.operand, v[5], &second.operand, v[8]);
    case SHAPE_npatch:
        fill_slice(&first, v + 3, 2); fill_slice(&second, v + 6, 4); fill_slice(&third, v + 10, 2);
        return CALL(Fnav, v[0], v[1], v[2], &first.operand, v[5], &second.operand, &third.operand, v[12]);
    default:
        fill_slice(&first, v + 3, 2); fill_slice(&second, v + 6, 2); fill_slice(&third, v + 8, 2);
        return CALL(Fnav, v[0], v[1], v[2], &first.operand, v[5], &second.operand, &third.operand, v[10]);
    }
}
static const int shape_values[] = {7, 8, 3, 2, 4, 7, 9, 13, 11, 9, 10, 11, 12, 13, 10};
static const struct { const char *name; int shape; } replay_names[] = {
#define UDF(c, id, shape, help) {#c, SHAPE_##shape},
#include "udf_list.h"
#undef UDF
};
/* Parse a list of 16-digit hex words; a "-" field is none (zero values). Returns the count or -1. */
static int parse_bits(const char *text, double *values, int limit) {
    if (strcmp(text, "-") == 0) { return 0; }
    int count = 0;
    for (const char *p = text;; p += 17) {
        if (count >= limit || strlen(p) < 16) { return -1; }
        char word[17] = {0}; memcpy(word, p, 16); char *end = NULL;
        if (strspn(word, "0123456789abcdefABCDEF") != 16) { return -1; }
        uint64_t bits = strtoull(word, &end, 16);
        if (end != word + 16) { return -1; }
        memcpy(&values[count++], &bits, sizeof(bits));
        if (p[16] == '\0') { return count; }
        if (p[16] != ',') { return -1; }
    }
}
static int same_bits(double a, double b) { uint64_t x = 0; uint64_t y = 0; memcpy(&x, &a, sizeof(x)); memcpy(&y, &b, sizeof(y)); return x == y; }
typedef struct { int replayed; int skipped; int unregistered; int shown; } ReplayCounts;
static int find_shape(const char *name) {
    for (size_t i = 0; i < sizeof(replay_names) / sizeof(replay_names[0]); ++i) { if (strcmp(replay_names[i].name, name) == 0) { return replay_names[i].shape; } }
    return -1;
}
int compare_result(const XLOPER12 *got, int status, const double *want, int wanted) {
    if (got == NULL) { return 0; }
    if (status != 0) { return got->xltype == xltypeErr && got->val.err == ((status & 255) == 1 ? xlerrNum : xlerrValue); }
    int ok = got->xltype == xltypeMulti && got->val.array.lparray != NULL && got->val.array.columns == wanted && got->val.array.rows == 1;
    for (int i = 0; ok && i < wanted; ++i) { ok = got->val.array.lparray[i].xltype == xltypeNum && same_bits(got->val.array.lparray[i].val.num, want[i]); }
    return ok;
}
/* Only the enum/count slots can lose an integer above the Excel exact-integer limit. */
static int skip_integer(int shape, const double *in) {
    double integer = 0;
    if (shape <= SHAPE_ring) { integer = in[3]; }
    if (shape >= SHAPE_mom && shape <= SHAPE_npoint) { integer = in[shape_values[shape] - 1]; }
    return integer > 9007199254740992.0;
}
static int replay_line(char *line, ReplayCounts *counts, HMODULE module) {
    char *fields[8] = {0}; size_t n = 0;
    for (char *p = line; n < 8;) { fields[n++] = p; p = strchr(p, '\t'); if (p == NULL) { break; } *p++ = '\0'; }
    if (n != 8 || strcmp(fields[0], "R") != 0) { return 0; }
    if (strcmp(fields[1], "f64") != 0) { ++counts->skipped; return 1; }
    char name[64] = {0}; size_t length = strcspn(fields[3], "/");
    if (length >= sizeof(name)) { return 0; }
    memcpy(name, fields[3], length);
    if (strcmp(name, "plate") == 0) { (void)strcpy(name, "circular_uniform"); }
    int shape = find_shape(name);
    if (shape < 0) { ++counts->unregistered; return 1; }
    char symbol[96] = {0}; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name);
    FARPROC address = GetProcAddress(module, symbol);
    double in[16] = {0}; double want[8] = {0}; int status = (int)strtol(fields[6], NULL, 10);
    if (address == NULL || parse_bits(fields[4], in, 16) != shape_values[shape]) { return 0; }
    int wanted = parse_bits(fields[5], want, 8);
    if (wanted < 0) { return 0; }
    /* An integer argument above 2^53 gives #NUM! in the UDF: the exact rule skips those rows. */
    if (skip_integer(shape, in)) { ++counts->skipped; return 1; }
    int ok = compare_result(call_udf(shape, address, in), status, want, wanted);
    if (!ok && counts->shown++ < 10) { (void)fprintf(stderr, "replay difference: %s %s\n", fields[3], fields[4]); }
    if (ok) { ++counts->replayed; }
    return ok;
}
/* A complete result stream has one positive decimal END count. */
static int parse_end(const char *line, long *ended) {
    const char *number = line + 4; char *end = NULL;
    if (*ended >= 0 || *number == '\0' || strspn(number, "0123456789") != strlen(number)) { return 0; }
    long count = strtol(number, &end, 10);
    if (count < 1 || *end != '\0') { return 0; }
    *ended = count; return 1;
}
/* Returns the number of failures; prints the counts. */
int run_replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "results file missing: %s\n", path); return 1; }
    static char line[4096];
    ReplayCounts counts = {0}; int differences = 0; int total = 0; long ended = -1;
    while (fgets(line, sizeof(line), file) != NULL) {
        char *stop = strpbrk(line, "\r\n");
        if (stop != NULL) { *stop = '\0'; }
        if (strncmp(line, "END ", 4) == 0) {
            if (!parse_end(line, &ended)) { ++differences; }
            continue;
        }
        if (ended >= 0 || strncmp(line, "R\t", 2) != 0) { ++differences; continue; }
        ++total;
        if (!replay_line(line, &counts, module)) { ++differences; }
    }
    if (ferror(file)) { ++differences; }
    (void)fclose(file);
    if (ended != total) { ++differences; (void)fprintf(stderr, "END count %ld, lines %d\n", ended, total); }
    (void)printf("replay: %d lines replayed, %d skipped (f32 or above 2^53), %d of functions not registered, %d differences\n", counts.replayed, counts.skipped, counts.unregistered, differences);
    return differences;
}
/* Given malformed replay fields, parsing must reject them before calling a UDF. */
int test_replay_parser(void) {
    int failures = 0;
    double inputs[16] = {0};
    inputs[8] = 0x1p53; failures += !(!skip_integer(SHAPE_mom, inputs));
    inputs[8] = 0x1.0000000000001p53; failures += !(skip_integer(SHAPE_mom, inputs));
    inputs[3] = inputs[8]; failures += !(skip_integer(SHAPE_round, inputs));
    failures += !(!skip_integer(SHAPE_four, inputs));
    long ended = -1;
    failures += !(!parse_end("END ", &ended)); failures += !(!parse_end("END 0", &ended));
    failures += !(!parse_end("END +1", &ended)); failures += !(!parse_end("END 1x", &ended));
    failures += !(parse_end("END 1", &ended) && ended == 1);
    failures += !(!parse_end("END 1", &ended));
    double values[2] = {0};
    failures += !(parse_bits("-", values, 2) == 0);
    failures += !(parse_bits("0000000000000000,8000000000000000", values, 2) == 2);
    failures += !(same_bits(values[0], 0.0) && same_bits(values[1], -0.0));
    failures += !(parse_bits("+000000000000000", values, 2) == -1);
    failures += !(parse_bits(" 000000000000000", values, 2) == -1);
    failures += !(parse_bits("0000000000000000,", values, 2) == -1);
    failures += !(parse_bits("0000000000000000", values, 0) == -1);
    return failures;
}
/* Given each new load, a worksheet call preserves C bits and rejects an invalid plate. */
int test_plate_call(int shape, FARPROC address) {
    if (address == NULL) { return 0; }
    double a[13] = {12, 1, 0.3, 1, 3, 1, 0.2, 1, 0.5};
    if (shape == SHAPE_aring) { a[8] = 0.6; a[9] = 0.5; }
    if (shape >= SHAPE_ledge) {
        const double levy[13] = {12, 1, 0.3, 1, 2, 2, 3, 1, 1, 0, 21};
        memcpy(a, levy, sizeof(a));
        if (shape == SHAPE_hledge) { a[8] = 2; a[9] = 1; a[10] = 0; a[11] = 21; }
        if (shape == SHAPE_pledge) { a[8] = 1; a[9] = 0.3; a[10] = 1; a[11] = 0; a[12] = 21; }
    }
    const RmPlatesshellsPlate plate = {a[0], a[1], a[2]};
    const int32_t edges[2] = {(int32_t)a[3], (int32_t)a[4]};
    RmPlatesshellsResult5 r = {0}; RmPlatesshellsResultMoments m = {0}; int32_t status = 0;
    switch (shape) {
    case SHAPE_aedge: status = rm_platesshells_annular_uniform_edges(&plate, edges, a[5], a[6], a[7], a[8], &r, NULL); break;
    case SHAPE_aring: status = rm_platesshells_annular_ring(&plate, edges, a[5], a[6], a[7], a[8], a[9], &r, NULL); break;
    case SHAPE_ledge: status = rm_platesshells_levy_edges_uniform(&plate, edges, a+5, a[7], a+8, 21, &m, NULL); break;
    case SHAPE_hledge: status = rm_platesshells_levy_edges_hydrostatic(&plate, edges, a+5, a+7, a+9, 21, &m, NULL); break;
    case SHAPE_pledge: status = rm_platesshells_levy_edges_point(&plate, edges, a+5, a[7], a+8, a+10, 21, &m, NULL); break;
    default: return 0;
    }
    const double round[] = {r.w, r.slope, r.mr, r.mt, r.shear};
    const double moments[] = {m.w, m.mx, m.my, m.mxy};
    int ok = status == 0 && compare_result(call_udf(shape, address, a), 0,
        shape < SHAPE_ledge ? round : moments, shape < SHAPE_ledge ? 5 : 4);
    const char *const names[] = {"annular_uniform_edges", "annular_ring", "levy_edges_uniform", "levy_edges_hydrostatic", "levy_edges_point"};
    char expected[128] = {0}; (void)snprintf(expected, sizeof(expected), "%s w=%.10f", names[shape-SHAPE_aedge], shape < SHAPE_ledge ? r.w : m.w);
    FILE *page = fopen("docs/excel-xll.md", "r");
    if (page == NULL) { return 0; }
    char line[2048] = {0}; int found = 0;
    while (fgets(line, sizeof(line), page) != NULL) { if (strstr(line, expected) != NULL) { found = 1; } }
    ok = ok && found && !ferror(page); (void)fclose(page);
    a[0] = -1;
    ok = ok && compare_result(call_udf(shape, address, a), 1, NULL, 0);
    a[0] = 12; a[3] = 0.5;
    ok = ok && compare_result(call_udf(shape, address, a), 1, NULL, 0);
    return ok;
}
static int plate_edge(const char *text, int levy) {
    if (strcmp(text, "ss") == 0) { return 0; }
    if (strcmp(text, "clamped") == 0) { return 1; }
    if (strcmp(text, "guided") == 0) { return 2; }
    return levy ? 2 : 3;
}
static void plate_numbers(const char *text, double a[8]) {
    const char *p = text;
    for (size_t i = 0; i < 8; ++i) {
        char *end = NULL; a[i] = strtod(p, &end);
        if (*end != ',') { break; }
        p = end + 1;
    }
}
static int plate_columns(char *line, char *f[10]) {
    size_t n = 0;
    for (char *p = line; n < 10;) {
        f[n++] = p; p = strchr(p, '\t');
        if (p == NULL) { break; }
        *p++ = '\0';
    }
    return n == 10;
}
typedef struct { double input[13]; char name[64]; int index; double expected; double bound; } PlateCase;
static int parse_plate_case(char *const f[10], int annular, PlateCase *c) {
    double a[8] = {0}; plate_numbers(f[3], a);
    double *v = c->input; v[0] = a[0]; v[1] = a[1]; v[2] = a[2];
    if (annular) {
        char *comma = strchr(f[1], ',');
        if (comma == NULL) { return 0; }
        *comma++ = '\0';
        v[3] = plate_edge(f[1], 0); v[4] = plate_edge(comma, 0);
        v[5] = a[3]; v[6] = a[4]; v[7] = a[5]; v[8] = a[7];
        if (strcmp(f[0], "annular_ring") == 0) { v[8] = a[6]; v[9] = a[7]; }
        (void)snprintf(c->name, sizeof(c->name), "%s", f[0]); c->index = (int)strtol(f[4], NULL, 10);
        c->expected = strtod(f[6], NULL); c->bound = strtod(f[8], NULL)*DBL_EPSILON*strtod(f[7], NULL);
        return 1;
    }
    v[3] = plate_edge(f[1], 1); v[4] = plate_edge(f[2], 1); v[5] = a[3]; v[6] = a[4]; v[7] = a[5];
    int at = 8;
    if (strcmp(f[0], "hydrostatic") == 0) { v[8] = a[6]; at = 9; }
    if (strcmp(f[0], "point") == 0) { v[8] = a[6]; v[9] = a[7]; at = 10; }
    v[at] = strtod(f[4], NULL); v[at+1] = strtod(f[5], NULL); v[at+2] = strtod(f[6], NULL);
    (void)snprintf(c->name, sizeof(c->name), "levy_edges_%s", f[0]); c->index = (int)strtol(f[7], NULL, 10);
    c->expected = strtod(f[8], NULL); c->bound = 1e-10*strtod(f[9], NULL);
    return 1;
}
static int check_plate_row(HMODULE module, char *line, int annular) {
    char *f[10] = {0}; PlateCase c = {0};
    if (!plate_columns(line, f) || !parse_plate_case(f, annular, &c)) { return 0; }
    int shape = find_shape(c.name); char symbol[96] = {0};
    (void)snprintf(symbol, sizeof(symbol), "xll_%s", c.name);
    FARPROC address = GetProcAddress(module, symbol);
    if (shape < 0 || address == NULL) { return 0; }
    const XLOPER12 *got = call_udf(shape, address, c.input);
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.lparray == NULL
        || c.index < 0 || c.index >= got->val.array.columns) { return 0; }
    double value = got->val.array.lparray[c.index].val.num;
    return value >= -DBL_MAX && value <= DBL_MAX && fabs(value-c.expected) <= c.bound;
}
/* Given independent reference tables, all new worksheet loads satisfy the Rust bounds. */
int replay_plate_cases(HMODULE module) {
    const char *const tables[] = {"tests/data/annular_edges.tsv", "tests/data/levy_edges.tsv"};
    int bad = 0; int rows = 0;
    for (size_t table = 0; table < 2; ++table) {
        FILE *file = fopen(tables[table], "r");
        if (file == NULL) { return 1; }
        char line[4096] = {0};
        while (fgets(line, sizeof(line), file) != NULL) {
            if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
            bad += !check_plate_row(module, line, table == 0); ++rows;
        }
        if (ferror(file)) { ++bad; } (void)fclose(file);
    }
    (void)printf("expanded plate reference rows: %d, differences: %d\n", rows, bad);
    return bad + (rows < 1000);
}
static int check_offcentre_row(FARPROC address, char *line) {
    char *f[10] = {0}; size_t n = 0;
    for (char *p = line; n < 10;) { f[n++] = p; p = strchr(p, '\t'); if (p == NULL) { break; } *p++ = '\0'; }
    if (n < 9) { return 0; }
    double a[9] = {0}; const char *p = f[3];
    for (size_t i = 0; i < 9; ++i) { char *end = NULL; a[i] = strtod(p, &end); if (*end != ',') { break; } p = end + 1; }
    const double v[10] = {a[0], a[1], a[2], strcmp(f[1], "clamped") == 0 ? 1 : 0, a[3], a[4], a[5], a[6], a[7], a[8]};
    const XLOPER12 *got = call_udf(SHAPE_ooff, address, v);
    const int index = (int)strtol(f[4], NULL, 10);
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.lparray == NULL || index < 0 || index >= got->val.array.columns) { return 0; }
    const double value = got->val.array.lparray[index].val.num;
    const double bound = strtod(f[8], NULL) * DBL_EPSILON * strtod(f[7], NULL);
    return fabs(value - strtod(f[6], NULL)) <= bound;
}
/* Given the off-centre reference table, the worksheet function satisfies the Rust bound for each row. */
int replay_offcentre_cases(HMODULE module) {
    FILE *file = fopen("tests/data/circular_offcentre.tsv", "r");
    FARPROC address = GetProcAddress(module, "xll_circular_offcentre");
    if (file == NULL) { return 1; }
    if (address == NULL) { (void)fclose(file); return 1; }
    int bad = 0; int rows = 0; char line[4096] = {0};
    while (fgets(line, sizeof(line), file) != NULL) {
        if (line[0] == '#' || strncmp(line, "circular_offcentre", 18) != 0) { continue; }
        bad += !check_offcentre_row(address, line); ++rows;
    }
    if (ferror(file)) { ++bad; }
    (void)fclose(file);
    (void)printf("off-centre reference rows: %d, differences: %d\n", rows, bad);
    return bad + (rows != 432);
}
