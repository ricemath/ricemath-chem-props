# Excel XLL add-in

## Status

The XLL runs in 64-bit Excel for Windows only. It is not signed and not published.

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

## Build

The gate builds the XLL with mingw-w64 and the Rust windows-gnu target:

```sh
tools/gate.sh
```

The output is `target/xll/ricemath_chemprops.xll`. The build has no signing step and no certificate placeholder.

## Install and unblock

These are owner steps; the build does not do them.

1. Copy the XLL to a trusted folder.
2. The add-in is never signed (owner decision D55). If the file was downloaded, right-click it, choose Properties, tick Unblock, and select OK.
3. In Excel choose File > Options > Add-ins > Excel Add-ins > Go > Browse, then select the XLL.
4. Windows SmartScreen or Excel may warn that the add-in is unsigned. This is expected; accept it only for a file you built yourself.

## The declarations

`excel-xll/src/xll_abi.h` holds own declarations, written as text from the public Excel C API reference.
No Microsoft SDK file is in the tree or fetched. This avoids the licence of the SDK header. Static size checks
pin the layout (32 bytes for `XLOPER12`, type at offset 24).

## Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more (see `tools/gate.sh`).
- clang-tidy and cppcheck run on the source and the harness.
- The wine harness `target/xll/harness.exe` loads the XLL, replays every fixture row and checks this document.
- The wine prefix is `target/xll/wine`. The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`.
- The harness uses the Windows exception syntax of the compiler; `tools/lint/baseline.txt` holds its one lint exception.

## Example

The harness prints these lines from the exported UDFs (12 significant digits) and compares them with this block.

<!-- expected output of the XLL harness example -->
```text
CHEMPROPS.CG_TC(1.5) = 7.34410841014e+01
CHEMPROPS.RACKETT_VOLUME(500, 4000000, 0.27, 300) = 1.02434777446e-04
CHEMPROPS.ANTOINE_PRESSURE(10, 1500, 230, 350) = 2.59294379740e+07
CHEMPROPS.CG_TC(NAN) = #NUM!
```


## Inverse functions and mixture rules

### `wagner_temperature`

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.WAGNER_TEMPERATURE({-7.8; 1.6; -2.1; -2.9}, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `wagner36_temperature`

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.WAGNER36_TEMPERATURE({-7.8; 1.6; -2.1; -2.9}, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `dippr_100_temperature`

`dippr_100_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.DIPPR_100_TEMPERATURE({2.0; 0.5; 0.0; 0.0; 0.0}, 127.0, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `dippr_101_temperature`

`dippr_101_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.DIPPR_101_TEMPERATURE({1.0; -100.0; 0.0; 0.0; 0.0}, 1.8221188003905089, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `dippr_102_temperature`

`dippr_102_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.DIPPR_102_TEMPERATURE({1.0; 1.0; 0.0; 0.0}, 250.0, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `dippr_104_temperature`

`dippr_104_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.DIPPR_104_TEMPERATURE({1.0; 100.0; 0.0; 0.0; 0.0}, 1.4, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `dippr_105_temperature`

`dippr_105_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.DIPPR_105_TEMPERATURE({1.0; 0.25; 600.0; 0.3}, 13.008606632701007, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `dippr_106_temperature`

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.DIPPR_106_TEMPERATURE({0.5; 0.3; 0.0; 0.0; 0.0}, 600.0, 0.4253486341099755, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `dippr_107_temperature`

`dippr_107_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```text
=CHEMPROPS.DIPPR_107_TEMPERATURE({1.0; 100.0; 500.0; 0.0; 300.0}, 31.408731935228438, 200.0, 450.0)
```

Result (six decimal places): `250.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `kay_tc`

`kay_tc(x, tc)`

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```text
=CHEMPROPS.KAY_TC({0.25; 0.75}, {400.0; 520.0})
```

Result (six decimal places): `490.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `kay_pc`

`kay_pc(x, pc)`

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```text
=CHEMPROPS.KAY_PC({0.25; 0.75}, {4000000.0; 3100000.0})
```

Result (six decimal places): `3325000.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `kay_omega`

`kay_omega(x, omega)`

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```text
=CHEMPROPS.KAY_OMEGA({0.25; 0.75}, {0.1; 0.3})
```

Result (six decimal places): `0.250000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `lorentz_sigma`

`lorentz_sigma(sigma_i, sigma_j)`

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```text
=CHEMPROPS.LORENTZ_SIGMA(3.0, 4.0)
```

Result (six decimal places): `3.500000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

### `berthelot_epsilon`

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```text
=CHEMPROPS.BERTHELOT_EPSILON(100.0, 400.0, 0.0)
```

Result (six decimal places): `200.000000`. Excel numbers use double precision; a separate f32 worksheet function is not offered. Errors become `#NUM!` for invalid input or no value.

