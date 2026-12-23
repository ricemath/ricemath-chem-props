

## Inverse functions and mixture rules

### `wagner_temperature`

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_wagner_temperature" USING coef, tc, pc, p, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_wagner_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `wagner36_temperature`

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_wagner36_temperature" USING coef, tc, pc, p, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_wagner36_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_100_temperature`

`dippr_100_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_dippr_100_temperature" USING c, y, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_100_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_101_temperature`

`dippr_101_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_dippr_101_temperature" USING c, y, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_101_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_102_temperature`

`dippr_102_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_dippr_102_temperature" USING c, y, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_102_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_104_temperature`

`dippr_104_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_dippr_104_temperature" USING c, y, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_104_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_105_temperature`

`dippr_105_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_dippr_105_temperature" USING c, y, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_105_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_106_temperature`

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_dippr_106_temperature" USING c, tc, y, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_106_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_107_temperature`

`dippr_107_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
CALL "rm_chemprops_dippr_107_temperature" USING c, y, t_lo, t_hi, out, detail RETURNING status
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_107_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `kay_tc`

`kay_tc(x, tc)`

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
CALL "rm_chemprops_kay_tc" USING x, tc, out, detail RETURNING status
```

Result (six decimal places): `490.000000`. For f32, use `rm_cobol_kay_tc_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `kay_pc`

`kay_pc(x, pc)`

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
CALL "rm_chemprops_kay_pc" USING x, pc, out, detail RETURNING status
```

Result (six decimal places): `3325000.000000`. For f32, use `rm_cobol_kay_pc_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `kay_omega`

`kay_omega(x, omega)`

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
CALL "rm_chemprops_kay_omega" USING x, omega, out, detail RETURNING status
```

Result (six decimal places): `0.250000`. For f32, use `rm_cobol_kay_omega_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `lorentz_sigma`

`lorentz_sigma(sigma_i, sigma_j)`

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
CALL "rm_chemprops_lorentz_sigma" USING sigma_i, sigma_j, out, detail RETURNING status
```

Result (six decimal places): `3.500000`. For f32, use `rm_cobol_lorentz_sigma_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `berthelot_epsilon`

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
CALL "rm_chemprops_berthelot_epsilon" USING eps_i, eps_j, k_ij, out, detail RETURNING status
```

Result (six decimal places): `200.000000`. For f32, use `rm_cobol_berthelot_epsilon_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

