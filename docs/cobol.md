# COBOL bindings

Compile examples with `cobc -x -free -fstatic-call -Icobol/copy`, and link the C library. For f32 calls also compile and link `cobol/src/f32.c`.


## Inverse functions and mixture rules

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.
Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

Use this common program setup, followed by one call below and the common finish.
All examples use double precision. Each call shows its output after rounding to six decimal places.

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
01 v-t-lo usage comp-2 value 200.0.
01 v-t-hi usage comp-2 value 450.0.
01 v-c-area.
   02 v-c usage comp-2 occurs 5 value 0.0.
01 v-y usage comp-2.
01 v-x-area.
   02 v-x usage comp-2 occurs 2.
01 v-x-len usage binary-double unsigned value 2.
01 v-tc-area.
   02 v-tc-values usage comp-2 occurs 2.
01 v-tc-len usage binary-double unsigned value 2.
01 v-pc-area.
   02 v-pc-values usage comp-2 occurs 2.
01 v-pc-len usage binary-double unsigned value 2.
01 v-omega-area.
   02 v-omega usage comp-2 occurs 2.
01 v-omega-len usage binary-double unsigned value 2.
01 v-sigma-i usage comp-2.
01 v-sigma-j usage comp-2.
01 v-eps-i usage comp-2.
01 v-eps-j usage comp-2.
01 v-k-ij usage comp-2.
procedure division.
```

Common finish:

```cobol
    if status-code not = 0
        move 1 to return-code
        stop run
    end-if
    compute shown-result rounded = result-value
    display function trim(shown-result)
    stop run.
```

For f32, replace `rm_chemprops_` with `rm_cobol_` and append `_f32`. Link `cobol/src/f32.c`, use COMP-1 arrays and output, and keep scalar arguments as promoted doubles. Status zero means success; outputs are valid on success.

### `wagner_temperature`

```cobol
    move -7.8 to v-coef(1)
    move 1.6 to v-coef(2)
    move -2.1 to v-coef(3)
    move -2.9 to v-coef(4)
    move 560.0 to v-tc
    move 4500000.0 to v-pc
    move 302.9397268897334 to v-p
    call "rm_chemprops_wagner_temperature" using
        by reference v-coef(1)
        by value v-tc v-pc v-p v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `wagner36_temperature`

```cobol
    move -7.8 to v-coef(1)
    move 1.6 to v-coef(2)
    move -2.1 to v-coef(3)
    move -2.9 to v-coef(4)
    move 560.0 to v-tc
    move 4500000.0 to v-pc
    move 463.5082105653022 to v-p
    call "rm_chemprops_wagner36_temperature" using
        by reference v-coef(1)
        by value v-tc v-pc v-p v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_100_temperature`

```cobol
    move 2.0 to v-c(1)
    move 0.5 to v-c(2)
    move 127.0 to v-y
    call "rm_chemprops_dippr_100_temperature" using
        by reference v-c(1)
        by value v-y v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_101_temperature`

```cobol
    move 1.0 to v-c(1)
    move -100.0 to v-c(2)
    move 1.8221188003905089 to v-y
    call "rm_chemprops_dippr_101_temperature" using
        by reference v-c(1)
        by value v-y v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_102_temperature`

```cobol
    move 1.0 to v-c(1)
    move 1.0 to v-c(2)
    move 250.0 to v-y
    call "rm_chemprops_dippr_102_temperature" using
        by reference v-c(1)
        by value v-y v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_104_temperature`

```cobol
    move 1.0 to v-c(1)
    move 100.0 to v-c(2)
    move 1.4 to v-y
    call "rm_chemprops_dippr_104_temperature" using
        by reference v-c(1)
        by value v-y v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_105_temperature`

```cobol
    move 1.0 to v-c(1)
    move 0.25 to v-c(2)
    move 600.0 to v-c(3)
    move 0.3 to v-c(4)
    move 13.008606632701007 to v-y
    call "rm_chemprops_dippr_105_temperature" using
        by reference v-c(1)
        by value v-y v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_106_temperature`

```cobol
    move 0.5 to v-c(1)
    move 0.3 to v-c(2)
    move 600.0 to v-tc
    move 0.4253486341099755 to v-y
    call "rm_chemprops_dippr_106_temperature" using
        by reference v-c(1)
        by value v-tc v-y v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_107_temperature`

```cobol
    move 1.0 to v-c(1)
    move 100.0 to v-c(2)
    move 500.0 to v-c(3)
    move 300.0 to v-c(5)
    move 31.408731935228438 to v-y
    call "rm_chemprops_dippr_107_temperature" using
        by reference v-c(1)
        by value v-y v-t-lo v-t-hi
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `kay_tc`

```cobol
    move 0.25 to v-x(1)
    move 0.75 to v-x(2)
    move 400.0 to v-tc-values(1)
    move 520.0 to v-tc-values(2)
    call "rm_chemprops_kay_tc" using
        by reference v-x(1)
        by value v-x-len
        by reference v-tc-values(1)
        by value v-tc-len
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.



Result (six decimal places): `490.000000`.

### `kay_pc`

```cobol
    move 0.25 to v-x(1)
    move 0.75 to v-x(2)
    move 4000000.0 to v-pc-values(1)
    move 3100000.0 to v-pc-values(2)
    call "rm_chemprops_kay_pc" using
        by reference v-x(1)
        by value v-x-len
        by reference v-pc-values(1)
        by value v-pc-len
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.



Result (six decimal places): `3325000.000000`.

### `kay_omega`

```cobol
    move 0.25 to v-x(1)
    move 0.75 to v-x(2)
    move 0.1 to v-omega(1)
    move 0.3 to v-omega(2)
    call "rm_chemprops_kay_omega" using
        by reference v-x(1)
        by value v-x-len
        by reference v-omega(1)
        by value v-omega-len
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.



Result (six decimal places): `0.250000`.

### `lorentz_sigma`

```cobol
    move 3.0 to v-sigma-i
    move 4.0 to v-sigma-j
    call "rm_chemprops_lorentz_sigma" using
        by value v-sigma-i v-sigma-j
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.



Result (six decimal places): `3.500000`.

### `berthelot_epsilon`

```cobol
    move 100.0 to v-eps-i
    move 400.0 to v-eps-j
    move 0.0 to v-k-ij
    call "rm_chemprops_berthelot_epsilon" using
        by value v-eps-i v-eps-j v-k-ij
        by reference result-value RM-DETAIL
        returning status-code
    end-call
```

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.



Result (six decimal places): `200.000000`.


## Numbers with an uncertainty

The plain calls above do not change. Plain calls do not change in signature, types, diagnostics,
result bits or dependencies. For a call with an uncertainty, add three copybooks:
`RMCPUNC` (working storage), `RMCPUNL` (linkage section) and `RMCPUNP` (the procedure
paragraphs). Each scalar function has a paragraph with the same name and the ending `-U`, for
example `JOBACK-TB-U`. The paragraph calls the C `_propagate` function. All tables are
passed by reference.

Plain call and call with an uncertainty, side by side:

```cobol
      *> plain
           CALL "rm_chemprops_joback_tb" USING BY VALUE SUM-IN
               BY REFERENCE PLAIN-OUT RM-DETAIL RETURNING RC
      *> with an uncertainty: inputs in plain order
           MOVE SUM-IN TO RMU-X(1)
           MOVE 1.0 TO RMU-U(1)
           PERFORM JOBACK-TB-U
```

After the paragraph, read `RMU-RC` (status; on an error `RM-DETAIL-FIELD` is `std_dev` for an
invalid deviation), `RMU-VALUE`, `RMU-STD-DEV`, `RMU-GRAD(1)` to `RMU-GRAD(n)` and `RMU-NOTE`.
Set `RMU-U(i)` to 0 for an exact input. A temperature deviation is a difference in K. With no
correlation the inputs are independent. For a correlation, set `RMU-USE-CORR` to 1 and fill
`RMU-R((i - 1) * n + j)` in row-major order.

`RMU-NOTE` is 0, or a kind plus 256 times (the input position from 1). Check it after every call,
also when the status is 0: kind 1 (`near_limit`) is a warning that an input interval of two
standard deviations leaves its range. `PERFORM NOTE-TEXT-U` puts the text of the note in
`RMU-NOTE-TEXT`. The example `cobol/test/uncertain-note.cob` checks this; `cobol/test/uncertain.cob`
compares every paragraph with `tests/data/uncertain_reference.tsv`.
