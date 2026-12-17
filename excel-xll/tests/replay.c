/* Replay of the native fixture results through the registered UDFs (a separate unit of the harness). */
#include "replay.h"
#include "xll_abi.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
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
/* One typed call per shape: the Windows x64 ABI needs the exact signature. */
#define CALL(type, ...) (((type)(void (*)(void))address)(__VA_ARGS__))
XLOPER12 *call_udf(int shape, FARPROC address, const double *v) {
    Slice first = {0}; Slice second = {0}; Slice third = {0};
    switch (shape) {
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
static const int shape_values[] = {7, 8, 3, 2, 4, 7, 9, 13, 11};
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
