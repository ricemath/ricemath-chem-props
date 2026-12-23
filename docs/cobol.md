# COBOL bindings

Compile examples with `cobc -x -free -fstatic-call -Icobol/copy`, and link the C library. For f32 calls also compile and link `cobol/src/f32.c`.


## Inverse functions and mixture rules

### `wagner_temperature`

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-coef-area.
   02 v-coef usage comp-2 occurs 4.
01 v-tc usage comp-2.
01 v-pc usage comp-2.
01 v-p usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move -7.8 to v-coef(1)
    move 1.6 to v-coef(2)
    move -2.1 to v-coef(3)
    move -2.9 to v-coef(4)
    move 560.0 to v-tc
    move 4500000.0 to v-pc
    move 302.9397268897334 to v-p
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_wagner_temperature" using
        by reference v-coef(1)
        by value v-tc
        by value v-pc
        by value v-p
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_wagner_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `wagner36_temperature`

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-coef-area.
   02 v-coef usage comp-2 occurs 4.
01 v-tc usage comp-2.
01 v-pc usage comp-2.
01 v-p usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move -7.8 to v-coef(1)
    move 1.6 to v-coef(2)
    move -2.1 to v-coef(3)
    move -2.9 to v-coef(4)
    move 560.0 to v-tc
    move 4500000.0 to v-pc
    move 463.5082105653022 to v-p
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_wagner36_temperature" using
        by reference v-coef(1)
        by value v-tc
        by value v-pc
        by value v-p
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_wagner36_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_100_temperature`

`dippr_100_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-c-area.
   02 v-c usage comp-2 occurs 5.
01 v-y usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move 2.0 to v-c(1)
    move 0.5 to v-c(2)
    move 0.0 to v-c(3)
    move 0.0 to v-c(4)
    move 0.0 to v-c(5)
    move 127.0 to v-y
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_dippr_100_temperature" using
        by reference v-c(1)
        by value v-y
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_100_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_101_temperature`

`dippr_101_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-c-area.
   02 v-c usage comp-2 occurs 5.
01 v-y usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move 1.0 to v-c(1)
    move -100.0 to v-c(2)
    move 0.0 to v-c(3)
    move 0.0 to v-c(4)
    move 0.0 to v-c(5)
    move 1.8221188003905089 to v-y
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_dippr_101_temperature" using
        by reference v-c(1)
        by value v-y
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_101_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_102_temperature`

`dippr_102_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-c-area.
   02 v-c usage comp-2 occurs 4.
01 v-y usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move 1.0 to v-c(1)
    move 1.0 to v-c(2)
    move 0.0 to v-c(3)
    move 0.0 to v-c(4)
    move 250.0 to v-y
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_dippr_102_temperature" using
        by reference v-c(1)
        by value v-y
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_102_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_104_temperature`

`dippr_104_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-c-area.
   02 v-c usage comp-2 occurs 5.
01 v-y usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move 1.0 to v-c(1)
    move 100.0 to v-c(2)
    move 0.0 to v-c(3)
    move 0.0 to v-c(4)
    move 0.0 to v-c(5)
    move 1.4 to v-y
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_dippr_104_temperature" using
        by reference v-c(1)
        by value v-y
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_104_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_105_temperature`

`dippr_105_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-c-area.
   02 v-c usage comp-2 occurs 4.
01 v-y usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move 1.0 to v-c(1)
    move 0.25 to v-c(2)
    move 600.0 to v-c(3)
    move 0.3 to v-c(4)
    move 13.008606632701007 to v-y
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_dippr_105_temperature" using
        by reference v-c(1)
        by value v-y
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_105_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_106_temperature`

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-c-area.
   02 v-c usage comp-2 occurs 5.
01 v-tc usage comp-2.
01 v-y usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move 0.5 to v-c(1)
    move 0.3 to v-c(2)
    move 0.0 to v-c(3)
    move 0.0 to v-c(4)
    move 0.0 to v-c(5)
    move 600.0 to v-tc
    move 0.4253486341099755 to v-y
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_dippr_106_temperature" using
        by reference v-c(1)
        by value v-tc
        by value v-y
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_106_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `dippr_107_temperature`

`dippr_107_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-c-area.
   02 v-c usage comp-2 occurs 5.
01 v-y usage comp-2.
01 v-t-lo usage comp-2.
01 v-t-hi usage comp-2.
procedure division.
    move 1.0 to v-c(1)
    move 100.0 to v-c(2)
    move 500.0 to v-c(3)
    move 0.0 to v-c(4)
    move 300.0 to v-c(5)
    move 31.408731935228438 to v-y
    move 200.0 to v-t-lo
    move 450.0 to v-t-hi
    call "rm_chemprops_dippr_107_temperature" using
        by reference v-c(1)
        by value v-y
        by value v-t-lo
        by value v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `250.000000`. For f32, use `rm_cobol_dippr_107_temperature_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `kay_tc`

`kay_tc(x, tc)`

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-x-area.
   02 v-x usage comp-2 occurs 2.
01 v-x-len usage binary-double unsigned.
01 v-tc-area.
   02 v-tc usage comp-2 occurs 2.
01 v-tc-len usage binary-double unsigned.
procedure division.
    move 0.25 to v-x(1)
    move 0.75 to v-x(2)
    move 2 to v-x-len
    move 400.0 to v-tc(1)
    move 520.0 to v-tc(2)
    move 2 to v-tc-len
    call "rm_chemprops_kay_tc" using
        by reference v-x(1)
        by value v-x-len
        by reference v-tc(1)
        by value v-tc-len
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `490.000000`. For f32, use `rm_cobol_kay_tc_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `kay_pc`

`kay_pc(x, pc)`

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-x-area.
   02 v-x usage comp-2 occurs 2.
01 v-x-len usage binary-double unsigned.
01 v-pc-area.
   02 v-pc usage comp-2 occurs 2.
01 v-pc-len usage binary-double unsigned.
procedure division.
    move 0.25 to v-x(1)
    move 0.75 to v-x(2)
    move 2 to v-x-len
    move 4000000.0 to v-pc(1)
    move 3100000.0 to v-pc(2)
    move 2 to v-pc-len
    call "rm_chemprops_kay_pc" using
        by reference v-x(1)
        by value v-x-len
        by reference v-pc(1)
        by value v-pc-len
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `3325000.000000`. For f32, use `rm_cobol_kay_pc_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `kay_omega`

`kay_omega(x, omega)`

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-x-area.
   02 v-x usage comp-2 occurs 2.
01 v-x-len usage binary-double unsigned.
01 v-omega-area.
   02 v-omega usage comp-2 occurs 2.
01 v-omega-len usage binary-double unsigned.
procedure division.
    move 0.25 to v-x(1)
    move 0.75 to v-x(2)
    move 2 to v-x-len
    move 0.1 to v-omega(1)
    move 0.3 to v-omega(2)
    move 2 to v-omega-len
    call "rm_chemprops_kay_omega" using
        by reference v-x(1)
        by value v-x-len
        by reference v-omega(1)
        by value v-omega-len
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `0.250000`. For f32, use `rm_cobol_kay_omega_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `lorentz_sigma`

`lorentz_sigma(sigma_i, sigma_j)`

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-sigma-i usage comp-2.
01 v-sigma-j usage comp-2.
procedure division.
    move 3.0 to v-sigma-i
    move 4.0 to v-sigma-j
    call "rm_chemprops_lorentz_sigma" using
        by value v-sigma-i
        by value v-sigma-j
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `3.500000`. For f32, use `rm_cobol_lorentz_sigma_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

### `berthelot_epsilon`

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```cobol
identification division.
program-id. example-call.
data division.
working-storage section.
copy RMCPDET.
01 result-value usage comp-2.
01 shown-result pic -(12)9.999999.
01 status-code usage binary-long.
01 v-eps-i usage comp-2.
01 v-eps-j usage comp-2.
01 v-k-ij usage comp-2.
procedure division.
    move 100.0 to v-eps-i
    move 400.0 to v-eps-j
    move 0.0 to v-k-ij
    call "rm_chemprops_berthelot_epsilon" using
        by value v-eps-i
        by value v-eps-j
        by value v-k-ij
        by reference result-value RM-DETAIL
        returning status-code
    end-call
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

Result (six decimal places): `200.000000`. For f32, use `rm_cobol_berthelot_epsilon_f32` from `cobol/src/f32.c`: COMP-1 arrays and output, promoted double scalar arguments. Status zero means success; outputs are only valid on success.

