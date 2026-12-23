/* C99 test of the _u and _propagate functions: layout, reference replay, NULL, notes, errors, threads. */
#include "ricemath_platesshells_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failures = 0;
static void check(const char *name, int ok) {
    if (!ok) {
        printf("FAIL %s\n", name);
        failures++;
    }
}
static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int same_bits_f32(float a, float b) {
    uint32_t x = 0;
    uint32_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int same_out(rm_measured_out a, rm_measured_out b) {
    return same_bits(a.value, b.value) && same_bits(a.std_dev, b.std_dev) && a.note == b.note;
}
static int same_u2(const RmPlatesshellsUncertain2 *a, const RmPlatesshellsUncertain2 *b) {
    return same_out(a->n_hoop, b->n_hoop) && same_out(a->n_meridian, b->n_meridian);
}
static int close_to(double a, double e) { return fabs(a - e) <= 1e-9 * fmax(fabs(e), 1e-13); }

#define EXT1(x, o) (x)[(o)]
#define EXT2(x, o) (x)[(o)], (x)[(o) + 1]
#define EXT3(x, o) (x)[(o)], (x)[(o) + 1], (x)[(o) + 2]
#define EXT4(x, o) (x)[(o)], (x)[(o) + 1], (x)[(o) + 2], (x)[(o) + 3]
#define PLATE_FN(NAME, K) \
    static int plain_##NAME(const double *a, int e, double *o) { \
        RmPlatesshellsPlate p = {a[0], a[1], a[2]}; \
        RmPlatesshellsResult5 r; \
        int s = rm_platesshells_##NAME(&p, e, EXT##K(a, 3), &r, NULL); \
        memcpy(o, &r, sizeof r); \
        return s; \
    } \
    static int u_##NAME(const rm_measured *m, int e, rm_measured_out *o) { \
        RmPlatesshellsMeasuredPlate p; \
        RmPlatesshellsUncertain5 r; \
        int s; \
        p.e = m[0]; \
        p.h = m[1]; \
        p.nu = m[2]; \
        s = rm_platesshells_##NAME##_u(&p, e, EXT##K(m, 3), &r, NULL); \
        memcpy(o, &r, sizeof r); \
        return s; \
    } \
    static int p_##NAME(int e, const double *v, const double *sd, rm_measured_out *o, double *g) { \
        double ov[5]; \
        double os[5]; \
        int on[5]; \
        int s = rm_platesshells_##NAME##_propagate(e, v, sd, NULL, ov, os, on, g, NULL); \
        int i; \
        for (i = 0; i < 5; i++) { \
            o[i].value = ov[i]; \
            o[i].std_dev = os[i]; \
            o[i].note = on[i]; \
        } \
        return s; \
    }
#define MEM_FN(NAME, K) \
    static int plain_##NAME(const double *a, int e, double *o) { \
        RmPlatesshellsResult2 r; \
        int s = rm_platesshells_##NAME(EXT##K(a, 0), &r, NULL); \
        (void)e; \
        memcpy(o, &r, sizeof r); \
        return s; \
    } \
    static int u_##NAME(const rm_measured *m, int e, rm_measured_out *o) { \
        RmPlatesshellsUncertain2 r; \
        int s = rm_platesshells_##NAME##_u(EXT##K(m, 0), &r, NULL); \
        (void)e; \
        memcpy(o, &r, sizeof r); \
        return s; \
    } \
    static int p_##NAME(int e, const double *v, const double *sd, rm_measured_out *o, double *g) { \
        double ov[2]; \
        double os[2]; \
        int on[2]; \
        int s = rm_platesshells_##NAME##_propagate(v, sd, NULL, ov, os, on, g, NULL); \
        int i; \
        (void)e; \
        for (i = 0; i < 2; i++) { \
            o[i].value = ov[i]; \
            o[i].std_dev = os[i]; \
            o[i].note = on[i]; \
        } \
        return s; \
    }

PLATE_FN(circular_uniform, 3)
PLATE_FN(annular_uniform, 4)
PLATE_FN(annular_inner_load, 4)
PLATE_FN(circular_point, 3)
PLATE_FN(circular_patch, 4)
MEM_FN(spherical_dome_weight, 3)
MEM_FN(spherical_dome_snow, 3)
MEM_FN(conical_roof_weight, 3)
MEM_FN(sphere_pressure, 2)
MEM_FN(cylinder_pressure, 2)
MEM_FN(cone_pressure, 3)
MEM_FN(ellipsoid_pressure, 4)
MEM_FN(torus_pressure, 4)

typedef int (*PlainFn)(const double *, int, double *);
typedef int (*UFn)(const rm_measured *, int, rm_measured_out *);
typedef int (*PFn)(int, const double *, const double *, rm_measured_out *, double *);
typedef struct { const char *name; int n, m; PlainFn plain; UFn u; PFn p; } Fn;
#define ROW(NAME, N, M) {#NAME, N, M, plain_##NAME, u_##NAME, p_##NAME}
static const Fn table[] = {
    ROW(circular_uniform, 6, 5), ROW(annular_uniform, 7, 5), ROW(annular_inner_load, 7, 5),
    ROW(circular_point, 6, 5), ROW(circular_patch, 7, 5), ROW(spherical_dome_weight, 3, 2),
    ROW(spherical_dome_snow, 3, 2), ROW(conical_roof_weight, 3, 2), ROW(sphere_pressure, 2, 2),
    ROW(cylinder_pressure, 2, 2), ROW(cone_pressure, 3, 2), ROW(ellipsoid_pressure, 4, 2),
    ROW(torus_pressure, 4, 2)};

static int parse_list(const char *s, double *out, int max) {
    int n = 0;
    while (*s && n < max) {
        char *end = NULL;
        out[n++] = strtod(s, &end);
        if (*end == ',') {
            s = end + 1;
        } else {
            break;
        }
    }
    return n;
}

static void layout(void) {
    check("size rm_measured", sizeof(rm_measured) == 16);
    check("size rm_measured_out", sizeof(rm_measured_out) == 24);
    check("offset note", offsetof(rm_measured_out, note) == 16);
    check("offset std_dev", offsetof(rm_measured, std_dev) == 8);
    check("size f32", sizeof(rm_measured_f32) == 8 && sizeof(rm_measured_out_f32) == 12);
    check("offset note f32", offsetof(rm_measured_out_f32, note) == 8);
}

static const Fn *find_fn(const char *name) {
    size_t i;
    for (i = 0; i < sizeof table / sizeof table[0]; i++) {
        if (strcmp(table[i].name, name) == 0) {
            return &table[i];
        }
    }
    return NULL;
}

static int split_row(char *line, char **col, int max) {
    int k = 0;
    char *t = line;
    col[k++] = t;
    while (*t && k < max) {
        if (*t == '\t') {
            *t = 0;
            col[k++] = t + 1;
        }
        t++;
    }
    return k;
}

static void replay_row(const Fn *fn, char **col) {
    double a[8] = {0};
    double sd[8] = {0};
    double expect_grad[8] = {0};
    double plain[5];
    double g[40];
    rm_measured m[8];
    rm_measured_out ou[5];
    rm_measured_out op[5];
    int edge = strcmp(col[1], "clamped") == 0 ? 1 : 0;
    int n = parse_list(col[2], a, 8);
    int idx;
    double expect_val;
    double expect_sd;
    int i;
    check("n args", n == fn->n);
    parse_list(col[3], sd, 8);
    idx = (int)strtol(col[4], NULL, 10);
    expect_val = strtod(col[5], NULL);
    parse_list(col[6], expect_grad, 8);
    expect_sd = strtod(col[7], NULL);
    for (i = 0; i < n; i++) {
        m[i].value = a[i];
        m[i].std_dev = sd[i];
    }
    check("plain status", fn->plain(a, edge, plain) == 0);
    check("u status", fn->u(m, edge, ou) == 0);
    check("p status", fn->p(edge, a, sd, op, g) == 0);
    check("u value bits", same_bits(ou[idx].value, plain[idx]));
    check("p value bits", same_bits(op[idx].value, plain[idx]));
    check("value vs reference", close_to(plain[idx], expect_val));
    check("u std_dev", close_to(ou[idx].std_dev, expect_sd));
    check("p std_dev", close_to(op[idx].std_dev, expect_sd));
    for (i = 0; i < n; i++) {
        double gi = g[(idx * n) + i];
        check("gradient", close_to(gi, expect_grad[i]) || fabs(gi - expect_grad[i]) < 1e-12);
    }
}

static void replay(const char *path) {
    FILE *f = fopen(path, "r");
    static char line[16384];
    int rows = 0;
    check("open reference", f != NULL);
    if (!f) {
        return;
    }
    while (fgets(line, sizeof line, f)) {
        char *col[8];
        const Fn *fn;
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) {
            continue;
        }
        if (split_row(line, col, 8) < 8 || strcmp(col[0], "plate") == 0) {
            continue;
        }
        fn = find_fn(col[0]);
        check("known function", fn != NULL);
        if (fn) {
            replay_row(fn, col);
            rows++;
        }
    }
    fclose(f);
    check("rows replayed", rows > 50);
}

static void bad_std_dev_cases(rm_measured p) {
    double bad[3] = {-1.0, INFINITY, NAN};
    RmPlatesshellsUncertain2 out;
    RmPlatesshellsUncertain2 before;
    RmPlatesshellsErrorDetail d;
    int i;
    for (i = 0; i < 3; i++) {
        rm_measured b = {2.0, bad[i]};
        int32_t s;
        memset(&out, 0x55, sizeof out);
        before = out;
        s = rm_platesshells_sphere_pressure_u(p, b, &out, &d);
        check("bad std_dev kind", (s & 255) == RM_PLATESSHELLS_BAD_STD_DEV && (s >> 8) == 2);
        check("bad std_dev names", strcmp(d.field, "radius") == 0);
        check("bad std_dev out unchanged", same_u2(&out, &before));
    }
}

static void range_cases(rm_measured p) {
    rm_measured neg = {-2.0, 0.1};
    rm_measured near_edge = {1.0, 0.6};
    RmPlatesshellsUncertain2 out;
    RmPlatesshellsUncertain2 before;
    RmPlatesshellsErrorDetail d;
    int32_t s;
    memset(&out, 0x55, sizeof out);
    before = out;
    s = rm_platesshells_sphere_pressure_u(p, neg, &out, &d);
    check("nominal outside range", (s & 255) == RM_PLATESSHELLS_INVALID_INPUT);
    check("nominal outside unchanged", same_u2(&out, &before));
    s = rm_platesshells_sphere_pressure_u(p, near_edge, &out, &d);
    check("near_limit status 0", s == 0);
    check("near_limit note", (out.n_hoop.note & 255) == RM_PLATESSHELLS_NOTE_NEAR_LIMIT && (out.n_hoop.note >> 8) == 2);
    check("near_limit full result", isfinite(out.n_hoop.value) && isfinite(out.n_hoop.std_dev));
}

static void propagate_cases(void) {
    double v[2] = {3.0, 2.0};
    double sd[2] = {0.1, 0.1};
    double ov[2] = {-1, -1};
    double os[2] = {-1, -1};
    double os2[2];
    double g[4];
    double corr_bad[4] = {2.0, 0.0, 0.0, 1.0};
    double corr_id[4] = {1.0, 0.0, 0.0, 1.0};
    double bsd[2] = {0.1, -0.1};
    int32_t on[2] = {-1, -1};
    int32_t s;
    check("NULL value", (rm_platesshells_sphere_pressure_propagate(NULL, sd, NULL, ov, os, on, NULL, NULL) & 255) == RM_PLATESSHELLS_NULL_POINTER);
    check("NULL out_value", (rm_platesshells_sphere_pressure_propagate(v, sd, NULL, NULL, os, on, NULL, NULL) & 255) == RM_PLATESSHELLS_NULL_POINTER);
    check("propagate ok no grad", rm_platesshells_sphere_pressure_propagate(v, sd, NULL, ov, os, on, NULL, NULL) == 0 && os[0] > 0);
    ov[0] = -1;
    ov[1] = -1;
    s = rm_platesshells_sphere_pressure_propagate(v, sd, corr_bad, ov, os2, on, g, NULL);
    check("bad correlation", (s & 255) == RM_PLATESSHELLS_BAD_CORRELATION && same_bits(ov[0], -1.0));
    s = rm_platesshells_sphere_pressure_propagate(v, sd, corr_id, ov, os2, on, g, NULL);
    check("identity corr equals NULL", s == 0 && same_bits(os2[0], os[0]) && same_bits(os2[1], os[1]));
    ov[0] = -1;
    s = rm_platesshells_sphere_pressure_propagate(v, bsd, NULL, ov, os, on, g, NULL);
    check("propagate bad std_dev", (s & 255) == RM_PLATESSHELLS_BAD_STD_DEV && same_bits(ov[0], -1.0));
}

static void errors_and_notes(void) {
    rm_measured p = {3.0, 0.1};
    rm_measured r = {2.0, 0.1};
    rm_measured e1 = {3.0, 0.0};
    rm_measured e2 = {2.0, 0.0};
    rm_measured_f32 pf = {3.0f, 0.1f};
    rm_measured_f32 rf = {2.0f, 0.1f};
    RmPlatesshellsUncertain2 out;
    RmPlatesshellsUncertain2_f32 of;
    RmPlatesshellsResult2_f32 pl;
    RmPlatesshellsUncertain5 out5;
    RmPlatesshellsErrorDetail d;
    int32_t s;
    s = rm_platesshells_sphere_pressure_u(p, r, &out, &d);
    check("ok status", s == 0 && d.code == 0);
    check("ok std_dev positive", out.n_hoop.std_dev > 0);
    s = rm_platesshells_sphere_pressure_u(e1, e2, &out, NULL);
    check("exact gives 0", s == 0 && out.n_hoop.std_dev == 0 && out.n_meridian.std_dev == 0);
    bad_std_dev_cases(p);
    range_cases(p);
    check("NULL out", (rm_platesshells_sphere_pressure_u(p, r, NULL, &d) & 255) == RM_PLATESSHELLS_NULL_POINTER);
    check("NULL out detail", strcmp(d.field, "out") == 0);
    check("NULL out, NULL detail", rm_platesshells_sphere_pressure_u(p, r, NULL, NULL) != 0);
    check("NULL plate", (rm_platesshells_circular_uniform_u(NULL, 1, p, p, r, &out5, NULL) & 255) == RM_PLATESSHELLS_NULL_POINTER);
    propagate_cases();
    check("f32 u", rm_platesshells_sphere_pressure_f32_u(pf, rf, &of, NULL) == 0);
    check("f32 plain", rm_platesshells_sphere_pressure_f32(3.0f, 2.0f, &pl, NULL) == 0);
    check("f32 bits", same_bits_f32(of.n_hoop.value, pl.n_hoop));
    check("note text", strlen(rm_platesshells_note_text(0)) > 0 && strlen(rm_platesshells_note_text(513)) > 0 && strlen(rm_platesshells_note_text(2)) > 0);
}

static void *worker(void *arg) {
    int i;
    int *bad = (int *)arg;
    rm_measured p = {3.0, 0.1};
    rm_measured r = {2.0, 0.1};
    RmPlatesshellsUncertain2 first;
    RmPlatesshellsUncertain2 o;
    rm_platesshells_sphere_pressure_u(p, r, &first, NULL);
    for (i = 0; i < 2000; i++) {
        rm_platesshells_sphere_pressure_u(p, r, &o, NULL);
        if (!same_u2(&o, &first)) {
            *bad = 1;
        }
    }
    return NULL;
}

int main(int argc, char **argv) {
    pthread_t th[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    layout();
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    errors_and_notes();
    for (i = 0; i < 4; i++) {
        pthread_create(&th[i], NULL, worker, &bad[i]);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(th[i], NULL);
    }
    check("4 threads", !bad[0] && !bad[1] && !bad[2] && !bad[3]);
    if (failures) {
        printf("%d failures\n", failures);
        return 1;
    }
    printf("uncertain C test ok\n");
    return 0;
}
