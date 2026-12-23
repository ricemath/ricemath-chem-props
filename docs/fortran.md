

# Fortran bindings

Use `iso_c_binding` and `ricemath_chemprops`. Declare `out` as `real(c_double)` and `status` as `integer(c_int32_t)`.

## Inverse functions and mixture rules

### `wagner_temperature`

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call wagner_temperature([-7.8_c_double, 1.6_c_double, -2.1_c_double, -2.9_c_double], 560.0_c_double, 4500000.0_c_double, 302.9397268897334_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `wagner36_temperature`

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call wagner36_temperature([-7.8_c_double, 1.6_c_double, -2.1_c_double, -2.9_c_double], 560.0_c_double, 4500000.0_c_double, 463.5082105653022_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `dippr_100_temperature`

`dippr_100_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call dippr_100_temperature([2.0_c_double, 0.5_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 127.0_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `dippr_101_temperature`

`dippr_101_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call dippr_101_temperature([1.0_c_double, -100.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 1.8221188003905089_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `dippr_102_temperature`

`dippr_102_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call dippr_102_temperature([1.0_c_double, 1.0_c_double, 0.0_c_double, 0.0_c_double], 250.0_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `dippr_104_temperature`

`dippr_104_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call dippr_104_temperature([1.0_c_double, 100.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 1.4_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `dippr_105_temperature`

`dippr_105_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call dippr_105_temperature([1.0_c_double, 0.25_c_double, 600.0_c_double, 0.3_c_double], 13.008606632701007_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `dippr_106_temperature`

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call dippr_106_temperature([0.5_c_double, 0.3_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 600.0_c_double, 0.4253486341099755_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `dippr_107_temperature`

`dippr_107_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```fortran
call dippr_107_temperature([1.0_c_double, 100.0_c_double, 500.0_c_double, 0.0_c_double, 300.0_c_double], 31.408731935228438_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Result (six decimal places): `250.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `kay_tc`

`kay_tc(x, tc)`

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```fortran
call kay_tc([0.25_c_double, 0.75_c_double], [400.0_c_double, 520.0_c_double], out, status)
```

Result (six decimal places): `490.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `kay_pc`

`kay_pc(x, pc)`

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```fortran
call kay_pc([0.25_c_double, 0.75_c_double], [4000000.0_c_double, 3100000.0_c_double], out, status)
```

Result (six decimal places): `3325000.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `kay_omega`

`kay_omega(x, omega)`

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```fortran
call kay_omega([0.25_c_double, 0.75_c_double], [0.1_c_double, 0.3_c_double], out, status)
```

Result (six decimal places): `0.250000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `lorentz_sigma`

`lorentz_sigma(sigma_i, sigma_j)`

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```fortran
call lorentz_sigma(3.0_c_double, 4.0_c_double, out, status)
```

Result (six decimal places): `3.500000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `berthelot_epsilon`

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```fortran
call berthelot_epsilon(100.0_c_double, 400.0_c_double, 0.0_c_double, out, status)
```

Result (six decimal places): `200.000000`. The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

