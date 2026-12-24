/* Worksheet functions with the suffix _U: values and standard deviations from cells. The result is
 * one row for each output: value, std_dev, note. All mechanics are delegated to the C library. */
#ifndef RICEMATH_XLL_U_H
#define RICEMATH_XLL_U_H
#include "ricemath_platesshells_uncertain.h"
#define TYPE_round_u "QBBBBBBBBBBBBB$"
#define TYPE_ring_u "QBBBBBBBBBBBBBBB$"
#define TYPE_tri_u "QBBBBBB$"
#define TYPE_duo_u "QBBBB$"
#define TYPE_four_u "QBBBBBBBB$"
#define N_round_u 13
#define N_ring_u 15
#define N_tri_u 6
#define N_duo_u 4
#define N_four_u 8
#define U_MAX_OUTPUTS 5U
#define U_NOTE_CHARS 160U
typedef int32_t (*PlateProp)(int32_t, const double *, const double *, const double *, double *, double *, int32_t *, double *, RmPlatesshellsErrorDetail *);
typedef int32_t (*PlainProp)(const double *, const double *, const double *, double *, double *, int32_t *, double *, RmPlatesshellsErrorDetail *);
static _Thread_local XLOPER12 u_cells[3U * U_MAX_OUTPUTS];
static _Thread_local XCHAR u_text[U_MAX_OUTPUTS][U_NOTE_CHARS + 1U];
/* The name of input k of a list, not counting the discrete input `edge`. */
static size_t input_name(const char *list, size_t k, char *token, size_t capacity) {
    size_t seen = 0; size_t start = 0; token[0] = '\0';
    while (list[start] != '\0') {
        size_t n = strcspn(list + start, ",");
        if (!(n == 4 && strncmp(list + start, "edge", 4) == 0)) {
            if (seen == k) { n = n < capacity - 1U ? n : capacity - 1U; memcpy(token, list + start, n); token[n] = '\0'; return n; }
            ++seen;
        }
        start += n; if (list[start] == ',') { ++start; }
    }
    return 0;
}
/* Store first and second as the text of one note cell. */
static void put_text(size_t row, const char *first, const char *second) {
    size_t n = 0; XCHAR *buffer = u_text[row];
    const char *parts[2] = {first, second};
    for (size_t p = 0; p < 2; ++p) {
        for (size_t i = 0; parts[p][i] != '\0' && n < U_NOTE_CHARS; ++i) { buffer[n + 1U] = (unsigned char)parts[p][i]; ++n; }
    }
    buffer[0] = (XCHAR)n;
}
static XLOPER12 *uncertain_result(int32_t status, size_t m, const double *value, const double *spread, const int32_t *note, const char *names) {
    if (status != 0) {
        const int32_t kind = status & 255;
        const int bad_input = kind == RM_PLATESSHELLS_INVALID_INPUT || kind == RM_PLATESSHELLS_BAD_STD_DEV
            || kind == RM_PLATESSHELLS_BAD_CORRELATION || kind == RM_PLATESSHELLS_UNAVAILABLE;
        return error_result(bad_input ? xlerrNum : xlerrValue);
    }
    for (size_t i = 0; i < m; ++i) {
        XLOPER12 *cell = u_cells + 3U * i;
        const int32_t code = note[i];
        if ((code & 255) == RM_PLATESSHELLS_NOTE_UNAVAILABLE) {
            cell[0].xltype = xltypeErr; cell[0].val.err = xlerrNA; cell[1] = cell[0];
            put_text(i, rm_platesshells_note_text(code), "");
        } else {
            cell[0].xltype = xltypeNum; cell[0].val.num = value[i];
            cell[1].xltype = xltypeNum; cell[1].val.num = spread[i];
            if ((code & 255) == RM_PLATESSHELLS_NOTE_NEAR_LIMIT) {
                char token[64] = {0};
                (void)input_name(names, (size_t)(code >> 8) - 1U, token, sizeof(token));
                put_text(i, "near_limit: ", token);
            } else { put_text(i, "", ""); }
        }
        cell[2].xltype = xltypeStr; cell[2].val.str = u_text[i];
    }
    output.xltype = xltypeMulti; output.val.array.lparray = u_cells;
    output.val.array.rows = (int32_t)m; output.val.array.columns = 3; return &output;
}
static XLOPER12 *propagate_plate(PlateProp function, const char *names, double edge, const double *value, const double *spread, size_t m) {
    if (edge != 0 && edge != 1) { return error_result(xlerrNum); }
    double out[U_MAX_OUTPUTS] = {0}; double out_spread[U_MAX_OUTPUTS] = {0}; int32_t note[U_MAX_OUTPUTS] = {0};
    int32_t status = function((int32_t)edge, value, spread, NULL, out, out_spread, note, NULL, NULL);
    return uncertain_result(status, m, out, out_spread, note, names);
}
static XLOPER12 *propagate_plain(PlainProp function, const char *names, const double *value, const double *spread, size_t m) {
    double out[U_MAX_OUTPUTS] = {0}; double out_spread[U_MAX_OUTPUTS] = {0}; int32_t note[U_MAX_OUTPUTS] = {0};
    int32_t status = function(value, spread, NULL, out, out_spread, note, NULL, NULL);
    return uncertain_result(status, m, out, out_spread, note, names);
}
#define PARAM_round_u PARAM_round, double se, double sh, double snu, double sa, double sq, double sr
#define PARAM_ring_u PARAM_ring, double se, double sh, double snu, double sa, double sb, double sq, double sr
#define PARAM_tri_u PARAM_tri, double sa, double sb, double sc
#define PARAM_duo_u PARAM_duo, double sa, double sb
#define PARAM_four_u PARAM_four, double sa, double sb, double sc, double sd
#define PASS_round_u PASS_round, se, sh, snu, sa, sq, sr
#define PASS_ring_u PASS_ring, se, sh, snu, sa, sb, sq, sr
#define PASS_tri_u PASS_tri, sa, sb, sc
#define PASS_duo_u PASS_duo, sa, sb
#define PASS_four_u PASS_four, sa, sb, sc, sd
static XLOPER12 *invoke_round_u(PlateProp function, const char *names, PARAM_round_u) {
    const double value[] = {e, h, nu, a, q, r}; const double spread[] = {se, sh, snu, sa, sq, sr};
    return propagate_plate(function, names, edge, value, spread, 5);
}
static XLOPER12 *invoke_ring_u(PlateProp function, const char *names, PARAM_ring_u) {
    const double value[] = {e, h, nu, a, b, q, r}; const double spread[] = {se, sh, snu, sa, sb, sq, sr};
    return propagate_plate(function, names, edge, value, spread, 5);
}
static XLOPER12 *invoke_tri_u(PlainProp function, const char *names, PARAM_tri_u) {
    const double value[] = {a, b, c}; const double spread[] = {sa, sb, sc};
    return propagate_plain(function, names, value, spread, 2);
}
static XLOPER12 *invoke_duo_u(PlainProp function, const char *names, PARAM_duo_u) {
    const double value[] = {a, b}; const double spread[] = {sa, sb};
    return propagate_plain(function, names, value, spread, 2);
}
static XLOPER12 *invoke_four_u(PlainProp function, const char *names, PARAM_four_u) {
    const double value[] = {a, b, c, d}; const double spread[] = {sa, sb, sc, sd};
    return propagate_plain(function, names, value, spread, 2);
}
#define UDFU(c, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##c##_u(PARAM_##shape##_u); \
    XLOPER12 *WINAPI xll_##c##_u(PARAM_##shape##_u) { return invoke_##shape##_u(rm_platesshells_##c##_propagate, NAMES_##id, PASS_##shape##_u); }
#include "udf_u_list.h"
#undef UDFU
#endif
