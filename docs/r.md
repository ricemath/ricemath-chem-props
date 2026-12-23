# R bindings

Load `ricemathchemprops` before calling these functions.


## Inverse functions and mixture rules

### `wagner_temperature`

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
wagner_temperature(c(-7.8, 1.6, -2.1, -2.9), 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `wagner36_temperature`

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
wagner36_temperature(c(-7.8, 1.6, -2.1, -2.9), 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `dippr_100_temperature`

`dippr_100_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
dippr_100_temperature(c(2.0, 0.5, 0.0, 0.0, 0.0), 127.0, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `dippr_101_temperature`

`dippr_101_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
dippr_101_temperature(c(1.0, -100.0, 0.0, 0.0, 0.0), 1.8221188003905089, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `dippr_102_temperature`

`dippr_102_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
dippr_102_temperature(c(1.0, 1.0, 0.0, 0.0), 250.0, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `dippr_104_temperature`

`dippr_104_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
dippr_104_temperature(c(1.0, 100.0, 0.0, 0.0, 0.0), 1.4, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `dippr_105_temperature`

`dippr_105_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
dippr_105_temperature(c(1.0, 0.25, 600.0, 0.3), 13.008606632701007, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `dippr_106_temperature`

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
dippr_106_temperature(c(0.5, 0.3, 0.0, 0.0, 0.0), 600.0, 0.4253486341099755, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `dippr_107_temperature`

`dippr_107_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```r
dippr_107_temperature(c(1.0, 100.0, 500.0, 0.0, 300.0), 31.408731935228438, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `kay_tc`

`kay_tc(x, tc)`

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```r
kay_tc(c(0.25, 0.75), c(400.0, 520.0))
```

Result (six decimal places): `490.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `kay_pc`

`kay_pc(x, pc)`

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```r
kay_pc(c(0.25, 0.75), c(4000000.0, 3100000.0))
```

Result (six decimal places): `3325000.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `kay_omega`

`kay_omega(x, omega)`

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```r
kay_omega(c(0.25, 0.75), c(0.1, 0.3))
```

Result (six decimal places): `0.250000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `lorentz_sigma`

`lorentz_sigma(sigma_i, sigma_j)`

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```r
lorentz_sigma(3.0, 4.0)
```

Result (six decimal places): `3.500000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

### `berthelot_epsilon`

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```r
berthelot_epsilon(100.0, 400.0, 0.0)
```

Result (six decimal places): `200.000000`. R numbers use double precision. A separate f32 function is not offered. Invalid input signals `chemprops_error`.

