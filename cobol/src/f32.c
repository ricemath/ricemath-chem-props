/* COBOL CALL promotes scalar COMP-1 arguments to double. Keep pointer buffers
 * in float and convert the promoted scalars at this boundary. */
#include "ricemath_chemprops.h"
int32_t rm_cobol_wagner_temperature_f32(const float *coef, double tc, double pc, double p, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_wagner_temperature_f32(const float *coef, double tc, double pc, double p, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_wagner_temperature_f32(coef, (float)tc, (float)pc, (float)p, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_wagner36_temperature_f32(const float *coef, double tc, double pc, double p, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_wagner36_temperature_f32(const float *coef, double tc, double pc, double p, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_wagner36_temperature_f32(coef, (float)tc, (float)pc, (float)p, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_dippr_100_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_100_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_100_temperature_f32(c, (float)y, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_dippr_101_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_101_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_101_temperature_f32(c, (float)y, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_dippr_102_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_102_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_102_temperature_f32(c, (float)y, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_dippr_104_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_104_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_104_temperature_f32(c, (float)y, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_dippr_105_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_105_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_105_temperature_f32(c, (float)y, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_dippr_106_temperature_f32(const float *c, double tc, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_106_temperature_f32(const float *c, double tc, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_106_temperature_f32(c, (float)tc, (float)y, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_dippr_107_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_107_temperature_f32(const float *c, double y, double t_lo, double t_hi, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_107_temperature_f32(c, (float)y, (float)t_lo, (float)t_hi, out, detail);
}
int32_t rm_cobol_kay_tc_f32(const float *x, size_t x_len, const float *tc, size_t tc_len, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_kay_tc_f32(const float *x, size_t x_len, const float *tc, size_t tc_len, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_kay_tc_f32(x, x_len, tc, tc_len, out, detail);
}
int32_t rm_cobol_kay_pc_f32(const float *x, size_t x_len, const float *pc, size_t pc_len, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_kay_pc_f32(const float *x, size_t x_len, const float *pc, size_t pc_len, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_kay_pc_f32(x, x_len, pc, pc_len, out, detail);
}
int32_t rm_cobol_kay_omega_f32(const float *x, size_t x_len, const float *omega, size_t omega_len, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_kay_omega_f32(const float *x, size_t x_len, const float *omega, size_t omega_len, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_kay_omega_f32(x, x_len, omega, omega_len, out, detail);
}
int32_t rm_cobol_lorentz_sigma_f32(double sigma_i, double sigma_j, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_lorentz_sigma_f32(double sigma_i, double sigma_j, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_lorentz_sigma_f32((float)sigma_i, (float)sigma_j, out, detail);
}
int32_t rm_cobol_berthelot_epsilon_f32(double eps_i, double eps_j, double k_ij, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_berthelot_epsilon_f32(double eps_i, double eps_j, double k_ij, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_berthelot_epsilon_f32((float)eps_i, (float)eps_j, (float)k_ij, out, detail);
}
int32_t rm_cobol_acentric_factor_f32(double pc, double psat, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_acentric_factor_f32(double pc, double psat, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_acentric_factor_f32((float)pc, (float)psat, out, detail);
}
int32_t rm_cobol_ambrose_walton_pressure_f32(double tc, double pc, double omega, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_ambrose_walton_pressure_f32(double tc, double pc, double omega, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_ambrose_walton_pressure_f32((float)tc, (float)pc, (float)omega, (float)t, out, detail);
}
int32_t rm_cobol_antoine_pressure_f32(double a, double b, double c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_antoine_pressure_f32(double a, double b, double c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_antoine_pressure_f32((float)a, (float)b, (float)c, (float)t, out, detail);
}
int32_t rm_cobol_antoine_temperature_f32(double a, double b, double c, double p, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_antoine_temperature_f32(double a, double b, double c, double p, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_antoine_temperature_f32((float)a, (float)b, (float)c, (float)p, out, detail);
}
int32_t rm_cobol_cg_omega_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_cg_omega_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_cg_omega_f32((float)sum, out, detail);
}
int32_t rm_cobol_cg_pc_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_cg_pc_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_cg_pc_f32((float)sum, out, detail);
}
int32_t rm_cobol_cg_tb_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_cg_tb_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_cg_tb_f32((float)sum, out, detail);
}
int32_t rm_cobol_cg_tc_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_cg_tc_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_cg_tc_f32((float)sum, out, detail);
}
int32_t rm_cobol_cg_tm_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_cg_tm_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_cg_tm_f32((float)sum, out, detail);
}
int32_t rm_cobol_cg_vc_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_cg_vc_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_cg_vc_f32((float)sum, out, detail);
}
int32_t rm_cobol_chapman_enskog_viscosity_f32(double mw, double sigma, double eps_k, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_chapman_enskog_viscosity_f32(double mw, double sigma, double eps_k, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_chapman_enskog_viscosity_f32((float)mw, (float)sigma, (float)eps_k, (float)t, out, detail);
}
int32_t rm_cobol_chen_enthalpy_f32(double tc, double pc, double tb, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_chen_enthalpy_f32(double tc, double pc, double tb, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_chen_enthalpy_f32((float)tc, (float)pc, (float)tb, out, detail);
}
int32_t rm_cobol_costald_volume_f32(double tc, double v_star, double omega, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_costald_volume_f32(double tc, double v_star, double omega, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_costald_volume_f32((float)tc, (float)v_star, (float)omega, (float)t, out, detail);
}
int32_t rm_cobol_dippr_100_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_100_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_100_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_dippr_101_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_101_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_101_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_dippr_102_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_102_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_102_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_dippr_104_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_104_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_104_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_dippr_105_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_105_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_105_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_dippr_106_f32(const float *c, double tc, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_106_f32(const float *c, double tc, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_106_f32(c, (float)tc, (float)t, out, detail);
}
int32_t rm_cobol_dippr_107_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_dippr_107_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_dippr_107_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_eucken_conductivity_f32(double mw, double cv, double eta, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_eucken_conductivity_f32(double mw, double cv, double eta, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_eucken_conductivity_f32((float)mw, (float)cv, (float)eta, out, detail);
}
int32_t rm_cobol_eucken_modified_conductivity_f32(double mw, double cv, double eta, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_eucken_modified_conductivity_f32(double mw, double cv, double eta, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_eucken_modified_conductivity_f32((float)mw, (float)cv, (float)eta, out, detail);
}
int32_t rm_cobol_joback_cp_f32(const float *sums, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_cp_f32(const float *sums, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_cp_f32(sums, (float)t, out, detail);
}
int32_t rm_cobol_joback_gf_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_gf_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_gf_f32((float)sum, out, detail);
}
int32_t rm_cobol_joback_hf_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_hf_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_hf_f32((float)sum, out, detail);
}
int32_t rm_cobol_joback_hfus_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_hfus_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_hfus_f32((float)sum, out, detail);
}
int32_t rm_cobol_joback_hvap_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_hvap_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_hvap_f32((float)sum, out, detail);
}
int32_t rm_cobol_joback_pc_f32(double atoms, double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_pc_f32(double atoms, double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_pc_f32((float)atoms, (float)sum, out, detail);
}
int32_t rm_cobol_joback_tb_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_tb_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_tb_f32((float)sum, out, detail);
}
int32_t rm_cobol_joback_tc_f32(double tb, double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_tc_f32(double tb, double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_tc_f32((float)tb, (float)sum, out, detail);
}
int32_t rm_cobol_joback_tm_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_tm_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_tm_f32((float)sum, out, detail);
}
int32_t rm_cobol_joback_vc_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_vc_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_vc_f32((float)sum, out, detail);
}
int32_t rm_cobol_joback_viscosity_f32(double mw, const float *sums, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_joback_viscosity_f32(double mw, const float *sums, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_joback_viscosity_f32((float)mw, sums, (float)t, out, detail);
}
int32_t rm_cobol_lee_kesler_acentric_f32(double tc, double pc, double tb, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_lee_kesler_acentric_f32(double tc, double pc, double tb, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_lee_kesler_acentric_f32((float)tc, (float)pc, (float)tb, out, detail);
}
int32_t rm_cobol_lee_kesler_pressure_f32(double tc, double pc, double omega, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_lee_kesler_pressure_f32(double tc, double pc, double omega, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_lee_kesler_pressure_f32((float)tc, (float)pc, (float)omega, (float)t, out, detail);
}
int32_t rm_cobol_letsou_stiel_viscosity_f32(double tc, double pc, double omega, double mw, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_letsou_stiel_viscosity_f32(double tc, double pc, double omega, double mw, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_letsou_stiel_viscosity_f32((float)tc, (float)pc, (float)omega, (float)mw, (float)t, out, detail);
}
int32_t rm_cobol_lydersen_pc_f32(double mw, double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_lydersen_pc_f32(double mw, double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_lydersen_pc_f32((float)mw, (float)sum, out, detail);
}
int32_t rm_cobol_lydersen_tc_f32(double tb, double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_lydersen_tc_f32(double tb, double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_lydersen_tc_f32((float)tb, (float)sum, out, detail);
}
int32_t rm_cobol_lydersen_vc_f32(double sum, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_lydersen_vc_f32(double sum, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_lydersen_vc_f32((float)sum, out, detail);
}
int32_t rm_cobol_nasa7_cp_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_nasa7_cp_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_nasa7_cp_r_f32(a, (float)t, out, detail);
}
int32_t rm_cobol_nasa7_h_rt_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_nasa7_h_rt_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_nasa7_h_rt_f32(a, (float)t, out, detail);
}
int32_t rm_cobol_nasa7_s_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_nasa7_s_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_nasa7_s_r_f32(a, (float)t, out, detail);
}
int32_t rm_cobol_nasa9_cp_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_nasa9_cp_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_nasa9_cp_r_f32(a, (float)t, out, detail);
}
int32_t rm_cobol_nasa9_h_rt_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_nasa9_h_rt_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_nasa9_h_rt_f32(a, (float)t, out, detail);
}
int32_t rm_cobol_nasa9_s_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_nasa9_s_r_f32(const float *a, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_nasa9_s_r_f32(a, (float)t, out, detail);
}
int32_t rm_cobol_pitzer_enthalpy_f32(double tc, double omega, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_pitzer_enthalpy_f32(double tc, double omega, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_pitzer_enthalpy_f32((float)tc, (float)omega, (float)t, out, detail);
}
int32_t rm_cobol_rackett_volume_f32(double tc, double pc, double zra, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_rackett_volume_f32(double tc, double pc, double zra, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_rackett_volume_f32((float)tc, (float)pc, (float)zra, (float)t, out, detail);
}
int32_t rm_cobol_rackett_volume_ref_f32(double tc, double zra, double t_ref, double v_ref, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_rackett_volume_ref_f32(double tc, double zra, double t_ref, double v_ref, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_rackett_volume_ref_f32((float)tc, (float)zra, (float)t_ref, (float)v_ref, (float)t, out, detail);
}
int32_t rm_cobol_record_eval_f32(const RmChempropsRecord *record, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_record_eval_f32(const RmChempropsRecord *record, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_record_eval_f32(record, (float)t, out, detail);
}
int32_t rm_cobol_riedel_enthalpy_f32(double tc, double pc, double tb, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_riedel_enthalpy_f32(double tc, double pc, double tb, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_riedel_enthalpy_f32((float)tc, (float)pc, (float)tb, out, detail);
}
int32_t rm_cobol_sato_riedel_conductivity_f32(double tc, double tb, double mw, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_sato_riedel_conductivity_f32(double tc, double tb, double mw, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_sato_riedel_conductivity_f32((float)tc, (float)tb, (float)mw, (float)t, out, detail);
}
int32_t rm_cobol_shomate_cp_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_shomate_cp_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_shomate_cp_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_shomate_enthalpy_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_shomate_enthalpy_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_shomate_enthalpy_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_shomate_entropy_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_shomate_entropy_f32(const float *c, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_shomate_entropy_f32(c, (float)t, out, detail);
}
int32_t rm_cobol_wagner36_pressure_f32(const float *coef, double tc, double pc, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_wagner36_pressure_f32(const float *coef, double tc, double pc, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_wagner36_pressure_f32(coef, (float)tc, (float)pc, (float)t, out, detail);
}
int32_t rm_cobol_wagner_pressure_f32(const float *coef, double tc, double pc, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_wagner_pressure_f32(const float *coef, double tc, double pc, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_wagner_pressure_f32(coef, (float)tc, (float)pc, (float)t, out, detail);
}
int32_t rm_cobol_watson_enthalpy_f32(double tc, double t_ref, double h_ref, double n, double t, float *out, RmChempropsErrorDetail *detail);
int32_t rm_cobol_watson_enthalpy_f32(double tc, double t_ref, double h_ref, double n, double t, float *out, RmChempropsErrorDetail *detail) {
    return rm_chemprops_watson_enthalpy_f32((float)tc, (float)t_ref, (float)h_ref, (float)n, (float)t, out, detail);
}
