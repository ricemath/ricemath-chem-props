#include "xll_abi.h"
#include "ricemath_chemprops.h"
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnls.h>
#include <stringapiset.h>
#include <libloaderapi.h>
#include <string.h>

static XllCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_chemprops_error_kind(code);
    result = (XLOPER12){.val.num = value, .xltype = xltypeNum};
    if (kind != RM_CHEMPROPS_OK) {
        result.xltype = xltypeErr;
        result.val.err = kind == RM_CHEMPROPS_INVALID_INPUT || kind == RM_CHEMPROPS_NO_VALUE ? xlerrNum : xlerrValue;
    }
    return &result;
}
typedef int32_t (*Scalar)(double, double *, RmChempropsErrorDetail *);
static XLOPER12 *scalar(Scalar core, double input) {
    double value = 0; int32_t code = core(input, &value, NULL); return finish(code, value);
}
typedef int32_t (*Text)(const char *, size_t, int32_t *, RmChempropsErrorDetail *);
static XLOPER12 *text(Text core, const XLOPER12 *input) {
    static _Thread_local char utf8[32767 * 3];
    if (input == NULL || (input->xltype & ~(xlbitXLFree | xlbitDLLFree)) != xltypeStr || input->val.str == NULL) { return finish(RM_CHEMPROPS_UNKNOWN_ERROR, 0); }
    int length = input->val.str[0];
    if (length > 32767) { return finish(RM_CHEMPROPS_INVALID_INPUT, 0); }
    int bytes = length == 0 ? 0 : WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, input->val.str + 1, length, utf8, (int)sizeof utf8, NULL, NULL);
    if (length != 0 && bytes == 0) { return finish(RM_CHEMPROPS_INVALID_INPUT, 0); }
    int32_t value = 0; int32_t code = core(utf8, (size_t)bytes, &value, NULL); return finish(code, (double)value);
}
#define ARG_scalar double
#define ARG_text const XLOPER12 *
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(ARG_##shape input); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(ARG_##shape input) { return shape(rm_chemprops_##name, input); }
#include "udf_list.h"
#undef UDF
#define TYPE_scalar "QB$"
#define TYPE_text "QQ$"
#define NAME_scalar "sum"
#define NAME_text "key"
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "CHEMPROPS." #id, NAME_##shape, help},
static const struct { const char *symbol, *type, *name, *argument, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static XLOPER12 string(const char *ascii, XCHAR *buffer, size_t capacity) {
    size_t length = strlen(ascii);
    if (length >= capacity) { return (XLOPER12){.val.err = xlerrValue, .xltype = xltypeErr}; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)ascii[i]; }
    return (XLOPER12){.val.str = buffer, .xltype = xltypeStr};
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof address == sizeof callback, "Windows procedure pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        const char *strings[] = {rows[i].symbol, rows[i].type, rows[i].name, rows[i].argument, "ricemath chemprops", "", "", rows[i].help, "Caller input; see function help for units."};
        XCHAR buffers[9][256]; XLOPER12 values[9]; XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum}; XLOPER12 registered = {0};
        for (size_t j = 0; j < 9; ++j) { values[j] = string(strings[j], buffers[j], 256); }
        XLOPER12 *args[] = {&module, &values[0], &values[1], &values[2], &values[3], &macro, &values[4], &values[5], &values[6], &values[7], &values[8]};
        if (callback(xlfRegister, 11, args, &registered) != xlretSuccess || registered.xltype != xltypeNum) { ok = 0; break; }
    }
    XLOPER12 *release[] = {&module};
    if (callback(xlFree, 1, release, NULL) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[64];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return finish(RM_CHEMPROPS_UNKNOWN_ERROR, 0); }
    result = string("ricemath chemprops", name, 64); return &result;
}
