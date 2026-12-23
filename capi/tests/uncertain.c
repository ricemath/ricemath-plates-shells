/* C99 test of the _u and _propagate functions: layout, reference replay, NULL, notes, errors, threads. */
#include "ricemath_platesshells_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failures = 0;
static void check(const char *name, int ok) {
    if (!ok) { printf("FAIL %s\n", name); failures++; }
}
static int same_bits(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }
static int close_to(double a, double e) { return fabs(a - e) <= 1e-9 * fmax(fabs(e), 1e-13); }

#define PLATE_FN(NAME, PX, MX) \
    static int plain_##NAME(const double *a, int e, double *o) { \
        RmPlatesshellsPlate p = {a[0], a[1], a[2]}; RmPlatesshellsResult5 r; \
        int s = rm_platesshells_##NAME(&p, e, PX, &r, NULL); memcpy(o, &r, sizeof r); return s; } \
    static int u_##NAME(const rm_measured *m, int e, rm_measured_out *o) { \
        RmPlatesshellsMeasuredPlate p; RmPlatesshellsUncertain5 r; int s; \
        p.e = m[0]; p.h = m[1]; p.nu = m[2]; \
        s = rm_platesshells_##NAME##_u(&p, e, MX, &r, NULL); memcpy(o, &r, sizeof r); return s; } \
    static int p_##NAME(int e, const double *v, const double *sd, rm_measured_out *o, double *g) { \
        double ov[5], os[5]; int on[5], s, i; \
        s = rm_platesshells_##NAME##_propagate(e, v, sd, NULL, ov, os, on, g, NULL); \
        for (i = 0; i < 5; i++) { o[i].value = ov[i]; o[i].std_dev = os[i]; o[i].note = on[i]; } return s; }
#define MEM_FN(NAME, PX, MX) \
    static int plain_##NAME(const double *a, int e, double *o) { \
        RmPlatesshellsResult2 r; int s = rm_platesshells_##NAME(PX, &r, NULL); (void)e; memcpy(o, &r, sizeof r); return s; } \
    static int u_##NAME(const rm_measured *m, int e, rm_measured_out *o) { \
        RmPlatesshellsUncertain2 r; int s = rm_platesshells_##NAME##_u(MX, &r, NULL); (void)e; memcpy(o, &r, sizeof r); return s; } \
    static int p_##NAME(int e, const double *v, const double *sd, rm_measured_out *o, double *g) { \
        double ov[2], os[2]; int on[2], s, i; (void)e; \
        s = rm_platesshells_##NAME##_propagate(v, sd, NULL, ov, os, on, g, NULL); \
        for (i = 0; i < 2; i++) { o[i].value = ov[i]; o[i].std_dev = os[i]; o[i].note = on[i]; } return s; }

PLATE_FN(circular_uniform, a[3] COMMA a[4] COMMA a[5], m[3] COMMA m[4] COMMA m[5])
