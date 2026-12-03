/* C99 ABI checks: offsets are independent of the generated declarations. */
#include "ricemath_chemprops.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;

static void check(int passed, const char *name)
{
    ++checks;
    if (!passed) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}

#define CHECK(expr) check((expr), #expr)

static void detail_check(const RmChempropsErrorDetail *detail, int32_t code,
                         const char *field, const char *reason, const char *name)
{
    check(detail->code == code, name);
    check(detail->set == 0, name);
    check(detail->expected == 0, name);
    check(detail->found == 0, name);
    check(detail->index == 0, name);
    check(detail->expected_value == 0, name);
    check(detail->found_value == 0, name);
    check(memcmp(detail->field, field, strlen(field) + 1) == 0, name);
    check(memcmp(detail->reason, reason, strlen(reason) + 1) == 0, name);
}

#define ERROR(call, code, field, reason) ( \
    memset(&detail, 0xff, sizeof detail), \
    check((call) == (code), #call " code"), \
    detail_check(&detail, code, field, reason, #call " detail"))

#define VALUE(call, expected) ( \
    out = -123, \
    memset(&detail, 0xff, sizeof detail), \
    check((call) == 0, #call " code"), \
    check((double)out == (double)(expected), #call " value"), \
    detail_check(&detail, 0, "", "", #call " detail"))

#define OFFSET(type, field, offset) CHECK(offsetof(type, field) == (offset))

static void layouts(void)
{
    CHECK(sizeof(RmChempropsErrorDetail) == 208);
    OFFSET(RmChempropsErrorDetail, code, 0);
    OFFSET(RmChempropsErrorDetail, set, 4);
    OFFSET(RmChempropsErrorDetail, expected, 8);
    OFFSET(RmChempropsErrorDetail, found, 16);
    OFFSET(RmChempropsErrorDetail, index, 24);
    OFFSET(RmChempropsErrorDetail, expected_value, 32);
    OFFSET(RmChempropsErrorDetail, found_value, 40);
    OFFSET(RmChempropsErrorDetail, field, 48);
    OFFSET(RmChempropsErrorDetail, reason, 80);
    CHECK(sizeof(RmChempropsRecord) == 96);
    OFFSET(RmChempropsRecord, present, 0);
    OFFSET(RmChempropsRecord, form, 4);
    OFFSET(RmChempropsRecord, count, 8);
    OFFSET(RmChempropsRecord, tmin, 16);
    OFFSET(RmChempropsRecord, tmax, 24);
    OFFSET(RmChempropsRecord, coefficients, 32);
}

/* One definition emits identical checks for double and float exports. */
#define DEFINE_TESTS(S, T) \
static void nulls##S(void) \
{ \
    const T zeros[9] = {0}; \
    const RmChempropsRecord record = {0}; \
    RmChempropsErrorDetail detail; \
    ERROR(rm_chemprops_is_inchikey##S("", 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_cg_tc##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_cg_pc##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_cg_vc##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_cg_tb##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_cg_tm##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_cg_omega##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_rackett_volume##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_rackett_volume_ref##S(0, 0, 0, 0, 0, NULL, &detail), 1539, "out", "the pointer is null"); \
    ERROR(rm_chemprops_costald_volume##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_dippr_100##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_dippr_101##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_dippr_102##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_dippr_104##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_dippr_105##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_dippr_106##S(zeros, 0, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_dippr_107##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_group_sum##S(zeros, 0, zeros, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_tb##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_tm##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_tc##S(0, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_pc##S(0, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_vc##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_hf##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_gf##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_hvap##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_hfus##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_cp##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_joback_viscosity##S(0, zeros, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_lydersen_tc##S(0, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_lydersen_pc##S(0, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_lydersen_vc##S(0, NULL, &detail), 515, "out", "the pointer is null"); \
    ERROR(rm_chemprops_nasa7_cp_r##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_nasa7_h_rt##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_nasa7_s_r##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_nasa9_cp_r##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_nasa9_h_rt##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_nasa9_s_r##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_shomate_cp##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_shomate_enthalpy##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_shomate_entropy##S(zeros, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_letsou_stiel_viscosity##S(0, 0, 0, 0, 0, NULL, &detail), 1539, "out", "the pointer is null"); \
    ERROR(rm_chemprops_chapman_enskog_viscosity##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_sato_riedel_conductivity##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_eucken_conductivity##S(0, 0, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_eucken_modified_conductivity##S(0, 0, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_antoine_pressure##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_antoine_temperature##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_wagner_pressure##S(zeros, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_wagner36_pressure##S(zeros, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_lee_kesler_pressure##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_ambrose_walton_pressure##S(0, 0, 0, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    ERROR(rm_chemprops_acentric_factor##S(0, 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_lee_kesler_acentric##S(0, 0, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_watson_enthalpy##S(0, 0, 0, 0, 0, NULL, &detail), 1539, "out", "the pointer is null"); \
    ERROR(rm_chemprops_pitzer_enthalpy##S(0, 0, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_riedel_enthalpy##S(0, 0, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_chen_enthalpy##S(0, 0, 0, NULL, &detail), 1027, "out", "the pointer is null"); \
    ERROR(rm_chemprops_parse_record##S("", 0, NULL, &detail), 771, "out", "the pointer is null"); \
    ERROR(rm_chemprops_record_eval##S(&record, 0, NULL, &detail), 771, "out", "the pointer is null"); \
} \
static void values##S(void) \
{ \
    RmChempropsErrorDetail detail; \
    T out; \
    /* values.tsv: cg_tc, case 589, t=-, x=1.0. */ \
    VALUE(rm_chemprops_cg_tc##S(1.0, &out, &detail), 0.0); \
    /* values.tsv: cg_tb, case 594, t=-, x=1.0. */ \
    VALUE(rm_chemprops_cg_tb##S(1.0, &out, &detail), 0.0); \
    /* values.tsv: cg_tm, case 599, t=-, x=1.0. */ \
    VALUE(rm_chemprops_cg_tm##S(1.0, &out, &detail), 0.0); \
    /* values.tsv: dippr_100, case 157, t=300.0, x=-. */ \
    const T dippr_100_c[] = {1.0,0.0,0.0,0.0,0.0}; \
    VALUE(rm_chemprops_dippr_100##S(dippr_100_c, 300.0, &out, &detail), 1.0); \
    /* values.tsv: dippr_101, case 166, t=300.0, x=-. */ \
    const T dippr_101_c[] = {-52.0,3700.0,5.900000095367432,-4.999999841327613e-22,10.0}; \
    VALUE(rm_chemprops_dippr_101##S(dippr_101_c, 300.0, &out, &detail), 0.0); \
    /* values.tsv: dippr_106, case 197, t=560.0, x=-. */ \
    const T dippr_106_c[] = {52000000.0,0.3799999952316284,0.0,0.0,0.0}; \
    VALUE(rm_chemprops_dippr_106##S(dippr_106_c, 560.0, 560.0, &out, &detail), 0.0); \
    /* values.tsv: dippr_107, case 210, t=5.0, x=-. */ \
    const T dippr_107_c[] = {33363.0,26790.0,2610.5,8896.0,1169.0}; \
    VALUE(rm_chemprops_dippr_107##S(dippr_107_c, 5.0, &out, &detail), 33363.0); \
    /* values.tsv: joback_tb, case 517, t=-, x=0.0. */ \
    VALUE(rm_chemprops_joback_tb##S(0.0, &out, &detail), 198.0); \
    /* values.tsv: joback_tm, case 520, t=-, x=120.5. */ \
    VALUE(rm_chemprops_joback_tm##S(120.5, &out, &detail), 243.0); \
    /* values.tsv: joback_vc, case 523, t=-, x=-17.5. */ \
    VALUE(rm_chemprops_joback_vc##S(-17.5, &out, &detail), 0.0); \
    /* values.tsv: joback_hf, case 526, t=-, x=0.0. */ \
    VALUE(rm_chemprops_joback_hf##S(0.0, &out, &detail), 68290.0); \
    /* values.tsv: joback_gf, case 529, t=-, x=0.0. */ \
    VALUE(rm_chemprops_joback_gf##S(0.0, &out, &detail), 53880.0); \
    /* values.tsv: joback_hvap, case 532, t=-, x=0.0. */ \
    VALUE(rm_chemprops_joback_hvap##S(0.0, &out, &detail), 15300.0); \
    /* values.tsv: joback_hfus, case 535, t=-, x=0.0. */ \
    VALUE(rm_chemprops_joback_hfus##S(0.0, &out, &detail), -880.0); \
    /* values.tsv: lydersen_vc, case 586, t=-, x=-40.0. */ \
    VALUE(rm_chemprops_lydersen_vc##S(-40.0, &out, &detail), 0.0); \
    /* values.tsv: shomate_cp, case 278, t=100.0, x=-. */ \
    const T shomate_cp_c[] = {25.0,0.0,0.0,0.0,0.0,-8.0,210.0,-0.5}; \
    VALUE(rm_chemprops_shomate_cp##S(shomate_cp_c, 100.0, &out, &detail), 25.0); \
    /* values.tsv: shomate_enthalpy, case 286, t=100.0, x=-. */ \
    const T shomate_enthalpy_c[] = {25.0,0.0,0.0,0.0,0.0,-8.0,210.0,-0.5}; \
    VALUE(rm_chemprops_shomate_enthalpy##S(shomate_enthalpy_c, 100.0, &out, &detail), -5.0); \
    /* values.tsv: antoine_pressure, case 12, t=60.5, x=-. */ \
    VALUE(rm_chemprops_antoine_pressure##S(4.5, 1500.0, -60.0, 60.5, &out, &detail), 0.0); \
    /* values.tsv: antoine_temperature, case 17, t=-, x=1000.0. */ \
    VALUE(rm_chemprops_antoine_temperature##S(4.5, 1500.0, -60.0, 1000.0, &out, &detail), 1060.0); \
    /* values.tsv: wagner_pressure, case 31, t=560.0, x=-. */ \
    const T wagner_pressure_coef[] = {-7.800000190734863,1.600000023841858,-2.0999999046325684,-2.9000000953674316}; \
    VALUE(rm_chemprops_wagner_pressure##S(wagner_pressure_coef, 560.0, 4500000.0, 560.0, &out, &detail), 4500000.0); \
    /* values.tsv: wagner36_pressure, case 50, t=560.0, x=-. */ \
    const T wagner36_pressure_coef[] = {-7.800000190734863,1.600000023841858,-2.0999999046325684,-2.9000000953674316}; \
    VALUE(rm_chemprops_wagner36_pressure##S(wagner36_pressure_coef, 560.0, 4500000.0, 560.0, &out, &detail), 4500000.0); \
    /* values.tsv: ambrose_walton_pressure, case 104, t=560.0, x=-. */ \
    VALUE(rm_chemprops_ambrose_walton_pressure##S(560.0, 4500000.0, 0.25, 560.0, &out, &detail), 4500000.0); \
    /* values.tsv: acentric_factor, case 124, t=-, x=450000.0. */ \
    VALUE(rm_chemprops_acentric_factor##S(4500000.0, 450000.0, &out, &detail), 0.0); \
    /* values.tsv: watson_enthalpy, case 445, t=350.0, x=-. */ \
    VALUE(rm_chemprops_watson_enthalpy##S(560.0, 350.0, 30000.0, 0.3799999952316284, 350.0, &out, &detail), 30000.0); \
    /* values.tsv: pitzer_enthalpy, case 469, t=560.0, x=-. */ \
    VALUE(rm_chemprops_pitzer_enthalpy##S(560.0, 0.25, 560.0, &out, &detail), 0.0); \
} \
static void errors##S(void) \
{ \
    RmChempropsErrorDetail detail; \
    const T bad[9] = {NAN}; \
    T out = -123; \
    ERROR(rm_chemprops_cg_tc##S(0, &out, &detail), 257, "sum", "must be finite and greater than 0"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_rackett_volume##S(0, 1, 1, 1, &out, &detail), 257, "tc", "must be finite and greater than 0"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_dippr_100##S(bad, 1, &out, &detail), 257, "c", "must be finite"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_group_sum##S(bad, 1, bad, 1, &out, &detail), 257, "counts", "must be finite and at least 0"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_joback_cp##S(bad, 1, &out, &detail), 257, "sums", "must be finite"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_lydersen_tc##S(0, 1, &out, &detail), 257, "tb", "must be finite and greater than 0"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_nasa7_cp_r##S(bad, 1, &out, &detail), 257, "a", "must be finite"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_eucken_conductivity##S(0, 1, 1, &out, &detail), 257, "mw", "must be finite and greater than 0"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_antoine_pressure##S(NAN, 1, 1, 1, &out, &detail), 257, "a", "must be finite"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_lee_kesler_pressure##S(0, 1, 1, 1, &out, &detail), 257, "tc", "must be finite and greater than 0"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_watson_enthalpy##S(0, 1, 1, 1, 1, &out, &detail), 257, "tc", "must be finite and greater than 0"); \
    CHECK(out == -123); \
    ERROR(rm_chemprops_dippr_100##S(NULL, 1, &out, &detail), 259, "c", "the pointer is null"); \
    CHECK(out == -123); \
    CHECK(rm_chemprops_cg_tc##S(0, &out, NULL) == 257); \
    CHECK(out == -123); \
    CHECK(rm_chemprops_joback_tb##S(0, &out, NULL) == 0); \
    CHECK(out == 198); \
    CHECK(rm_chemprops_cg_tc##S(0, NULL, NULL) == 515); \
    /* Empty slices use valid pointers but read no elements (fixture case 72). */ \
    VALUE(rm_chemprops_group_sum##S(bad, 0, bad, 0, &out, &detail), 0); \
} \
static void loader##S(void) \
{ \
    RmChempropsErrorDetail detail; \
    RmChempropsRecord record = {0}; \
    RmChempropsRecord before; \
    size_t index; \
    T out = -123; \
    int32_t valid = -1; \
    const char key[] = "AAAAAAAAAAAAAA-BBBBBBBBBB-N"; \
    const char bad[] = {(char)-1, '\0'}; \
    /* records.tsv case 615; every numeric field is exactly representable. */ \
    const char line[] = "test-liquid-a;;;psat Pa;antoine;200.0;600.0;4.5 1500.0 -60.0"; \
    CHECK(rm_chemprops_is_inchikey##S(key, sizeof key - 1, &valid, &detail) == 0); \
    CHECK(valid == 1); \
    detail_check(&detail, 0, "", "", "inchikey success detail"); \
    ERROR(rm_chemprops_is_inchikey##S(bad, 1, &valid, &detail), 257, "key", "must be UTF-8"); \
    CHECK(valid == 1); \
    CHECK(rm_chemprops_parse_record##S(line, sizeof line - 1, &record, &detail) == 0); \
    detail_check(&detail, 0, "", "", "parse success detail"); \
    CHECK(record.present == 1); \
    CHECK(record.form == 0); \
    CHECK(record.count == 3); \
    CHECK(record.tmin == 200); \
    CHECK(record.tmax == 600); \
    CHECK(record.coefficients[0] == 4.5); \
    CHECK(record.coefficients[1] == 1500); \
    CHECK(record.coefficients[2] == -60); \
    CHECK(record.coefficients[3] == 0 && record.coefficients[4] == 0); \
    CHECK(record.coefficients[5] == 0 && record.coefficients[6] == 0 && record.coefficients[7] == 0); \
    before = record; \
    ERROR(rm_chemprops_parse_record##S("a;b", 3, &record, &detail), 1, "fields", "must have exactly eight fields"); \
    CHECK(record.present == before.present && record.form == before.form); \
    CHECK(record.count == before.count); \
    CHECK(record.tmin == before.tmin && record.tmax == before.tmax); \
    for (index = 0; index < 8; ++index) { \
        CHECK(record.coefficients[index] == before.coefficients[index]); \
    } \
    ERROR(rm_chemprops_record_eval##S(&record, 1, &out, &detail), 513, "t", "must be in the record temperature range"); \
    CHECK(out == -123); \
    CHECK(rm_chemprops_record_eval##S(&record, 300, &out, NULL) == 0); \
    CHECK(isfinite(out) && out > 0); \
    CHECK(rm_chemprops_parse_record##S("", 0, &record, &detail) == 0); \
    CHECK(record.present == 0); \
    CHECK(record.form == 0 && record.count == 0 && record.tmin == 0 && record.tmax == 0); \
    detail_check(&detail, 0, "", "", "blank record detail"); \
}

DEFINE_TESTS(, double)
DEFINE_TESTS(_f32, float)

static void fixed_functions(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"
    };
    int32_t kind;
    for (kind = 0; kind < 6; ++kind) {
        CHECK(rm_chemprops_error_kind(kind + 768) == kind);
        CHECK(strcmp(rm_chemprops_error_kind_name(kind + 768), names[kind]) == 0);
    }
    CHECK(strcmp(rm_chemprops_error_kind_name(255), "unknown") == 0);
    CHECK(strcmp(rm_chemprops_version(), "0.1.0") == 0);
}

int main(void)
{
    layouts();
    nulls();
    nulls_f32();
    values();
    values_f32();
    errors();
    errors_f32();
    loader();
    loader_f32();
    fixed_functions();
    printf("%u checks\n", checks);
    return failed;
}
