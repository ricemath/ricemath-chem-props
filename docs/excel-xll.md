# Excel XLL add-in

## Install

The XLL runs in 64-bit Excel for Windows only. It is not signed and not published.

### Build

Build the XLL with mingw-w64 and the Rust windows-gnu target:

```sh
tools/gate.sh
```

The output is `target/xll/ricemath_chemprops.xll`. The build has no signing step and no certificate placeholder.

### Unblock and load

Do these steps by hand on your computer.

1. Copy the XLL to a trusted folder.
2. The add-in is never code-signed. If the file was downloaded, right-click it, choose Properties, tick Unblock, and select OK.
3. In Excel choose File > Options > Add-ins > Excel Add-ins > Go > Browse, then select the XLL.
4. Windows SmartScreen or Excel may warn that the add-in is unsigned. This is expected; accept it only for a file you built yourself.

## Which route

- The Office.js add-in ([the main Excel page](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md), with a section for every function) works where it exists: web, Mac and Windows.
- The XLL works in Windows desktop Excel only. It needs no web server and is faster on large sheets.
- Both use the same names `CHEMPROPS.<ID>`. Load only one of them.

## Functions

Each function is a user-defined function (UDF) that calls the C function of [docs/c-api.md](c-api.md).
Arguments are plain numbers in the units of the C function, or ranges for coefficient lists.
All coefficients are caller inputs. Enum numbers: the C error kinds are 0 ok, 1 invalid input,
2 no value, 3 null pointer, 4 panic, 5 unknown error; any non-zero kind shows as `#NUM!`.

| Excel name | Arguments and result (units) | C function |
| --- | --- | --- |
| `CHEMPROPS.IS_INCHIKEY` | key ; output is dimensionless (0 or 1) | `rm_chemprops_is_inchikey` |
| `CHEMPROPS.VERSION` | no argument ; the library version as text | `rm_chemprops_version` |
| `CHEMPROPS.CG_TC` | sum ; result in K | `rm_chemprops_cg_tc` |
| `CHEMPROPS.CG_PC` | sum ; result in Pa | `rm_chemprops_cg_pc` |
| `CHEMPROPS.CG_VC` | sum ; result in m^3/mol | `rm_chemprops_cg_vc` |
| `CHEMPROPS.CG_TB` | sum ; result in K | `rm_chemprops_cg_tb` |
| `CHEMPROPS.CG_TM` | sum ; result in K | `rm_chemprops_cg_tm` |
| `CHEMPROPS.CG_OMEGA` | sum ; result in dimensionless | `rm_chemprops_cg_omega` |
| `CHEMPROPS.RACKETT_VOLUME` | tc,pc,zra,t ; result in m^3/mol | `rm_chemprops_rackett_volume` |
| `CHEMPROPS.RACKETT_VOLUME_REF` | tc,zra,t_ref,v_ref,t ; result in m^3/mol | `rm_chemprops_rackett_volume_ref` |
| `CHEMPROPS.COSTALD_VOLUME` | tc,v_star,omega,t ; result in m^3/mol | `rm_chemprops_costald_volume` |
| `CHEMPROPS.DIPPR_100` | c,t ; result in caller coefficient units | `rm_chemprops_dippr_100` |
| `CHEMPROPS.DIPPR_101` | c,t ; result in caller coefficient units | `rm_chemprops_dippr_101` |
| `CHEMPROPS.DIPPR_102` | c,t ; result in caller coefficient units | `rm_chemprops_dippr_102` |
| `CHEMPROPS.DIPPR_104` | c,t ; result in caller coefficient units | `rm_chemprops_dippr_104` |
| `CHEMPROPS.DIPPR_105` | c,t ; result in caller coefficient units | `rm_chemprops_dippr_105` |
| `CHEMPROPS.DIPPR_106` | c,tc,t ; result in caller coefficient units | `rm_chemprops_dippr_106` |
| `CHEMPROPS.DIPPR_107` | c,t ; result in caller coefficient units | `rm_chemprops_dippr_107` |
| `CHEMPROPS.GROUP_SUM` | counts,values ; result in caller contribution units | `rm_chemprops_group_sum` |
| `CHEMPROPS.JOBACK_TB` | sum ; result in K | `rm_chemprops_joback_tb` |
| `CHEMPROPS.JOBACK_TM` | sum ; result in K | `rm_chemprops_joback_tm` |
| `CHEMPROPS.JOBACK_TC` | tb,sum ; result in K | `rm_chemprops_joback_tc` |
| `CHEMPROPS.JOBACK_PC` | atoms,sum ; result in Pa | `rm_chemprops_joback_pc` |
| `CHEMPROPS.JOBACK_VC` | sum ; result in m^3/mol | `rm_chemprops_joback_vc` |
| `CHEMPROPS.JOBACK_HF` | sum ; result in J/mol | `rm_chemprops_joback_hf` |
| `CHEMPROPS.JOBACK_GF` | sum ; result in J/mol | `rm_chemprops_joback_gf` |
| `CHEMPROPS.JOBACK_HVAP` | sum ; result in J/mol | `rm_chemprops_joback_hvap` |
| `CHEMPROPS.JOBACK_HFUS` | sum ; result in J/mol | `rm_chemprops_joback_hfus` |
| `CHEMPROPS.JOBACK_CP` | sums,t ; result in J/(mol K) | `rm_chemprops_joback_cp` |
| `CHEMPROPS.JOBACK_VISCOSITY` | mw,sums,t ; result in Pa s | `rm_chemprops_joback_viscosity` |
| `CHEMPROPS.LYDERSEN_TC` | tb,sum ; result in K | `rm_chemprops_lydersen_tc` |
| `CHEMPROPS.LYDERSEN_PC` | mw,sum ; result in Pa | `rm_chemprops_lydersen_pc` |
| `CHEMPROPS.LYDERSEN_VC` | sum ; result in m^3/mol | `rm_chemprops_lydersen_vc` |
| `CHEMPROPS.NASA7_CP_R` | a,t ; result dimensionless | `rm_chemprops_nasa7_cp_r` |
| `CHEMPROPS.NASA7_H_RT` | a,t ; result dimensionless | `rm_chemprops_nasa7_h_rt` |
| `CHEMPROPS.NASA7_S_R` | a,t ; result dimensionless | `rm_chemprops_nasa7_s_r` |
| `CHEMPROPS.NASA9_CP_R` | a,t ; result dimensionless | `rm_chemprops_nasa9_cp_r` |
| `CHEMPROPS.NASA9_H_RT` | a,t ; result dimensionless | `rm_chemprops_nasa9_h_rt` |
| `CHEMPROPS.NASA9_S_R` | a,t ; result dimensionless | `rm_chemprops_nasa9_s_r` |
| `CHEMPROPS.SHOMATE_CP` | c,t ; result in J/(mol K) | `rm_chemprops_shomate_cp` |
| `CHEMPROPS.SHOMATE_ENTHALPY` | c,t ; result in kJ/mol | `rm_chemprops_shomate_enthalpy` |
| `CHEMPROPS.SHOMATE_ENTROPY` | c,t ; result in J/(mol K) | `rm_chemprops_shomate_entropy` |
| `CHEMPROPS.LETSOU_STIEL_VISCOSITY` | tc,pc,omega,mw,t ; result in Pa s | `rm_chemprops_letsou_stiel_viscosity` |
| `CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY` | mw,sigma,eps_k,t ; result in Pa s | `rm_chemprops_chapman_enskog_viscosity` |
| `CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY` | tc,tb,mw,t ; result in W/(m K) | `rm_chemprops_sato_riedel_conductivity` |
| `CHEMPROPS.EUCKEN_CONDUCTIVITY` | mw,cv,eta ; result in W/(m K) | `rm_chemprops_eucken_conductivity` |
| `CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY` | mw,cv,eta ; result in W/(m K) | `rm_chemprops_eucken_modified_conductivity` |
| `CHEMPROPS.ANTOINE_PRESSURE` | a,b,c,t ; result in Pa | `rm_chemprops_antoine_pressure` |
| `CHEMPROPS.ANTOINE_TEMPERATURE` | a,b,c,p ; result in K | `rm_chemprops_antoine_temperature` |
| `CHEMPROPS.WAGNER_PRESSURE` | coef,tc,pc,t ; result in Pa | `rm_chemprops_wagner_pressure` |
| `CHEMPROPS.WAGNER36_PRESSURE` | coef,tc,pc,t ; result in Pa | `rm_chemprops_wagner36_pressure` |
| `CHEMPROPS.LEE_KESLER_PRESSURE` | tc,pc,omega,t ; result in Pa | `rm_chemprops_lee_kesler_pressure` |
| `CHEMPROPS.AMBROSE_WALTON_PRESSURE` | tc,pc,omega,t ; result in Pa | `rm_chemprops_ambrose_walton_pressure` |
| `CHEMPROPS.ACENTRIC_FACTOR` | pc,psat ; result dimensionless | `rm_chemprops_acentric_factor` |
| `CHEMPROPS.LEE_KESLER_ACENTRIC` | tc,pc,tb ; result dimensionless | `rm_chemprops_lee_kesler_acentric` |
| `CHEMPROPS.WATSON_ENTHALPY` | tc,t_ref,h_ref,n,t ; result in the unit of h_ref | `rm_chemprops_watson_enthalpy` |
| `CHEMPROPS.PITZER_ENTHALPY` | tc,omega,t ; result in J/mol | `rm_chemprops_pitzer_enthalpy` |
| `CHEMPROPS.RIEDEL_ENTHALPY` | tc,pc,tb ; result in J/mol | `rm_chemprops_riedel_enthalpy` |
| `CHEMPROPS.CHEN_ENTHALPY` | tc,pc,tb ; result in J/mol | `rm_chemprops_chen_enthalpy` |
| `CHEMPROPS.PARSE_RECORD` | line ; reads line_len UTF-8 bytes, writes the numeric record (K, caller units) | `rm_chemprops_parse_record` |
| `CHEMPROPS.RECORD_EVAL` | record,t ; result in the unit of the record form | `rm_chemprops_record_eval` |

## Errors

- `#NUM!`: the C function returned an error kind (invalid input, no value, or a non-finite argument).
- `#VALUE!`: an argument has the wrong Excel type (for example a number where text is needed, or a bad range).

## Example

These example results use 12 significant digits.

<!-- expected output of the XLL harness example -->
```text
CHEMPROPS.CG_TC(1.5) = 7.34410841014e+01
CHEMPROPS.RACKETT_VOLUME(500, 4000000, 0.27, 300) = 1.02434777446e-04
CHEMPROPS.ANTOINE_PRESSURE(10, 1500, 230, 350) = 2.59294379740e+07
CHEMPROPS.CG_TC(NAN) = #NUM!
```


## Standard deviations

Existing formulas do not change. This section is for a sheet where a measured input has a standard deviation. Each function of the Office.js add-in table has a twin with `_U` at the end.

The same name cannot return the standard deviation, because one cell holds one number. The `_U` twin takes the inputs, then one standard deviation for each input, and returns a row of three cells.

Plain formula and `_U` formula side by side:

```text
=CHEMPROPS.CG_TC(1.5)
=CHEMPROPS.CG_TC_U(1.5, 0.1)
```

The first formula gives one number, about 73.4410841014. The second gives the same value in its first cell, the standard deviation (about 12.0752) in its second cell and an empty note in its third cell. With a standard deviation of 0.8 the note cell holds `near_limit: ... input sum ...` and the result stays whole.

Inputs are independent. A call with linked inputs needs the `propagate` function of the [JavaScript module](wasm.md) with a correlation matrix.

| Excel name | Arguments (the standard deviations follow with the suffix `_sd`) | In plain words |
| --- | --- | --- |
| `CHEMPROPS.CG_TC_U` | sum, sum_sd | The same calculation as [`cg_tc`](#cg_tc), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_PC_U` | sum, sum_sd | The same calculation as [`cg_pc`](#cg_pc), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_VC_U` | sum, sum_sd | The same calculation as [`cg_vc`](#cg_vc), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_TB_U` | sum, sum_sd | The same calculation as [`cg_tb`](#cg_tb), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_TM_U` | sum, sum_sd | The same calculation as [`cg_tm`](#cg_tm), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_OMEGA_U` | sum, sum_sd | The same calculation as [`cg_omega`](#cg_omega), for numbers that come with an uncertainty. |
| `CHEMPROPS.RACKETT_VOLUME_U` | tc, pc, zra, t, tc_sd, pc_sd, zra_sd, t_sd | The same calculation as [`rackett_volume`](#rackett_volume), for numbers that come with an uncertainty. |
| `CHEMPROPS.RACKETT_VOLUME_REF_U` | tc, zra, t_ref, v_ref, t, tc_sd, zra_sd, t_ref_sd, v_ref_sd, t_sd | The same calculation as [`rackett_volume_ref`](#rackett_volume_ref), for numbers that come with an uncertainty. |
| `CHEMPROPS.COSTALD_VOLUME_U` | tc, v_star, omega, t, tc_sd, v_star_sd, omega_sd, t_sd | The same calculation as [`costald_volume`](#costald_volume), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_TB_U` | sum, sum_sd | The same calculation as [`joback_tb`](#joback_tb), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_TM_U` | sum, sum_sd | The same calculation as [`joback_tm`](#joback_tm), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_TC_U` | tb, sum, tb_sd, sum_sd | The same calculation as [`joback_tc`](#joback_tc), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_PC_U` | atoms, sum, atoms_sd, sum_sd | The same calculation as [`joback_pc`](#joback_pc), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_VC_U` | sum, sum_sd | The same calculation as [`joback_vc`](#joback_vc), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_HF_U` | sum, sum_sd | The same calculation as [`joback_hf`](#joback_hf), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_GF_U` | sum, sum_sd | The same calculation as [`joback_gf`](#joback_gf), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_HVAP_U` | sum, sum_sd | The same calculation as [`joback_hvap`](#joback_hvap), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_HFUS_U` | sum, sum_sd | The same calculation as [`joback_hfus`](#joback_hfus), for numbers that come with an uncertainty. |
| `CHEMPROPS.LYDERSEN_TC_U` | tb, sum, tb_sd, sum_sd | The same calculation as [`lydersen_tc`](#lydersen_tc), for numbers that come with an uncertainty. |
| `CHEMPROPS.LYDERSEN_PC_U` | mw, sum, mw_sd, sum_sd | The same calculation as [`lydersen_pc`](#lydersen_pc), for numbers that come with an uncertainty. |
| `CHEMPROPS.LYDERSEN_VC_U` | sum, sum_sd | The same calculation as [`lydersen_vc`](#lydersen_vc), for numbers that come with an uncertainty. |
| `CHEMPROPS.LETSOU_STIEL_VISCOSITY_U` | tc, pc, omega, mw, t, tc_sd, pc_sd, omega_sd, mw_sd, t_sd | The same calculation as [`letsou_stiel_viscosity`](#letsou_stiel_viscosity), for numbers that come with an uncertainty. |
| `CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY_U` | mw, sigma, eps_k, t, mw_sd, sigma_sd, eps_k_sd, t_sd | The same calculation as [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), for numbers that come with an uncertainty. |
| `CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY_U` | tc, tb, mw, t, tc_sd, tb_sd, mw_sd, t_sd | The same calculation as [`sato_riedel_conductivity`](#sato_riedel_conductivity), for numbers that come with an uncertainty. |
| `CHEMPROPS.EUCKEN_CONDUCTIVITY_U` | mw, cv, eta, mw_sd, cv_sd, eta_sd | The same calculation as [`eucken_conductivity`](#eucken_conductivity), for numbers that come with an uncertainty. |
| `CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY_U` | mw, cv, eta, mw_sd, cv_sd, eta_sd | The same calculation as [`eucken_modified_conductivity`](#eucken_modified_conductivity), for numbers that come with an uncertainty. |
| `CHEMPROPS.ANTOINE_PRESSURE_U` | a, b, c, t, a_sd, b_sd, c_sd, t_sd | The same calculation as [`antoine_pressure`](#antoine_pressure), for numbers that come with an uncertainty. |
| `CHEMPROPS.ANTOINE_TEMPERATURE_U` | a, b, c, p, a_sd, b_sd, c_sd, p_sd | The same calculation as [`antoine_temperature`](#antoine_temperature), for numbers that come with an uncertainty. |
| `CHEMPROPS.LEE_KESLER_PRESSURE_U` | tc, pc, omega, t, tc_sd, pc_sd, omega_sd, t_sd | The same calculation as [`lee_kesler_pressure`](#lee_kesler_pressure), for numbers that come with an uncertainty. |
| `CHEMPROPS.AMBROSE_WALTON_PRESSURE_U` | tc, pc, omega, t, tc_sd, pc_sd, omega_sd, t_sd | The same calculation as [`ambrose_walton_pressure`](#ambrose_walton_pressure), for numbers that come with an uncertainty. |
| `CHEMPROPS.ACENTRIC_FACTOR_U` | pc, psat, pc_sd, psat_sd | The same calculation as [`acentric_factor`](#acentric_factor), for numbers that come with an uncertainty. |
| `CHEMPROPS.LEE_KESLER_ACENTRIC_U` | tc, pc, tb, tc_sd, pc_sd, tb_sd | The same calculation as [`lee_kesler_acentric`](#lee_kesler_acentric), for numbers that come with an uncertainty. |
| `CHEMPROPS.WATSON_ENTHALPY_U` | tc, t_ref, h_ref, n, t, tc_sd, t_ref_sd, h_ref_sd, n_sd, t_sd | The same calculation as [`watson_enthalpy`](#watson_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.PITZER_ENTHALPY_U` | tc, omega, t, tc_sd, omega_sd, t_sd | The same calculation as [`pitzer_enthalpy`](#pitzer_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.RIEDEL_ENTHALPY_U` | tc, pc, tb, tc_sd, pc_sd, tb_sd | The same calculation as [`riedel_enthalpy`](#riedel_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.CHEN_ENTHALPY_U` | tc, pc, tb, tc_sd, pc_sd, tb_sd | The same calculation as [`chen_enthalpy`](#chen_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.RECORD_EVAL_U` | record, t, t_sd | The same calculation as [`record_eval`](#record_eval), for a temperature that comes with an uncertainty. |
| `CHEMPROPS.LORENTZ_SIGMA_U` | sigma_i, sigma_j, sigma_i_sd, sigma_j_sd |
| `CHEMPROPS.BERTHELOT_EPSILON_U` | eps_i, eps_j, k_ij, eps_i_sd, eps_j_sd, k_ij_sd |

Rules of the `_U` functions:

- The arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input; for a temperature it is a difference in K.
- The result is a row of three cells: value, std_dev, note. The value has the same bits as the plain result. When all standard deviations are 0, std_dev is 0.
- An empty standard deviation cell counts as 0.
- The note cell is empty. When the interval of 2 standard deviations around an input leaves the valid range of that input, the result is still complete and the note cell holds a `near_limit` text that names the input.
- When an output is unavailable, its first two cells show `#N/A` and the note cell gives the reason. Every function here has one output, so an unavailable output gives the error instead.
- A standard deviation that is negative, infinite or not a number gives an error that names `std_dev`. A nominal value outside its range gives the same error as the plain function.
- A refused call shows `#NUM!` (bad value or `std_dev`) or `#VALUE!`, as for the plain function. An XLL cell error holds no text, so the reason is in the [C API](c-api.md) detail only.

Functions that Excel does not have today are not in scope for `_U`: the functions with arrays of coefficients or counts (`DIPPR_100` to `DIPPR_107`, their `_TEMPERATURE` forms, `WAGNER_PRESSURE`, `WAGNER36_PRESSURE`, `GROUP_SUM`, `JOBACK_CP`, `JOBACK_VISCOSITY`, `NASA7_*`, `NASA9_*`, `SHOMATE_*`, `KAY_*`), `PARSE_RECORD` and `IS_INCHIKEY`. The `_propagate` calls with a correlation matrix, the single-precision forms and the batch functions of the Rust crate also have no Excel function.

## Inverse functions and mixture rules

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.
Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `wagner_temperature`

```text
=CHEMPROPS.WAGNER_TEMPERATURE({-7.8; 1.6; -2.1; -2.9}, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)
```

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `wagner36_temperature`

```text
=CHEMPROPS.WAGNER36_TEMPERATURE({-7.8; 1.6; -2.1; -2.9}, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)
```

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_100_temperature`

```text
=CHEMPROPS.DIPPR_100_TEMPERATURE({2.0; 0.5; 0.0; 0.0; 0.0}, 127.0, 200.0, 450.0)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_101_temperature`

```text
=CHEMPROPS.DIPPR_101_TEMPERATURE({1.0; -100.0; 0.0; 0.0; 0.0}, 1.8221188003905089, 200.0, 450.0)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_102_temperature`

```text
=CHEMPROPS.DIPPR_102_TEMPERATURE({1.0; 1.0; 0.0; 0.0}, 250.0, 200.0, 450.0)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_104_temperature`

```text
=CHEMPROPS.DIPPR_104_TEMPERATURE({1.0; 100.0; 0.0; 0.0; 0.0}, 1.4, 200.0, 450.0)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_105_temperature`

```text
=CHEMPROPS.DIPPR_105_TEMPERATURE({1.0; 0.25; 600.0; 0.3}, 13.008606632701007, 200.0, 450.0)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_106_temperature`

```text
=CHEMPROPS.DIPPR_106_TEMPERATURE({0.5; 0.3; 0.0; 0.0; 0.0}, 600.0, 0.4253486341099755, 200.0, 450.0)
```

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `dippr_107_temperature`

```text
=CHEMPROPS.DIPPR_107_TEMPERATURE({1.0; 100.0; 500.0; 0.0; 300.0}, 31.408731935228438, 200.0, 450.0)
```

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.



Result (six decimal places): `250.000000`.

### `kay_tc`

```text
=CHEMPROPS.KAY_TC({0.25; 0.75}, {400.0; 520.0})
```

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.



Result (six decimal places): `490.000000`.

### `kay_pc`

```text
=CHEMPROPS.KAY_PC({0.25; 0.75}, {4000000.0; 3100000.0})
```

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.



Result (six decimal places): `3325000.000000`.

### `kay_omega`

```text
=CHEMPROPS.KAY_OMEGA({0.25; 0.75}, {0.1; 0.3})
```

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.



Result (six decimal places): `0.250000`.

### `lorentz_sigma`

```text
=CHEMPROPS.LORENTZ_SIGMA(3.0, 4.0)
```

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.



Result (six decimal places): `3.500000`.

### `berthelot_epsilon`

```text
=CHEMPROPS.BERTHELOT_EPSILON(100.0, 400.0, 0.0)
```

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.



Result (six decimal places): `200.000000`.

## Technical notes

### The declarations

`excel-xll/src/xll_abi.h` holds own declarations, written as text from the public Excel C API reference.
No Microsoft SDK file is in the tree or fetched. This avoids the licence of the SDK header. Static size checks
pin the layout (32 bytes for `XLOPER12`, type at offset 24).

### Lint and tests

The harness prints these lines from the exported UDFs (12 significant digits) and compares them with this block.

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more (see `tools/gate.sh`).
- clang-tidy and cppcheck run on the source and the harness.
- The wine harness `target/xll/harness.exe` loads the XLL, replays every fixture row and checks this document.
- The wine prefix is `target/xll/wine`. The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`.
- The harness uses the Windows exception syntax of the compiler; `tools/lint/baseline.txt` holds its one lint exception.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.
