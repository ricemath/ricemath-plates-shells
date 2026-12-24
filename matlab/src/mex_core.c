/* MEX gateway of ricemath.platesshells over the C library.
 *
 * Call: ricemath_platesshells_mex(name, args...). The commands "version" and "functions" take no
 * argument. Every other name is a row of the generated table. All numbers come from the C library.
 */
#include <mex.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_platesshells_mex_table.h"

#define ID_PREFIX "ricemath:platesshells:"
#define MAX_FIELDS 8
#define NAME_SIZE 64

static size_t table_size(void)
{
    return sizeof(rm_table) / sizeof(rm_table[0]);
}

static void fail(const char *kind, const char *text)
{
    char id[NAME_SIZE];
    (void)snprintf(id, sizeof id, ID_PREFIX "%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static double elem(const mxArray *a, size_t i)
{
    if (mxIsSingle(a)) {
        const float *p = (const float *)mxGetData(a);
        return (double)p[i];
    }
    return mxGetPr(a)[i];
}

static const RmEntry *find_entry(const char *name)
{
    for (size_t i = 0; i < table_size(); i++) {
        if (strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

static size_t expected_count(char kind)
{
    if (kind == 'B') {
        return 2;
    }
    if (kind == 'P') {
        return 3;
    }
    if (kind >= '2' && kind <= '9') {
        return (size_t)(kind - '0');
    }
    return 1;
}

static int is_integer_in(double v, double lo, double hi)
{
    return (v >= lo && v <= hi && v == (double)(long long)v) ? 1 : 0;
}

static void check_arg(const mxArray *a, char kind)
{
    if (!(mxIsDouble(a) || mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a)) {
        fail("invalid_input", "every argument must be a real double or single array");
    }
    if (kind != 's' && mxGetNumberOfElements(a) != expected_count(kind)) {
        fail("invalid_input", "an argument has the wrong number of elements");
    }
    if (kind == 'E' && !is_integer_in(elem(a, 0), -2147483648.0, 2147483647.0)) {
        fail("invalid_input", "edge must be an integer");
    }
    if (kind == 'B') {
        for (size_t j = 0; j < 2; j++) {
            if (!is_integer_in(elem(a, j), -2147483648.0, 2147483647.0)) {
                fail("invalid_input", "edges must contain two integers");
            }
        }
    }
    if (kind == 'T' && !is_integer_in(elem(a, 0), 0.0, 4294967295.0)) {
        fail("invalid_input", "terms must be a non-negative integer");
    }
}

/* Index of the first scalar-kind argument that is not 1x1, or the first scalar-kind argument. */
static size_t shape_arg(const RmEntry *e, const mxArray *const *args)
{
    size_t first = 0;
    int have_first = 0;
    for (size_t k = 0; e->kinds[k] != '\0'; k++) {
        if (e->kinds[k] != 's') {
            continue;
        }
        if (have_first == 0) {
            first = k;
            have_first = 1;
        }
        if (mxGetNumberOfElements(args[k]) != 1) {
            return k;
        }
    }
    if (have_first == 0) {
        for (size_t k = 0; e->kinds[k] != '\0'; k++) {
            if (e->kinds[k] == 'T') {
                return k;
            }
        }
    }
    return first;
}

static int same_shape(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    const mwSize *da = mxGetDimensions(a);
    const mwSize *db = mxGetDimensions(b);
    for (mwSize i = 0; i < nd; i++) {
        if (da[i] != db[i]) {
            return 0;
        }
    }
    return 1;
}

/* Check all arguments; give the index of the shape argument and whether any input is single. */
static int check_all(const RmEntry *e, const mxArray *const *args, size_t *shape)
{
    int single = 0;
    for (size_t k = 0; e->kinds[k] != '\0'; k++) {
        check_arg(args[k], e->kinds[k]);
        single |= mxIsSingle(args[k]) ? 1 : 0;
    }
    *shape = shape_arg(e, args);
    for (size_t k = 0; e->kinds[k] != '\0'; k++) {
        if (e->kinds[k] == 's' && mxGetNumberOfElements(args[k]) != 1 &&
            !same_shape(args[k], args[*shape])) {
            fail("invalid_input", "array arguments must have the same size");
        }
    }
    return single;
}

/* Copy the arguments that do not broadcast (plate, edge, terms, vectors) into a. */
static void fill_fixed(const RmEntry *e, const mxArray *const *args, RmArgs *a)
{
    size_t vi = 0;
    for (size_t k = 0; e->kinds[k] != '\0'; k++) {
        const char kind = e->kinds[k];
        if (kind == 'P') {
            for (size_t j = 0; j < 3; j++) {
                a->plate[j] = elem(args[k], j);
            }
        } else if (kind == 'B') {
            a->edges[0] = (int32_t)elem(args[k], 0);
            a->edges[1] = (int32_t)elem(args[k], 1);
        } else if (kind == 'E') {
            a->edge = (int32_t)elem(args[k], 0);
        } else if (kind == 'T') {
            a->terms = (uint32_t)elem(args[k], 0);
        } else if (kind != 's') {
            for (size_t j = 0; j < expected_count(kind); j++) {
                a->vec[vi][j] = elem(args[k], j);
            }
            vi++;
        }
    }
}

static void fill_scalars(const RmEntry *e, const mxArray *const *args, size_t i, RmArgs *a)
{
    size_t si = 0;
    for (size_t k = 0; e->kinds[k] != '\0'; k++) {
        if (e->kinds[k] == 's') {
            a->sc[si] = elem(args[k], mxGetNumberOfElements(args[k]) == 1 ? 0 : i);
            si++;
        }
    }
}

static void raise_c_error(int32_t code, const RmPlatesshellsErrorDetail *detail)
{
    char text[NAME_SIZE + 192];
    (void)snprintf(text, sizeof text, "%.31s: %.127s (argument index %d)", detail->field,
                   detail->reason, (int)(code >> 8) - 1);
    fail(rm_platesshells_error_kind_name(code), text);
}

static void split_fields(const char *fields, char *buf, size_t size, const char **names)
{
    (void)snprintf(buf, size, "%s", fields);
    size_t n = 0;
    char *p = buf;
    while (*p != '\0' && n < MAX_FIELDS) {
        names[n] = p;
        n++;
        while (*p != ' ' && *p != '\0') {
            p++;
        }
        if (*p == ' ') {
            *p = '\0';
            p++;
        }
    }
}

static void store(mxArray *arr, int single, size_t i, double v)
{
    if (single != 0) {
        float *p = (float *)mxGetData(arr);
        p[i] = (float)v;
    } else {
        mxGetPr(arr)[i] = v;
    }
}

static void run_entry(const RmEntry *e, const mxArray *const *args, mxArray **result)
{
    size_t shape = 0;
    const int single = check_all(e, args, &shape);
    const mxArray *shape_a = args[shape];
    const size_t count = mxGetNumberOfElements(shape_a);
    const mwSize nd = mxGetNumberOfDimensions(shape_a);
    char buf[NAME_SIZE * 2];
    const char *names[MAX_FIELDS] = {NULL};
    split_fields(e->fields, buf, sizeof buf, names);
    mxArray *s = mxCreateStructMatrix(1, 1, e->nres, names);
    mxArray *arrs[MAX_FIELDS] = {NULL};
    for (int k = 0; k < e->nres; k++) {
        arrs[k] = mxCreateNumericArray(nd, mxGetDimensions(shape_a),
                                       single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
        mxSetFieldByNumber(s, 0, k, arrs[k]);
    }
    RmArgs a;
    (void)memset(&a, 0, sizeof a);
    fill_fixed(e, args, &a);
    for (size_t i = 0; i < count; i++) {
        double out[MAX_FIELDS] = {0};
        RmPlatesshellsErrorDetail detail;
        (void)memset(&detail, 0, sizeof detail);
        fill_scalars(e, args, i, &a);
        const int32_t code = (single != 0 ? e->f32 : e->f64)(&a, out, &detail);
        if (code != 0) {
            detail.field[sizeof detail.field - 1] = '\0';
            detail.reason[sizeof detail.reason - 1] = '\0';
            raise_c_error(code, &detail);
        }
        for (int k = 0; k < e->nres; k++) {
            store(arrs[k], single, i, out[k]);
        }
    }
    *result = s;
}

#define MAX_IN 8

static int is_record(const mxArray *a)
{
    return mxIsStruct(a) && mxGetNumberOfElements(a) == 1 &&
           mxGetField(a, 0, "value") != NULL && mxGetField(a, 0, "std_dev") != NULL;
}

/* Read count numbers from a plain real array or from one field of a record. */
static void read_numbers(const mxArray *a, size_t count, double *dst)
{
    if (!(mxIsDouble(a) || mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a) ||
        mxGetNumberOfElements(a) != count) {
        fail("invalid_input", "an uncertain call takes scalar inputs, no array of structs");
    }
    for (size_t j = 0; j < count; j++) {
        dst[j] = elem(a, j);
    }
}

/* Fill the values and standard deviations of one argument; a plain number has std_dev 0. */
static size_t read_measured(const mxArray *a, size_t count, double *v, double *u)
{
    if (mxIsStruct(a)) {
        if (!is_record(a)) {
            fail("invalid_input", "a struct input needs the fields value and std_dev");
        }
        read_numbers(mxGetField(a, 0, "value"), count, v);
        read_numbers(mxGetField(a, 0, "std_dev"), count, u);
    } else {
        read_numbers(a, count, v);
        for (size_t j = 0; j < count; j++) {
            u[j] = 0.0;
        }
    }
    return count;
}

static const char *nth_word(const char *text, int n, char *buf, size_t size)
{
    const char *p = text;
    for (int k = 0; k < n && *p != '\0'; k++) {
        while (*p != ' ' && *p != '\0') {
            p++;
        }
        if (*p == ' ') {
            p++;
        }
    }
    size_t len = 0;
    while (p[len] != ' ' && p[len] != '\0' && len + 1 < size) {
        buf[len] = p[len];
        len++;
    }
    buf[len] = '\0';
    return buf;
}

/* Call the propagation form: any struct argument selects it. */
static void run_uncertain(const RmEntry *e, const mxArray *const *args, mxArray **result)
{
    if (e->uncertain == NULL) {
        fail("invalid_input", "this function has no uncertain form");
    }
    double v[MAX_IN] = {0};
    double u[MAX_IN] = {0};
    int32_t edge = 0;
    size_t at = 0;
    for (size_t k = 0; e->kinds[k] != '\0'; k++) {
        const char kind = e->kinds[k];
        if (kind == 'P') {
            at += read_measured(args[k], 3, v + at, u + at);
        } else if (kind == 'E') {
            check_arg(args[k], kind);
            edge = (int32_t)elem(args[k], 0);
        } else if (kind == 's' && at < MAX_IN) {
            at += read_measured(args[k], 1, v + at, u + at);
        } else {
            fail("invalid_input", "this argument has no uncertain form");
        }
    }
    double ov[MAX_FIELDS] = {0};
    double os[MAX_FIELDS] = {0};
    int32_t note[MAX_FIELDS] = {0};
    double grad[MAX_FIELDS * MAX_IN] = {0};
    RmPlatesshellsErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t code = e->uncertain(edge, v, u, ov, os, note, grad, &detail);
    if (code != 0) {
        detail.field[sizeof detail.field - 1] = '\0';
        detail.reason[sizeof detail.reason - 1] = '\0';
        raise_c_error(code, &detail);
    }
    char buf[NAME_SIZE * 2];
    const char *names[MAX_FIELDS + 2] = {NULL};
    split_fields(e->fields, buf, sizeof buf, names);
    const char *sub[2] = {"value", "std_dev"};
    const char *unavailable_names[MAX_FIELDS] = {NULL};
    size_t bad = 0;
    for (int k = 0; k < e->nres; k++) {
        if ((note[k] & 255) == RM_PLATESSHELLS_NOTE_UNAVAILABLE) {
            unavailable_names[bad] = names[k];
            bad++;
        }
    }
    names[e->nres] = "gradient";
    names[e->nres + 1] = "unavailable";
    mxArray *s = mxCreateStructMatrix(1, 1, e->nres + 2, names);
    mxArray *why = mxCreateStructMatrix(1, 1, (int)bad, unavailable_names);
    size_t w = 0;
    for (int k = 0; k < e->nres; k++) {
        mxArray *one = mxCreateStructMatrix(1, 1, 2, sub);
        mxSetFieldByNumber(one, 0, 0, mxCreateDoubleScalar(ov[k]));
        mxSetFieldByNumber(one, 0, 1, mxCreateDoubleScalar(os[k]));
        mxSetFieldByNumber(s, 0, k, one);
        const int kind = note[k] & 255;
        if (kind == RM_PLATESSHELLS_NOTE_UNAVAILABLE) {
            mxSetFieldByNumber(why, 0, (int)w,
                               mxCreateString(rm_platesshells_note_text(note[k])));
            w++;
        } else if (kind == RM_PLATESSHELLS_NOTE_NEAR_LIMIT) {
            char input[NAME_SIZE];
            (void)nth_word(e->inputs, (note[k] >> 8) - 1, input, sizeof input);
            mexWarnMsgIdAndTxt(ID_PREFIX "near_limit",
                               "near_limit: output %s: input %s is within 2 standard deviations "
                               "of its limit",
                               names[k], input);
        }
    }
    mxArray *g = mxCreateDoubleMatrix((mwSize)e->nres, (mwSize)e->nin, mxREAL);
    for (int k = 0; k < e->nres; k++) {
        for (int j = 0; j < e->nin; j++) {
            mxGetPr(g)[(size_t)j * (size_t)e->nres + (size_t)k] = grad[k * e->nin + j];
        }
    }
    mxSetFieldByNumber(s, 0, e->nres, g);
    mxSetFieldByNumber(s, 0, e->nres + 1, why);
    *result = s;
}

static int any_struct(const mxArray *const *args, size_t n)
{
    for (size_t k = 0; k < n; k++) {
        if (mxIsStruct(args[k])) {
            return 1;
        }
    }
    return 0;
}

/* A context belongs to one invocation, including when term calls this gateway again. */
typedef struct RmTermContext {
    const mxArray *handle;
    mxArray *exception;
    int failed;
} RmTermContext;

static double series_term(uint32_t k, void *opaque)
{
    RmTermContext *ctx = (RmTermContext *)opaque;
    if (ctx->failed != 0) {
        return mxGetNaN();
    }
    mxArray *args[2] = {(mxArray *)ctx->handle, mxCreateDoubleScalar((double)k)};
    mxArray *value = NULL;
    ctx->exception = mexCallMATLABWithTrap(1, &value, 2, args, "feval");
    mxDestroyArray(args[1]);
    double term = mxGetNaN();
    if (ctx->exception == NULL && value != NULL && mxIsNumeric(value) &&
        !mxIsComplex(value) && !mxIsSparse(value) && mxGetNumberOfElements(value) == 1) {
        term = mxGetScalar(value);
    }
    if (value != NULL) {
        mxDestroyArray(value);
    }
    ctx->failed = ctx->exception != NULL || !mxIsFinite(term);
    return term;
}

static void series_arg_error(const char *field, const char *reason, int index)
{
    RmPlatesshellsErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    (void)snprintf(detail.field, sizeof detail.field, "%s", field);
    (void)snprintf(detail.reason, sizeof detail.reason, "%s", reason);
    raise_c_error(1 + 256 * (index + 1), &detail);
}

static int series_scalar(const mxArray *a)
{
    return (mxIsDouble(a) || mxIsSingle(a)) && !mxIsComplex(a) &&
           !mxIsSparse(a) && mxGetNumberOfElements(a) == 1;
}

static void run_series(const RmEntry *e, const mxArray *const *args, mxArray **result)
{
    if (!mxIsClass(args[2], "function_handle")) {
        series_arg_error("term", "must be a function handle", 0);
    }
    if (!series_scalar(args[1])) {
        series_arg_error("rel_tol", "must be a real numeric scalar", 3);
    }
    if (!series_scalar(args[0]) ||
        !is_integer_in(mxGetScalar(args[0]), 0.0, 4294967295.0)) {
        series_arg_error("max_terms", "must be an integer from 0 to 2^32-1", 2);
    }
    RmTermContext ctx = {args[2], NULL, 0};
    RmArgs a;
    (void)memset(&a, 0, sizeof a);
    a.term = series_term;
    a.ctx = &ctx;
    a.terms = (uint32_t)mxGetScalar(args[0]);
    a.sc[0] = mxGetScalar(args[1]);
    double out[2] = {0};
    RmPlatesshellsErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t code = e->f64(&a, out, &detail);
    /* Never raise a MATLAB error while the C library is on the stack. */
    if (ctx.exception != NULL) {
        const mxArray *id = mxGetField(ctx.exception, 0, "identifier");
        const mxArray *message = mxGetField(ctx.exception, 0, "message");
        char *error_id = id != NULL ? mxArrayToString(id) : NULL;
        char *error_text = message != NULL ? mxArrayToString(message) : NULL;
        mxDestroyArray(ctx.exception);
        if (error_id != NULL && error_text != NULL) {
            mexErrMsgIdAndTxt(error_id, "%s", error_text);
        }
        fail("unknown_error", "callback exception could not be raised");
    }
    if (code != 0) {
        raise_c_error(code, &detail);
    }
    const char *names[] = {"sum", "terms"};
    *result = mxCreateStructMatrix(1, 1, 2, names);
    mxSetFieldByNumber(*result, 0, 0, mxCreateDoubleScalar(out[0]));
    mxSetFieldByNumber(*result, 0, 1, mxCreateDoubleScalar(out[1]));
}

static void list_functions(mxArray **result)
{
    mxArray *c = mxCreateCellMatrix(1, (mwSize)table_size());
    for (size_t i = 0; i < table_size(); i++) {
        mxSetCell(c, (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    *result = c;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[NAME_SIZE];
    (void)nlhs;
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        fail("invalid_input", "the first argument must be a function name");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_platesshells_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(&plhs[0]);
    } else {
        const RmEntry *e = find_entry(name);
        if (e == NULL) {
            fail("invalid_input", "unknown function name");
        } else if ((size_t)(nrhs - 1) != strlen(e->kinds)) {
            fail("invalid_input", "wrong number of arguments");
        } else if (e->f32 == NULL) {
            run_series(e, &prhs[1], &plhs[0]);
        } else if (any_struct(&prhs[1], (size_t)(nrhs - 1))) {
            run_uncertain(e, &prhs[1], &plhs[0]);
        } else {
            run_entry(e, &prhs[1], &plhs[0]);
        }
    }
}
