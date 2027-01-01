#include "xll_abi.h"
#include "ricemath_chemprops.h"
#include "ricemath_chemprops_uncertain.h"
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnls.h>
#include <stringapiset.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <math.h>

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
typedef struct { double *data; size_t count; } Vector;
static int32_t copy_vector(const XLOPER12 *input, Vector *out, size_t required) {
    if ((input->xltype & ~(xlbitXLFree | xlbitDLLFree)) != xltypeMulti) { return RM_CHEMPROPS_UNKNOWN_ERROR; }
    if (input->val.array.rows < 0 || input->val.array.columns < 0) { return RM_CHEMPROPS_INVALID_INPUT; }
    size_t n = (size_t)input->val.array.rows * (size_t)input->val.array.columns;
    if ((required != 0 && n != required) || n > SIZE_MAX / sizeof(double)) { return RM_CHEMPROPS_INVALID_INPUT; }
    if (n != 0 && input->val.array.lparray == NULL) { return RM_CHEMPROPS_UNKNOWN_ERROR; }
    out->data = calloc(n == 0 ? 1 : n, sizeof(double)); out->count = n;
    if (out->data == NULL) { return RM_CHEMPROPS_UNKNOWN_ERROR; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &input->val.array.lparray[i];
        if (cell->xltype == xltypeNum) { out->data[i] = cell->val.num; }
        else if (cell->xltype == xltypeInt) { out->data[i] = (double)cell->val.w; }
        else { return RM_CHEMPROPS_UNKNOWN_ERROR; }
    }
    return RM_CHEMPROPS_OK;
}
static int32_t vector(const XLOPER12 *input, Vector *out, size_t required) {
    if (input == NULL || callback == NULL) { return RM_CHEMPROPS_UNKNOWN_ERROR; }
    XLOPER12 source = *input; XLOPER12 coerced = {0}; XLOPER12 target = {.val.w = (int32_t)xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {&source, &target};
    if (callback(xlCoerce, 2, args, &coerced) != xlretSuccess) { return RM_CHEMPROPS_UNKNOWN_ERROR; }
    int32_t code = copy_vector(&coerced, out, required);
    XLOPER12 *release[] = {&coerced}; (void)callback(xlFree, 1, release, NULL); return code;
}
#define ARG_bbbb double a0, double a1, double a2, double a3
#define PASS_bbbb a0, a1, a2, a3
typedef int32_t (*Core_bbbb)(double, double, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *bbbb(Core_bbbb core, ARG_bbbb) { double value = 0; int32_t code = core(a0, a1, a2, a3, &value, NULL); return finish(code, value); }
#define ARG_bbbbb double a0, double a1, double a2, double a3, double a4
#define PASS_bbbbb a0, a1, a2, a3, a4
typedef int32_t (*Core_bbbbb)(double, double, double, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *bbbbb(Core_bbbbb core, ARG_bbbbb) { double value = 0; int32_t code = core(a0, a1, a2, a3, a4, &value, NULL); return finish(code, value); }
#define ARG_qb5 const XLOPER12 *a0, double a1
#define PASS_qb5 a0, a1
typedef int32_t (*Core_qb5)(const double *, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qb5(Core_qb5 core, ARG_qb5) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a0, &v, 5); if (code == 0) { code = core(v.data, a1, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qb4 const XLOPER12 *a0, double a1
#define PASS_qb4 a0, a1
typedef int32_t (*Core_qb4)(const double *, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qb4(Core_qb4 core, ARG_qb4) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a0, &v, 4); if (code == 0) { code = core(v.data, a1, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qbb5 const XLOPER12 *a0, double a1, double a2
#define PASS_qbb5 a0, a1, a2
typedef int32_t (*Core_qbb5)(const double *, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qbb5(Core_qbb5 core, ARG_qbb5) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a0, &v, 5); if (code == 0) { code = core(v.data, a1, a2, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_bb double a0, double a1
#define PASS_bb a0, a1
typedef int32_t (*Core_bb)(double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *bb(Core_bb core, ARG_bb) { double value = 0; int32_t code = core(a0, a1, &value, NULL); return finish(code, value); }
#define ARG_bqb2 double a0, const XLOPER12 *a1, double a2
#define PASS_bqb2 a0, a1, a2
typedef int32_t (*Core_bqb2)(double, const double *, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *bqb2(Core_bqb2 core, ARG_bqb2) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a1, &v, 2); if (code == 0) { code = core(a0, v.data, a2, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qb7 const XLOPER12 *a0, double a1
#define PASS_qb7 a0, a1
typedef int32_t (*Core_qb7)(const double *, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qb7(Core_qb7 core, ARG_qb7) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a0, &v, 7); if (code == 0) { code = core(v.data, a1, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qb9 const XLOPER12 *a0, double a1
#define PASS_qb9 a0, a1
typedef int32_t (*Core_qb9)(const double *, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qb9(Core_qb9 core, ARG_qb9) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a0, &v, 9); if (code == 0) { code = core(v.data, a1, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qb8 const XLOPER12 *a0, double a1
#define PASS_qb8 a0, a1
typedef int32_t (*Core_qb8)(const double *, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qb8(Core_qb8 core, ARG_qb8) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a0, &v, 8); if (code == 0) { code = core(v.data, a1, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_bbb double a0, double a1, double a2
#define PASS_bbb a0, a1, a2
typedef int32_t (*Core_bbb)(double, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *bbb(Core_bbb core, ARG_bbb) { double value = 0; int32_t code = core(a0, a1, a2, &value, NULL); return finish(code, value); }
#define ARG_qbbb4 const XLOPER12 *a0, double a1, double a2, double a3
#define PASS_qbbb4 a0, a1, a2, a3
typedef int32_t (*Core_qbbb4)(const double *, double, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qbbb4(Core_qbbb4 core, ARG_qbbb4) { double value = 0; int32_t code = 0; Vector v = {0}; code = vector(a0, &v, 4); if (code == 0) { code = core(v.data, a1, a2, a3, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qbbb5 const XLOPER12 *a0, double a1, double a2, double a3
#define PASS_qbbb5 a0, a1, a2, a3
typedef int32_t (*Core_qbbb5)(const double *, double, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qbbb5(Core_qbbb5 core, ARG_qbbb5) { double value = 0; Vector v = {0}; int32_t code = vector(a0, &v, 5); if (code == 0) { code = core(v.data, a1, a2, a3, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qbbbb5 const XLOPER12 *a0, double a1, double a2, double a3, double a4
#define PASS_qbbbb5 a0, a1, a2, a3, a4
typedef int32_t (*Core_qbbbb5)(const double *, double, double, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qbbbb5(Core_qbbbb5 core, ARG_qbbbb5) { double value = 0; Vector v = {0}; int32_t code = vector(a0, &v, 5); if (code == 0) { code = core(v.data, a1, a2, a3, a4, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_qbbbbb4 const XLOPER12 *a0, double a1, double a2, double a3, double a4, double a5
#define PASS_qbbbbb4 a0, a1, a2, a3, a4, a5
typedef int32_t (*Core_qbbbbb4)(const double *, double, double, double, double, double, double *, RmChempropsErrorDetail *);
static XLOPER12 *qbbbbb4(Core_qbbbbb4 core, ARG_qbbbbb4) { double value = 0; Vector v = {0}; int32_t code = vector(a0, &v, 4); if (code == 0) { code = core(v.data, a1, a2, a3, a4, a5, &value, NULL); } free(v.data); return finish(code, value); }
#define ARG_version void
#define PASS_version 0
typedef const char *(*Version)(void);
static XLOPER12 *version(Version core, int unused) {
    static _Thread_local XCHAR buffer[64]; static _Thread_local XLOPER12 cell; (void)unused;
    const char *value = core(); size_t length = value == NULL ? 0 : strlen(value);
    if (value == NULL || length >= sizeof buffer / sizeof buffer[0]) { return finish(RM_CHEMPROPS_UNKNOWN_ERROR, 0); }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)value[i]; }
    cell = (XLOPER12){.val.str = buffer, .xltype = xltypeStr}; return &cell;
}
#define ARG_scalar double input
#define PASS_scalar input
#define ARG_text const XLOPER12 *input
#define PASS_text input
static XLOPER12 *group(int32_t (*core)(const double *, size_t, const double *, size_t, double *, RmChempropsErrorDetail *), const XLOPER12 *counts, const XLOPER12 *values) {
    Vector a = {0}; Vector b = {0}; double value = 0; int32_t code = vector(counts, &a, 0);
    if (code == 0) { code = vector(values, &b, 0); } if (code == 0) { code = core(a.data, a.count, b.data, b.count, &value, NULL); }
    free(a.data); free(b.data); return finish(code, value);
}
static XLOPER12 *parse(int32_t (*core)(const char *, size_t, RmChempropsRecord *, RmChempropsErrorDetail *), const XLOPER12 *input) {
    static _Thread_local XLOPER12 cells[13]; static _Thread_local char utf8[32767 * 3];
    if (input == NULL || input->xltype != xltypeStr || input->val.str == NULL) { return finish(RM_CHEMPROPS_UNKNOWN_ERROR, 0); }
    int length = input->val.str[0]; if (length > 32767) { return finish(RM_CHEMPROPS_INVALID_INPUT, 0); }
    int bytes = length == 0 ? 0 : WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, input->val.str + 1, length, utf8, (int)sizeof utf8, NULL, NULL);
    if (length != 0 && bytes == 0) { return finish(RM_CHEMPROPS_INVALID_INPUT, 0); }
    RmChempropsRecord r = {0}; int32_t code = core(utf8, (size_t)bytes, &r, NULL); if (code != 0) { return finish(code, 0); }
    double numbers[13] = {(double)r.present, (double)r.form, (double)r.count, r.tmin, r.tmax}; memcpy(numbers + 5, r.coefficients, sizeof r.coefficients);
    for (size_t i = 0; i < 13; ++i) { cells[i] = (XLOPER12){.val.num = numbers[i], .xltype = xltypeNum}; }
    result = (XLOPER12){.val.array = {cells, 1, 13}, .xltype = xltypeMulti}; return &result;
}
static XLOPER12 *record(int32_t (*core)(const RmChempropsRecord *, double, double *, RmChempropsErrorDetail *), const XLOPER12 *input, double t) {
    Vector v = {0}; double value = 0; int32_t code = vector(input, &v, 13);
    if (code == 0 && (v.data[0] != 1 || !(v.data[1] >= 0 && v.data[1] <= 11) || trunc(v.data[1]) != v.data[1] || !(v.data[2] >= 0 && v.data[2] <= 8) || trunc(v.data[2]) != v.data[2])) { code = RM_CHEMPROPS_INVALID_INPUT; }
    if (code == 0) { RmChempropsRecord r = {.present = 1, .form = (int32_t)v.data[1], .count = (uint64_t)v.data[2], .tmin = v.data[3], .tmax = v.data[4]}; memcpy(r.coefficients, v.data + 5, sizeof r.coefficients); code = core(&r, t, &value, NULL); }
    free(v.data); return finish(code, value);
}
#define ARG_group const XLOPER12 *a, const XLOPER12 *b
#define PASS_group a, b
#define ARG_parse const XLOPER12 *input
#define PASS_parse input
#define ARG_record const XLOPER12 *input, double t
#define PASS_record input, t
/* _U functions: the inputs, then one standard deviation for each input; the result is a row of value, std_dev, note. */
static void ascii_cell(XLOPER12 *cell, XCHAR *buffer, size_t capacity, const char *text) {
    size_t length = strlen(text); if (length >= capacity) { length = capacity - 1; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)text[i]; }
    *cell = (XLOPER12){.val.str = buffer, .xltype = xltypeStr};
}
static void input_name(const char *names, int32_t position, char *out, size_t capacity) {
    const char *start = names; int32_t index = 0;
    while (index < position && *start != '\0' && *start != ';') { if (*start == ',') { ++index; } ++start; }
    size_t length = strcspn(start, ",;"); if (length >= capacity) { length = capacity - 1; }
    memcpy(out, start, length); out[length] = '\0';
}
static XLOPER12 *measured_row(int32_t code, const rm_measured_out *out, const char *names) {
    static _Thread_local XLOPER12 cells[3]; static _Thread_local XCHAR note[200];
    if (rm_chemprops_error_kind(code) != RM_CHEMPROPS_OK) { return finish(code, 0); }
    cells[0] = (XLOPER12){.val.num = out->value, .xltype = xltypeNum}; cells[1] = (XLOPER12){.val.num = out->std_dev, .xltype = xltypeNum};
    ascii_cell(&cells[2], note, 200, "");
    if (out->note != 0) {
        char message[160]; char name[48]; int32_t kind = out->note & 255; int32_t position = (out->note >> 8) - 1;
        input_name(names, position, name, sizeof name);
        (void)snprintf(message, sizeof message, "%s: input %s", rm_chemprops_note_text(kind), name);
        ascii_cell(&cells[2], note, 200, message);
        if (kind == RM_CHEMPROPS_NOTE_UNAVAILABLE) { cells[0] = (XLOPER12){.val.err = xlerrNA, .xltype = xltypeErr}; cells[1] = cells[0]; }
    }
    result = (XLOPER12){.val.array = {cells, 1, 3}, .xltype = xltypeMulti}; return &result;
}
typedef int32_t (*CoreU1)(rm_measured, rm_measured_out *, RmChempropsErrorDetail *);
typedef int32_t (*CoreU2)(rm_measured, rm_measured, rm_measured_out *, RmChempropsErrorDetail *);
typedef int32_t (*CoreU3)(rm_measured, rm_measured, rm_measured, rm_measured_out *, RmChempropsErrorDetail *);
typedef int32_t (*CoreU4)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, RmChempropsErrorDetail *);
typedef int32_t (*CoreU5)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, RmChempropsErrorDetail *);
typedef int32_t (*CoreUr)(const RmChempropsRecord *, rm_measured, rm_measured_out *, RmChempropsErrorDetail *);
#define ARGU_1 double x0, double s0
#define ARGU_2 double x0, double x1, double s0, double s1
#define ARGU_3 double x0, double x1, double x2, double s0, double s1, double s2
#define ARGU_4 double x0, double x1, double x2, double x3, double s0, double s1, double s2, double s3
#define ARGU_5 double x0, double x1, double x2, double x3, double x4, double s0, double s1, double s2, double s3, double s4
#define ARGU_r const XLOPER12 *record, double x0, double s0
#define CALLU_1(core) core((rm_measured){x0, s0}, &o, NULL)
#define CALLU_2(core) core((rm_measured){x0, s0}, (rm_measured){x1, s1}, &o, NULL)
#define CALLU_3(core) core((rm_measured){x0, s0}, (rm_measured){x1, s1}, (rm_measured){x2, s2}, &o, NULL)
#define CALLU_4(core) core((rm_measured){x0, s0}, (rm_measured){x1, s1}, (rm_measured){x2, s2}, (rm_measured){x3, s3}, &o, NULL)
#define CALLU_5(core) core((rm_measured){x0, s0}, (rm_measured){x1, s1}, (rm_measured){x2, s2}, (rm_measured){x3, s3}, (rm_measured){x4, s4}, &o, NULL)
#define UDFU_BODY(n) static XLOPER12 *measured_##n(CoreU##n core, const char *names, ARGU_##n) { rm_measured_out o = {0}; int32_t code = CALLU_##n(core); return measured_row(code, &o, names); }
UDFU_BODY(1) UDFU_BODY(2) UDFU_BODY(3) UDFU_BODY(4) UDFU_BODY(5)
static XLOPER12 *measured_r(CoreUr core, const char *names, ARGU_r) {
    Vector v = {0}; rm_measured_out o = {0}; int32_t code = vector(record, &v, 13);
    if (code == 0 && (v.data[0] != 1 || !(v.data[1] >= 0 && v.data[1] <= 11) || trunc(v.data[1]) != v.data[1] || !(v.data[2] >= 0 && v.data[2] <= 8) || trunc(v.data[2]) != v.data[2])) { code = RM_CHEMPROPS_INVALID_INPUT; }
    if (code == 0) { RmChempropsRecord r = {.present = 1, .form = (int32_t)v.data[1], .count = (uint64_t)v.data[2], .tmin = v.data[3], .tmax = v.data[4]}; memcpy(r.coefficients, v.data + 5, sizeof r.coefficients); code = core(&r, (rm_measured){x0, s0}, &o, NULL); }
    free(v.data); return measured_row(code, &o, names);
}
#define UDFU(name, id, n, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(ARGU_##n); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(ARGU_##n) { return PASSU_##n(measured_##n, rm_chemprops_##name##_u, help); }
#define PASSU_1(f, core, help) f(core, help, x0, s0)
#define PASSU_2(f, core, help) f(core, help, x0, x1, s0, s1)
#define PASSU_3(f, core, help) f(core, help, x0, x1, x2, s0, s1, s2)
#define PASSU_4(f, core, help) f(core, help, x0, x1, x2, x3, s0, s1, s2, s3)
#define PASSU_5(f, core, help) f(core, help, x0, x1, x2, x3, x4, s0, s1, s2, s3, s4)
#define PASSU_r(f, core, help) f(core, help, record, x0, s0)
#include "udf_u_list.h"
#undef UDFU
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(ARG_##shape); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(ARG_##shape) { return shape(rm_chemprops_##name, PASS_##shape); }
#include "udf_list.h"
#undef UDF
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "CHEMPROPS." #id, help, help},
#define UDFU(name, id, n, help) {"xll_" #name "_u", TYPE_u##n, "CHEMPROPS." #id, help, help},
static const struct { const char *symbol, *type, *name, *argument, *help; } rows[] = {
#include "udf_list.h"
#include "udf_u_list.h"
};
#undef UDF
#undef UDFU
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
        char arguments[128]; size_t length = strcspn(rows[i].argument, ";");
        if (length >= sizeof arguments) { ok = 0; break; } memcpy(arguments, rows[i].argument, length); arguments[length] = '\0';
        const char *strings[] = {rows[i].symbol, rows[i].type, rows[i].name, arguments, "ricemath chemprops", "", "", rows[i].help, "Caller input; see function help for units."};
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
