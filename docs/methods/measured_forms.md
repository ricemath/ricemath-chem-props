# Measured coefficient forms

The starting equation for each entry is its linked plain model. For independent perturbations
with mean zero and variance `s_i^2`, the first-order expansion is
`f(x + delta) = f(x) + sum_i (df/dx_i) delta_i`.
Taking the variance and using independence removes cross terms, giving
`s_y^2 = sum_i ((df/dx_i) s_i)^2`. No new property constants are introduced.

For a smooth scalar function, central slopes at widths h and h/2 have leading errors
proportional to h squared. Combining them as `(4*narrow - wide)/3` cancels that term.
The engine also checks agreement between second-order left and right slopes, tries up to
eight widths, and permits one-sided slopes only at a domain edge. Joback heat capacity
uses its short analytic polynomial gradient through the existing propagation engine. A failed convergence
check gives an unavailable error. Independent contributions are accumulated with hypot.
These numerical checks are local estimates, rather than a proof of differentiability.

Each coefficient and physical scalar input is measured independently; exact inputs are not
varied. Inverse solver bounds stay exact settings. Nominal values use the plain function in
the caller type, bit for bit; derivatives use f64. Within two standard deviations of a domain
edge, the result carries a near-limit warning. Correlated inputs require caller propagation.

## dippr_100_u

Applies the derivation above to [`dippr_100`](dippr.md#dippr_100). Units and nominal errors are those of that model. The test `dippr_100_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_101_u

Applies the derivation above to [`dippr_101`](dippr.md#dippr_101). Units and nominal errors are those of that model. The test `dippr_101_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_102_u

Applies the derivation above to [`dippr_102`](dippr.md#dippr_102). Units and nominal errors are those of that model. The test `dippr_102_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_104_u

Applies the derivation above to [`dippr_104`](dippr.md#dippr_104). Units and nominal errors are those of that model. The test `dippr_104_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_105_u

Applies the derivation above to [`dippr_105`](dippr.md#dippr_105). Units and nominal errors are those of that model. The test `dippr_105_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_106_u

Applies the derivation above to [`dippr_106`](dippr.md#dippr_106). Units and nominal errors are those of that model. The test `dippr_106_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_107_u

Applies the derivation above to [`dippr_107`](dippr.md#dippr_107). Units and nominal errors are those of that model. The test `dippr_107_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## wagner_temperature_u

Applies the derivation above to [`wagner_temperature`](inverse.md#wagner_temperature). Units and nominal errors are those of that model. The test `wagner_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## wagner36_temperature_u

Applies the derivation above to [`wagner36_temperature`](inverse.md#wagner36_temperature). Units and nominal errors are those of that model. The test `wagner36_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_100_temperature_u

Applies the derivation above to [`dippr_100_temperature`](inverse.md#dippr_100_temperature). Units and nominal errors are those of that model. The test `dippr_100_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_101_temperature_u

Applies the derivation above to [`dippr_101_temperature`](inverse.md#dippr_101_temperature). Units and nominal errors are those of that model. The test `dippr_101_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_102_temperature_u

Applies the derivation above to [`dippr_102_temperature`](inverse.md#dippr_102_temperature). Units and nominal errors are those of that model. The test `dippr_102_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_104_temperature_u

Applies the derivation above to [`dippr_104_temperature`](inverse.md#dippr_104_temperature). Units and nominal errors are those of that model. The test `dippr_104_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_105_temperature_u

Applies the derivation above to [`dippr_105_temperature`](inverse.md#dippr_105_temperature). Units and nominal errors are those of that model. The test `dippr_105_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_107_temperature_u

Applies the derivation above to [`dippr_107_temperature`](inverse.md#dippr_107_temperature). Units and nominal errors are those of that model. The test `dippr_107_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## dippr_106_temperature_u

Applies the derivation above to [`dippr_106_temperature`](inverse.md#dippr_106_temperature). Units and nominal errors are those of that model. The test `dippr_106_temperature_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## joback_cp_u

Applies the derivation above to [`joback_cp`](joback.md#joback_cp). Units and nominal errors are those of that model. The test `joback_cp_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## joback_viscosity_u

Applies the derivation above to [`joback_viscosity`](joback.md#joback_viscosity). Units and nominal errors are those of that model. The test `joback_viscosity_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## nasa7_cp_r_u

Applies the derivation above to [`nasa7_cp_r`](nasa.md#nasa7_cp_r). Units and nominal errors are those of that model. The test `nasa7_cp_r_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## nasa7_h_rt_u

Applies the derivation above to [`nasa7_h_rt`](nasa.md#nasa7_h_rt). Units and nominal errors are those of that model. The test `nasa7_h_rt_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## nasa7_s_r_u

Applies the derivation above to [`nasa7_s_r`](nasa.md#nasa7_s_r). Units and nominal errors are those of that model. The test `nasa7_s_r_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## nasa9_cp_r_u

Applies the derivation above to [`nasa9_cp_r`](nasa.md#nasa9_cp_r). Units and nominal errors are those of that model. The test `nasa9_cp_r_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## nasa9_h_rt_u

Applies the derivation above to [`nasa9_h_rt`](nasa.md#nasa9_h_rt). Units and nominal errors are those of that model. The test `nasa9_h_rt_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## nasa9_s_r_u

Applies the derivation above to [`nasa9_s_r`](nasa.md#nasa9_s_r). Units and nominal errors are those of that model. The test `nasa9_s_r_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## shomate_cp_u

Applies the derivation above to [`shomate_cp`](nasa.md#shomate_cp). Units and nominal errors are those of that model. The test `shomate_cp_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## shomate_enthalpy_u

Applies the derivation above to [`shomate_enthalpy`](nasa.md#shomate_enthalpy). Units and nominal errors are those of that model. The test `shomate_enthalpy_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## shomate_entropy_u

Applies the derivation above to [`shomate_entropy`](nasa.md#shomate_entropy). Units and nominal errors are those of that model. The test `shomate_entropy_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## wagner_pressure_u

Applies the derivation above to [`wagner_pressure`](vapor.md#wagner_pressure). Units and nominal errors are those of that model. The test `wagner_pressure_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## wagner36_pressure_u

Applies the derivation above to [`wagner36_pressure`](vapor.md#wagner36_pressure). Units and nominal errors are those of that model. The test `wagner36_pressure_analytic_and_bits` in `tests/uncertain_rest.rs` checks an analytic partial derivative and identical nominal bits.

## group_sum_u

First-order propagation of the bilinear sum `sum a_i b_i` for independent inputs: the variance is `sum (b_i s_ai)^2 + (a_i s_bi)^2`. The value is the plain result. No source is needed; coefficients are caller inputs.

## kay_tc_u

First-order propagation of the bilinear sum `sum a_i b_i` for independent inputs: the variance is `sum (b_i s_ai)^2 + (a_i s_bi)^2`. The value is the plain result. No source is needed; coefficients are caller inputs.

## kay_pc_u

First-order propagation of the bilinear sum `sum a_i b_i` for independent inputs: the variance is `sum (b_i s_ai)^2 + (a_i s_bi)^2`. The value is the plain result. No source is needed; coefficients are caller inputs.

## kay_omega_u

First-order propagation of the bilinear sum `sum a_i b_i` for independent inputs: the variance is `sum (b_i s_ai)^2 + (a_i s_bi)^2`. The value is the plain result. No source is needed; coefficients are caller inputs.
