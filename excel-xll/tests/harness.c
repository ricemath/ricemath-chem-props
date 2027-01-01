#include "harness.h"
#include "xll_abi.h"
#include "ricemath_chemprops.h"
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnls.h>
#include <stringapiset.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <errhandlingapi.h>
#include <stdio.h>
#include <string.h>
#include <math.h>

#define UDF(name, id, shape, help) {"xll_" #name, "CHEMPROPS." #id, TYPE_##shape, help},
#define UDFU(name, id, n, help) {"xll_" #name "_u", "CHEMPROPS." #id, TYPE_u##n, help},
static const UdfRow rows[] = {
#include "udf_list.h"
#include "udf_u_list.h"
};
#undef UDF
#undef UDFU
static unsigned seen[sizeof rows / sizeof rows[0]], failures, frees;
static int reject_registration;
const UdfRow *harness_rows(size_t *count) { *count = sizeof rows / sizeof rows[0]; return rows; }
void harness_check(int ok) { if (!ok) { ++failures; puts("FAIL: XLL contract"); } }
static int equals(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree && count == 1 && args != NULL) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count >= 1 && args != NULL && result != NULL) { *result = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count != 11 || args == NULL || result == NULL) { return 1; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (!equals(args[1], rows[i].symbol)) { continue; }
        ++seen[i]; harness_check(equals(args[2], rows[i].type)); harness_check(equals(args[3], rows[i].name));
        harness_check(equals(args[6], "ricemath chemprops")); harness_check(equals(args[9], rows[i].help));
        harness_check(args[4]->xltype == xltypeStr && args[5]->val.num == 1.0);
        result->xltype = reject_registration ? xltypeErr : xltypeNum; result->val.num = (double)(i + 1); return xlretSuccess;
    }
    harness_check(0); return 1;
}
void harness_symbol(HMODULE module, const char *name, void *output) {
    FARPROC p = GetProcAddress(module, name); harness_check(p != NULL); memcpy(output, (const void *)&p, sizeof p);
}
uint64_t harness_bits(double value) { uint64_t raw; memcpy(&raw, &value, sizeof raw); return raw; }
static void numeric(HMODULE module, const char *name, int32_t (*core)(double, double *, RmChempropsErrorDetail *)) {
    typedef XLOPER12 * (WINAPI *Udf)(double);
    Udf udf; harness_symbol(module, name, (void *)&udf);
    if (udf == NULL) { return; }
    const double inputs[] = {2.0, NAN, INFINITY, -INFINITY, 0.0, -1.0, 0.5, 1.0};
    for (size_t i = 0; i < sizeof inputs / sizeof inputs[0]; ++i) {
        double expected = 0; int32_t kind = rm_chemprops_error_kind(core(inputs[i], &expected, NULL));
        const XLOPER12 *value = udf(inputs[i]);
        harness_check(value != NULL);
        if (value == NULL) { continue; }
        if (kind == RM_CHEMPROPS_OK) { harness_check(value->xltype == xltypeNum && harness_bits(value->val.num) == harness_bits(expected)); }
        else { harness_check(value->xltype == xltypeErr && value->val.err == xlerrNum); }
    }
}
static void text_udf(HMODULE module) {
    typedef XLOPER12 * (WINAPI *Udf)(XLOPER12 *);
    Udf udf; harness_symbol(module, "xll_is_inchikey", (void *)&udf);
    if (udf == NULL) { return; }
    const char *key = "AAAAAAAAAAAAAA-BBBBBBBBBB-C";
    XCHAR wide[28] = {27};
    for (size_t i = 0; i < 27; ++i) { wide[i + 1] = (XCHAR)(unsigned char)key[i]; }
    XLOPER12 input = {.val.str = wide, .xltype = xltypeStr};
    int32_t expected = 0; harness_check(rm_chemprops_is_inchikey(key, strlen(key), &expected, NULL) == 0);
    const XLOPER12 *value = udf(&input); harness_check(value != NULL && value->xltype == xltypeNum && value->val.num == (double)expected);
    XCHAR bad[] = {1, 0xd800}; input.val.str = bad; value = udf(&input); harness_check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
    XCHAR lower[] = {1, 'a'}; input.val.str = lower; value = udf(&input); harness_check(value != NULL && value->xltype == xltypeNum && value->val.num == 0);
    input.xltype = xltypeNum; value = udf(&input); harness_check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrValue);
}
static void version_udf(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Udf)(void); Udf udf; harness_symbol(module, "xll_version", (void *)&udf);
    if (udf == NULL) { return; }
    const char *expected = rm_chemprops_version(); const XLOPER12 *value = udf();
    harness_check(value != NULL && value->xltype == xltypeStr && equals(value, expected));
}
static void array_edges(HMODULE module) {
    typedef XLOPER12 *(WINAPI *Pair)(const XLOPER12 *, const XLOPER12 *); typedef XLOPER12 *(WINAPI *Array)(const XLOPER12 *, double);
    Pair group; Array dippr; harness_symbol(module, "xll_group_sum", (void *)&group); harness_symbol(module, "xll_dippr_100", (void *)&dippr); if (group == NULL || dippr == NULL) { return; }
    XLOPER12 counts[4] = {{.val.num = 1, .xltype = xltypeNum}, {.val.w = 2, .xltype = xltypeInt}, {.val.num = 3, .xltype = xltypeNum}, {.val.num = 4, .xltype = xltypeNum}};
    XLOPER12 values[4] = {{.val.num = 4, .xltype = xltypeNum}, {.val.num = 3, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 left = {.val.array = {counts, 2, 2}, .xltype = xltypeMulti}; XLOPER12 right = {.val.array = {values, 2, 2}, .xltype = xltypeMulti};
    const XLOPER12 *got = group(&left, &right); double expected = 0; const double a[] = {1, 2, 3, 4}; const double b[] = {4, 3, 2, 1}; harness_check(rm_chemprops_group_sum(a, 4, b, 4, &expected, NULL) == 0); harness_check(got->xltype == xltypeNum && harness_bits(got->val.num) == harness_bits(expected));
    got = dippr(&left, 300); harness_check(got->xltype == xltypeErr && got->val.err == xlerrNum);
    XLOPER12 error = {.val.err = xlerrValue, .xltype = xltypeErr}; left.val.array.lparray = &error; left.val.array.rows = 1; left.val.array.columns = 1; got = group(&left, &right); harness_check(got->xltype == xltypeErr && got->val.err == xlerrValue);
}
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { printf("LoadLibraryW failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Auto)(void);
    typedef XLOPER12 * (WINAPI *Info)(XLOPER12 *);
    Auto open; Auto close; harness_symbol(module, "xlAutoOpen", (void *)&open); harness_symbol(module, "xlAutoClose", (void *)&close);
    Info info; harness_symbol(module, "xlAddInManagerInfo12", (void *)&info);
    if (open != NULL) { harness_check(open() == 1); }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { harness_check(seen[i] == 1); }
    harness_check(frees == 1); array_edges(module); coverage(); replay(module, argv[2]);
    numeric(module, "xll_cg_tc", rm_chemprops_cg_tc); numeric(module, "xll_cg_pc", rm_chemprops_cg_pc); numeric(module, "xll_cg_vc", rm_chemprops_cg_vc);
    text_udf(module);
    version_udf(module);
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    if (info != NULL) { harness_check(equals(info(&action), "ricemath chemprops")); action.val.num = 0; harness_check(info(&action)->xltype == xltypeErr); }
    unsigned before = frees; reject_registration = 1; if (open != NULL) { harness_check(open() == 0); } harness_check(frees == before + 1);
    if (close != NULL) { harness_check(close() == 1); }
    docs_check(module);
    uncertain_check(module);
    harness_check(FreeLibrary(module) != 0); printf("XLL: %u registrations, 60 UDFs, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
