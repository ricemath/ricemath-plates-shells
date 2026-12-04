/* C99 ABI, exact fixture values, errors and optional detail smoke test. */
#include "ricemath_platesshells.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks = 0;
static int result = 0;

static void check(const char *name, int passed)
{
    ++checks;
    if (!passed) {
        (void)printf("FAILED: %s\n", name);
        result = 1;
    }
}

#define CHECK(expr) check(#expr, (expr))
#define OFFSET(type, field, bytes) CHECK(offsetof(type, field) == (bytes))

static void detail_check(const RmPlatesshellsErrorDetail *detail,
                         int32_t code, const char *field, const char *reason)
{
    CHECK(detail->code == code);
    CHECK(detail->set == 0);
    CHECK(detail->expected == 0);
    CHECK(detail->found == 0);
    CHECK(detail->index == 0);
    CHECK(detail->expected_value == 0);
    CHECK(detail->found_value == 0);
    CHECK(strcmp(detail->field, field) == 0);
    CHECK(strcmp(detail->reason, reason) == 0);
}

static void detail_layout(void)
{
    CHECK(sizeof(RmPlatesshellsErrorDetail) == 208);
    OFFSET(RmPlatesshellsErrorDetail, code, 0);
    OFFSET(RmPlatesshellsErrorDetail, set, 4);
    OFFSET(RmPlatesshellsErrorDetail, expected, 8);
    OFFSET(RmPlatesshellsErrorDetail, found, 16);
    OFFSET(RmPlatesshellsErrorDetail, index, 24);
    OFFSET(RmPlatesshellsErrorDetail, expected_value, 32);
    OFFSET(RmPlatesshellsErrorDetail, found_value, 40);
    OFFSET(RmPlatesshellsErrorDetail, field, 48);
    OFFSET(RmPlatesshellsErrorDetail, reason, 80);
}

/* Compare byte snapshots to detect any write, including an equal float value. */
#define ERROR(call, code, field, reason) do { \
    unsigned char saved[sizeof out]; \
    unsigned char after[sizeof out]; \
    (void)memcpy(saved, &out, sizeof out); \
    (void)memset(&detail, 0x5a, sizeof detail); \
    CHECK((call) == (code)); \
    detail_check(&detail, code, field, reason); \
    (void)memcpy(after, &out, sizeof out); \
    CHECK(memcmp(saved, after, sizeof out) == 0); \
} while (0)

/* Given either float ABI, when called, then these same checks hold.
 * Exact values below come from cases.tsv and cases_f32.tsv: circular_uniform
 * ss/u25, circular_patch clamped/c53, annular_uniform ss/a36,
 * annular_inner_load clamped/a35, circular_point clamped/c19, cylinder_edge
 * e66, membrane m0, dome d0, Navier n6/n10, Levy l35.
 * Only exactly representable components of those rows are compared. */
#define TEST_TYPE(T, S) \
static void layouts##S(void) \
{ \
    CHECK(sizeof(RmPlatesshellsPlate##S) == 3 * sizeof(T)); \
    OFFSET(RmPlatesshellsPlate##S, e, 0); \
    OFFSET(RmPlatesshellsPlate##S, h, sizeof(T)); \
    OFFSET(RmPlatesshellsPlate##S, nu, 2 * sizeof(T)); \
    CHECK(sizeof(RmPlatesshellsResult5##S) == 5 * sizeof(T)); \
    OFFSET(RmPlatesshellsResult5##S, w, 0); \
    OFFSET(RmPlatesshellsResult5##S, slope, sizeof(T)); \
    OFFSET(RmPlatesshellsResult5##S, mr, 2 * sizeof(T)); \
    OFFSET(RmPlatesshellsResult5##S, mt, 3 * sizeof(T)); \
    OFFSET(RmPlatesshellsResult5##S, shear, 4 * sizeof(T)); \
    CHECK(sizeof(RmPlatesshellsResult4##S) == 4 * sizeof(T)); \
    OFFSET(RmPlatesshellsResult4##S, w, 0); \
    OFFSET(RmPlatesshellsResult4##S, slope, sizeof(T)); \
    OFFSET(RmPlatesshellsResult4##S, mx, 2 * sizeof(T)); \
    OFFSET(RmPlatesshellsResult4##S, qx, 3 * sizeof(T)); \
    CHECK(sizeof(RmPlatesshellsResult2##S) == 2 * sizeof(T)); \
    OFFSET(RmPlatesshellsResult2##S, n_meridian, 0); \
    OFFSET(RmPlatesshellsResult2##S, n_hoop, sizeof(T)); \
    CHECK(sizeof(RmPlatesshellsResultMoments##S) == 4 * sizeof(T)); \
    OFFSET(RmPlatesshellsResultMoments##S, w, 0); \
    OFFSET(RmPlatesshellsResultMoments##S, mx, sizeof(T)); \
    OFFSET(RmPlatesshellsResultMoments##S, my, 2 * sizeof(T)); \
    OFFSET(RmPlatesshellsResultMoments##S, mxy, 3 * sizeof(T)); \
} \
static void circular##S(void) \
{ \
    const RmPlatesshellsPlate##S plate = {12, 1, 0}; \
    const RmPlatesshellsPlate##S bad_plate = {0, 1, 0}; \
    RmPlatesshellsResult5##S out = {0}; \
    RmPlatesshellsErrorDetail detail; \
    (void)memset(&detail, 0x5a, sizeof detail); \
    CHECK(rm_platesshells_circular_uniform##S(&plate, 0, 40, 1, 0, &out, &detail) == 0); \
    CHECK(out.w == 200000 && out.slope == 0 && out.mr == 300 && out.mt == 300 && out.shear == 0); \
    detail_check(&detail, 0, "", ""); \
    CHECK(rm_platesshells_circular_patch##S(&plate, 1, (T)1.5, 10000, (T)1.5, (T)1.5, &out, NULL) == 0); \
    CHECK(out.w == 0 && out.slope == 0 && out.mr == (T)-2812.5 && out.mt == 0 && out.shear == -7500); \
    CHECK(rm_platesshells_circular_point##S(&plate, 1, (T)0.001, -250, (T)0.001, &out, NULL) == 0); \
    CHECK(out.w == 0 && out.slope == 0 && out.mt == 0); \
    ERROR(rm_platesshells_circular_uniform##S(&bad_plate, 0, 1, 1, 0, &out, &detail), \
          257, "e", "must be finite and greater than 0"); \
    ERROR(rm_platesshells_circular_patch##S(&plate, 0, 0, 1, 1, 0, &out, &detail), \
          769, "a", "must be finite and greater than 0"); \
    ERROR(rm_platesshells_circular_uniform##S(&plate, 0, 0, 1, 0, &out, &detail), \
          769, "a", "must be finite and greater than 0"); \
    ERROR(rm_platesshells_circular_point##S(&plate, 1, 0, 1, 0, &out, &detail), \
          769, "a", "must be finite and greater than 0"); \
} \
static void annular##S(void) \
{ \
    const RmPlatesshellsPlate##S plate = {12, 1, 0}; \
    RmPlatesshellsResult5##S out = {0}; \
    RmPlatesshellsErrorDetail detail; \
    CHECK(rm_platesshells_annular_uniform##S(&plate, 0, (T)1.5, (T)0.375, 10000, (T)0.375, &out, NULL) == 0); \
    CHECK(out.shear == 0); \
    CHECK(rm_platesshells_annular_inner_load##S(&plate, 1, (T)1.5, (T)0.015, 10000, (T)1.5, &out, NULL) == 0); \
    CHECK(out.w == 0 && out.slope == 0 && out.mt == 0); \
    ERROR(rm_platesshells_annular_inner_load##S(&plate, 0, 0, 1, 1, 1, &out, &detail), \
          769, "a", "must be finite and greater than 0"); \
    ERROR(rm_platesshells_annular_uniform##S(&plate, 0, 0, 1, 1, 1, &out, &detail), \
          769, "a", "must be finite and greater than 0"); \
} \
static void rectangles##S(void) \
{ \
    const RmPlatesshellsPlate##S plate = {(T)210000000000.0, (T)0.02, (T)0.3}; \
    const T size[2] = {2, 3}; \
    const T at[2] = {0, (T)1.2000000000000002}; \
    const T patch[4] = {1, (T)1.5, (T)0.4, (T)0.8999999999999999}; \
    const T load[2] = {1, (T)1.5}; \
    const T long_size[2] = {1, 4}; \
    const T centre[2] = {(T)0.5, 0}; \
    const RmPlatesshellsPlate##S simple = {12, 1, 0}; \
    RmPlatesshellsResultMoments##S out = {0}; \
    RmPlatesshellsErrorDetail detail; \
    CHECK(rm_platesshells_navier_uniform##S(&plate, size, 10000, at, 25, &out, NULL) == 0); \
    CHECK(out.w == 0 && out.mx == 0 && out.my == 0); \
    CHECK(rm_platesshells_navier_patch##S(&plate, size, 10000, patch, at, 6, &out, NULL) == 0); \
    CHECK(out.w == 0 && out.mx == 0 && out.my == 0); \
    CHECK(rm_platesshells_navier_point##S(&plate, size, 5000, load, at, 6, &out, NULL) == 0); \
    CHECK(out.w == 0 && out.mx == 0 && out.my == 0); \
    CHECK(rm_platesshells_levy_clamped##S(&simple, long_size, 10000, centre, 401, &out, NULL) == 0); \
    CHECK(out.mxy == 0); \
    CHECK(rm_platesshells_levy_simply_supported##S(&simple, long_size, 10000, centre, 401, &out, NULL) == 0); \
    CHECK(out.mxy == 0); \
    ERROR(rm_platesshells_navier_patch##S(&plate, size, (T)NAN, patch, at, 1, &out, &detail), \
          769, "q", "must be finite"); \
    ERROR(rm_platesshells_navier_point##S(&plate, size, (T)NAN, load, at, 1, &out, &detail), \
          769, "p", "must be finite"); \
    ERROR(rm_platesshells_levy_simply_supported##S(&plate, size, (T)NAN, at, 1, &out, &detail), \
          769, "q", "must be finite"); \
    ERROR(rm_platesshells_navier_uniform##S(&plate, size, (T)NAN, at, 1, &out, &detail), \
          769, "q", "must be finite"); \
    ERROR(rm_platesshells_levy_clamped##S(&plate, size, (T)NAN, at, 1, &out, &detail), \
          769, "q", "must be finite"); \
} \
static void membranes##S(void) \
{ \
    RmPlatesshellsResult2##S out = {0}; \
    RmPlatesshellsErrorDetail detail; \
    CHECK(rm_platesshells_sphere_pressure##S(200000, (T)1.5, &out, NULL) == 0); \
    CHECK(out.n_meridian == 150000 && out.n_hoop == 150000); \
    CHECK(rm_platesshells_cylinder_pressure##S(200000, (T)1.5, &out, NULL) == 0); \
    CHECK(out.n_meridian == 150000 && out.n_hoop == 300000); \
    CHECK(rm_platesshells_cone_pressure##S(200000, 0, 2, &out, NULL) == 0); \
    CHECK(out.n_meridian == 200000 && out.n_hoop == 400000); \
    CHECK(rm_platesshells_ellipsoid_pressure##S(200000, 2, 1, 0, &out, NULL) == 0); \
    CHECK(out.n_meridian == 400000 && out.n_hoop == 400000); \
    CHECK(rm_platesshells_torus_pressure##S(200000, 1, 3, 0, &out, NULL) == 0); \
    CHECK(out.n_meridian == 200000 && out.n_hoop == 100000); \
    ERROR(rm_platesshells_cylinder_pressure##S(1, 0, &out, &detail), \
          513, "radius", "must be finite and greater than 0"); \
    ERROR(rm_platesshells_cone_pressure##S((T)NAN, 0, 2, &out, &detail), \
          257, "p", "must be finite"); \
    ERROR(rm_platesshells_ellipsoid_pressure##S((T)NAN, 2, 1, 0, &out, &detail), \
          257, "p", "must be finite"); \
    ERROR(rm_platesshells_torus_pressure##S((T)NAN, 1, 3, 0, &out, &detail), \
          257, "p", "must be finite"); \
    ERROR(rm_platesshells_sphere_pressure##S(1, 0, &out, &detail), \
          513, "radius", "must be finite and greater than 0"); \
} \
static void domes##S(void) \
{ \
    RmPlatesshellsResult2##S out = {0}; \
    RmPlatesshellsErrorDetail detail; \
    CHECK(rm_platesshells_spherical_dome_weight##S(3500, 5, 0, &out, NULL) == 0); \
    CHECK(out.n_meridian == -8750 && out.n_hoop == -8750); \
    CHECK(rm_platesshells_spherical_dome_snow##S(3500, 5, 0, &out, NULL) == 0); \
    CHECK(out.n_meridian == -8750 && out.n_hoop == -8750); \
    CHECK(rm_platesshells_conical_roof_weight##S(3500, 0, 0, &out, NULL) == 0); \
    CHECK(out.n_meridian == 0 && out.n_hoop == 0); \
    ERROR(rm_platesshells_spherical_dome_snow##S(1, 0, 0, &out, &detail), \
          513, "radius", "must be finite and greater than 0"); \
    ERROR(rm_platesshells_conical_roof_weight##S((T)NAN, 0, 0, &out, &detail), \
          257, "g", "must be finite"); \
    ERROR(rm_platesshells_spherical_dome_weight##S(1, 0, 0, &out, &detail), \
          513, "radius", "must be finite and greater than 0"); \
} \
static void cylinder##S(void) \
{ \
    const RmPlatesshellsPlate##S plate = {12, 1, 0}; \
    const T loads[2] = {(T)2.5, -3}; \
    RmPlatesshellsResult4##S out = {9, 9, 9, 9}; \
    RmPlatesshellsErrorDetail detail; \
    CHECK(rm_platesshells_cylinder_edge##S(&plate, 100, loads, 0, &out, NULL) == 0); \
    CHECK(out.mx == (T)2.5 && out.qx == -3); \
    ERROR(rm_platesshells_cylinder_edge##S(&plate, 0, loads, 0, &out, &detail), \
          513, "radius", "must be finite and greater than 0"); \
} \
static void pointers##S(void) \
{ \
    const RmPlatesshellsPlate##S plate = {12, 1, 0}; \
    const T loads[2] = {0, 0}; \
    RmPlatesshellsResult4##S out = {9, 9, 9, 9}; \
    const RmPlatesshellsResult4##S sentinel = {9, 9, 9, 9}; \
    RmPlatesshellsErrorDetail detail; \
    ERROR(rm_platesshells_cylinder_edge##S(&plate, -1, loads, 0, NULL, &detail), \
          1282, "out", "the pointer is null"); \
    ERROR(rm_platesshells_cylinder_edge##S(&plate, -1, NULL, 0, &out, &detail), \
          770, "loads", "the pointer is null"); \
    CHECK(out.w == sentinel.w && out.slope == sentinel.slope && out.mx == sentinel.mx && out.qx == sentinel.qx); \
    ERROR(rm_platesshells_cylinder_edge##S(NULL, -1, NULL, 0, &out, &detail), \
          258, "plate", "the pointer is null"); \
    CHECK(out.w == sentinel.w && out.slope == sentinel.slope && out.mx == sentinel.mx && out.qx == sentinel.qx); \
    ERROR(rm_platesshells_cylinder_edge##S(&plate, 0, loads, 0, &out, &detail), \
          513, "radius", "must be finite and greater than 0"); \
    CHECK(out.w == sentinel.w && out.slope == sentinel.slope && out.mx == sentinel.mx && out.qx == sentinel.qx); \
    CHECK(rm_platesshells_cylinder_edge##S(&plate, 0, loads, 0, &out, NULL) == 513); \
    CHECK(out.w == sentinel.w && out.slope == sentinel.slope && out.mx == sentinel.mx && out.qx == sentinel.qx); \
    CHECK(rm_platesshells_cylinder_edge##S(&plate, 1, loads, 0, NULL, NULL) == 1282); \
} \
static void run##S(void) \
{ \
    layouts##S(); circular##S(); annular##S(); rectangles##S(); \
    membranes##S(); domes##S(); cylinder##S(); pointers##S(); \
}

TEST_TYPE(double, )
TEST_TYPE(float, _f32)

static void fixed_functions(void)
{
    int32_t kind;
    static const char *const names[] = {
        "ok", "invalid_input", "null_pointer", "panic", "unknown_error"
    };
    for (kind = 0; kind < 5; ++kind) {
        CHECK(rm_platesshells_error_kind(kind + 256 * 6) == kind);
        CHECK(strcmp(rm_platesshells_error_kind_name(kind + 256 * 6), names[kind]) == 0);
    }
    CHECK(strcmp(rm_platesshells_error_kind_name(77), "unknown") == 0);
    CHECK(strcmp(rm_platesshells_version(), "0.1.0") == 0);
}

int main(void)
{
    detail_layout();
    run();
    run_f32();
    fixed_functions();
    (void)printf("%u checks\n", checks);
    return result;
}
