/* MEX gateway over the ricemath htconv C library (one translation unit).
 * Calls: ricemath_htconv_mex('version'), ricemath_htconv_mex('functions'),
 * ricemath_htconv_mex(name, use_single, arg1, arg2, ...).
 * The second form gives a struct with the fields value and out_of_range.
 */
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_htconv_mex_table.h"

#define RM_NAME_MAX 96

static const rm_mex_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < (size_t)RM_MEX_COUNT; i++) {
        if (strcmp(rm_mex_table[i].name, name) == 0) {
            return &rm_mex_table[i];
        }
    }
    return NULL;
}

static void check_code(char kind, double v)
{
    const double top = (kind == 'u') ? 4294967295.0 : 2147483647.0;
    const double low = (kind == 'u') ? 0.0 : -2147483648.0;
    if (!(isfinite(v) && v == floor(v) && v >= low && v <= top)) {
        mexErrMsgIdAndTxt("ricemath:htconv:invalid_input", "an integer code is not valid");
    }
}

/* The common size of the arguments: scalars broadcast, others must match. */
static const mxArray *common_shape(int count, const mxArray *const *args)
{
    const mxArray *shape = NULL;
    for (int i = 0; i < count; i++) {
        if (mxGetNumberOfElements(args[i]) == 1) {
            continue;
        }
        if (shape == NULL) {
            shape = args[i];
            continue;
        }
        const mwSize nd = mxGetNumberOfDimensions(shape);
        const mwSize *d0 = mxGetDimensions(shape);
        const mwSize *d1 = mxGetDimensions(args[i]);
        if (nd != mxGetNumberOfDimensions(args[i]) || memcmp(d0, d1, (size_t)nd * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:htconv:invalid_input",
                              "the sizes of the arguments do not match");
        }
    }
    return shape;
}

static void raise_status(int32_t code, const rm_htconv_error_detail *detail)
{
    char id[RM_NAME_MAX];
    (void)snprintf(id, sizeof id, "ricemath:htconv:%s", rm_htconv_error_kind_name(code));
    mexErrMsgIdAndTxt(id, "%s: %s", detail->field, detail->reason);
}

static void run_call(const rm_mex_entry *entry, bool single, const mxArray *const *args,
                     mxArray **plhs)
{
    const int count = entry->nargs;
    const mxArray *shape = common_shape(count, args);
    const mwSize one[2] = {1, 1};
    const mwSize nd = (shape != NULL) ? mxGetNumberOfDimensions(shape) : 2;
    const mwSize *dims = (shape != NULL) ? mxGetDimensions(shape) : one;
    mxArray *value = mxCreateNumericArray(nd, dims, mxDOUBLE_CLASS, mxREAL);
    mxArray *oor = mxCreateNumericArray(nd, dims, mxDOUBLE_CLASS, mxREAL);
    double *pv = mxGetPr(value);
    double *po = mxGetPr(oor);
    const size_t total = mxGetNumberOfElements(value);
    double in[8];
    for (size_t k = 0; k < total; k++) {
        for (int i = 0; i < count; i++) {
            const double *p = mxGetPr(args[i]);
            in[i] = (mxGetNumberOfElements(args[i]) == 1) ? p[0] : p[k];
            if (entry->kinds[i] != 'd') {
                check_code(entry->kinds[i], in[i]);
            }
        }
        rm_htconv_error_detail detail;
        int32_t flag = 0;
        (void)memset(&detail, 0, sizeof detail);
        const rm_mex_fn fn = single ? entry->f32 : entry->f64;
        const int32_t code = fn(in, &pv[k], &flag, &detail);
        if (code != 0) {
            raise_status(code, &detail);
        }
        po[k] = (double)flag;
    }
    const char *fields[2] = {"value", "out_of_range"};
    plhs[0] = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetFieldByNumber(plhs[0], 0, 0, value);
    mxSetFieldByNumber(plhs[0], 0, 1, oor);
}

static void list_functions(mxArray **plhs)
{
    plhs[0] = mxCreateCellMatrix((mwSize)RM_MEX_COUNT, 1);
    for (size_t i = 0; i < (size_t)RM_MEX_COUNT; i++) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_mex_table[i].name));
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_NAME_MAX];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt("ricemath:htconv:invalid_input", "the first argument is a name");
    }
    if (nlhs > 1) {
        mexErrMsgIdAndTxt("ricemath:htconv:invalid_input", "one output only");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_htconv_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
        return;
    }
    const rm_mex_entry *entry = find_entry(name);
    if (entry == NULL) {
        mexErrMsgIdAndTxt("ricemath:htconv:unknown_error", "unknown function");
        return;
    }
    if (nrhs != entry->nargs + 2) {
        mexErrMsgIdAndTxt("ricemath:htconv:invalid_input", "wrong number of arguments");
    }
    for (int i = 2; i < nrhs; i++) {
        if (!mxIsDouble(prhs[i]) || mxIsComplex(prhs[i])) {
            mexErrMsgIdAndTxt("ricemath:htconv:invalid_input", "inputs are real doubles");
        }
    }
    run_call(entry, mxGetScalar(prhs[1]) != 0.0, &prhs[2], plhs);
}
