# ricemath-chem-props

This crate calculates properties of pure chemical compounds in Rust.
It gives vapor pressure (Pa), heat capacity (J/(mol K)), liquid molar volume (m³/mol) and transport properties.
It is for engineers and scientists.
It uses the Antoine, Wagner, DIPPR, NASA, Shomate and group-contribution methods.
You supply all coefficients and group contributions; the crate embeds no property data.

- `no_std` (disable the default `std` feature).
- No allocation in the correlations.
- No unsafe code.
- `f32` and `f64` inputs and results.
- The same bits on every platform: all transcendental functions use `libm`.
- Compounds use names, InChIKeys and PubChem CIDs as keys.

## Install

```sh
cargo add ricemath-chem-props
```

Or put this line under `[dependencies]` in your Cargo.toml:

```toml
ricemath-chem-props = "0.1"
```

For `no_std`, use `ricemath-chem-props = { version = "0.1", default-features = false }`.

## Example

This example calculates an Antoine vapor pressure and then the saturation temperature.
The pressure and temperature units are the units of the coefficients.
The coefficients are invented test numbers and describe no fluid.
The test `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs) runs this example.

```rust
use ricemath_chem_props::{Error, antoine_pressure, antoine_temperature};

// Invented test coefficients, not property data; choose consistent units.
let temperature = 400.0_f64;
let pressure = antoine_pressure(4.5_f64, 1500.0, -60.0, temperature)?;
let recovered = antoine_temperature(4.5_f64, 1500.0, -60.0, pressure)?;
assert!((recovered - temperature).abs() < 1e-9);
let pressure_f32 = antoine_pressure(4.5_f32, 1500.0, -60.0, 400.0)?;
assert!(pressure_f32 > 0.0);
Ok::<(), Error>(())
```

## What you can calculate

See the [guide index and “Which function do I need?” map](docs/guide/index.md).

- [Compute vapor pressure and saturation temperature](docs/guide/vapor-pressure-and-saturation-temperature.md): Antoine, Wagner, Lee-Kesler, Ambrose-Walton, and acentric factors.
- [Evaluate DIPPR equation forms](docs/guide/dippr-equation-forms.md): caller coefficients for forms 100, 101, 102, 104, 105, 106, and 107.
- [Compute ideal-gas heat capacity, enthalpy, and entropy](docs/guide/ideal-gas-heat-capacity-enthalpy-entropy.md): NASA 7-term, NASA 9-term, and Shomate.
- [Estimate saturated liquid molar volume](docs/guide/saturated-liquid-molar-volume.md): Rackett, Spencer-Danner, and COSTALD.
- [Estimate viscosity and thermal conductivity](docs/guide/viscosity-and-thermal-conductivity.md): Letsou-Stiel, Chapman-Enskog, Sato-Riedel, and Eucken.
- [Estimate enthalpy of vaporization](docs/guide/enthalpy-of-vaporization.md): Watson, Pitzer, Riedel, and Chen.
- [Estimate properties from group contributions](docs/guide/properties-from-group-contributions.md): Joback-Reid, Lydersen, and Constantinou-Gani.
- [Load and evaluate caller coefficients](docs/guide/load-and-evaluate-caller-coefficients.md): borrowed text records with temperature bounds.

## Function index

The names below come from the re-exports in [src/lib.rs](src/lib.rs).
Every free function at the crate root is listed. Numerical functions return `Result<T, Error>`;
`parse_record` returns `Result<Option<Record<'_>>, Error>`, and `is_inchikey` returns `bool`.
Temperatures are in K and pressures in Pa unless stated otherwise. `tc`, `pc`, and `tb` denote
critical temperature, critical pressure, and normal boiling temperature. `omega` and compressibility
factors are dimensionless. Group sums use each method's contribution units; no contribution tables
are included. Array lengths, coefficient order, and full input rules are in the linked module docs.

The following 59 functions have route O measurements. The last two columns reproduce
`worst` from [the validation report](docs/validation-report.json): maximum
`abs(result - oracle) / (epsilon * scale)` for each type, not relative error or a fixture-bound ratio.
The fixture defines `scale`; full domains and summaries are in [spec/](spec/).

| Function | What it gives | Domain (short form; see spec) | O f64 | O f32 |
|---|---|---|---:|---:|
| `acentric_factor` | Acentric factor (unitless) | pc, psat > 0; supply psat at 0.7 tc | 2.500e-01 | 2.845e-01 |
| `ambrose_walton_pressure` | Vapor pressure (Pa) (Ambrose-Walton) | 0 < t ≤ tc; finite omega | 1.058e+02 | 3.127e-01 |
| `antoine_pressure` | Vapor pressure (coefficient pressure units) (Antoine) | t + c > 0 | 3.127e+01 | 4.694e-01 |
| `antoine_temperature` | Saturation temperature (coefficient temperature units) (Antoine) | p > 0; finite coefficients; attainable inverse | 3.262e+01 | 4.073e-01 |
| `cg_omega` | Acentric factor (unitless) (Constantinou-Gani-O'Connell) | sum > 0 | 3.734e+00 | 1.654e-01 |
| `cg_pc` | Critical pressure (Pa) (Constantinou-Gani) | Finite sum | 8.800e-01 | 2.517e-01 |
| `cg_tb` | Normal boiling temperature (K) (Constantinou-Gani) | sum > 0 | 0.000e+00 | 3.790e-01 |
| `cg_tc` | Critical temperature (K) (Constantinou-Gani) | sum > 0 | 9.436e-01 | 4.283e-01 |
| `cg_tm` | Melting temperature (K) (Constantinou-Gani) | sum > 0 | 0.000e+00 | 2.881e-01 |
| `cg_vc` | Critical molar volume (m³/mol) (Constantinou-Gani) | Finite sum | 9.939e-01 | 2.682e-01 |
| `chapman_enskog_viscosity` | Gas viscosity (Pa s) (Chapman-Enskog/Neufeld) | mw, sigma, eps_k, t > 0 | 7.733e-01 | 4.268e-01 |
| `chen_enthalpy` | Enthalpy of vaporization (J/mol) (Chen) | 0 < tb < tc; pc > 0 | 6.671e+00 | 3.543e-01 |
| `costald_volume` | Saturated liquid molar volume (m³/mol) (COSTALD) | 0.25 ≤ t/tc ≤ 0.95 | 2.827e+00 | 2.899e-01 |
| `dippr_100` | Property (coefficient units) (DIPPR 100) | t > 0 | 1.721e+00 | 3.277e-01 |
| `dippr_101` | Property (coefficient units) (DIPPR 101) | t > 0 | 2.149e+01 | 2.462e-01 |
| `dippr_102` | Property (coefficient units) (DIPPR 102) | t > 0 | 1.600e+01 | 3.555e-01 |
| `dippr_104` | Property (coefficient units) (DIPPR 104) | t > 0 | 6.872e-01 | 3.399e-01 |
| `dippr_105` | Density (coefficient units) (DIPPR 105) | t > 0; B, C > 0; t ≤ C | 9.840e-01 | 4.262e-01 |
| `dippr_106` | Property (coefficient units) (DIPPR 106) | 0 < t ≤ tc | 4.169e+00 | 2.863e-01 |
| `dippr_107` | Heat capacity (coefficient units) (DIPPR 107) | t > 0; C, E > 0 | 6.957e-01 | 4.601e-01 |
| `eucken_conductivity` | Gas thermal conductivity (W/(m K)) (Eucken) | mw, cv, eta > 0 | 6.948e-01 | 2.705e-01 |
| `eucken_modified_conductivity` | Gas thermal conductivity (W/(m K)) (Modified Eucken) | mw, cv, eta > 0 | 7.007e-01 | 1.762e-01 |
| `group_sum` | Weighted contribution sum (contribution units) | Counts ≥ 0; equal lengths; empty gives 0 | 0.000e+00 | 3.217e-01 |
| `joback_cp` | Ideal-gas heat capacity (J/(mol K)) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 3.489e+00 | 2.862e-01 |
| `joback_gf` | Gibbs energy of formation (J/mol) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 3.167e+00 | 1.055e-01 |
| `joback_hf` | Enthalpy of formation (J/mol) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 1.792e+00 | 1.024e-01 |
| `joback_hfus` | Enthalpy of fusion (J/mol) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 0.000e+00 | 1.189e-01 |
| `joback_hvap` | Enthalpy of vaporization (J/mol) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 0.000e+00 | 1.146e-01 |
| `joback_pc` | Critical pressure (Pa) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 2.920e+00 | 2.905e-01 |
| `joback_tb` | Normal boiling temperature (K) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 0.000e+00 | 4.066e-01 |
| `joback_tc` | Critical temperature (K) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 5.707e+00 | 3.214e-01 |
| `joback_tm` | Melting temperature (K) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 0.000e+00 | 4.620e-01 |
| `joback_vc` | Critical molar volume (m³/mol) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 0.000e+00 | 2.241e-01 |
| `joback_viscosity` | Liquid viscosity (Pa s) (Joback) | Finite sums; applicable tb, atoms, mw, t > 0 | 4.794e+01 | 3.332e-01 |
| `lee_kesler_acentric` | Acentric factor (unitless) (Lee-Kesler) | 0 < tb < tc | 3.468e+01 | 2.399e-01 |
| `lee_kesler_pressure` | Vapor pressure (Pa) (Lee-Kesler) | 0 < t ≤ tc; finite omega | 1.525e+01 | 4.635e-01 |
| `letsou_stiel_viscosity` | Liquid viscosity (Pa s) (Letsou-Stiel) | tc, pc, mw, t > 0; finite omega; nonnegative estimate | 8.609e+00 | 3.426e-01 |
| `lydersen_pc` | Critical pressure (Pa) (Lydersen) | mw > 0; finite sum | 1.669e+00 | 2.284e-01 |
| `lydersen_tc` | Critical temperature (K) (Lydersen) | tb > 0; finite sum | 1.208e+00 | 2.048e-01 |
| `lydersen_vc` | Critical molar volume (m³/mol) (Lydersen) | Finite sum | 7.629e-01 | 2.119e-01 |
| `nasa7_cp_r` | Heat capacity / R (unitless) (NASA 7-term) | t > 0; caller selects coefficient temperature range | 0.000e+00 | 3.690e-01 |
| `nasa7_h_rt` | Enthalpy / (R T) (unitless) (NASA 7-term) | t > 0; caller selects coefficient temperature range | 1.106e+00 | 4.194e-01 |
| `nasa7_s_r` | Entropy / R (unitless) (NASA 7-term) | t > 0; caller selects coefficient temperature range | 7.893e-01 | 3.782e-01 |
| `nasa9_cp_r` | Heat capacity / R (unitless) (NASA 9-term) | t > 0; caller selects coefficient temperature range | 7.911e-01 | 3.312e-01 |
| `nasa9_h_rt` | Enthalpy / (R T) (unitless) (NASA 9-term) | t > 0; caller selects coefficient temperature range | 5.862e-01 | 2.720e-01 |
| `nasa9_s_r` | Entropy / R (unitless) (NASA 9-term) | t > 0; caller selects coefficient temperature range | 1.318e+00 | 2.498e-01 |
| `parse_record` | Optional borrowed record (no numeric unit) | Eight fields; 12 supported forms; 0 < tmin < tmax | 0.000e+00 | 0.000e+00 |
| `pitzer_enthalpy` | Enthalpy of vaporization (J/mol) (Pitzer) | 0 < t ≤ tc; finite omega | 6.951e+00 | 2.398e-01 |
| `rackett_volume` | Saturated liquid molar volume (m³/mol) (Rackett) | 0 < t ≤ tc | 9.002e-01 | 2.622e-01 |
| `rackett_volume_ref` | Saturated liquid molar volume (m³/mol) (Rackett) | 0 < t ≤ tc; t_ref ≤ tc | 6.407e-01 | 4.193e-01 |
| `record_eval` | Property (selected form's units) | Supported record form; tmin ≤ t ≤ tmax | 2.599e+01 | 3.555e-01 |
| `riedel_enthalpy` | Enthalpy of vaporization (J/mol) (Riedel) | 0 < tb < tc; pc > 0 | 2.340e+00 | 2.615e-01 |
| `sato_riedel_conductivity` | Liquid thermal conductivity (W/(m K)) (Sato-Riedel) | mw, tb, tc, t > 0; tb < tc; t ≤ tc | 1.702e+00 | 4.107e-01 |
| `shomate_cp` | Heat capacity (J/(mol K)) (Shomate) | t > 0; caller selects coefficient temperature range | 0.000e+00 | 3.479e-01 |
| `shomate_enthalpy` | H − H(298.15 K) (kJ/mol) (Shomate) | t > 0; caller selects coefficient temperature range | 5.119e+01 | 1.397e-01 |
| `shomate_entropy` | Entropy (J/(mol K)) (Shomate) | t > 0; caller selects coefficient temperature range | 0.000e+00 | 3.780e-01 |
| `wagner36_pressure` | Vapor pressure (Pa) (Wagner 3-6) | 0 < t ≤ tc | 7.554e+01 | 4.542e-01 |
| `wagner_pressure` | Vapor pressure (Pa) (Wagner 2.5-5) | 0 < t ≤ tc | 5.023e+01 | 4.207e-01 |
| `watson_enthalpy` | Enthalpy of vaporization (reference enthalpy units) (Watson) | 0 < t ≤ tc; 0 < t_ref < tc | 8.471e-01 | 3.283e-01 |

The shared key helper has no numerical route O measurement:

| Function | What it gives | Domain |
|---|---|---|
| `is_inchikey` | Format match (unitless) | Key text; checks shape, not the check digit. |

Load one caller record and evaluate it. All numbers below are invented test numbers, not property
data; this polynomial describes no compound. Empty key and identifier fields are permitted.

```rs
use ricemath_chem_props::{parse_record, record_eval};

let record = parse_record("example;;;cp;dippr100;200;400;2 0.5 0 0 0")?
    .expect("the invented test record is not blank");
let cp = record_eval(&record, 300.0_f64)?;
assert_eq!(cp, 152.0);
Ok::<(), ricemath_chem_props::Error>(())
```

## Handle errors and choose input types

`Error` is non-exhaustive; include a fallback arm when matching it.
`Error::InvalidInput { name, reason }` identifies the first invalid argument in signature order:
NaN, infinity, a failed domain rule, mismatched group slices, or a malformed record field.
`Error::NoValue { reason }` means the calculation cannot return a finite, normal-or-zero value in
the output type, or produces a negative result where the method requires a nonnegative result.
A computation that underflows to zero in `f64` returns zero. An unattainable Antoine inverse also
returns `NoValue`. `is_inchikey` instead returns false for a malformed key.

Use positive absolute temperatures except for Antoine, whose temperature follows its coefficients
and requires `t + c > 0`. Methods using critical-temperature differences enforce `t <= tc`;
COSTALD requires `0.25 <= t / tc <= 0.95`. Watson reference temperature and boiling temperatures
used below the critical point must be strictly below `tc`; Rackett's reference may equal `tc`.
DIPPR forms also check their coefficient-specific domains. Callers select valid coefficient ranges,
including the NASA temperature range; these checks do not establish physical applicability.

The sealed `Float` trait supports `f32` and `f64`. Numerical functions compute in `f64`, then round
once to the requested type. A result representable in `f64` may give `NoValue` in `f32`.
`parse_record` stores `f64` coefficients; `record_eval` accepts either output type.
For `no_std`, disable the default `std` feature (see [Install](#install)).

All transcendental functions use `libm`. The core allocates nothing and forbids unsafe code.
The shared root API also includes `Compound`, `Form`, `Record`, `Float`, `Error`, `GAS_CONSTANT`,
`INCHIKEY_LEN`, and `VERSION`.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 118 function/type entries for 59 functions: 2,228 fixture rows, including 1,102 expected-error rows.
Route O replays a 60-digit mpmath oracle; `worst` is absolute error divided by `epsilon * scale`, with maxima 105.8 (`f64`) and 0.4694 (`f32`), compared with each fixture's bound.
Route S checks alternative evaluations at 120 digits during generation; route P tests identities, limits, and rounding in Rust, as described in [PLAN.md](PLAN.md) and [spec/](spec/).
These are equation-evaluation checks with invented inputs, not measured physical accuracy; route X (an independent property library) is absent.
The report counts route O rows only; it supplies no S/P counts. Method constants are not yet checked against the cited originals.

## Other languages

### JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper, published on npm as `@ricemath/chem-props`.

```sh
npm install @ricemath/chem-props
```

See [docs/wasm.md](docs/wasm.md).

### Python

The repository of this crate also contains a binding over the C library (package `pyrmathchemprops` in `python/`, ctypes and pyo3) for Python.
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library (`capi/`) with 123 functions: a `double` and an `_f32` entry point for each of 60 functions, plus three error and version helpers.
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with the same 60 functions (`wasm/`) and a typed JavaScript wrapper (`wasm/js/`) for WebAssembly and JavaScript.
Status: complete, not yet published.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port (package `chemprops` in `go/`, standard library only, `float32` and `float64`) for Go.
Status: complete, not yet published.
Install: `go get ricemath.com/chem-props@latest`.
See https://pkg.go.dev/ricemath.com/chem-props and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library through FFI::Platypus (`perl/`) for Perl.
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in over the WebAssembly module (`excel/`) for Excel (Office add-in).
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains an XLL add-in for 64-bit Excel for Windows (`excel-xll/`) for Excel (XLL add-in).
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library (`matlab/`) for MATLAB and Octave.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specs record every citation below as `read: none`, `locator: missing`. Equations and constants
were recalled; listing a source does not claim that its text was consulted. See [PROVENANCE.md](PROVENANCE.md).

- [Vapor pressure](spec/vapor.yaml): Antoine (1888); Wagner (1973).
- [Corresponding states](spec/vapor_cs.yaml): Lee and Kesler (1975); Ambrose and Walton (1989); Pitzer et al. (1955).
- [DIPPR forms](spec/dippr.yaml): AIChE DIPPR project 801 equation forms; no coefficient data included.
- [Ideal-gas polynomials](spec/nasa.yaml): McBride, Zehe and Gordon (2002), NASA/TP-2002-211556; Shomate (1954).
- [Liquid volume](spec/density.yaml): Rackett (1970); Spencer and Danner (1972); Hankinson and Thomson (1979), COSTALD.
- [Transport](spec/transport.yaml): Letsou and Stiel (1973); Neufeld, Janzen and Aziz (1972); Sato-Riedel and Eucken relations via recalled textbook literature of Reid, Prausnitz and Poling.
- [Vaporization](spec/vaporization.yaml): Watson (1943); Pitzer et al. (1955); Riedel (1954); Chen (1965).
- [Joback](spec/joback.yaml): Joback and Reid (1987).
- [Lydersen](spec/lydersen.yaml): Lydersen (1955).
- [Constantinou-Gani](spec/constantinou_gani.yaml): Constantinou and Gani (1994); Constantinou, Gani and O'Connell (1995).
- [Group sums](spec/groups.yaml): the group-contribution principle attributed to Joback-Reid, Lydersen, and Constantinou-Gani.
- [Record loader](spec/loader.yaml): the crate's own record format; no external source.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).
