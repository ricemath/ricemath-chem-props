# Compute vapor pressure and saturation temperature

Compute vapor pressure (vapour pressure, Pa) with Antoine, Wagner, Lee-Kesler, or Ambrose-Walton, and recover saturation temperature with inverse Antoine. Antoine units follow your coefficients; the other pressure methods use K and Pa. Supply your own coefficients or critical constants: the crate embeds no fluid data.

## Compute pressure and recover temperature

This invented Antoine fit uses K and Pa and describes no fluid. `?` propagates errors; the test prints both results.

```rust
use ricemath_chem_props::{antoine_pressure, antoine_temperature};
use std::io::Write;

let t = 400.0_f64; // K
let p = antoine_pressure(4.5_f64, 1500.0, -60.0, t)?; // Pa for this fit
let recovered = antoine_temperature(4.5_f64, 1500.0, -60.0, p)?;
assert!((recovered - t).abs() < 1e-9);
writeln!(
    std::io::stdout(),
    "pressure = {p} Pa; saturation temperature = {recovered} K"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

Use `wagner_pressure` for the Wagner 2.5-5 form or `wagner36_pressure` for the 3-6 form. Lee-Kesler and Ambrose-Walton take `tc`, `pc`, and acentric factor `omega`. `acentric_factor` takes a supplied saturation pressure at `0.7 tc`; `lee_kesler_acentric` estimates it from normal boiling temperature. Only Antoine has a supplied inverse.

## Check inputs before computing

All inputs must be finite. These are API domains, not validated fluid fit intervals.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Antoine `a`, `b`, `c` | Fit units, base-10 form | Finite; negative `b` allowed | `InvalidInput` |
| Antoine `t` | Fit temperature unit | `t + c > 0` | `InvalidInput` |
| Antoine inverse `p` | Fit pressure unit | `p > 0` | `InvalidInput` |
| Wagner `coef` | Dimensionless | Four finite coefficients | `InvalidInput` |
| `tc`, `pc` | K, Pa | Positive | `InvalidInput` |
| Other pressure `t` | K | `0 < t <= tc` | `InvalidInput` |
| `omega` | Dimensionless | Finite | `InvalidInput` |
| `psat` for acentric factor | Pa | Positive; supply at `0.7 tc` | `InvalidInput` for nonpositive values |
| `tb` for Lee-Kesler acentric | K | `0 < tb < tc` | `InvalidInput` |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first bad argument; correct it before retrying. `NoValue { reason }` covers an unattainable Antoine inverse or a result outside the output type's finite, normal-or-zero range. Prefer `f64` for extreme pressures and inspect the coefficients. Propagate errors with `?`; include a fallback arm if matching the non-exhaustive `Error` enum.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines each scale and tolerance. Invented cases test arithmetic, not agreement with measured fluid properties.

| Function | worst f64 | worst f32 |
|---|---|---|
| `antoine_pressure` | 3.127e1 | 4.694e-1 |
| `antoine_temperature` | 3.262e1 | 4.073e-1 |
| `wagner_pressure` | 5.023e1 | 4.207e-1 |
| `wagner36_pressure` | 7.554e1 | 4.542e-1 |
| `lee_kesler_pressure` | 1.525e1 | 4.635e-1 |
| `ambrose_walton_pressure` | 1.058e2 | 3.127e-1 |
| `acentric_factor` | 2.500e-1 | 2.845e-1 |
| `lee_kesler_acentric` | 3.468e1 | 2.399e-1 |

## Avoid pitfalls near the domain edges

Keep Antoine pressure and temperature units consistent with its base-10 coefficients. Stay within the fit interval yourself. Near `t + c = 0`, pressures can leave the normal `f32` range. All functions compute in `f64` and round once; a nonzero subnormal result gives `NoValue`, while underflow to zero during `f64` computation returns zero. Wagner returns `pc` at `t = tc`.

## Related functions and guides

See [vapor API and input rules](../../src/vapor.rs), [corresponding-states API](../../src/vapor_cs.rs), and their citations in [vapor spec](../../spec/vapor.yaml) and [corresponding-states spec](../../spec/vapor_cs.yaml). For other caller fits, [evaluate DIPPR forms](dippr-equation-forms.md); for liquid volume, [use Rackett or COSTALD](saturated-liquid-molar-volume.md).
