/* Test helpers for the COBOL replay: exact text to number conversion and the tolerance check. */
#include <math.h>
#include <stdint.h>
#include <stdlib.h>

void rm_cobol_strtod(const char *text, double *out);
void rm_cobol_strtof(const char *text, float *out);
void rm_cobol_within(const double *y, const double *o, const double *scale, const double *k,
                     const double *eps, int32_t *ok);

void rm_cobol_strtod(const char *text, double *out) { *out = strtod(text, NULL); }

void rm_cobol_strtof(const char *text, float *out) { *out = strtof(text, NULL); }

/* ok = 1 when |y - o| <= k * eps * scale (the fixture bound); ok = 0 otherwise or for nan. */
void rm_cobol_within(const double *y, const double *o, const double *scale, const double *k,
                     const double *eps, int32_t *ok) {
    const double bound = *k * *eps * *scale;
    *ok = (!isnan(*y) && fabs(*y - *o) <= bound) ? 1 : 0;
}
