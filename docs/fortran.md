

# Fortran bindings

Use `iso_c_binding` and `ricemath_chemprops`. Declare `out` as `real(c_double)` and `status` as `integer(c_int32_t)`.

## Inverse functions and mixture rules

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.
Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

The `_f32` subroutine takes `real(c_float)` arrays and scalars. Status zero means success; optional `field` names the bad input. Use `real(c_double)` for the plain call.

### `wagner_temperature`

```fortran
call wagner_temperature([-7.8_c_double, 1.6_c_double, -2.1_c_double, -2.9_c_double], 560.0_c_double, 4500000.0_c_double, 302.9397268897334_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `wagner36_temperature`

```fortran
call wagner36_temperature([-7.8_c_double, 1.6_c_double, -2.1_c_double, -2.9_c_double], 560.0_c_double, 4500000.0_c_double, 463.5082105653022_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_100_temperature`

```fortran
call dippr_100_temperature([2.0_c_double, 0.5_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 127.0_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_101_temperature`

```fortran
call dippr_101_temperature([1.0_c_double, -100.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 1.8221188003905089_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_102_temperature`

```fortran
call dippr_102_temperature([1.0_c_double, 1.0_c_double, 0.0_c_double, 0.0_c_double], 250.0_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_104_temperature`

```fortran
call dippr_104_temperature([1.0_c_double, 100.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 1.4_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_105_temperature`

```fortran
call dippr_105_temperature([1.0_c_double, 0.25_c_double, 600.0_c_double, 0.3_c_double], 13.008606632701007_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_106_temperature`

```fortran
call dippr_106_temperature([0.5_c_double, 0.3_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double], 600.0_c_double, 0.4253486341099755_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_107_temperature`

```fortran
call dippr_107_temperature([1.0_c_double, 100.0_c_double, 500.0_c_double, 0.0_c_double, 300.0_c_double], 31.408731935228438_c_double, 200.0_c_double, 450.0_c_double, out, status)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `kay_tc`

```fortran
call kay_tc([0.25_c_double, 0.75_c_double], [400.0_c_double, 520.0_c_double], out, status)
```

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.



Result (six decimal places): `490.000000`.

### `kay_pc`

```fortran
call kay_pc([0.25_c_double, 0.75_c_double], [4000000.0_c_double, 3100000.0_c_double], out, status)
```

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.



Result (six decimal places): `3325000.000000`.

### `kay_omega`

```fortran
call kay_omega([0.25_c_double, 0.75_c_double], [0.1_c_double, 0.3_c_double], out, status)
```

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.



Result (six decimal places): `0.250000`.

### `lorentz_sigma`

```fortran
call lorentz_sigma(3.0_c_double, 4.0_c_double, out, status)
```

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.



Result (six decimal places): `3.500000`.

### `berthelot_epsilon`

```fortran
call berthelot_epsilon(100.0_c_double, 400.0_c_double, 0.0_c_double, out, status)
```

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.



Result (six decimal places): `200.000000`.


## Example

```fortran
program plain
  use, intrinsic :: iso_c_binding
  use ricemath_chemprops
  implicit none
  real(c_double) :: pressure
  integer(c_int32_t) :: status
  call antoine_pressure(8.07131_c_double, 1730.63_c_double, 233.426_c_double, 300.0_c_double, pressure, status)
end program plain
```

Status zero means success. The call is the same as before.

## Numbers with an uncertainty

Some numbers come from a measurement. The module `ricemath_chemprops_uncertain` adds, for each scalar function, a call with the same name that takes one `measured` number for each plain input, in the same order. A `measured` number holds `value` and `std_dev`. Use `exact(value)` for an input with no deviation. The unit of `std_dev` is the unit of the value; for a temperature it is a difference in kelvin.

```fortran
program both
  use, intrinsic :: iso_c_binding
  use ricemath_chemprops_uncertain
  implicit none
  real(c_double) :: pressure
  type(measured_out) :: m
  integer(c_int32_t) :: status
  ! Plain call, as before.
  call antoine_pressure(8.07131_c_double, 1730.63_c_double, 233.426_c_double, 300.0_c_double, pressure, status)
  ! Measured call: the same name, one measured number for each input.
  call antoine_pressure(exact(8.07131_c_double), exact(1730.63_c_double), exact(233.426_c_double), &
      & measured(300.0_c_double, 0.5_c_double), m, status)
  print *, m%value, m%std_dev, m%gradient(1:m%count)
end program both
```

The output `m` has `value` (the plain result, bit for bit), `std_dev`, `gradient` (one entry for each input, in plain order, `count` entries) and `note`. An optional last argument `corr` is a square matrix of correlations; when it is omitted, the inputs are independent. The variance is the sum over i and j of g(i) g(j) u(i) u(j) r(i,j). If all inputs are exact, `std_dev` is zero.

Notes: always read `note` after a call, also when `status` is zero. `note_text(m)` returns the text: an empty text for no note, `near_limit: <input>` when the interval of two standard deviations of an input leaves its range (the result is still complete), and `unavailable` when the output cannot be given. `note_kind(m)` and `note_position(m)` give the kind and the one-based input position.

Errors: a negative, infinite or NaN `std_dev` gives a nonzero `status` and `field` is `std_dev`. Any other error of the plain call keeps its reason and its `field`. A wrong correlation shape gives `field` equal to `r`.

Plain calls do not change. The specific procedures, their arguments, their types, their results and their error text stay as they are, and the library needs no new dependency for them.
