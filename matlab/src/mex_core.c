/* MEX gateway over the C library of ricemath-chem-props. One translation unit.
 *
 * ricemath_chemprops_mex('version')            crate version, char
 * ricemath_chemprops_mex('functions')          [names, layout] of the bound functions
 * ricemath_chemprops_mex(name, in1, in2, ...)  real arrays in; one result array out
 *
 * Scalar inputs broadcast; the result keeps the shape of the non-scalar input. A coefficient
 * array has a fixed length (layout column 2 on). A single input calls the _f32 export.
 * A C status throws ricemath:chemprops:<kind name> with the error detail text.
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

/* Checks the inputs; returns the input that sets the result shape, or null for all scalars. */
static const mxArray *shape_of(const MexEntry *e, const mxArray *const *args, size_t *count,
                               int *single)
{
    const mxArray *ref = NULL;
    *count = 1;
    for (int k = 0; k < e->nparam; k++) {
        if ((!mxIsDouble(args[k]) && !mxIsSingle(args[k])) || mxIsComplex(args[k])) {
            fail("bad_argument", "every input must be a real double or single array");
        }
        *single = *single || mxIsSingle(args[k]);
        const size_t n = mxGetNumberOfElements(args[k]);
        if (e->lens[k] > 0) {
            if (n != (size_t)e->lens[k]) {
                fail("bad_argument", "a coefficient array has the wrong length");
            }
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

static void flat_args(const MexEntry *e, const mxArray *const *args, size_t i, double *flat)
{
    size_t pos = 0;
    for (int k = 0; k < e->nparam; k++) {
        if (e->lens[k] > 0) {
            for (size_t j = 0; j < (size_t)e->lens[k]; j++) {
                flat[pos++] = element(args[k], j);
            }
        } else {
            flat[pos++] = element(args[k], mxGetNumberOfElements(args[k]) == 1 ? 0 : i);
        }
    }
}

static int32_t call_one(const MexEntry *e, const double *flat, int single, double *value,
                        RmChempropsErrorDetail *detail)
{
    if (!single) {
        return e->f64(flat, value, detail);
    }
    float in[MEX_MAX_FLAT] = {0.0F};
    float result = 0.0F;
    for (size_t k = 0; k < (size_t)MEX_MAX_FLAT; k++) {
        in[k] = (float)flat[k];
    }
    const int32_t code = e->f32(in, &result, detail);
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

static mxArray *compute(const MexEntry *e, const mxArray *const *args)
{
    size_t count = 0;
    int single = 0;
    const mxArray *ref = shape_of(e, args, &count, &single);
    const mwSize scalar_dims[2] = {1, 1};
    mxArray *result = mxCreateNumericArray(ref != NULL ? mxGetNumberOfDimensions(ref) : 2,
                                           ref != NULL ? mxGetDimensions(ref) : scalar_dims,
                                           single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    void *data = mxGetData(result);
    RmChempropsErrorDetail detail;
    (void)memset(&detail, 0, sizeof detail);
    for (size_t i = 0; i < count; i++) {
        double flat[MEX_MAX_FLAT] = {0.0};
        double value = 0.0;
        flat_args(e, args, i, flat);
        const int32_t code = call_one(e, flat, single, &value, &detail);
        if (code != RM_CHEMPROPS_OK) {
            char text[sizeof detail.field + sizeof detail.reason + 4];
            (void)snprintf(text, sizeof text, "%s: %s", detail.field, detail.reason);
            fail(rm_chemprops_error_kind_name(code), text);
        }
        store(data, single, i, value);
    }
    return result;
}

static void list_functions(int nlhs, mxArray *plhs[])
{
    const size_t n = MEX_TABLE_LEN;
    mxArray *names = mxCreateCellMatrix((mwSize)n, 1);
    for (size_t i = 0; i < n; i++) {
        mxSetCell(names, (mwIndex)i, mxCreateString(MEX_TABLE[i].name));
    }
    plhs[0] = names;
    if (nlhs > 1) {
        mxArray *layout = mxCreateDoubleMatrix((mwSize)n, (mwSize)(MEX_MAX_PARAMS + 1), mxREAL);
        double *p = mxGetPr(layout);
        for (size_t i = 0; i < n; i++) {
            p[i] = (double)MEX_TABLE[i].nparam;
            for (size_t k = 0; k < (size_t)MEX_MAX_PARAMS; k++) {
                p[i + (k + 1) * n] = (double)MEX_TABLE[i].lens[k];
            }
        }
        plhs[1] = layout;
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, (mwSize)sizeof name) != 0) {
        fail("bad_call", "the first argument must be a function name or a command");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_chemprops_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(nlhs, plhs);
    } else {
        const MexEntry *e = find_entry(name);
        if (e == NULL) {
            fail("unknown_function", name);
        } else if (nrhs - 1 != e->nparam) {
            fail("bad_argument_count", "the number of input arguments is wrong");
        } else {
            plhs[0] = compute(e, prhs + 1);
        }
    }
}
