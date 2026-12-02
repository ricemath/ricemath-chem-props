# Compute ideal-gas heat capacity, enthalpy, and entropy

Compute ideal-gas heat capacity (J/(mol K)), molar enthalpy (J/mol), and molar entropy (J/(mol K)) with NASA 7-term, NASA 9-term, or Shomate polynomials. Supply coefficients for the required temperature interval; the crate does not select intervals or embed fluid data. The NASA forms are cited to McBride, Zehe, and Gordon, NASA/TP-2002-211556, in the crate spec.

## Compute molar properties from NASA coefficients

This invented NASA 7-term array describes no species. Multiply the dimensionless results by the molar gas constant, and enthalpy by temperature too.

```rust
use ricemath_chem_props::{GAS_CONSTANT, nasa7_cp_r, nasa7_h_rt, nasa7_s_r};
use std::io::Write;

let a = [3.5_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]; // Invented coefficients
let t = 400.0_f64; // K
let cp = GAS_CONSTANT * nasa7_cp_r(&a, t)?; // J/(mol K)
let h = GAS_CONSTANT * t * nasa7_h_rt(&a, t)?; // J/mol
let s = GAS_CONSTANT * nasa7_s_r(&a, t)?; // J/(mol K)
assert!(cp.is_finite() && h.is_finite() && s.is_finite());
writeln!(
    std::io::stdout(),
    "cp = {cp} J/(mol K); h = {h} J/mol; s = {s} J/(mol K)"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

For NASA 9-term arrays use `nasa9_cp_r`, `nasa9_h_rt`, and `nasa9_s_r` with the same output conversions. `shomate_cp` and `shomate_entropy` return J/(mol K) directly; `shomate_enthalpy` returns `H - H(298.15 K)` in **kJ/mol**, not J/mol.

## Check inputs before computing

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `t` | K | Finite and positive; within caller-selected coefficient interval | `InvalidInput` for nonfinite or nonpositive; interval unchecked |
| NASA 7 `a` | NASA coefficient units | Seven finite entries `a0..a6`; `a5`, `a6` are integration constants | `InvalidInput`; wrong length is a compile error |
| NASA 9 `a` | NASA coefficient units | Nine finite entries `a0..a6`, `b1`, `b2` | `InvalidInput`; wrong length is a compile error |
| Shomate `c` | Shomate coefficient units | Eight finite entries `[A, B, C, D, E, F, G, H]` | `InvalidInput`; wrong length is a compile error |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first invalid array or temperature. Correct that input. `NoValue { reason }` indicates a nonfinite or nonzero subnormal output for the requested type; inspect extreme temperatures and coefficients, and consider `f64`. Propagate with `?`; include a fallback arm if matching non-exhaustive `Error`. Negative results are allowed: the API does not check physical plausibility. Check conversions after the API call too, since your multiplications are outside its result checks.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines scales and tolerances. These invented cases test arithmetic, not agreement with measured properties or the example's later unit conversions.

| Function | worst f64 | worst f32 |
|---|---|---|
| `nasa7_cp_r` | 0.000e0 | 3.690e-1 |
| `nasa7_h_rt` | 1.106e0 | 4.194e-1 |
| `nasa7_s_r` | 7.893e-1 | 3.782e-1 |
| `nasa9_cp_r` | 7.911e-1 | 3.312e-1 |
| `nasa9_h_rt` | 5.862e-1 | 2.720e-1 |
| `nasa9_s_r` | 1.318e0 | 2.498e-1 |
| `shomate_cp` | 0.000e0 | 3.479e-1 |
| `shomate_enthalpy` | 5.119e1 | 1.397e-1 |
| `shomate_entropy` | 0.000e0 | 3.780e-1 |

## Avoid pitfalls near the domain edges

Pass K to Shomate: the function scales temperature internally. NASA outputs are dimensionless ratios; preserve the supplied enthalpy and entropy reference constants when comparing datasets. No function switches coefficient sets at an interval boundary. All calculations use `f64` and round once for `f32`; nonzero subnormal or overflowing outputs give `NoValue`, while underflow to zero in `f64` returns zero. Small positive temperatures can amplify inverse powers and logarithms.

## Related functions and guides

See [NASA and Shomate API and equations](../../src/nasa.rs) and [spec with citations](../../spec/nasa.yaml). For other temperature-dependent fits, [evaluate DIPPR forms](dippr-equation-forms.md); for liquid volume, [use Rackett or COSTALD](saturated-liquid-molar-volume.md).
