/* .Call layer of the R package: one entry point over the C library of capi/. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>

#include "ricemath_platesshells.h"
#include "ricemath_platesshells_uncertain.h"

typedef RmPlatesshellsErrorDetail Detail;
typedef RmPlatesshellsPlate Plate;

typedef struct {
  int count;                  /* number of doubles the caller passes */
  int nout;                   /* number of result values */
  const char *const *labels;  /* names of the result values */
} Spec;

static const char *const L5[] = {"w", "slope", "mr", "mt", "shear"};
static const char *const L4[] = {"w", "slope", "mx", "qx"};
static const char *const L2[] = {"n_meridian", "n_hoop"};
static const char *const LO[] = {"w", "mr", "mt", "mrt"};
static const char *const LM[] = {"w", "mx", "my", "mxy"};

/* The order is the order of the function list in R/functions.R. */
static const Spec SPECS[] = {
    {7, 5, L5},  /* 0 circular_uniform */
    {8, 5, L5},  /* 1 annular_uniform */
    {8, 5, L5},  /* 2 annular_inner_load */
    {7, 5, L5},  /* 3 circular_point */
    {8, 5, L5},  /* 4 circular_patch */
    {7, 4, L4},  /* 5 cylinder_edge */
    {3, 2, L2},  /* 6 spherical_dome_weight */
    {3, 2, L2},  /* 7 spherical_dome_snow */
    {3, 2, L2},  /* 8 conical_roof_weight */
    {9, 4, LM},  /* 9 levy_simply_supported */
    {9, 4, LM},  /* 10 levy_clamped */
    {2, 2, L2},  /* 11 sphere_pressure */
    {2, 2, L2},  /* 12 cylinder_pressure */
    {3, 2, L2},  /* 13 cone_pressure */
    {4, 2, L2},  /* 14 ellipsoid_pressure */
    {4, 2, L2},  /* 15 torus_pressure */
    {9, 4, LM},  /* 16 navier_uniform */
    {13, 4, LM}, /* 17 navier_patch */
    {11, 4, LM}, /* 18 navier_point */
    {9, 5, L5},  /* 19 annular_uniform_edges */
    {10, 5, L5}, /* 20 annular_ring */
    {11, 4, LM}, /* 21 levy_edges_uniform */
    {12, 4, LM}, /* 22 levy_edges_hydrostatic */
    {13, 4, LM}, /* 23 levy_edges_point */
    {10, 4, LO}, /* 24 circular_offcentre */
};
#define NSPECS ((int)(sizeof SPECS / sizeof SPECS[0]))

static int to_int(double v, int *ok) {
  if (!isfinite(v) || v != floor(v) || v < -2147483648.0 || v > 2147483647.0) {
    *ok = 0;
    return 0;
  }
  return (int)v;
}

static void put_moments(double *out, const RmPlatesshellsResultMoments *m) {
  out[0] = m->w;
  out[1] = m->mx;
  out[2] = m->my;
  out[3] = m->mxy;
}

static int32_t call_round(int id, const double *a, double *out, Detail *d, int *ok) {
  Plate p = {a[0], a[1], a[2]};
  RmPlatesshellsResult5 r;
  int32_t code;
  int e = to_int(a[3], ok);
  if (!*ok) return 0;
  switch (id) {
  case 0: code = rm_platesshells_circular_uniform(&p, e, a[4], a[5], a[6], &r, d); break;
  case 1: code = rm_platesshells_annular_uniform(&p, e, a[4], a[5], a[6], a[7], &r, d); break;
  case 2: code = rm_platesshells_annular_inner_load(&p, e, a[4], a[5], a[6], a[7], &r, d); break;
  case 3: code = rm_platesshells_circular_point(&p, e, a[4], a[5], a[6], &r, d); break;
  default: code = rm_platesshells_circular_patch(&p, e, a[4], a[5], a[6], a[7], &r, d); break;
  }
  out[0] = r.w;
  out[1] = r.slope;
  out[2] = r.mr;
  out[3] = r.mt;
  out[4] = r.shear;
  return code;
}

static int32_t call_shell(int id, const double *a, double *out, Detail *d) {
  RmPlatesshellsResult2 r;
  int32_t code;
  switch (id) {
  case 6: code = rm_platesshells_spherical_dome_weight(a[0], a[1], a[2], &r, d); break;
  case 7: code = rm_platesshells_spherical_dome_snow(a[0], a[1], a[2], &r, d); break;
  case 8: code = rm_platesshells_conical_roof_weight(a[0], a[1], a[2], &r, d); break;
  case 11: code = rm_platesshells_sphere_pressure(a[0], a[1], &r, d); break;
  case 12: code = rm_platesshells_cylinder_pressure(a[0], a[1], &r, d); break;
  case 13: code = rm_platesshells_cone_pressure(a[0], a[1], a[2], &r, d); break;
  case 14: code = rm_platesshells_ellipsoid_pressure(a[0], a[1], a[2], a[3], &r, d); break;
  default: code = rm_platesshells_torus_pressure(a[0], a[1], a[2], a[3], &r, d); break;
  }
  out[0] = r.n_meridian;
  out[1] = r.n_hoop;
  return code;
}

static int32_t call_rect(int id, const double *a, double *out, Detail *d, int *ok) {
  Plate p = {a[0], a[1], a[2]};
  RmPlatesshellsResultMoments r;
  int32_t code;
  int t;
  int last = id == 17 ? 12 : (id == 18 ? 10 : 8);
  t = to_int(a[last], ok);
  if (!*ok || t < 0) {
    *ok = 0;
    return 0;
  }
  switch (id) {
  case 9: code = rm_platesshells_levy_simply_supported(&p, a + 3, a[5], a + 6, (uint32_t)t, &r, d); break;
  case 10: code = rm_platesshells_levy_clamped(&p, a + 3, a[5], a + 6, (uint32_t)t, &r, d); break;
  case 16: code = rm_platesshells_navier_uniform(&p, a + 3, a[5], a + 6, (uint32_t)t, &r, d); break;
  case 17: code = rm_platesshells_navier_patch(&p, a + 3, a[5], a + 6, a + 10, (uint32_t)t, &r, d); break;
  default: code = rm_platesshells_navier_point(&p, a + 3, a[5], a + 6, a + 8, (uint32_t)t, &r, d); break;
  }
  put_moments(out, &r);
  return code;
}

static int32_t call_offcentre(const double *a, double *out, Detail *d, int *ok) {
  Plate p = {a[0], a[1], a[2]};
  RmPlatesshellsResultOffcentre r = {0};
  int e = to_int(a[3], ok);
  double terms = a[9];
  if (!*ok) return 0;
  if (!isfinite(terms) || terms != floor(terms) || terms < 0 || terms > 4294967295.0) {
    *ok = 0;
    return 0;
  }
  int32_t code = rm_platesshells_circular_offcentre(&p, e, a[4], a[5], a[6], a + 7, (uint32_t)terms, &r, d);
  if (code == 0) {
    out[0] = r.w; out[1] = r.mr; out[2] = r.mt; out[3] = r.mrt;
  }
  return code;
}

static int32_t call_expanded(int id, const double *a, double *out, Detail *d, int *ok) {
  Plate p = {a[0], a[1], a[2]};
  int32_t edges[2] = {to_int(a[3], ok), to_int(a[4], ok)};
  if (!*ok) return 0;
  if (id <= 20) {
    RmPlatesshellsResult5 r = {0};
    int32_t code = id == 19
        ? rm_platesshells_annular_uniform_edges(&p, edges, a[5], a[6], a[7], a[8], &r, d)
        : rm_platesshells_annular_ring(&p, edges, a[5], a[6], a[7], a[8], a[9], &r, d);
    if (code == 0) {
      out[0] = r.w; out[1] = r.slope; out[2] = r.mr; out[3] = r.mt; out[4] = r.shear;
    }
    return code;
  }
  int last = id == 21 ? 10 : (id == 22 ? 11 : 12);
  double terms = a[last];
  if (!isfinite(terms) || terms != floor(terms) || terms < 0 || terms > 4294967295.0) {
    *ok = 0;
    return 0;
  }
  uint32_t t = (uint32_t)terms;
  RmPlatesshellsResultMoments r = {0};
  int32_t code;
  if (id == 21) code = rm_platesshells_levy_edges_uniform(&p, edges, a + 5, a[7], a + 8, t, &r, d);
  else if (id == 22) code = rm_platesshells_levy_edges_hydrostatic(&p, edges, a + 5, a + 7, a + 9, t, &r, d);
  else code = rm_platesshells_levy_edges_point(&p, edges, a + 5, a[7], a + 8, a + 10, t, &r, d);
  if (code == 0) put_moments(out, &r);
  return code;
}

static int32_t dispatch(int id, const double *a, double *out, Detail *d, int *ok) {
  if (id == 24) return call_offcentre(a, out, d, ok);
  if (id >= 19) return call_expanded(id, a, out, d, ok);
  if (id <= 4) return call_round(id, a, out, d, ok);
  if (id == 5) {
    Plate p = {a[0], a[1], a[2]};
    RmPlatesshellsResult4 r;
    int32_t code = rm_platesshells_cylinder_edge(&p, a[3], a + 4, a[6], &r, d);
    out[0] = r.w;
    out[1] = r.slope;
    out[2] = r.mx;
    out[3] = r.qx;
    return code;
  }
  if (id == 9 || id == 10 || id >= 16) return call_rect(id, a, out, d, ok);
  return call_shell(id, a, out, d);
}

/* .Call(C_rm_call, id, x): list(values, code, field, reason). A bad whole-number argument gives code -1. */
SEXP C_rm_call(SEXP sid, SEXP sx) {
  if (TYPEOF(sid) != INTSXP || Rf_length(sid) != 1 || TYPEOF(sx) != REALSXP) {
    Rf_error("bad call: id must be one integer and x a numeric vector");
  }
  int id = INTEGER(sid)[0];
  if (id < 0 || id >= NSPECS || Rf_length(sx) != SPECS[id].count) {
    Rf_error("bad call: wrong function number or argument count");
  }
  const Spec *s = &SPECS[id];
  double out[5] = {0, 0, 0, 0, 0};
  Detail d;
  memset(&d, 0, sizeof d);
  int ok = 1;
  int32_t code = dispatch(id, REAL(sx), out, &d, &ok);
  const char *names[] = {"values", "code", "field", "reason", ""};
  SEXP res = PROTECT(Rf_mkNamed(VECSXP, names));
  if (!ok) {
    SET_VECTOR_ELT(res, 1, Rf_ScalarInteger(-1));
    SET_VECTOR_ELT(res, 2, Rf_mkString("-"));
    SET_VECTOR_ELT(res, 3, Rf_mkString("an integer argument is not a whole number in range"));
    UNPROTECT(1);
    return res;
  }
  SET_VECTOR_ELT(res, 1, Rf_ScalarInteger(code));
  if (code == 0) {
    SEXP v = PROTECT(Rf_allocVector(REALSXP, s->nout));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, s->nout));
    for (int i = 0; i < s->nout; i++) {
      REAL(v)[i] = out[i];
      SET_STRING_ELT(nm, i, Rf_mkChar(s->labels[i]));
    }
    Rf_setAttrib(v, R_NamesSymbol, nm);
    SET_VECTOR_ELT(res, 0, v);
    UNPROTECT(2);
  } else {
    d.field[sizeof d.field - 1] = 0;
    d.reason[sizeof d.reason - 1] = 0;
    SET_VECTOR_ELT(res, 2, Rf_mkString(d.field));
    SET_VECTOR_ELT(res, 3, Rf_mkString(d.reason));
  }
  UNPROTECT(1);
  return res;
}

/* .Call(C_rm_propagate, id, edge, value, std_dev, corr): the _propagate form of a function with an
 * uncertain version. id is the function number of C_rm_call. corr is a numeric n x n matrix or NULL.
 * Returns list(code, field, reason, value, std_dev, note, grad); grad is outputs x inputs row-major. */
#define PROP_ARGS value, sd, corr, ov, os, on, grad, &d
#define PROP_PARAMS const double *value, const double *sd, const double *corr, double *ov, double *os, int32_t *on, double *grad
static int32_t prop_dispatch(int id, int edge, PROP_PARAMS, Detail *dp) {
  Detail d;
  int32_t code;
  switch (id) {
    case 0: code = rm_platesshells_circular_uniform_propagate(edge, PROP_ARGS); break;
    case 1: code = rm_platesshells_annular_uniform_propagate(edge, PROP_ARGS); break;
    case 2: code = rm_platesshells_annular_inner_load_propagate(edge, PROP_ARGS); break;
    case 3: code = rm_platesshells_circular_point_propagate(edge, PROP_ARGS); break;
    case 4: code = rm_platesshells_circular_patch_propagate(edge, PROP_ARGS); break;
    case 6: code = rm_platesshells_spherical_dome_weight_propagate(PROP_ARGS); break;
    case 7: code = rm_platesshells_spherical_dome_snow_propagate(PROP_ARGS); break;
    case 8: code = rm_platesshells_conical_roof_weight_propagate(PROP_ARGS); break;
    case 11: code = rm_platesshells_sphere_pressure_propagate(PROP_ARGS); break;
    case 12: code = rm_platesshells_cylinder_pressure_propagate(PROP_ARGS); break;
    case 13: code = rm_platesshells_cone_pressure_propagate(PROP_ARGS); break;
    case 14: code = rm_platesshells_ellipsoid_pressure_propagate(PROP_ARGS); break;
    case 15: code = rm_platesshells_torus_pressure_propagate(PROP_ARGS); break;
    default: Rf_error("bad call: this function has no uncertain version");
  }
  *dp = d;
  return code;
}

SEXP C_rm_propagate(SEXP sid, SEXP sedge, SEXP svalue, SEXP ssd, SEXP scorr) {
  int id = Rf_asInteger(sid);
  int n = Rf_length(svalue);
  if (TYPEOF(svalue) != REALSXP || TYPEOF(ssd) != REALSXP || Rf_length(ssd) != n) {
    Rf_error("bad call: value and std_dev must be numeric vectors of the same length");
  }
  const double *corr = NULL;
  if (scorr != R_NilValue) {
    if (TYPEOF(scorr) != REALSXP || Rf_length(scorr) != n * n) Rf_error("bad call: corr must be n x n");
    corr = REAL(scorr);
  }
  int nout = (id <= 4) ? 5 : 2;
  SEXP ov = PROTECT(Rf_allocVector(REALSXP, nout));
  SEXP os = PROTECT(Rf_allocVector(REALSXP, nout));
  SEXP on = PROTECT(Rf_allocVector(INTSXP, nout));
  SEXP gr = PROTECT(Rf_allocVector(REALSXP, nout * n));
  Detail d;
  memset(&d, 0, sizeof d);
  int32_t code = prop_dispatch(id, Rf_asInteger(sedge), REAL(svalue), REAL(ssd), corr, REAL(ov), REAL(os),
                               INTEGER(on), REAL(gr), &d);
  d.field[sizeof d.field - 1] = 0;
  d.reason[sizeof d.reason - 1] = 0;
  const char *names[] = {"code", "field", "reason", "value", "std_dev", "note", "grad", ""};
  SEXP res = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(code));
  SET_VECTOR_ELT(res, 1, Rf_mkString(d.field));
  SET_VECTOR_ELT(res, 2, Rf_mkString(d.reason));
  SET_VECTOR_ELT(res, 3, ov);
  SET_VECTOR_ELT(res, 4, os);
  SET_VECTOR_ELT(res, 5, on);
  SET_VECTOR_ELT(res, 6, gr);
  UNPROTECT(5);
  return res;
}

/* .Call(C_rm_series, which, term, max_terms, rel_tol): the series sums. which is 0 for ST and 1 for
 * Aitken. term is an R function of the index k (counted from 0). An R error in the term is caught
 * here and does not cross the C call: the term then gives NaN, the library stops with an error, and
 * the message of the R error goes back in `callback` so the R side can raise it.
 * Returns list(values, code, field, reason, callback). */
typedef struct {
  SEXP fn;
  int failed;
  char message[512];
} TermCtx;

static double term_cb(uint32_t k, void *vctx) {
  TermCtx *c = (TermCtx *)vctx;
  if (c->failed) return NAN;
  int err = 0;
  SEXP call = PROTECT(Rf_lang2(c->fn, Rf_ScalarReal((double)k)));
  SEXP v = PROTECT(R_tryEvalSilent(call, R_GlobalEnv, &err));
  double x = NAN;
  if (err) {
    c->failed = 1;
    const char *m = R_curErrorBuf();
    strncpy(c->message, m ? m : "error in term", sizeof c->message - 1);
    c->message[sizeof c->message - 1] = 0;
  } else if (TYPEOF(v) != REALSXP && TYPEOF(v) != INTSXP && TYPEOF(v) != LGLSXP) {
    c->failed = 1;
    strncpy(c->message, "term must return one number", sizeof c->message - 1);
  } else if (Rf_length(v) != 1) {
    c->failed = 1;
    strncpy(c->message, "term must return one number", sizeof c->message - 1);
  } else {
    x = Rf_asReal(v);
  }
  UNPROTECT(2);
  return x;
}

SEXP C_rm_series(SEXP swhich, SEXP sterm, SEXP smax, SEXP stol) {
  if (!Rf_isFunction(sterm) || TYPEOF(smax) != REALSXP || Rf_length(smax) != 1 || TYPEOF(stol) != REALSXP ||
      Rf_length(stol) != 1) {
    Rf_error("bad call: term must be a function, max_terms and rel_tol one number each");
  }
  int which = Rf_asInteger(swhich);
  double mx = REAL(smax)[0];
  const char *names[] = {"values", "code", "field", "reason", "callback", ""};
  SEXP res = PROTECT(Rf_mkNamed(VECSXP, names));
  if (!isfinite(mx) || mx != floor(mx) || mx < 0.0 || mx > 4294967295.0) {
    SET_VECTOR_ELT(res, 1, Rf_ScalarInteger(-1));
    SET_VECTOR_ELT(res, 2, Rf_mkString("max_terms"));
    SET_VECTOR_ELT(res, 3, Rf_mkString("must be a whole number from 0 to 4294967295"));
    SET_VECTOR_ELT(res, 4, Rf_mkString(""));
    UNPROTECT(1);
    return res;
  }
  TermCtx ctx;
  ctx.fn = sterm;
  ctx.failed = 0;
  ctx.message[0] = 0;
  double sum = 0.0;
  uint32_t used = 0;
  Detail d;
  memset(&d, 0, sizeof d);
  int32_t code = which == 0
                     ? rm_platesshells_series_sum_st(term_cb, &ctx, (uint32_t)mx, REAL(stol)[0], &sum, &used, &d)
                     : rm_platesshells_series_sum_aitken(term_cb, &ctx, (uint32_t)mx, REAL(stol)[0], &sum, &used, &d);
  SET_VECTOR_ELT(res, 1, Rf_ScalarInteger(code));
  SET_VECTOR_ELT(res, 4, Rf_mkString(ctx.message));
  if (code == 0) {
    SEXP v = PROTECT(Rf_allocVector(REALSXP, 2));
    SEXP nm = PROTECT(Rf_allocVector(STRSXP, 2));
    REAL(v)[0] = sum;
    REAL(v)[1] = (double)used;
    SET_STRING_ELT(nm, 0, Rf_mkChar("sum"));
    SET_STRING_ELT(nm, 1, Rf_mkChar("terms"));
    Rf_setAttrib(v, R_NamesSymbol, nm);
    SET_VECTOR_ELT(res, 0, v);
    UNPROTECT(2);
  } else {
    d.field[sizeof d.field - 1] = 0;
    d.reason[sizeof d.reason - 1] = 0;
    SET_VECTOR_ELT(res, 2, Rf_mkString(d.field));
    SET_VECTOR_ELT(res, 3, Rf_mkString(d.reason));
  }
  UNPROTECT(1);
  return res;
}

SEXP C_rm_version(void) { return Rf_mkString(rm_platesshells_version()); }

SEXP C_rm_kind_name(SEXP scode) {
  return Rf_mkString(rm_platesshells_error_kind_name(Rf_asInteger(scode)));
}

static const R_CallMethodDef CALLS[] = {
    {"C_rm_call", (DL_FUNC)&C_rm_call, 2},
    {"C_rm_propagate", (DL_FUNC)&C_rm_propagate, 5},
    {"C_rm_series", (DL_FUNC)&C_rm_series, 4},
    {"C_rm_version", (DL_FUNC)&C_rm_version, 0},
    {"C_rm_kind_name", (DL_FUNC)&C_rm_kind_name, 1},
    {NULL, NULL, 0},
};

void R_init_ricemathplatesshells(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
