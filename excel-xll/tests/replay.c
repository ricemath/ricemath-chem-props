/* Included by the harness: fixture results are generated, never hand-authored. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const functions[] = {
    "is_inchikey", "cg_tc", "cg_pc", "cg_vc", "cg_tb", "cg_tm", "cg_omega", "rackett_volume",
    "rackett_volume_ref", "costald_volume", "dippr_100", "dippr_101", "dippr_102", "dippr_104", "dippr_105", "dippr_106",
    "dippr_107", "group_sum", "joback_tb", "joback_tm", "joback_tc", "joback_pc", "joback_vc", "joback_hf",
    "joback_gf", "joback_hvap", "joback_hfus", "joback_cp", "joback_viscosity", "lydersen_tc", "lydersen_pc", "lydersen_vc",
    "nasa7_cp_r", "nasa7_h_rt", "nasa7_s_r", "nasa9_cp_r", "nasa9_h_rt", "nasa9_s_r", "shomate_cp", "shomate_enthalpy",
    "shomate_entropy", "letsou_stiel_viscosity", "chapman_enskog_viscosity", "sato_riedel_conductivity", "eucken_conductivity", "eucken_modified_conductivity", "antoine_pressure", "antoine_temperature",
    "wagner_pressure", "wagner36_pressure", "lee_kesler_pressure", "ambrose_walton_pressure", "acentric_factor", "lee_kesler_acentric", "watson_enthalpy", "pitzer_enthalpy", "riedel_enthalpy", "chen_enthalpy", "parse_record", "record_eval"
};
static void coverage(void) {
    FILE *file = fopen("capi/include/ricemath_chemprops.h", "r"); check(file != NULL);
    if (file == NULL) { return; }
    char line[2048]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char name[128];
        if (sscanf(line, "int32_t rm_chemprops_%127[^ (]", name) != 1 || strstr(name, "_f32") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        char exported[160]; (void)snprintf(exported, sizeof exported, "xll_%s", name);
        int found = 0;
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { if (strcmp(exported, rows[i].symbol) == 0) { found = 1; break; } }
        if (!found) { printf("Missing UDF for rm_chemprops_%s\n", name); } check(found); ++count;
    }
    check(count == 60); check(fclose(file) == 0);
}
static size_t unhex(char *text, double *out, size_t capacity) {
    size_t n = 0;
    if (strcmp(text, "-") == 0) { return 0; }
    char *token = strtok(text, ",");
    while (token != NULL) {
        char *end = NULL; uint64_t raw = strtoull(token, &end, 16);
        if (strlen(token) != 16 || end == NULL || *end != '\0' || n == capacity) { return capacity + 1; }
        memcpy(&out[n++], &raw, sizeof raw); token = strtok(NULL, ",");
    }
    return n;
}
static XLOPER12 multi(double *numbers, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = numbers[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti};
}
/* Shape dispatch is added with the wrappers; this baseline must fail coverage. */
static const XLOPER12 *invoke(HMODULE module, unsigned number, double *a, size_t n) {
    (void)module; (void)number; (void)a; (void)n; return NULL;
}
static int same(const XLOPER12 *got, double *expected, size_t n, int status) {
    if (got == NULL) { return 0; }
    if (status != 0) { int kind = status & 255; return got->xltype == xltypeErr && got->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue); }
    if (n == 1) { return got->xltype == xltypeNum && bits(got->val.num) == bits(expected[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)n) { return 0; }
    for (size_t i = 0; i < n; ++i) { const XLOPER12 *cell = &got->val.array.lparray[i]; if (cell->xltype != xltypeNum || bits(cell->val.num) != bits(expected[i])) { return 0; } }
    return 1;
}
static void replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); check(file != NULL); if (file == NULL) { return; }
    char line[65536]; unsigned total = 0, replayed = 0, skipped = 0, differences = 0, ended = 0; unsigned samples[60] = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        unsigned end = 0;
        if (sscanf(line, "END %u", &end) == 1) { check(end == total); ended = 1; break; }
        char *fields[8]; size_t nf = 0; char *token = strtok(line, "\t\r\n");
        while (token != NULL && nf < 8) { fields[nf++] = token; token = strtok(NULL, "\t\r\n"); }
        if (nf != 8 || strcmp(fields[0], "R") != 0) { check(0); continue; } ++total;
        if (strcmp(fields[1], "f64") != 0) { continue; }
        unsigned number = (unsigned)strtoul(fields[2], NULL, 10);
        if (number >= 60) { check(0); continue; }
        char exported[128]; (void)snprintf(exported, sizeof exported, "xll_%s", functions[number]);
        if (GetProcAddress(module, exported) == NULL) { ++skipped; continue; }
        double args[4096], expected[16]; size_t na = unhex(fields[4], args, 4096), ne = unhex(fields[5], expected, 16);
        if (na > 4096 || ne > 16) { check(0); continue; }
        int status = (int)strtol(fields[6], NULL, 10); const XLOPER12 *got = invoke(module, number, args, na); ++replayed;
        if (!same(got, expected, ne, status)) { if (differences < 10) { printf("Replay differs: %s case %s status %d\n", functions[number], fields[3], status); } ++differences; }
        else if (status == 0) { ++samples[number]; }
    }
    check(ended != 0); check(differences == 0); check(replayed != 0); check(fclose(file) == 0);
    for (unsigned i = 1; i < 60; ++i) { if (samples[i] == 0) { printf("No valid replay: %s\n", functions[i]); check(0); } }
    printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total rows)\n", replayed, skipped, differences, total);
}
