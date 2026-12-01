# ricemath-chem-props

Pure-component property correlations and estimation methods in Rust for `f32` and `f64`: vapor
pressure (Antoine, Wagner, Lee-Kesler, Ambrose-Walton), the DIPPR equation forms 100 to 107,
ideal-gas cp, h and s polynomials (NASA 7-term and 9-term, Shomate), saturated liquid volume
(Rackett, COSTALD), viscosity and thermal conductivity estimates (Letsou-Stiel, Chapman-Enskog,
Sato-Riedel, Eucken), the enthalpy of vaporization (Watson, Pitzer, Riedel, Chen), the
group-contribution estimates of Joback, Lydersen and Constantinou-Gani, and a loader for caller
coefficient records. `no_std`, no allocation, no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`).

The crate holds the equations, not the data. All coefficients and group contributions are caller
inputs: the crate embeds no property table (many published tables are licensed data). Load your own
coefficients (DIPPR, ChemSep, Yaws, your own fits) with the loader. Compounds are keyed by name,
InChIKey and PubChem CID, never by CAS number.

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the compound key, the Antoine and Wagner
vapor pressure, the group sum, the oracle fixtures of every planned function and the gate. The
SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the
crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits and a second route at 120 digits,
and by properties. Temperatures are in K; pressures in Pa; other units are in the module docs.

```rust
use ricemath_chem_props::{antoine_pressure, wagner_pressure};

// test coefficients, not property data
let p = antoine_pressure(4.5_f64, 1500.0, -60.0, 360.0).unwrap(); // 10^-0.5
let pw = wagner_pressure(&[-7.8_f64, 1.6, -2.1, -2.9], 560.0, 4.5e6, 300.0).unwrap();
```

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
