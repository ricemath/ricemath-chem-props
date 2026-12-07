# PLAN: ricemath-chem-props

Status: all rows of release 0.1 are done. Release 0.1 is ready for the owner's decision;
the owner decides and then publishes. Nothing is published; the crate keeps `publish = false`.

Plan row: THERMO-5 (`ricemathplan/domains/thermo-thermo-chem.md`), crate `ricemath-chem-props`. Its
scope: "Correlations: vapor pressure (Antoine, Wagner, DIPPR forms), heat capacity, density
(Rackett), viscosity, conductivity, critical-property estimation (Joback, Lydersen), plus a
permissive property dataset". Its source note: "`chemicals` (MIT); data provenance per table
(R4-8)"; its risk: "Data licensing is the hard part". The data-licence check of row R4-8 is
`ricemathplan/32-data-licence-chem-props-materials-optical.md` (file 32): it decides what data the
crate may embed (section "Data rules").

## Why build it

1. Rust has no crate of these correlations known to the seed author (not checked: nothing may be
   downloaded). The Python package `chemicals` (MIT) has them, with data files that the crate may
   not copy (file 32).
2. This crate is `no_std`, allocates nothing and takes `f32` and `f64` through one API: a
   microcontroller build is a gate step, and the same core can carry the C, WebAssembly, Go and
   Python bindings later.
3. Every value is checked by fixtures: an mpmath oracle at 60 digits and a second route at 120
   digits, with a sha256 MANIFEST in the gate.
4. The data risk is cut out: release 0.1 embeds no data (scope cut 1). A caller loads its own
   coefficients (licensed DIPPR, ChemSep, Yaws or Poling values, or its own fits) through the
   loader.

## Scope of release 0.1 (reduced scope, file 32)

Pure-component property correlations and estimation methods, for `f32` and `f64`, `no_std`, no
allocation, no unsafe code. Units: K, Pa, m^3/mol, J/mol, J/(mol K), Pa s, W/(m K), molar mass in
g/mol; the correlations with caller coefficients (Antoine, DIPPR, Shomate) use the units of the
coefficients.

| Module | Functions | Row |
|---|---|---|
| `vapor` | `antoine_pressure`, `antoine_temperature`, `wagner_pressure`, `wagner36_pressure` | seed |
| `groups` | `group_sum` | seed |
| `vapor_cs` | `lee_kesler_pressure`, `ambrose_walton_pressure`, `acentric_factor`, `lee_kesler_acentric` | VAPOR-CORRESPONDING-STATES |
| `dippr` | `dippr_100`, `dippr_101`, `dippr_102`, `dippr_104`, `dippr_105`, `dippr_106`, `dippr_107` | DIPPR-EQUATION-FORMS |
| `nasa` | `nasa7_cp_r`, `nasa7_h_rt`, `nasa7_s_r`, `nasa9_cp_r`, `nasa9_h_rt`, `nasa9_s_r`, `shomate_cp`, `shomate_enthalpy`, `shomate_entropy` | NASA-AND-SHOMATE-POLYNOMIALS |
| `density` | `rackett_volume`, `rackett_volume_ref`, `costald_volume` | RACKETT-AND-COSTALD |
| `transport` | `letsou_stiel_viscosity`, `chapman_enskog_viscosity`, `sato_riedel_conductivity`, `eucken_conductivity`, `eucken_modified_conductivity` | TRANSPORT-ESTIMATES |
| `vaporization` | `watson_enthalpy`, `pitzer_enthalpy`, `riedel_enthalpy`, `chen_enthalpy` | ENTHALPY-OF-VAPORIZATION |
| `joback` | `joback_tb`, `joback_tm`, `joback_tc`, `joback_pc`, `joback_vc`, `joback_hf`, `joback_gf`, `joback_hvap`, `joback_hfus`, `joback_cp`, `joback_viscosity` | JOBACK-ESTIMATION |
| `lydersen` | `lydersen_tc`, `lydersen_pc`, `lydersen_vc` | LYDERSEN-AND-CONSTANTINOU-GANI |
| `constantinou_gani` | `cg_tc`, `cg_pc`, `cg_vc`, `cg_tb`, `cg_tm`, `cg_omega` | LYDERSEN-AND-CONSTANTINOU-GANI |
| `loader` | `Form`, `Record`, `parse_record`, `record_eval` | USER-COEFFICIENT-LOADER |

Shared API (seed, complete): `Float`, `Error`, `Compound` (with `is_inchikey`, `INCHIKEY_LEN`),
`GAS_CONSTANT`, and the crate-internal checks of `src/error.rs`.

## Data rules (hard limits, file 32; decisions the owner can change)

1. Scope cut 1: release 0.1 embeds no property data. The seed could read no permitted source: the
   original papers of Joback, Lydersen and Constantinou-Gani are not on this machine; CoolProp is
   not in the oracle environment (a CoolProp 8.1.0 package sits in the private environment of
   another project; the seed did not use it); the NASA Glenn report NASA/TP-2002-211556 is not on
   this machine; nothing may be downloaded. So every coefficient and every group contribution is a
   caller input, and the values in `tests/fixtures/` are invented test inputs.
2. A later data table may come only from: group-contribution parameters typed from the original
   papers (Joback, Lydersen, Constantinou-Gani); CoolProp fluid constants (MIT, with the notice and
   the EOS citation of each fluid); NASA Glenn coefficients from NASA/TP-2002-211556 (US government
   work, with a NOTICE line); own fits from CoolProp. Each table needs a `PROVENANCE.md` row (source,
   licence, URL, locator) first. IUPAC atomic weights are allowed by file 32 but not by the seed
   brief: they wait for an owner decision.
3. Never embedded, also not in tests: CRC Handbook, Yaws, Poling (appendix A), Perry's, DIPPR 801,
   VDI Heat Atlas (PPDS), NIST WebBook and JANAF (NIST SRD), ChemSep (Artistic-2.0), and the data
   files of the `chemicals` package. A caller loads such values through the loader.
4. Compound keys: name, InChIKey, PubChem CID (`Compound`). No CAS Registry Number and no CAS
   lookup: a public CAS list needs a CAS licence.
5. Added to the plan row: the Lee-Kesler and Ambrose-Walton vapor pressure, COSTALD, the
   Chapman-Enskog, Sato-Riedel and Eucken estimates, the Watson, Pitzer, Riedel and Chen enthalpy of
   vaporization, NASA 9-term and Shomate forms, and Constantinou-Gani (file 32 names it). Not in
   0.1: the Chung and Lucas transport methods, mixture rules, surface tension, the inverse of Wagner
   and of the DIPPR forms, the choice of a NASA temperature range by the crate.

## Design points

- G1. Errors: `Error::InvalidInput { name, reason }` (NaN, infinite, a wrong slice length, a value
  outside the rule of the argument, a bad field of a record line) and `Error::NoValue` (the result is
  not finite in the type, is below the smallest normal magnitude of the type and not 0, or is less
  than 0 for a function with a positive result). One `#[non_exhaustive]` enum. The first bad argument
  in the order of the signature. A result that underflows to 0 in the `f64` computation is the value 0.
- G2. Float: the sealed trait `Float` for `f32` and `f64`. Every function converts its arguments to
  `f64` (exact), computes in `f64` and rounds the result to the type at the end. The `f32` result is
  the rounded `f64` result (a test checks the bits).
- G3. `no_std` without the default feature `std`, no allocation, `#![forbid(unsafe_code)]`, only
  `libm`. Coefficient sets are fixed-size arrays (`&[T; N]`): no length error, no indexing.
- G4. Range rules: a function of `tc - t` takes `t <= tc` (`at_most`); a boiling temperature must be less than `tc`; a density reference
  temperature `t_ref` may equal `tc` (`t_ref <= tc`, as in `spec/density.yaml`); COSTALD takes `0.25 <= t / tc <= 0.95`. Each method doc names
  its rules; outside them the function gives `InvalidInput` and computes nothing.
- G5. Stable forms: `tau = (tc - t) / tc` in place of `1 - t / tc`; polynomials in Horner form;
  each module doc gives the operation order, and the fixture tolerance factors are measured for it.
- G6. Compound keys (`src/compound.rs`): name, InChIKey (form checked, check digit not), PubChem CID.
- G7. Group-contribution methods take sums of contributions (`group_sum`), never a table: the caller
  types the contributions from the paper.
- G8. The loader parses one line at a time and borrows it: `name;inchikey;cid;property;form;tmin;
  tmax;coefficients`, 12 forms; `record_eval` checks `tmin <= t <= tmax` and calls the function of the
  form. A blank or `#` line gives `Ok(None)`.

## Sources and validation routes

- Route O: the formulas of `tools/oracle/formulas.py` in mpmath at 60 digits, rounded to f64.
- Route S (120 digits; the generator stops when O and S differ by more than `1e-40 * scale`): inverse
  round trips (Antoine both ways, the Lee-Kesler acentric factor through the Lee-Kesler pressure),
  the quadrature of cp for h and s and the derivative of h for cp (NASA, Shomate), power sums against
  Horner forms, exp-log and product forms against powers, `2 atanh((s - 1) / (s + 1))` for `ln s`.
  Route S checks the evaluation of an equation; it cannot find a wrong recalled constant.
- Route X: none. No independent property library is in the oracle environment (fluids, ht, gsw,
  acoustics, miepython and scipy have none of these correlations; `chemicals`, `thermo` and CoolProp
  are not installed there), and nothing may be downloaded.
- Route P: the property tests of each test file (round trips, the critical point, monotony, scale
  rules, `f32` = rounded `f64`).
- The bound of each row: `|y - o| <= k eps scale`; `scale = |o|` for the functions with a positive
  result and for `dippr_102`, `dippr_105`, `dippr_106`, `parse_record` (a 0 must be exact), else
  `max(|o|, 1)`. `k` is the smallest power of two at least 4 times the largest error of the float
  mirror over the rows of the key, and at least 16.
- Every method constant is recalled by the seed author: every citation is `read: none` with the
  locator `missing`. Before release, a person checks each constant against the paper (release
  checklist).

## Hard cases in the fixtures

The critical point `t = tc` (Wagner gives `pc`; DIPPR 106, Pitzer and Watson give exact 0) and
`t` just below `tc`; `t` above `tc` (`InvalidInput`), and a density `t_ref` above `tc` (`InvalidInput`; `t_ref = tc` is accepted); Antoine
with `t + c` near 0 (underflow to a subnormal: `NoValue`; to 0 in `f64`: the value 0) and a result
above the `f32` range (`NoValue` in the f32 file); Wagner at 40 K (below the `f32` range); a
negative Antoine `b`; Lee-Kesler and Ambrose-Walton for `omega` from -0.2 to 1.5; COSTALD at both
ends of its range; Letsou-Stiel far above its range; group sums that make a negative property
(`NoValue`) and a sum of 1 in Constantinou-Gani (`tc = 0`); the group sum of `1e30 - 1e30 + 1`; every
argument with NaN, infinity, 0 and -1 where its rule refuses them; and record lines with each field
wrong. The cancellation cases where no stable form exists (a group sum near minus the method
constant, `p` near `10^a` in the Antoine inverse) are left out: they would set a large `k` for every
row of the key.

## Accuracy table

Largest route O errors from `docs/validation-report.json`, in units of `epsilon * scale`:
`abs(result - oracle) / (epsilon * scale)`, using each fixture's scale and each type's epsilon.
These measure equation evaluation with invented inputs, not physical accuracy. They are not
ratios to the fixture bound (which also includes the tolerance factor k).

| Function | O f64 | O f32 |
|---|---:|---:|
| `acentric_factor` | 2.500e-01 | 2.845e-01 |
| `ambrose_walton_pressure` | 1.058e+02 | 3.127e-01 |
| `antoine_pressure` | 3.127e+01 | 4.694e-01 |
| `antoine_temperature` | 3.262e+01 | 4.073e-01 |
| `cg_omega` | 3.734e+00 | 1.654e-01 |
| `cg_pc` | 8.800e-01 | 2.517e-01 |
| `cg_tb` | 0.000e+00 | 3.790e-01 |
| `cg_tc` | 9.436e-01 | 4.283e-01 |
| `cg_tm` | 0.000e+00 | 2.881e-01 |
| `cg_vc` | 9.939e-01 | 2.682e-01 |
| `chapman_enskog_viscosity` | 7.733e-01 | 4.268e-01 |
| `chen_enthalpy` | 6.671e+00 | 3.543e-01 |
| `costald_volume` | 2.827e+00 | 2.899e-01 |
| `dippr_100` | 1.721e+00 | 3.277e-01 |
| `dippr_101` | 2.149e+01 | 2.462e-01 |
| `dippr_102` | 1.600e+01 | 3.555e-01 |
| `dippr_104` | 6.872e-01 | 3.399e-01 |
| `dippr_105` | 9.840e-01 | 4.262e-01 |
| `dippr_106` | 4.169e+00 | 2.863e-01 |
| `dippr_107` | 6.957e-01 | 4.601e-01 |
| `eucken_conductivity` | 6.948e-01 | 2.705e-01 |
| `eucken_modified_conductivity` | 7.007e-01 | 1.762e-01 |
| `group_sum` | 0.000e+00 | 3.217e-01 |
| `joback_cp` | 3.489e+00 | 2.862e-01 |
| `joback_gf` | 3.167e+00 | 1.055e-01 |
| `joback_hf` | 1.792e+00 | 1.024e-01 |
| `joback_hfus` | 0.000e+00 | 1.189e-01 |
| `joback_hvap` | 0.000e+00 | 1.146e-01 |
| `joback_pc` | 2.920e+00 | 2.905e-01 |
| `joback_tb` | 0.000e+00 | 4.066e-01 |
| `joback_tc` | 5.707e+00 | 3.214e-01 |
| `joback_tm` | 0.000e+00 | 4.620e-01 |
| `joback_vc` | 0.000e+00 | 2.241e-01 |
| `joback_viscosity` | 4.794e+01 | 3.332e-01 |
| `lee_kesler_acentric` | 3.468e+01 | 2.399e-01 |
| `lee_kesler_pressure` | 1.525e+01 | 4.635e-01 |
| `letsou_stiel_viscosity` | 8.609e+00 | 3.426e-01 |
| `lydersen_pc` | 1.669e+00 | 2.284e-01 |
| `lydersen_tc` | 1.208e+00 | 2.048e-01 |
| `lydersen_vc` | 7.629e-01 | 2.119e-01 |
| `nasa7_cp_r` | 0.000e+00 | 3.690e-01 |
| `nasa7_h_rt` | 1.106e+00 | 4.194e-01 |
| `nasa7_s_r` | 7.893e-01 | 3.782e-01 |
| `nasa9_cp_r` | 7.911e-01 | 3.312e-01 |
| `nasa9_h_rt` | 5.862e-01 | 2.720e-01 |
| `nasa9_s_r` | 1.318e+00 | 2.498e-01 |
| `parse_record` | 0.000e+00 | 0.000e+00 |
| `pitzer_enthalpy` | 6.951e+00 | 2.398e-01 |
| `rackett_volume` | 9.002e-01 | 2.622e-01 |
| `rackett_volume_ref` | 6.407e-01 | 4.193e-01 |
| `record_eval` | 2.599e+01 | 3.555e-01 |
| `riedel_enthalpy` | 2.340e+00 | 2.615e-01 |
| `sato_riedel_conductivity` | 1.702e+00 | 4.107e-01 |
| `shomate_cp` | 0.000e+00 | 3.479e-01 |
| `shomate_enthalpy` | 5.119e+01 | 1.397e-01 |
| `shomate_entropy` | 0.000e+00 | 3.780e-01 |
| `wagner36_pressure` | 7.554e+01 | 4.542e-01 |
| `wagner_pressure` | 5.023e+01 | 4.207e-01 |
| `watson_enthalpy` | 8.471e-01 | 3.283e-01 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances come from a
float mirror of the stated method in the generator, not from the code of the row. If a row cannot meet
a tolerance with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (case, t, x), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `CHEMPROPS-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `vapor`, `groups`, oracle, fixtures, stubs, specs, gate | - |
| VAPOR-CORRESPONDING-STATES | `vapor_cs` | - |
| DIPPR-EQUATION-FORMS | `dippr` | - |
| NASA-AND-SHOMATE-POLYNOMIALS | `nasa` | - |
| RACKETT-AND-COSTALD | `density` | - |
| TRANSPORT-ESTIMATES | `transport` | - |
| ENTHALPY-OF-VAPORIZATION | `vaporization` | - |
| JOBACK-ESTIMATION | `joback` | - |
| LYDERSEN-AND-CONSTANTINOU-GANI | `lydersen`, `constantinou_gani` | - |
| USER-COEFFICIENT-LOADER | `loader` | DIPPR-EQUATION-FORMS, NASA-AND-SHOMATE-POLYNOMIALS |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -9 | Unpublished C library (`capi/`), 123 functions, header, replay and thread tests, `docs/c-api.md` and checked C99 example | release rows above |
| CHEMPROPS-WASM-1 to -5 | Unpublished WebAssembly module (`wasm/`), JavaScript wrapper and types, gate replay of fixtures, `docs/wasm.md` and checked Node example | C library rows |
| PYTHON-1 to -4 | Unpublished ctypes package (`python/`), equal-bit fixture replay and thread tests, `docs/python.md` and checked Python example | C library and WebAssembly replay rows |

The eight rows without a dependency edit disjoint files (their own module, test and spec files) and
run in parallel. Only the seed and the report row edit `src/lib.rs` and `tools/gate.sh`; only the seed
and the release row edit `Cargo.toml`, `README.md`, `PLAN.md` and `CHANGELOG.md`.

## Later, not in 0.1

Data tables from the permitted sources (data rule 2), each after a provenance row: the Joback,
Lydersen and Constantinou-Gani group tables typed from the papers (the paper must be on disk first),
CoolProp fluid constants and own Wagner, Rackett and transport fits (CoolProp in the oracle
environment first), NASA Glenn coefficients (the report on disk first); a named-compound API over
those tables; route X from `chemicals` or CoolProp when the owner installs them; inverse functions;
mixture rules; C, WebAssembly, Go and Python bindings; calculator pages; units.

## Not measured or not done in the seed

- No paper, report or book was read: every citation is `read: none` with locator `missing`, and every
  method constant is recalled. Route S checks the evaluation, not the constants.
- No data table (scope cut 1).
- The tolerances of the stub functions are not yet met by crate code; the seed tests prove that the
  oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The mirror uses
  numpy's `exp`, `log`, `power`, `cbrt`, `sinh` and `cosh`; the crate uses `libm`; the factor 4 covers
  the difference (the seed functions pass).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
