# Wrappers of the C library. Each checks its inputs in R, then makes one .Call.

cg_tc <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 0L, c(.num(sum, 1, "sum"))))
}

cg_pc <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 1L, c(.num(sum, 1, "sum"))))
}

cg_vc <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 2L, c(.num(sum, 1, "sum"))))
}

cg_tb <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 3L, c(.num(sum, 1, "sum"))))
}

cg_tm <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 4L, c(.num(sum, 1, "sum"))))
}

cg_omega <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 5L, c(.num(sum, 1, "sum"))))
}

rackett_volume <- function(tc, pc, zra, t) {
  .chem_value(.Call(C_chemprops_call, 6L, c(.num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(zra, 1, "zra"), .num(t, 1, "t"))))
}

rackett_volume_ref <- function(tc, zra, t_ref, v_ref, t) {
  .chem_value(.Call(C_chemprops_call, 7L, c(.num(tc, 1, "tc"), .num(zra, 1, "zra"), .num(t_ref, 1, "t_ref"), .num(v_ref, 1, "v_ref"), .num(t, 1, "t"))))
}

costald_volume <- function(tc, v_star, omega, t) {
  .chem_value(.Call(C_chemprops_call, 8L, c(.num(tc, 1, "tc"), .num(v_star, 1, "v_star"), .num(omega, 1, "omega"), .num(t, 1, "t"))))
}

dippr_100 <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 9L, c(.num(c, 5, "c"), .num(t, 1, "t"))))
}

dippr_101 <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 10L, c(.num(c, 5, "c"), .num(t, 1, "t"))))
}

dippr_104 <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 11L, c(.num(c, 5, "c"), .num(t, 1, "t"))))
}

dippr_107 <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 12L, c(.num(c, 5, "c"), .num(t, 1, "t"))))
}

dippr_102 <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 13L, c(.num(c, 4, "c"), .num(t, 1, "t"))))
}

dippr_105 <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 14L, c(.num(c, 4, "c"), .num(t, 1, "t"))))
}

dippr_106 <- function(c, tc, t) {
  .chem_value(.Call(C_chemprops_call, 15L, c(.num(c, 5, "c"), .num(tc, 1, "tc"), .num(t, 1, "t"))))
}

joback_tb <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 16L, c(.num(sum, 1, "sum"))))
}

joback_tm <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 17L, c(.num(sum, 1, "sum"))))
}

joback_vc <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 18L, c(.num(sum, 1, "sum"))))
}

joback_hf <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 19L, c(.num(sum, 1, "sum"))))
}

joback_gf <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 20L, c(.num(sum, 1, "sum"))))
}

joback_hvap <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 21L, c(.num(sum, 1, "sum"))))
}

joback_hfus <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 22L, c(.num(sum, 1, "sum"))))
}

joback_tc <- function(tb, sum) {
  .chem_value(.Call(C_chemprops_call, 23L, c(.num(tb, 1, "tb"), .num(sum, 1, "sum"))))
}

joback_pc <- function(atoms, sum) {
  .chem_value(.Call(C_chemprops_call, 24L, c(.num(atoms, 1, "atoms"), .num(sum, 1, "sum"))))
}

joback_cp <- function(sums, t) {
  .chem_value(.Call(C_chemprops_call, 25L, c(.num(sums, 4, "sums"), .num(t, 1, "t"))))
}

joback_viscosity <- function(mw, sums, t) {
  .chem_value(.Call(C_chemprops_call, 26L, c(.num(mw, 1, "mw"), .num(sums, 2, "sums"), .num(t, 1, "t"))))
}

lydersen_tc <- function(tb, sum) {
  .chem_value(.Call(C_chemprops_call, 27L, c(.num(tb, 1, "tb"), .num(sum, 1, "sum"))))
}

lydersen_pc <- function(mw, sum) {
  .chem_value(.Call(C_chemprops_call, 28L, c(.num(mw, 1, "mw"), .num(sum, 1, "sum"))))
}

lydersen_vc <- function(sum) {
  .chem_value(.Call(C_chemprops_call, 29L, c(.num(sum, 1, "sum"))))
}

nasa7_cp_r <- function(a, t) {
  .chem_value(.Call(C_chemprops_call, 30L, c(.num(a, 7, "a"), .num(t, 1, "t"))))
}

nasa7_h_rt <- function(a, t) {
  .chem_value(.Call(C_chemprops_call, 31L, c(.num(a, 7, "a"), .num(t, 1, "t"))))
}

nasa7_s_r <- function(a, t) {
  .chem_value(.Call(C_chemprops_call, 32L, c(.num(a, 7, "a"), .num(t, 1, "t"))))
}

nasa9_cp_r <- function(a, t) {
  .chem_value(.Call(C_chemprops_call, 33L, c(.num(a, 9, "a"), .num(t, 1, "t"))))
}

nasa9_h_rt <- function(a, t) {
  .chem_value(.Call(C_chemprops_call, 34L, c(.num(a, 9, "a"), .num(t, 1, "t"))))
}

nasa9_s_r <- function(a, t) {
  .chem_value(.Call(C_chemprops_call, 35L, c(.num(a, 9, "a"), .num(t, 1, "t"))))
}

shomate_cp <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 36L, c(.num(c, 8, "c"), .num(t, 1, "t"))))
}

shomate_enthalpy <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 37L, c(.num(c, 8, "c"), .num(t, 1, "t"))))
}

shomate_entropy <- function(c, t) {
  .chem_value(.Call(C_chemprops_call, 38L, c(.num(c, 8, "c"), .num(t, 1, "t"))))
}

letsou_stiel_viscosity <- function(tc, pc, omega, mw, t) {
  .chem_value(.Call(C_chemprops_call, 39L, c(.num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(omega, 1, "omega"), .num(mw, 1, "mw"), .num(t, 1, "t"))))
}

chapman_enskog_viscosity <- function(mw, sigma, eps_k, t) {
  .chem_value(.Call(C_chemprops_call, 40L, c(.num(mw, 1, "mw"), .num(sigma, 1, "sigma"), .num(eps_k, 1, "eps_k"), .num(t, 1, "t"))))
}

sato_riedel_conductivity <- function(tc, tb, mw, t) {
  .chem_value(.Call(C_chemprops_call, 41L, c(.num(tc, 1, "tc"), .num(tb, 1, "tb"), .num(mw, 1, "mw"), .num(t, 1, "t"))))
}

eucken_conductivity <- function(mw, cv, eta) {
  .chem_value(.Call(C_chemprops_call, 42L, c(.num(mw, 1, "mw"), .num(cv, 1, "cv"), .num(eta, 1, "eta"))))
}

eucken_modified_conductivity <- function(mw, cv, eta) {
  .chem_value(.Call(C_chemprops_call, 43L, c(.num(mw, 1, "mw"), .num(cv, 1, "cv"), .num(eta, 1, "eta"))))
}

antoine_pressure <- function(a, b, c, t) {
  .chem_value(.Call(C_chemprops_call, 44L, c(.num(a, 1, "a"), .num(b, 1, "b"), .num(c, 1, "c"), .num(t, 1, "t"))))
}

antoine_temperature <- function(a, b, c, p) {
  .chem_value(.Call(C_chemprops_call, 45L, c(.num(a, 1, "a"), .num(b, 1, "b"), .num(c, 1, "c"), .num(p, 1, "p"))))
}

wagner_pressure <- function(coef, tc, pc, t) {
  .chem_value(.Call(C_chemprops_call, 46L, c(.num(coef, 4, "coef"), .num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(t, 1, "t"))))
}

wagner36_pressure <- function(coef, tc, pc, t) {
  .chem_value(.Call(C_chemprops_call, 47L, c(.num(coef, 4, "coef"), .num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(t, 1, "t"))))
}

lee_kesler_pressure <- function(tc, pc, omega, t) {
  .chem_value(.Call(C_chemprops_call, 48L, c(.num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(omega, 1, "omega"), .num(t, 1, "t"))))
}

ambrose_walton_pressure <- function(tc, pc, omega, t) {
  .chem_value(.Call(C_chemprops_call, 49L, c(.num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(omega, 1, "omega"), .num(t, 1, "t"))))
}

acentric_factor <- function(pc, psat) {
  .chem_value(.Call(C_chemprops_call, 50L, c(.num(pc, 1, "pc"), .num(psat, 1, "psat"))))
}

lee_kesler_acentric <- function(tc, pc, tb) {
  .chem_value(.Call(C_chemprops_call, 51L, c(.num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(tb, 1, "tb"))))
}

riedel_enthalpy <- function(tc, pc, tb) {
  .chem_value(.Call(C_chemprops_call, 52L, c(.num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(tb, 1, "tb"))))
}

chen_enthalpy <- function(tc, pc, tb) {
  .chem_value(.Call(C_chemprops_call, 53L, c(.num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(tb, 1, "tb"))))
}

watson_enthalpy <- function(tc, t_ref, h_ref, n, t) {
  .chem_value(.Call(C_chemprops_call, 54L, c(.num(tc, 1, "tc"), .num(t_ref, 1, "t_ref"), .num(h_ref, 1, "h_ref"), .num(n, 1, "n"), .num(t, 1, "t"))))
}

pitzer_enthalpy <- function(tc, omega, t) {
  .chem_value(.Call(C_chemprops_call, 55L, c(.num(tc, 1, "tc"), .num(omega, 1, "omega"), .num(t, 1, "t"))))
}


wagner_temperature <- function(coef, tc, pc, p, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 56L, c(.num(coef, 4, "coef"), .num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(p, 1, "p"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

wagner36_temperature <- function(coef, tc, pc, p, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 57L, c(.num(coef, 4, "coef"), .num(tc, 1, "tc"), .num(pc, 1, "pc"), .num(p, 1, "p"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

dippr_100_temperature <- function(c, y, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 58L, c(.num(c, 5, "c"), .num(y, 1, "y"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

dippr_101_temperature <- function(c, y, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 59L, c(.num(c, 5, "c"), .num(y, 1, "y"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

dippr_102_temperature <- function(c, y, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 60L, c(.num(c, 4, "c"), .num(y, 1, "y"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

dippr_104_temperature <- function(c, y, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 61L, c(.num(c, 5, "c"), .num(y, 1, "y"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

dippr_105_temperature <- function(c, y, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 62L, c(.num(c, 4, "c"), .num(y, 1, "y"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

dippr_106_temperature <- function(c, tc, y, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 63L, c(.num(c, 5, "c"), .num(tc, 1, "tc"), .num(y, 1, "y"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

dippr_107_temperature <- function(c, y, t_lo, t_hi) {
  .chem_value(.Call(C_chemprops_call, 64L, c(.num(c, 5, "c"), .num(y, 1, "y"), .num(t_lo, 1, "t_lo"), .num(t_hi, 1, "t_hi"))))
}

lorentz_sigma <- function(sigma_i, sigma_j) {
  .chem_value(.Call(C_chemprops_call, 65L, c(.num(sigma_i, 1, "sigma_i"), .num(sigma_j, 1, "sigma_j"))))
}

berthelot_epsilon <- function(eps_i, eps_j, k_ij) {
  .chem_value(.Call(C_chemprops_call, 66L, c(.num(eps_i, 1, "eps_i"), .num(eps_j, 1, "eps_j"), .num(k_ij, 1, "k_ij"))))
}

kay_tc <- function(x, tc) {
  .reject_uncertain(x, "x", sys.call())
  .reject_uncertain(tc, "tc", sys.call())
  if (!is.numeric(x)) .input_error("x", "must be numbers", sys.call())
  if (!is.numeric(tc)) .input_error("tc", "must be numbers", sys.call())
  .chem_value(.Call(C_chemprops_kay, 0L, as.numeric(x), as.numeric(tc)))
}

kay_pc <- function(x, pc) {
  .reject_uncertain(x, "x", sys.call())
  .reject_uncertain(pc, "pc", sys.call())
  if (!is.numeric(x)) .input_error("x", "must be numbers", sys.call())
  if (!is.numeric(pc)) .input_error("pc", "must be numbers", sys.call())
  .chem_value(.Call(C_chemprops_kay, 1L, as.numeric(x), as.numeric(pc)))
}

kay_omega <- function(x, omega) {
  .reject_uncertain(x, "x", sys.call())
  .reject_uncertain(omega, "omega", sys.call())
  if (!is.numeric(x)) .input_error("x", "must be numbers", sys.call())
  if (!is.numeric(omega)) .input_error("omega", "must be numbers", sys.call())
  .chem_value(.Call(C_chemprops_kay, 2L, as.numeric(x), as.numeric(omega)))
}
