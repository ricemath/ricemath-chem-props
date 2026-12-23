# R bindings

Load `ricemathchemprops` before calling these functions.


## Inverse functions and mixture rules

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.
Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

R numbers use double precision. A separate f32 function is not offered.
Invalid input signals `chemprops_error`; a missing inverse has no value.
Examples print the result to six decimal places.

| Plain call | Inputs | Result unit | Example | Output |
| --- | --- | --- | --- | --- |
| `wagner_temperature(coef, tc, pc, p, t_lo, t_hi)` | `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `wagner_temperature(c(-7.8, 1.6, -2.1, -2.9), 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)` | `250.000000` |
| `wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)` | `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `wagner36_temperature(c(-7.8, 1.6, -2.1, -2.9), 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)` | `250.000000` |
| `dippr_100_temperature(c, y, t_lo, t_hi)` | `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `dippr_100_temperature(c(2.0, 0.5, 0.0, 0.0, 0.0), 127.0, 200.0, 450.0)` | `250.000000` |
| `dippr_101_temperature(c, y, t_lo, t_hi)` | `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `dippr_101_temperature(c(1.0, -100.0, 0.0, 0.0, 0.0), 1.8221188003905089, 200.0, 450.0)` | `250.000000` |
| `dippr_102_temperature(c, y, t_lo, t_hi)` | `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `dippr_102_temperature(c(1.0, 1.0, 0.0, 0.0), 250.0, 200.0, 450.0)` | `250.000000` |
| `dippr_104_temperature(c, y, t_lo, t_hi)` | `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `dippr_104_temperature(c(1.0, 100.0, 0.0, 0.0, 0.0), 1.4, 200.0, 450.0)` | `250.000000` |
| `dippr_105_temperature(c, y, t_lo, t_hi)` | `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `dippr_105_temperature(c(1.0, 0.25, 600.0, 0.3), 13.008606632701007, 200.0, 450.0)` | `250.000000` |
| `dippr_106_temperature(c, tc, y, t_lo, t_hi)` | `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `dippr_106_temperature(c(0.5, 0.3, 0.0, 0.0, 0.0), 600.0, 0.4253486341099755, 200.0, 450.0)` | `250.000000` |
| `dippr_107_temperature(c, y, t_lo, t_hi)` | `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. | K | `dippr_107_temperature(c(1.0, 100.0, 500.0, 0.0, 300.0), 31.408731935228438, 200.0, 450.0)` | `250.000000` |
| `kay_tc(x, tc)` | `x`: nonnegative fractions that sum to one; `tc`: finite caller values. | K | `kay_tc(c(0.25, 0.75), c(400.0, 520.0))` | `490.000000` |
| `kay_pc(x, pc)` | `x`: nonnegative fractions that sum to one; `pc`: finite caller values. | the input pressure unit | `kay_pc(c(0.25, 0.75), c(4000000.0, 3100000.0))` | `3325000.000000` |
| `kay_omega(x, omega)` | `x`: nonnegative fractions that sum to one; `omega`: finite caller values. | dimensionless | `kay_omega(c(0.25, 0.75), c(0.1, 0.3))` | `0.250000` |
| `lorentz_sigma(sigma_i, sigma_j)` | `sigma_i`: finite caller values; `sigma_j`: finite caller values. | the input length unit | `lorentz_sigma(3.0, 4.0)` | `3.500000` |
| `berthelot_epsilon(eps_i, eps_j, k_ij)` | `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. | the input energy or temperature unit | `berthelot_epsilon(100.0, 400.0, 0.0)` | `200.000000` |
