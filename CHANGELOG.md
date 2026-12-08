# Changelog

## Unreleased

- `python/`: unpublished ctypes package, fixture replay and thread tests, and a documented Python example.
- `python/pyo3/`: unpublished pyo3 package (own workspace and `Cargo.lock`) with the module `pyrmathchemprops._native_pyo3` and the exception classes of the ctypes layer.
- `capi/`: unpublished C library with 123 functions, caller-owned error details, replay and thread tests, and a documented C99 example.
- `wasm/`: unpublished WebAssembly module and JavaScript wrapper, with a gate replay of the fixtures and a documented Node example.

## 0.1.0 (not yet published)

- Pure-component correlations for f32/f64; no_std, no allocation, libm only.
- Shared API: Float, Error, Compound, Form, Record, GAS_CONSTANT, INCHIKEY_LEN, VERSION,
  and the is_inchikey format helper. No property data is embedded.
- Implemented functions (all coefficients and contributions are caller inputs):
  - constantinou_gani: `cg_tc`, `cg_pc`, `cg_vc`, `cg_tb`, `cg_tm`, `cg_omega`.
  - density: `rackett_volume`, `rackett_volume_ref`, `costald_volume`.
  - dippr: `dippr_100`, `dippr_101`, `dippr_102`, `dippr_104`, `dippr_105`, `dippr_106`, `dippr_107`.
  - groups: `group_sum`.
  - joback: `joback_tb`, `joback_tm`, `joback_tc`, `joback_pc`, `joback_vc`, `joback_hf`, `joback_gf`, `joback_hvap`, `joback_hfus`, `joback_cp`, `joback_viscosity`.
  - loader: `parse_record`, `record_eval`.
  - lydersen: `lydersen_tc`, `lydersen_pc`, `lydersen_vc`.
  - nasa: `nasa7_cp_r`, `nasa7_h_rt`, `nasa7_s_r`, `nasa9_cp_r`, `nasa9_h_rt`, `nasa9_s_r`, `shomate_cp`, `shomate_enthalpy`, `shomate_entropy`.
  - transport: `letsou_stiel_viscosity`, `chapman_enskog_viscosity`, `sato_riedel_conductivity`, `eucken_conductivity`, `eucken_modified_conductivity`.
  - vapor: `antoine_pressure`, `antoine_temperature`, `wagner_pressure`, `wagner36_pressure`.
  - vapor_cs: `lee_kesler_pressure`, `ambrose_walton_pressure`, `acentric_factor`, `lee_kesler_acentric`.
  - vaporization: `watson_enthalpy`, `pitzer_enthalpy`, `riedel_enthalpy`, `chen_enthalpy`.
- Root re-exports and docs/validation-report.json: 118 function/type measurements for
  59 functions against route O; route S generation checks and route P Rust tests.
- Release checklist: docs/release-checklist-0.1.md. Method constants await checks against
  the original papers; publish remains disabled pending the owner's decision.
