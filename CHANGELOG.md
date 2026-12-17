# Release notes

This file lists what is new for a user in each release of `ricemath-chem-props`.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `dippr_100_batch`, `nasa7_cp_r_batch` and `shomate_cp_batch`. Each one computes its function for many temperatures in one call. Each result has the same bits as the function for one temperature.
- Rust: if the output slice and the temperature slice have different lengths, a batch call gives `BatchError::LengthMismatch` and writes nothing. `batch_kernel` gives the name of the code that the batch functions use.
- No change to the other functions or their results. The Python package has no batch functions.
- With the optional `simd` feature, batch polynomials use NEON on ARM64.
- Results keep the scalar bits for both `f32` and `f64` inputs.

## Python 0.1.1 (2026-12-11)

- The package `pyrmathchemprops` is on PyPI.
- It gives the same functions as the Rust crate. Errors are Python exceptions.
- It has a documented example.

## JavaScript 0.1.1 (2026-12-10)

- The package `@ricemath/chem-props` is on npm.
- It runs the WebAssembly module of the library from Node and from a browser.
- It has a documented example for Node and for a browser.

## Rust 0.1.1 (2026-12-08)

- Patch release of the crate `ricemath-chem-props` on crates.io.
- The functions do not change from release 0.1.0.

## Rust 0.1.0 (2026-12-07)

- First release of the crate `ricemath-chem-props` on crates.io.
- Pure-component correlations for `f32` and `f64`. The crate has no allocation, needs only `libm`, and works with `no_std`.
- The crate holds no property data. You give all coefficients and group contributions.
- Shared items: `Float`, `Error`, `Compound`, `Form`, `Record`, `GAS_CONSTANT`, `INCHIKEY_LEN`, `VERSION` and the format check `is_inchikey`.
- 59 functions:
  - Vapor pressure: `antoine_pressure`, `antoine_temperature`, `wagner_pressure`, `wagner36_pressure`, `lee_kesler_pressure`, `ambrose_walton_pressure`, `acentric_factor`, `lee_kesler_acentric`.
  - DIPPR equation forms: `dippr_100`, `dippr_101`, `dippr_102`, `dippr_104`, `dippr_105`, `dippr_106`, `dippr_107`.
  - Heat capacity, enthalpy and entropy: `nasa7_cp_r`, `nasa7_h_rt`, `nasa7_s_r`, `nasa9_cp_r`, `nasa9_h_rt`, `nasa9_s_r`, `shomate_cp`, `shomate_enthalpy`, `shomate_entropy`.
  - Liquid volume: `rackett_volume`, `rackett_volume_ref`, `costald_volume`.
  - Viscosity and thermal conductivity: `letsou_stiel_viscosity`, `chapman_enskog_viscosity`, `sato_riedel_conductivity`, `eucken_conductivity`, `eucken_modified_conductivity`.
  - Enthalpy of vaporization: `watson_enthalpy`, `pitzer_enthalpy`, `riedel_enthalpy`, `chen_enthalpy`.
  - Group contributions: `group_sum`, `joback_tb`, `joback_tm`, `joback_tc`, `joback_pc`, `joback_vc`, `joback_hf`, `joback_gf`, `joback_hvap`, `joback_hfus`, `joback_cp`, `joback_viscosity`, `lydersen_tc`, `lydersen_pc`, `lydersen_vc`, `cg_tc`, `cg_pc`, `cg_vc`, `cg_tb`, `cg_tm`, `cg_omega`.
  - Coefficient loader: `parse_record`, `record_eval`.
- The functions agree with an independent check on test inputs. The report is `docs/validation-report.json`.
