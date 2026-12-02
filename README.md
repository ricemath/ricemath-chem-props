# ricemath-chem-props

Compute pure-component vapor pressure (Pa), heat capacity (J/(mol K)), liquid molar volume (m³/mol), and transport properties in Rust for engineers and scientists using Antoine, Wagner, DIPPR, NASA, Shomate, and group-contribution methods.

All coefficients and group contributions are caller inputs. The crate embeds no property data.
Compounds use names, InChIKeys, and PubChem CIDs as keys. Correlations allocate nothing.

## What you can compute

These links reserve the filenames for the upcoming guides; the guide pages are not yet present.

- [Compute vapor pressure and saturation temperature](docs/guide/vapor-pressure-and-saturation-temperature.md): Antoine, Wagner, Lee-Kesler, Ambrose-Walton, and acentric factors.
- [Evaluate DIPPR equation forms](docs/guide/dippr-equation-forms.md): caller coefficients for forms 100, 101, 102, 104, 105, 106, and 107.
- [Compute ideal-gas heat capacity, enthalpy, and entropy](docs/guide/ideal-gas-heat-capacity-enthalpy-entropy.md): NASA 7-term, NASA 9-term, and Shomate.
- [Estimate saturated liquid molar volume](docs/guide/saturated-liquid-molar-volume.md): Rackett, Spencer-Danner, and COSTALD.
- [Estimate viscosity and thermal conductivity](docs/guide/viscosity-and-thermal-conductivity.md): Letsou-Stiel, Chapman-Enskog, Sato-Riedel, and Eucken.
- [Estimate enthalpy of vaporization](docs/guide/enthalpy-of-vaporization.md): Watson, Pitzer, Riedel, and Chen.
- [Estimate properties from group contributions](docs/guide/properties-from-group-contributions.md): Joback-Reid, Lydersen, and Constantinou-Gani.
- [Load and evaluate caller coefficients](docs/guide/load-and-evaluate-caller-coefficients.md): borrowed text records with temperature bounds.

## Install and compute vapor pressure

The package is unpublished (`publish = false`, version `0.0.0`). For a local checkout,
put this entry under your application's `[dependencies]`, adjusting the path:

```toml
ricemath-chem-props = { path = "../ricemath-chem-props-rust" }
```

Compute Antoine vapor pressure and recover its saturation temperature. Antoine pressure and
temperature units follow the supplied coefficients; these invented coefficients describe no fluid.
The example is tested by `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).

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

## Function index

The names below come from the re-exports in [src/lib.rs](src/lib.rs).
Every free function at the crate root is listed. Numerical functions return `Result<T, Error>`;
`parse_record` returns `Result<Option<Record<'_>>, Error>`, and `is_inchikey` returns `bool`.
Temperatures are in K and pressures in Pa unless stated otherwise. `tc`, `pc`, and `tb` denote
critical temperature, critical pressure, and normal boiling temperature. `omega` and compressibility
factors are dimensionless. Group sums use each method's contribution units; no contribution tables
are included. Array lengths, coefficient order, and full input rules are in the linked module docs.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `is_inchikey` | Format match (unitless) | Key (text) | Checks shape, not the check digit; [compound](src/compound.rs). |
| `cg_omega` | Acentric factor (unitless) | Contribution sum (method units) | Constantinou-Gani-O'Connell; [group estimates](src/constantinou_gani.rs). |
| `cg_pc` | Critical pressure (Pa) | Contribution sum (method units) | Constantinou-Gani. |
| `cg_tb` | Normal boiling temperature (K) | Contribution sum (method units) | Constantinou-Gani. |
| `cg_tc` | Critical temperature (K) | Contribution sum (method units) | Constantinou-Gani. |
| `cg_tm` | Melting temperature (K) | Contribution sum (method units) | Constantinou-Gani. |
| `cg_vc` | Critical molar volume (m³/mol) | Contribution sum (method units) | Constantinou-Gani. |
| `costald_volume` | Saturated liquid molar volume (m³/mol) | `tc`, `t` (K), `v_star` (m³/mol), `omega` | Hankinson-Thomson COSTALD; [density](src/density.rs). |
| `rackett_volume` | Saturated liquid molar volume (m³/mol) | `tc`, `t` (K), `pc` (Pa), `zra` | Rackett, Spencer-Danner. |
| `rackett_volume_ref` | Saturated liquid molar volume (m³/mol) | `tc`, `t_ref`, `t` (K), `v_ref` (m³/mol), `zra` | Rackett relative to a supplied reference point. |
| `dippr_100` | Property (coefficient units) | `c` (5 coefficients), `t` (K) | Polynomial; [DIPPR forms](src/dippr.rs). |
| `dippr_101` | Property (coefficient units) | `c` (5 coefficients), `t` (K) | Exponential form. |
| `dippr_102` | Property (coefficient units) | `c` (4 coefficients), `t` (K) | Rational power form. |
| `dippr_104` | Property (coefficient units) | `c` (5 coefficients), `t` (K) | Inverse-power form. |
| `dippr_105` | Density (coefficient units) | `c` (4 coefficients), `t` (K) | Density form with temperature limit in `c`. |
| `dippr_106` | Property (coefficient units) | `c` (5 coefficients), `tc`, `t` (K) | Reduced-temperature power form. |
| `dippr_107` | Heat capacity (coefficient units) | `c` (5 coefficients), `t` (K) | Hyperbolic form. |
| `group_sum` | Weighted contribution sum (contribution units) | Counts (unitless), contributions (method units) | Equal-length slices; empty slices give zero; [groups](src/groups.rs). |
| `joback_cp` | Ideal-gas heat capacity (J/(mol K)) | 4 contribution sums (method units), `t` (K) | Joback-Reid polynomial; [Joback](src/joback.rs). |
| `joback_gf` | Gibbs energy of formation (J/mol) | Contribution sum (method units) | Joback-Reid. |
| `joback_hf` | Enthalpy of formation (J/mol) | Contribution sum (method units) | Joback-Reid. |
| `joback_hfus` | Enthalpy of fusion (J/mol) | Contribution sum (method units) | Joback-Reid. |
| `joback_hvap` | Enthalpy of vaporization (J/mol) | Contribution sum (method units) | Joback-Reid at normal boiling point. |
| `joback_pc` | Critical pressure (Pa) | Atom count (unitless), contribution sum (method units) | Joback-Reid. |
| `joback_tb` | Normal boiling temperature (K) | Contribution sum (method units) | Joback-Reid. |
| `joback_tc` | Critical temperature (K) | `tb` (K), contribution sum (method units) | Joback-Reid. |
| `joback_tm` | Melting temperature (K) | Contribution sum (method units) | Joback-Reid. |
| `joback_vc` | Critical molar volume (m³/mol) | Contribution sum (method units) | Joback-Reid. |
| `joback_viscosity` | Liquid viscosity (Pa s) | `mw` (g/mol), 2 contribution sums (method units), `t` (K) | Joback-Reid. |
| `parse_record` | Optional borrowed record (no numeric unit) | One semicolon-delimited text line | Blank/comment lines give `None`; [loader](src/loader.rs). |
| `record_eval` | Property (selected form's units) | Record, `t` (K) | Enforces the record's inclusive temperature bounds. |
| `lydersen_pc` | Critical pressure (Pa) | `mw` (g/mol), contribution sum (method units) | [Lydersen](src/lydersen.rs). |
| `lydersen_tc` | Critical temperature (K) | `tb` (K), contribution sum (method units) | Lydersen. |
| `lydersen_vc` | Critical molar volume (m³/mol) | Contribution sum (method units) | Lydersen. |
| `nasa7_cp_r` | Heat capacity / R (unitless) | `a` (7 coefficients), `t` (K) | Caller selects the coefficient range; [NASA and Shomate](src/nasa.rs). |
| `nasa7_h_rt` | Enthalpy / (R T) (unitless) | `a` (7 coefficients), `t` (K) | NASA 7-term. |
| `nasa7_s_r` | Entropy / R (unitless) | `a` (7 coefficients), `t` (K) | NASA 7-term. |
| `nasa9_cp_r` | Heat capacity / R (unitless) | `a` (9 coefficients), `t` (K) | NASA 9-term. |
| `nasa9_h_rt` | Enthalpy / (R T) (unitless) | `a` (9 coefficients), `t` (K) | NASA 9-term. |
| `nasa9_s_r` | Entropy / R (unitless) | `a` (9 coefficients), `t` (K) | NASA 9-term. |
| `shomate_cp` | Heat capacity (J/(mol K)) | `c` (8 coefficients), `t` (K) | Shomate, scaled temperature internally. |
| `shomate_enthalpy` | H − H(298.15 K) (kJ/mol) | `c` (8 coefficients), `t` (K) | Shomate reference enthalpy difference. |
| `shomate_entropy` | Entropy (J/(mol K)) | `c` (8 coefficients), `t` (K) | Shomate. |
| `chapman_enskog_viscosity` | Gas viscosity (Pa s) | `mw` (g/mol), `sigma` (Å), `eps_k`, `t` (K) | Neufeld collision integral; [transport](src/transport.rs). |
| `eucken_conductivity` | Gas thermal conductivity (W/(m K)) | `mw` (g/mol), `cv` (J/(mol K)), `eta` (Pa s) | Eucken. |
| `eucken_modified_conductivity` | Gas thermal conductivity (W/(m K)) | `mw` (g/mol), `cv` (J/(mol K)), `eta` (Pa s) | Modified Eucken. |
| `letsou_stiel_viscosity` | Liquid viscosity (Pa s) | `tc`, `t` (K), `pc` (Pa), `omega`, `mw` (g/mol) | Letsou-Stiel. |
| `sato_riedel_conductivity` | Liquid thermal conductivity (W/(m K)) | `tc`, `tb`, `t` (K), `mw` (g/mol) | Sato-Riedel. |
| `antoine_pressure` | Vapor pressure (coefficient pressure units) | `a`, `b`, `c` (coefficient units), `t` (coefficient temperature units) | Base-10 Antoine; [vapor](src/vapor.rs). |
| `antoine_temperature` | Saturation temperature (coefficient temperature units) | `a`, `b`, `c` (coefficient units), `p` (coefficient pressure units) | Inverse base-10 Antoine. |
| `wagner_pressure` | Vapor pressure (Pa) | 4 unitless coefficients, `tc`, `t` (K), `pc` (Pa) | Wagner 2.5-5 form. |
| `wagner36_pressure` | Vapor pressure (Pa) | 4 unitless coefficients, `tc`, `t` (K), `pc` (Pa) | Wagner 3-6 form. |
| `acentric_factor` | Acentric factor (unitless) | `pc`, `psat` (Pa) | Supply `psat` at 0.7 `tc`; [corresponding states](src/vapor_cs.rs). |
| `ambrose_walton_pressure` | Vapor pressure (Pa) | `tc`, `t` (K), `pc` (Pa), `omega` | Ambrose-Walton. |
| `lee_kesler_acentric` | Acentric factor (unitless) | `tc`, `tb` (K), `pc` (Pa) | Lee-Kesler at normal boiling pressure. |
| `lee_kesler_pressure` | Vapor pressure (Pa) | `tc`, `t` (K), `pc` (Pa), `omega` | Lee-Kesler. |
| `chen_enthalpy` | Enthalpy of vaporization (J/mol) | `tc`, `tb` (K), `pc` (Pa) | Chen at normal boiling point; [vaporization](src/vaporization.rs). |
| `pitzer_enthalpy` | Enthalpy of vaporization (J/mol) | `tc`, `t` (K), `omega` | Pitzer. |
| `riedel_enthalpy` | Enthalpy of vaporization (J/mol) | `tc`, `tb` (K), `pc` (Pa) | Riedel at normal boiling point. |
| `watson_enthalpy` | Enthalpy of vaporization (reference enthalpy units) | `tc`, `t_ref`, `t` (K), `h_ref` (e.g. J/mol), `n` (unitless) | Watson with caller-supplied exponent. |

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
For `no_std`, disable the default `std` feature:

```toml
ricemath-chem-props = { path = "../ricemath-chem-props-rust", default-features = false }
```

All transcendental functions use `libm`. The core allocates nothing and forbids unsafe code.
The shared root API also includes `Compound`, `Form`, `Record`, `Float`, `Error`, `GAS_CONSTANT`,
`INCHIKEY_LEN`, and `VERSION`.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 118 function/type entries for 59 functions: 2,228 fixture rows, including 1,102 expected-error rows.
Route O replays a 60-digit mpmath oracle; `worst` is absolute error divided by `epsilon * scale`, with maxima 105.8 (`f64`) and 0.4694 (`f32`), compared with each fixture's bound.
Route S checks alternative evaluations at 120 digits during generation; route P tests identities, limits, and rounding in Rust, as described in [PLAN.md](PLAN.md) and [spec/](spec/).
These are equation-evaluation checks with invented inputs, not measured physical accuracy; route X (an independent property library) is absent.
The report counts route O rows only; it supplies no S/P counts. Method constants still need checking against the cited originals before release.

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
