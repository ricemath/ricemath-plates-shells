/* C99 calls with caller-owned results and an optional error detail. */
#include "ricemath_platesshells.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    const RmPlatesshellsPlate plate = {210e9, 0.01, 0.3};
    const double size[2] = {1.0, 1.0};
    const double at[2] = {0.5, 0.5};
    RmPlatesshellsResult5 circular = {0};
    RmPlatesshellsResultMoments navier = {0};
    RmPlatesshellsResult2 dome = {0};
    RmPlatesshellsResult2_f32 sphere = {0};
    RmPlatesshellsErrorDetail detail = {0};
    int32_t code = 0;

    if (rm_platesshells_circular_uniform(&plate, 1, 0.5, 1e4, 0.0,
                                       &circular, &detail) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("circular: w=%.15g mr=%.15g\n", circular.w, circular.mr);
    if (rm_platesshells_navier_uniform(&plate, size, 1e4, at, 25,
                                     &navier, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("navier: w=%.15g mx=%.15g\n", navier.w, navier.mx);
    if (rm_platesshells_spherical_dome_weight(2e3, 5.0, 0.5, &dome, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("dome: meridian=%.15g hoop=%.15g\n", dome.n_meridian, dome.n_hoop);
    if (rm_platesshells_sphere_pressure_f32(1e5F, 2.0F, &sphere, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("sphere_f32: meridian=%.6g hoop=%.6g\n",
                 (double)sphere.n_meridian, (double)sphere.n_hoop);
    code = rm_platesshells_sphere_pressure_f32(1e5F, -2.0F, &sphere, &detail);
    if (code == 0) {
        return EXIT_FAILURE;
    }
    (void)printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
                 " field=%s reason=%s\n", code, rm_platesshells_error_kind(code),
                 rm_platesshells_error_kind_name(code), code / 256 - 1,
                 detail.field, detail.reason);
    return EXIT_SUCCESS;
}
