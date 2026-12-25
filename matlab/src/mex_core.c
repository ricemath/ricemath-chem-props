/* MEX gateway over the C library of ricemath-chem-props. One translation unit.
 *
 * ricemath_chemprops_mex('version')            crate version, char
 * ricemath_chemprops_mex('functions')          [names, layout] of the bound functions
 * ricemath_chemprops_mex(name, in1, in2, ...)  real arrays in; one result array out
 *
 * Scalar inputs broadcast; the result keeps the shape of the non-scalar input. A coefficient
 * array has a fixed length (layout column 2 on). A single input calls the _f32 export.
 * One output throws on a C status; two outputs return an empty result and error detail.
 */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_chemprops.h"
#include "ricemath_chemprops_mex_table.h"

static void fail(const char *kind, const char *text)
{
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:chemprops:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

/* Keep integer detail values exact, including values beyond the double integer range. */
static mxArray *integer_detail(uint64_t value)
{
    mxArray *out = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    uint64_t *data = mxGetData(out);
    *data = value;
    return out;
}

static mxArray *error_detail(int32_t code, const RmChempropsErrorDetail *d, const char *text)
{
    const char *fields[] = {"status", "kind_name", "message", "code", "set", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 7, fields);
    mxSetField(out, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_chemprops_error_kind_name(code)));
    mxSetField(out, 0, "message", mxCreateString(text));
    mxSetField(out, 0, "code", mxCreateDoubleScalar((double)d->code));
    mxSetField(out, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(out, 0, "field", mxCreateString(d->field));
    mxSetField(out, 0, "reason", mxCreateString(d->reason));
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {d->expected, d->found, d->index};
    for (unsigned int k = 0; k < 5; k++) {
        if ((d->set & (1u << k)) != 0) {
            (void)mxAddField(out, names[k]);
            mxArray *value = k < 3 ? integer_detail(integers[k]) :
                mxCreateDoubleScalar(k == 3 ? d->expected_value : d->found_value);
            mxSetField(out, 0, names[k], value);
        }
    }
    return out;
}

static mxArray *finish(int32_t code, const RmChempropsErrorDetail *d, mxArray *result,
                        mxArray **err)
{
    if (code == RM_CHEMPROPS_OK) {
        if (err != NULL) {
            *err = mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        return result;
    }
    mxDestroyArray(result);
    char text[sizeof d->field + sizeof d->reason + 32];
    if (rm_chemprops_error_kind(code) == RM_CHEMPROPS_INVALID_INPUT) {
        (void)snprintf(text, sizeof text, "invalid input %s: %s", d->field, d->reason);
    } else if (rm_chemprops_error_kind(code) == RM_CHEMPROPS_NO_VALUE) {
        (void)snprintf(text, sizeof text, "no value: %s", d->reason);
    } else {
        (void)snprintf(text, sizeof text, "%s: %s", d->field, d->reason);
    }
    if (err == NULL) {
        fail(rm_chemprops_error_kind_name(code), text);
    } else {
        *err = error_detail(code, d, text);
    }
    return mxCreateDoubleMatrix(0, 0, mxREAL);
}

static const MexEntry *find_entry(const char *name)
{
    for (size_t i = 0; i < (size_t)MEX_TABLE_LEN; i++) {
        if (strcmp(MEX_TABLE[i].name, name) == 0) {
            return &MEX_TABLE[i];
        }
    }
    return NULL;
}

static double element(const mxArray *a, size_t i)
{
    if (mxIsSingle(a)) {
        const float *data = mxGetData(a);
        return (double)data[i];
    }
    const double *data = mxGetData(a);
    return data[i];
}

static void check_vector(const mxArray *arg, int length)
{
    const size_t n = mxGetNumberOfElements(arg);
    if (mxGetNumberOfDimensions(arg) != 2 ||
        (n != 0 && mxGetM(arg) != 1 && mxGetN(arg) != 1)) {
        fail("bad_argument", "a coefficient input must be a vector");
    }
    if (length > 0 && n != (size_t)length) {
        fail("bad_argument", "a coefficient array has the wrong length");
    }
}

/* Checks the inputs; returns the input that sets the result shape, or null for all scalars. */
static const mxArray *shape_of(const MexEntry *e, const mxArray *const *args, size_t *count,
                               int *single)
{
    const mxArray *ref = NULL;
    *count = 1;
    for (int k = 0; k < e->nparam; k++) {
        if ((!mxIsDouble(args[k]) && !mxIsSingle(args[k])) || mxIsComplex(args[k]) ||
            mxIsSparse(args[k])) {
            fail("bad_argument", "every input must be a real double or single array");
        }
        *single = *single || mxIsSingle(args[k]);
        const size_t n = mxGetNumberOfElements(args[k]);
        if (e->lens[k] != 0) {
            check_vector(args[k], e->lens[k]);
        } else if (n != 1) {
            if (ref != NULL && n != *count) {
                fail("bad_argument", "input sizes do not match");
            }
            *count = n;
            ref = args[k];
        }
    }
    return ref;
}

/* Convert once per call. Reserve one element even for an empty slice: C requires nonnull. */
static void prepare(const MexEntry *e, const mxArray *const *args, int single,
                    void **buffers, size_t *lengths)
{
    for (int k = 0; k < e->nparam; k++) {
        const size_t n = mxGetNumberOfElements(args[k]);
        lengths[k] = n;
        buffers[k] = mxCalloc(n == 0 ? 1 : n, single ? sizeof(float) : sizeof(double));
        for (size_t j = 0; j < n; j++) {
            if (single) {
                float *p = buffers[k];
                p[j] = (float)element(args[k], j);
            } else {
                double *p = buffers[k];
                p[j] = element(args[k], j);
            }
        }
    }
}

static int32_t call_one(const MexEntry *e, void *const *buffers, const size_t *lengths,
                        size_t i, int single, double *value, RmChempropsErrorDetail *detail)
{
    const double *in64[MEX_MAX_PARAMS] = {NULL};
    const float *in32[MEX_MAX_PARAMS] = {NULL};
    for (int k = 0; k < e->nparam; k++) {
        const size_t offset = e->lens[k] == 0 && lengths[k] != 1 ? i : 0;
        if (single) {
            const float *p = buffers[k];
            in32[k] = p + offset;
        } else {
            const double *p = buffers[k];
            in64[k] = p + offset;
        }
    }
    if (!single) {
        return e->f64(in64, lengths, value, detail);
    }
    float result = 0.0F;
    const int32_t code = e->f32(in32, lengths, &result, detail);
    *value = (double)result;
    return code;
}

static void store(void *data, int single, size_t i, double value)
{
    if (single) {
        float *p = data;
        p[i] = (float)value;
    } else {
        double *p = data;
        p[i] = value;
    }
}

static mxArray *compute(const MexEntry *e, const mxArray *const *args, mxArray **err)
{
    size_t count = 0;
    int single = 0;
    const mxArray *ref = shape_of(e, args, &count, &single);
    const mwSize scalar_dims[2] = {1, 1};
    mxArray *result = mxCreateNumericArray(ref != NULL ? mxGetNumberOfDimensions(ref) : 2,
                                           ref != NULL ? mxGetDimensions(ref) : scalar_dims,
                                           single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    void *data = mxGetData(result);
    void *buffers[MEX_MAX_PARAMS] = {NULL};
    size_t lengths[MEX_MAX_PARAMS] = {0};
    prepare(e, args, single, buffers, lengths);
    RmChempropsErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    int32_t code = RM_CHEMPROPS_OK;
    for (size_t i = 0; i < count; i++) {
        double value = 0.0;
        code = call_one(e, buffers, lengths, i, single, &value, &detail);
        if (code != RM_CHEMPROPS_OK) {
            break;
        }
        store(data, single, i, value);
    }
    for (int k = 0; k < e->nparam; k++) {
        mxFree(buffers[k]);
    }
    return finish(code, &detail, result, err);
}

static const MexUnc *find_unc(const char *name)
{
    for (size_t i = 0; i < (size_t)MEX_UNC_LEN; i++) {
        if (strcmp(MEX_UNC[i].name, name) == 0) {
            return &MEX_UNC[i];
        }
    }
    return NULL;
}

static int has_struct(const mxArray *const *args, int count)
{
    for (int k = 0; k < count; k++) {
        if (mxIsStruct(args[k])) {
            return 1;
        }
    }
    return 0;
}

static double scalar_of(const mxArray *a, const char *what)
{
    if ((!mxIsDouble(a) && !mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a) ||
        mxGetNumberOfElements(a) != 1) {
        fail("bad_argument", what);
    }
    return element(a, 0);
}

/* A plain number is exact; a scalar struct holds value and std_dev. Struct arrays are refused. */
static void measured_input(const mxArray *a, double *value, double *std_dev)
{
    if (!mxIsStruct(a)) {
        *value = scalar_of(a, "an uncertain call takes real scalars or measured structs");
        *std_dev = 0.0;
        return;
    }
    if (mxGetNumberOfElements(a) != 1) {
        fail("bad_argument", "a measured input must be a scalar struct, not a struct array");
    }
    const mxArray *v = mxGetField(a, 0, "value");
    const mxArray *s = mxGetField(a, 0, "std_dev");
    if (v == NULL || s == NULL || mxGetNumberOfFields(a) != 2) {
        fail("bad_argument", "a measured struct has exactly the fields value and std_dev");
    }
    *value = scalar_of(v, "a measured value must be a real scalar");
    *std_dev = scalar_of(s, "a measured std_dev must be a real scalar");
}

static void warn_near_limit(int32_t note)
{
    const int32_t position = note / 256 - 1;
    if (position >= 0) {
        mexWarnMsgIdAndTxt("ricemath:chemprops:near_limit", "%s (input %d)",
                           rm_chemprops_note_text(note), (int)position + 1);
    } else {
        mexWarnMsgIdAndTxt("ricemath:chemprops:near_limit", "%s", rm_chemprops_note_text(note));
    }
}

static mxArray *uncertain_output(const rm_measured_out *out, const double *gradient, int n)
{
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(result, 0, "value", mxCreateDoubleScalar(out->value));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(out->std_dev));
    mxArray *g = mxCreateDoubleMatrix(1, (mwSize)n, mxREAL);
    (void)memcpy(mxGetData(g), gradient, (size_t)n * sizeof *gradient);
    mxSetField(result, 0, "gradient", g);
    const int32_t kind = out->note % 256;
    mxSetField(result, 0, "unavailable",
               mxCreateString(kind == RM_CHEMPROPS_NOTE_UNAVAILABLE ?
                              rm_chemprops_note_text(out->note) : ""));
    return result;
}

static mxArray *uncertain_call(const MexEntry *e, const mxArray *const *args, mxArray **err)
{
    const MexUnc *f = find_unc(e->name);
    if (f == NULL) {
        fail("bad_argument", "this function has no uncertain form");
        return NULL;
    }
    double x[MEX_MAX_PARAMS] = {0.0};
    double u[MEX_MAX_PARAMS] = {0.0};
    double gradient[MEX_MAX_PARAMS] = {0.0};
    for (int k = 0; k < e->nparam; k++) {
        measured_input(args[k], &x[k], &u[k]);
    }
    rm_measured_out out = {0.0, 0.0, 0};
    RmChempropsErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t code = f->f(x, u, NULL, &out, gradient, &detail);
    if (code != RM_CHEMPROPS_OK) {
        return finish(code, &detail, mxCreateDoubleMatrix(0, 0, mxREAL), err);
    }
    if (out.note % 256 == RM_CHEMPROPS_NOTE_NEAR_LIMIT) {
        warn_near_limit(out.note);
    }
    return finish(code, &detail, uncertain_output(&out, gradient, e->nparam), err);
}

static void list_functions(int nlhs, mxArray *plhs[])
{
    const char *special[] = {"is_inchikey", "parse_record", "record_eval"};
    const size_t n = MEX_TABLE_LEN + 3;
    mxArray *names = mxCreateCellMatrix((mwSize)n, 1);
    for (size_t i = 0; i < n; i++) {
        mxSetCell(names, (mwIndex)i, mxCreateString(i < MEX_TABLE_LEN ? MEX_TABLE[i].name : special[i - MEX_TABLE_LEN]));
    }
    plhs[0] = names;
    if (nlhs > 1) {
        mxArray *layout = mxCreateDoubleMatrix((mwSize)n, (mwSize)(MEX_MAX_PARAMS + 1), mxREAL);
        double *p = mxGetPr(layout);
        for (size_t i = 0; i < n; i++) {
            if (i >= MEX_TABLE_LEN) {
                p[i] = i == n - 1 ? 2.0 : 1.0;
                continue;
            }
            p[i] = (double)MEX_TABLE[i].nparam;
            for (size_t k = 0; k < (size_t)MEX_MAX_PARAMS; k++) {
                p[i + (k + 1) * n] = (double)MEX_TABLE[i].lens[k];
            }
        }
        plhs[1] = layout;
    }
}

static mxArray *record_output(const RmChempropsRecord *r)
{
    const char *fields[] = {"present", "form", "count", "tmin", "tmax", "coefficients"};
    mxArray *out = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(out, 0, "present", mxCreateDoubleScalar((double)r->present));
    mxSetField(out, 0, "form", mxCreateDoubleScalar((double)r->form));
    mxSetField(out, 0, "count", integer_detail(r->count));
    mxSetField(out, 0, "tmin", mxCreateDoubleScalar(r->tmin));
    mxSetField(out, 0, "tmax", mxCreateDoubleScalar(r->tmax));
    mxArray *coef = mxCreateDoubleMatrix(1, 8, mxREAL);
    (void)memcpy(mxGetData(coef), r->coefficients, sizeof r->coefficients);
    mxSetField(out, 0, "coefficients", coef);
    return out;
}

static double record_scalar(const mxArray *r, const char *name)
{
    const mxArray *field = mxGetField(r, 0, name);
    if (field == NULL || !mxIsNumeric(field) || mxIsComplex(field) ||
        mxIsSparse(field) || mxGetNumberOfElements(field) != 1) {
        fail("bad_argument", "record fields must be real numeric scalars");
    }
    return mxGetScalar(field);
}

static RmChempropsRecord record_input(const mxArray *arg)
{
    if (!mxIsStruct(arg) || mxGetNumberOfElements(arg) != 1) {
        fail("bad_argument", "record must be a scalar struct");
    }
    RmChempropsRecord r = {0};
    const double present = record_scalar(arg, "present");
    const double form = record_scalar(arg, "form");
    const double count = record_scalar(arg, "count");
    /* Bound conversions before the integer casts; the C API validates the record itself. */
    if (!(present >= 0 && present <= 1 && form >= 0 && form <= 11 &&
          count >= 0 && count <= 8) || present != (double)(int32_t)present ||
        form != (double)(int32_t)form || count != (double)(uint64_t)count) {
        fail("bad_argument", "record codes or count are outside their integer ranges");
    }
    r.present = (int32_t)present;
    r.form = (int32_t)form;
    r.count = (uint64_t)count;
    r.tmin = record_scalar(arg, "tmin");
    r.tmax = record_scalar(arg, "tmax");
    const mxArray *coef = mxGetField(arg, 0, "coefficients");
    if (coef == NULL || (!mxIsDouble(coef) && !mxIsSingle(coef)) ||
        mxIsComplex(coef) || mxIsSparse(coef)) {
        fail("bad_argument", "record coefficients must be a real vector");
    }
    check_vector(coef, 8);
    for (size_t k = 0; k < 8; k++) {
        r.coefficients[k] = element(coef, k);
    }
    return r;
}

static mxArray *eval_record(const mxArray *const *args, mxArray **err)
{
    const RmChempropsRecord r = record_input(args[0]);
    const mxArray *t = args[1];
    if ((!mxIsDouble(t) && !mxIsSingle(t)) || mxIsComplex(t) || mxIsSparse(t) ||
        mxGetNumberOfElements(t) != 1) {
        fail("bad_argument", "record temperature must be a real scalar");
    }
    RmChempropsErrorDetail detail = {0};
    int32_t code = 0;
    mxArray *out = mxCreateNumericMatrix(1, 1, mxIsSingle(t) ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                        mxREAL);
    if (mxIsSingle(t)) {
        float *value = mxGetData(out);
        code = rm_chemprops_record_eval_f32(&r, (float)element(t, 0), value, &detail);
    } else {
        double *value = mxGetData(out);
        code = rm_chemprops_record_eval(&r, element(t, 0), value, &detail);
    }
    return finish(code, &detail, out, err);
}

static mxArray *text_call(const char *name, const mxArray *arg, mxArray **err)
{
    if (!mxIsChar(arg) || (mxGetNumberOfElements(arg) != 0 && mxGetM(arg) != 1)) {
        fail("bad_argument", "text input must be a char row vector");
    }
    char *text = mxArrayToString(arg);
    if (text == NULL) {
        fail("bad_argument", "text input could not be converted to UTF-8");
        return NULL;
    }
    RmChempropsErrorDetail detail = {0};
    int32_t code = 0;
    mxArray *out = NULL;
    if (strcmp(name, "is_inchikey") == 0) {
        int32_t value = 0;
        code = rm_chemprops_is_inchikey(text, strlen(text), &value, &detail);
        out = mxCreateLogicalScalar(value != 0);
    } else {
        RmChempropsRecord r = {0};
        code = rm_chemprops_parse_record(text, strlen(text), &r, &detail);
        out = record_output(&r);
    }
    mxFree(text);
    return finish(code, &detail, out, err);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, (mwSize)sizeof name) != 0) {
        fail("bad_call", "the first argument must be a function name or a command");
    }
    mxArray **err = nlhs > 1 ? &plhs[1] : NULL;
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_chemprops_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(nlhs, plhs);
    } else if (strcmp(name, "record_eval") == 0) {
        if (nrhs != 3) {
            fail("bad_argument_count", "record_eval takes a record and temperature");
        }
        plhs[0] = eval_record(prhs + 1, err);
    } else if (strcmp(name, "parse_record") == 0 || strcmp(name, "is_inchikey") == 0) {
        if (nrhs != 2) {
            fail("bad_argument_count", "text functions take one char input");
        }
        plhs[0] = text_call(name, prhs[1], err);
    } else {
        const MexEntry *e = find_entry(name);
        if (e == NULL) {
            fail("unknown_function", name);
        } else if (nrhs - 1 != e->nparam) {
            fail("bad_argument_count", "the number of input arguments is wrong");
        } else {
            plhs[0] = has_struct(prhs + 1, e->nparam) ? uncertain_call(e, prhs + 1, err) :
                                                          compute(e, prhs + 1, err);
        }
    }
}
