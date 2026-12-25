/* _U functions: value and std_dev against the reference table, plain bits, errors and the note cell. */
#include "harness.h"
#include "xll_abi.h"
#include "ricemath_chemprops.h"
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>

typedef XLOPER12 *(WINAPI *U1)(double, double);
typedef XLOPER12 *(WINAPI *U2)(double, double, double, double);
typedef XLOPER12 *(WINAPI *U3)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U4)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U5)(double, double, double, double, double, double, double, double, double, double);

static XLOPER12 *call_u(FARPROC address, size_t n, const double *x, const double *s) {
    U1 f1; U2 f2; U3 f3; U4 f4; U5 f5;
    switch (n) {
    case 1: memcpy((void *)&f1, (const void *)&address, sizeof f1); return f1(x[0], s[0]);
    case 2: memcpy((void *)&f2, (const void *)&address, sizeof f2); return f2(x[0], x[1], s[0], s[1]);
    case 3: memcpy((void *)&f3, (const void *)&address, sizeof f3); return f3(x[0], x[1], x[2], s[0], s[1], s[2]);
    case 4: memcpy((void *)&f4, (const void *)&address, sizeof f4); return f4(x[0], x[1], x[2], x[3], s[0], s[1], s[2], s[3]);
    case 5: memcpy((void *)&f5, (const void *)&address, sizeof f5); return f5(x[0], x[1], x[2], x[3], x[4], s[0], s[1], s[2], s[3], s[4]);
    default: return NULL;
    }
}
static int wide_equals(const XLOPER12 *cell, const char *text) {
    size_t length = strlen(text);
    if (cell->xltype != xltypeStr || cell->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (cell->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void reference_rows(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); harness_check(file != NULL);
    if (file == NULL) { return; }
    char line[4096]; unsigned checked = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *name = strtok(line, "\t");
        size_t length = name == NULL ? 0 : strlen(name);
        if (length < 3 || name[0] == '#' || strcmp(name + length - 2, "_u") != 0) { continue; }
        char symbol[160]; (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
        FARPROC address = GetProcAddress(module, symbol);
        if (address == NULL) { continue; }
        char *count = strtok(NULL, "\t"); size_t n = count == NULL ? 0 : (size_t)strtoul(count, NULL, 10);
        double x[5] = {0}, s[5] = {0}, g[5] = {0}, value = 0; int complete = n >= 1 && n <= 5;
        for (size_t i = 0; complete && i < n; ++i) { char *t = strtok(NULL, "\t"); complete = t != NULL; if (complete) { x[i] = strtod(t, NULL); s[i] = fabs(x[i]) * 1e-4; } }
        char *t = complete ? strtok(NULL, "\t") : NULL; complete = t != NULL; if (complete) { value = strtod(t, NULL); }
        for (size_t i = 0; complete && i < n; ++i) { t = strtok(NULL, "\t"); complete = t != NULL; if (complete) { g[i] = strtod(t, NULL); } }
        if (!complete) { continue; }
        double variance = 0; for (size_t i = 0; i < n; ++i) { variance += (g[i] * s[i]) * (g[i] * s[i]); }
        double want = sqrt(variance);
        const XLOPER12 *row = call_u(address, n, x, s);
        harness_check(row != NULL && row->xltype == xltypeMulti && row->val.array.rows == 1 && row->val.array.columns == 3);
        if (row == NULL || row->xltype != xltypeMulti) { continue; }
        const XLOPER12 *cells = row->val.array.lparray;
        harness_check(cells[0].xltype == xltypeNum && fabs(cells[0].val.num - value) <= 1e-12 * fabs(value));
        harness_check(cells[1].xltype == xltypeNum && fabs(cells[1].val.num - want) <= 1e-9 * want);
        ++checked;
    }
    harness_check(fclose(file) == 0); harness_check(checked >= 60);
}
void uncertain_check(HMODULE module) {
    reference_rows(module, "tests/data/uncertain_reference.tsv");
    FARPROC address = GetProcAddress(module, "xll_cg_tc_u"); harness_check(address != NULL);
    if (address == NULL) { return; }
    double plain = 0; harness_check(rm_chemprops_cg_tc(2.0, &plain, NULL) == 0);
    double x[1] = {2.0}, zero[1] = {0.0}, wide[1] = {0.9}, negative[1] = {-1.0}, nan[1] = {NAN};
    const XLOPER12 *row = call_u(address, 1, x, zero);
    harness_check(row != NULL && row->xltype == xltypeMulti);
    if (row != NULL && row->xltype == xltypeMulti) {
        const XLOPER12 *cells = row->val.array.lparray;
        harness_check(harness_bits(cells[0].val.num) == harness_bits(plain) && cells[1].val.num == 0.0 && wide_equals(&cells[2], ""));
    }
    row = call_u(address, 1, x, wide);
    harness_check(row != NULL && row->xltype == xltypeMulti);
    if (row != NULL && row->xltype == xltypeMulti) { harness_check(wide_equals(&row->val.array.lparray[2], "near_limit: input sum")); }
    row = call_u(address, 1, x, negative); harness_check(row != NULL && row->xltype == xltypeErr && row->val.err == xlerrNum);
    row = call_u(address, 1, x, nan); harness_check(row != NULL && row->xltype == xltypeErr && row->val.err == xlerrNum);
    double outside[1] = {-1.0}; row = call_u(address, 1, outside, zero); harness_check(row != NULL && row->xltype == xltypeErr && row->val.err == xlerrNum);
}
