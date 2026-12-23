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
