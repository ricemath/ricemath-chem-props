/* Fixture replay and UDF coverage checks: fixture results are generated, never hand-authored. */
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
#include <float.h>
#include <math.h>
static const char *const functions[] = {
    "is_inchikey", "cg_tc", "cg_pc", "cg_vc", "cg_tb", "cg_tm", "cg_omega", "rackett_volume",
    "rackett_volume_ref", "costald_volume", "dippr_100", "dippr_101", "dippr_102", "dippr_104", "dippr_105", "dippr_106",
    "dippr_107", "group_sum", "joback_tb", "joback_tm", "joback_tc", "joback_pc", "joback_vc", "joback_hf",
    "joback_gf", "joback_hvap", "joback_hfus", "joback_cp", "joback_viscosity", "lydersen_tc", "lydersen_pc", "lydersen_vc",
    "nasa7_cp_r", "nasa7_h_rt", "nasa7_s_r", "nasa9_cp_r", "nasa9_h_rt", "nasa9_s_r", "shomate_cp", "shomate_enthalpy",
    "shomate_entropy", "letsou_stiel_viscosity", "chapman_enskog_viscosity", "sato_riedel_conductivity", "eucken_conductivity", "eucken_modified_conductivity", "antoine_pressure", "antoine_temperature",
    "wagner_pressure", "wagner36_pressure", "lee_kesler_pressure", "ambrose_walton_pressure", "acentric_factor", "lee_kesler_acentric", "watson_enthalpy", "pitzer_enthalpy", "riedel_enthalpy", "chen_enthalpy", "parse_record", "record_eval"
};
void coverage(void) {
    size_t row_count = 0; const UdfRow *rows = harness_rows(&row_count);
    FILE *file = fopen("capi/include/ricemath_chemprops.h", "r"); harness_check(file != NULL);
    if (file == NULL) { return; }
    char line[2048]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char name[128];
        if (sscanf(line, "int32_t rm_chemprops_%127[^ (]", name) != 1 || strstr(name, "_f32") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        char exported[160]; (void)snprintf(exported, sizeof exported, "xll_%s", name);
        int found = 0;
        for (size_t i = 0; i < row_count; ++i) { if (strcmp(exported, rows[i].symbol) == 0) { found = 1; break; } }
        if (!found) { printf("Missing UDF for rm_chemprops_%s\n", name); } harness_check(found); ++count;
    }
    harness_check(count == 74); harness_check(fclose(file) == 0);
}
static size_t unhex(char *text, double *out, size_t capacity) {
    size_t n = 0;
    if (strcmp(text, "-") == 0) { return 0; }
    const char *token = strtok(text, ",");
    while (token != NULL) {
        char *end = NULL; uint64_t raw = strtoull(token, &end, 16);
        if (strlen(token) != 16 || end == NULL || *end != '\0' || n == capacity) { return capacity + 1; }
        memcpy(&out[n++], &raw, sizeof raw); token = strtok(NULL, ",");
    }
    return n;
}
static XLOPER12 multi(const double *numbers, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = numbers[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti};
}
static const XLOPER12 *call_text(FARPROC address, const double *a, size_t n) { (void)address; (void)a; (void)n; return NULL; }
static const XLOPER12 *call_scalar(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 1) { return NULL; }  return udf(a[0]);
}
static const XLOPER12 *call_bbbb(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(double, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 4) { return NULL; }  return udf(a[0], a[1], a[2], a[3]);
}
static const XLOPER12 *call_bbbbb(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(double, double, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 5) { return NULL; }  return udf(a[0], a[1], a[2], a[3], a[4]);
}
static const XLOPER12 *call_qb5(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 6) { return NULL; } static XLOPER12 cells[5]; static XLOPER12 input; input = multi(a + 0, 5, cells);  return udf(&input, a[5]);
}
static const XLOPER12 *call_qb4(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 5) { return NULL; } static XLOPER12 cells[4]; static XLOPER12 input; input = multi(a + 0, 4, cells);  return udf(&input, a[4]);
}
static const XLOPER12 *call_qbb5(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 7) { return NULL; } static XLOPER12 cells[5]; static XLOPER12 input; input = multi(a + 0, 5, cells);  return udf(&input, a[5], a[6]);
}
static const XLOPER12 *call_group(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n < 1 || a[0] < 0 || a[0] > (double)(n - 1)) { return NULL; } size_t count = (size_t)a[0]; static XLOPER12 cells[4096]; static XLOPER12 left; static XLOPER12 right; left = multi(a + 1, count, cells); right = multi(a + 1 + count, n - 1 - count, cells + count); return udf(&left, &right);
}
static const XLOPER12 *call_bb(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 2) { return NULL; }  return udf(a[0], a[1]);
}
static const XLOPER12 *call_bqb2(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(double, const XLOPER12 *, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 4) { return NULL; } static XLOPER12 cells[2]; static XLOPER12 input; input = multi(a + 1, 2, cells);  return udf(a[0], &input, a[3]);
}
static const XLOPER12 *call_qb7(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 8) { return NULL; } static XLOPER12 cells[7]; static XLOPER12 input; input = multi(a + 0, 7, cells);  return udf(&input, a[7]);
}
static const XLOPER12 *call_qb9(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 10) { return NULL; } static XLOPER12 cells[9]; static XLOPER12 input; input = multi(a + 0, 9, cells);  return udf(&input, a[9]);
}
static const XLOPER12 *call_qb8(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 9) { return NULL; } static XLOPER12 cells[8]; static XLOPER12 input; input = multi(a + 0, 8, cells);  return udf(&input, a[8]);
}
static const XLOPER12 *call_bbb(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 3) { return NULL; }  return udf(a[0], a[1], a[2]);
}
static const XLOPER12 *call_qbbb4(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 7) { return NULL; } static XLOPER12 cells[4]; static XLOPER12 input; input = multi(a + 0, 4, cells);  return udf(&input, a[4], a[5], a[6]);
}
static const XLOPER12 *call_parse(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); static XCHAR wide[4097]; if (n > 4096) { return NULL; } wide[0] = (XCHAR)n; for (size_t i = 0; i < n; ++i) { if (a[i] < 0 || a[i] > 255) { return NULL; } wide[i + 1] = (XCHAR)a[i]; } static XLOPER12 input; input = (XLOPER12){.val.str = wide, .xltype = xltypeStr}; return udf(&input);
}
static const XLOPER12 *call_record(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); if (n != 14) { return NULL; } static XLOPER12 cells[13]; static XLOPER12 input; input = multi(a, 13, cells); return udf(&input, a[13]);
}
static int32_t reference_parse(const double *a, size_t n, double *out) {
    char bytes[4096] = {0}; for (size_t i = 0; i < n; ++i) { bytes[i] = (char)(unsigned char)a[i]; }
    RmChempropsRecord r = {0}; int32_t code = rm_chemprops_parse_record(bytes, n, &r, NULL);
    if (code == 0) { out[0] = (double)r.present; out[1] = (double)r.form; out[2] = (double)r.count; out[3] = r.tmin; out[4] = r.tmax; memcpy(out + 5, r.coefficients, sizeof r.coefficients); } return code;
}
static int32_t reference_record(const double *a, double *out) {
    RmChempropsRecord r = {.present = (int32_t)a[0], .form = (int32_t)a[1], .count = (uint64_t)a[2], .tmin = a[3], .tmax = a[4]}; memcpy(r.coefficients, a + 5, sizeof r.coefficients); return rm_chemprops_record_eval(&r, a[13], out, NULL);
}
#define REF_text(core, a, n, out) ((out)[0] = 0, RM_CHEMPROPS_OK)
#define REF_parse(core, a, n, out) reference_parse((a), (n), (out))
#define REF_record(core, a, n, out) reference_record((a), (out))
#define REF_group(core, a, n, out) core((a) + 1, (size_t)(a)[0], (a) + 1 + (size_t)(a)[0], (n) - 1 - (size_t)(a)[0], (out), NULL)
#define REF_scalar(core, a, n, out) core((a)[0], (out), NULL)
#define REF_bbbb(core, a, n, out) core((a)[0], (a)[1], (a)[2], (a)[3], (out), NULL)
#define REF_bbbbb(core, a, n, out) core((a)[0], (a)[1], (a)[2], (a)[3], (a)[4], (out), NULL)
#define REF_qb5(core, a, n, out) core((a) + 0, (a)[5], (out), NULL)
#define REF_qb4(core, a, n, out) core((a) + 0, (a)[4], (out), NULL)
#define REF_qbb5(core, a, n, out) core((a) + 0, (a)[5], (a)[6], (out), NULL)
#define REF_bb(core, a, n, out) core((a)[0], (a)[1], (out), NULL)
#define REF_bqb2(core, a, n, out) core((a)[0], (a) + 1, (a)[3], (out), NULL)
#define REF_qb7(core, a, n, out) core((a) + 0, (a)[7], (out), NULL)
#define REF_qb9(core, a, n, out) core((a) + 0, (a)[9], (out), NULL)
#define REF_qb8(core, a, n, out) core((a) + 0, (a)[8], (out), NULL)
#define REF_bbb(core, a, n, out) core((a)[0], (a)[1], (a)[2], (out), NULL)
#define REF_qbbb4(core, a, n, out) core((a) + 0, (a)[4], (a)[5], (a)[6], (out), NULL)
#define REF_qbbbbb4(f, a, n, o) ((n) == 9 ? (f)((a), (a)[4], (a)[5], (a)[6], (a)[7], (a)[8], (o), NULL) : RM_CHEMPROPS_INVALID_INPUT)
static const XLOPER12 *call_qbbbbb4(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double, double); Udf udf;
    if (n != 9) { return NULL; }
    memcpy((void *)&udf, (const void *)&address, sizeof udf);
    static _Thread_local XLOPER12 cells[4]; static _Thread_local XLOPER12 input; input = multi(a, 4, cells);
    return udf(&input, a[4], a[5], a[6], a[7], a[8]);
}
#define REF_qbbb5(f, a, n, o) ((n) == 8 ? (f)((a), (a)[5], (a)[6], (a)[7], (o), NULL) : RM_CHEMPROPS_INVALID_INPUT)
static const XLOPER12 *call_qbbb5(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf;
    if (n != 8) { return NULL; }
    memcpy((void *)&udf, (const void *)&address, sizeof udf);
    static _Thread_local XLOPER12 cells[5]; static _Thread_local XLOPER12 input; input = multi(a, 5, cells);
    return udf(&input, a[5], a[6], a[7]);
}
#define REF_qbbbb5(f, a, n, o) ((n) == 9 ? (f)((a), (a)[5], (a)[6], (a)[7], (a)[8], (o), NULL) : RM_CHEMPROPS_INVALID_INPUT)
static const XLOPER12 *call_qbbbb5(FARPROC address, const double *a, size_t n) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double); Udf udf;
    if (n != 9) { return NULL; }
    memcpy((void *)&udf, (const void *)&address, sizeof udf);
    static _Thread_local XLOPER12 cells[5]; static _Thread_local XLOPER12 input; input = multi(a, 5, cells);
    return udf(&input, a[5], a[6], a[7], a[8]);
}
#define UDF(name, id, shape, help) static int32_t ref_##name(const double *a, size_t n, double *out) { (void)a; (void)n; (void)out; return REF_##shape(rm_chemprops_##name, a, n, out); }
#include "udf_list.h"
#undef UDF
typedef const XLOPER12 *(*ReplayCall)(FARPROC, const double *, size_t);
#define UDF(entry, id, shape, help) {#entry, call_##shape, ref_##entry},
static const struct { const char *name; ReplayCall call; int32_t (*reference)(const double *, size_t, double *); } calls[] = {
#include "udf_list.h"
};
#undef UDF
static const XLOPER12 *invoke(HMODULE module, unsigned number, const double *a, size_t n) {
    for (size_t i = 0; i < sizeof calls / sizeof calls[0]; ++i) {
        if (strcmp(functions[number], calls[i].name) == 0) { char name[128]; (void)snprintf(name, sizeof name, "xll_%s", calls[i].name); return calls[i].call(GetProcAddress(module, name), a, n); }
    }
    return NULL;
}
static int same(const XLOPER12 *got, const double *expected, size_t n, int status) {
    if (got == NULL) { return 0; }
    if (status != 0) { int kind = status & 255; return got->xltype == xltypeErr && got->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue); }
    if (n == 1) { return got->xltype == xltypeNum && harness_bits(got->val.num) == harness_bits(expected[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)n) { return 0; }
    for (size_t i = 0; i < n; ++i) { const XLOPER12 *cell = &got->val.array.lparray[i]; if (cell->xltype != xltypeNum || harness_bits(cell->val.num) != harness_bits(expected[i])) { return 0; } }
    return 1;
}
typedef struct { unsigned replayed, skipped, differences, samples[60]; } Replay;
static void reference_bits(unsigned number, const double *args, size_t na, const double *expected, size_t ne) {
    for (size_t i = 0; i < sizeof calls / sizeof calls[0]; ++i) { if (strcmp(functions[number], calls[i].name) != 0) { continue; } double native[16] = {0}; harness_check(calls[i].reference(args, na, native) == 0); for (size_t j = 0; j < ne; ++j) { harness_check(harness_bits(native[j]) == harness_bits(expected[j])); } }
}
static void replay_row(HMODULE module, char **fields, Replay *state) {
        if (strcmp(fields[1], "f64") != 0) { return; }
        unsigned number = (unsigned)strtoul(fields[2], NULL, 10);
        if (number >= 60) { harness_check(0); return; }
        char exported[128]; (void)snprintf(exported, sizeof exported, "xll_%s", functions[number]);
        if (GetProcAddress(module, exported) == NULL) { ++state->skipped; return; }
        double args[4096]; double expected[16]; size_t na = unhex(fields[4], args, 4096); size_t ne = unhex(fields[5], expected, 16);
        if (na > 4096 || ne > 16) { harness_check(0); return; }
        int status = (int)strtol(fields[6], NULL, 10); const XLOPER12 *got = invoke(module, number, args, na); ++state->replayed;
        if (!same(got, expected, ne, status)) { if (state->differences < 10) { printf("Replay differs: %s case %s status %d\n", functions[number], fields[3], status); } ++state->differences; }
        else if (status == 0) {
            ++state->samples[number];
            reference_bits(number, args, na, expected, ne);
        }
}
void replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); harness_check(file != NULL); if (file == NULL) { return; }
    char line[65536]; unsigned total = 0; Replay state = {0}; unsigned ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { harness_check(strtoul(line + 4, NULL, 10) == total); ended = 1; break; }
        char *fields[8]; size_t nf = 0; char *token = strtok(line, "\t\r\n");
        while (token != NULL && nf < 8) { fields[nf++] = token; token = strtok(NULL, "\t\r\n"); }
        if (nf != 8 || strcmp(fields[0], "R") != 0) { harness_check(0); continue; } ++total;
        replay_row(module, fields, &state);
    }
    harness_check(ended != 0); harness_check(state.differences == 0); harness_check(state.replayed != 0); harness_check(fclose(file) == 0);
    for (unsigned i = 1; i < 60; ++i) { if (state.samples[i] == 0) { printf("No valid replay: %s\n", functions[i]); harness_check(0); } }
    printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total rows)\n", state.replayed, state.skipped, state.differences, total);
}

/* Read expansion references in place and call the registered UDFs with their native ABI. */
static size_t expansion_numbers(char *text, double *values) {
    size_t count = 0;
    char *end = text;
    while (*text != '\0') {
        double value = strtod(text, &end);
        if (end == text || count == 16) { break; }
        values[count++] = value; text = end;
    }
    return count;
}
static const XLOPER12 *expansion_call(HMODULE module, const char *name, double *p, size_t np, double *b, size_t nb, const double *v) {
    char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
    FARPROC address = GetProcAddress(module, symbol);
    if (address == NULL) { harness_check(0); return NULL; }
    static _Thread_local XLOPER12 cells[16]; static _Thread_local XLOPER12 first; first = multi(p, np, cells);
    static _Thread_local XLOPER12 other[16]; static _Thread_local XLOPER12 second; second = multi(b, nb, other);
    if (strcmp(name, "wagner_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 4; return udf(&first, p[4], p[5], v[0], v[1], v[2]); }
    if (strcmp(name, "wagner36_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 4; return udf(&first, p[4], p[5], v[0], v[1], v[2]); }
    if (strcmp(name, "dippr_100_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 5; return udf(&first, v[0], v[1], v[2]); }
    if (strcmp(name, "dippr_101_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 5; return udf(&first, v[0], v[1], v[2]); }
    if (strcmp(name, "dippr_102_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 4; return udf(&first, v[0], v[1], v[2]); }
    if (strcmp(name, "dippr_104_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 5; return udf(&first, v[0], v[1], v[2]); }
    if (strcmp(name, "dippr_105_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 4; return udf(&first, v[0], v[1], v[2]); }
    if (strcmp(name, "dippr_106_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 5; return udf(&first, p[5], v[0], v[1], v[2]); }
    if (strcmp(name, "dippr_107_temperature") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); first.val.array.columns = 5; return udf(&first, v[0], v[1], v[2]); }
    if (strcmp(name, "kay_tc") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); return udf(&first, &second); }
    if (strcmp(name, "kay_pc") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); return udf(&first, &second); }
    if (strcmp(name, "kay_omega") == 0) { typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); return udf(&first, &second); }
    if (strcmp(name, "lorentz_sigma") == 0) { typedef XLOPER12 *(WINAPI *Udf)(double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); return udf(p[0], b[0]); }
    if (strcmp(name, "berthelot_epsilon") == 0) { typedef XLOPER12 *(WINAPI *Udf)(double, double, double); Udf udf; memcpy((void *)&udf, (const void *)&address, sizeof udf); return udf(p[0], b[0], v[0]); }
    harness_check(0); return NULL;
}
static size_t expansion_fields(char *line, char **fields) {
    size_t nf = 1;
    fields[0] = line;
    for (char *c = line; *c != '\0'; ++c) {
        if (*c != '\t') { continue; }
        *c = '\0';
        if (nf == 6) { return 7; }
        fields[nf++] = c + 1;
    }
    return nf;
}
static void expansion_row(HMODULE module, char **fields, size_t group) {
    double p[16] = {0}; double b[16] = {0}; double v[3] = {0};
    size_t np = expansion_numbers(fields[1], p); size_t nb = 0;
    double want;
    if (group == 0) {
        want = strtod(fields[2], NULL); v[0] = strtod(fields[3], NULL);
        v[1] = strtod(fields[4], NULL); v[2] = strtod(fields[5], NULL);
    } else {
        nb = expansion_numbers(fields[2], b); v[0] = strtod(fields[3], NULL);
        want = strtod(fields[4], NULL);
    }
    const XLOPER12 *got = expansion_call(module, fields[0], p, np, b, nb, v);
    double tol = group == 0 ? 1e-8 * want : 4 * DBL_EPSILON * fmax(fabs(want), 1e-300);
    harness_check(got != NULL && got->xltype == xltypeNum && fabs(got->val.num - want) <= tol);
    if (group == 0) { v[1] = 0; } else { p[0] = -1; }
    got = expansion_call(module, fields[0], p, np, b, nb, v);
    harness_check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum);
}
static unsigned expansion_file(HMODULE module, const char *path, size_t group) {
    FILE *file = fopen(path, "r"); harness_check(file != NULL);
    if (file == NULL) { return 0; }
    unsigned count = 0;
    char line[2048];
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#') { continue; }
        char *fields[6] = {NULL};
        size_t nf = expansion_fields(line, fields);
        if (nf != (group == 0 ? 6u : 5u)) { harness_check(0); continue; }
        expansion_row(module, fields, group);
        ++count;
    }
    harness_check(fclose(file) == 0);
    return count;
}
void expansion(HMODULE module) {
    unsigned count = expansion_file(module, "tests/data/inverse.tsv", 0);
    count += expansion_file(module, "tests/data/mixture.tsv", 1);
    harness_check(count == 67);
}
