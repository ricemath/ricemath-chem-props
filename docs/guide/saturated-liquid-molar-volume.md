# Estimate saturated liquid molar volume

Estimate saturated liquid molar volume (m³/mol) with Rackett, the Spencer-Danner form, or Hankinson-Thomson COSTALD. Supply critical constants and a Rackett factor, a reference volume, or a COSTALD characteristic volume and acentric factor. The crate embeds no fluid data.

## Compute volume with a Rackett reference point

These invented inputs describe no fluid. The example computes a reference volume, then checks that the reference form reproduces the direct Rackett calculation at the target temperature.

```rust
use ricemath_chem_props::{rackett_volume, rackett_volume_ref};
use std::io::Write;

let tc = 640.0_f64; // K; invented critical temperature
let pc = 3.2e6_f64; // Pa; invented critical pressure
let zra = 0.27_f64; // Dimensionless invented Rackett factor
let t_ref = 320.0_f64; // K
let t = 400.0_f64; // K
let v_ref = rackett_volume(tc, pc, zra, t_ref)?; // m^3/mol
let v = rackett_volume_ref(tc, zra, t_ref, v_ref, t)?;
let direct = rackett_volume(tc, pc, zra, t)?;
assert!((v - direct).abs() <= 16.0 * f64::EPSILON * direct.abs());
writeln!(
    std::io::stdout(),
    "saturated liquid molar volume = {v} m^3/mol"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

Use `costald_volume(tc, v_star, omega, t)` for COSTALD, with a supplied characteristic volume and acentric factor. A molar volume is not a mass density; any conversion also needs a consistent molar mass.

## Check inputs before computing

All inputs must be finite. API ranges do not establish applicability to your fluid.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `tc`, Rackett `pc` | K, Pa | Positive | `InvalidInput` |
| Rackett `zra` | Dimensionless | Positive | `InvalidInput` |
| Rackett `t`, `t_ref` | K | `0 < t <= tc`, `0 < t_ref <= tc` | `InvalidInput` |
| Rackett `v_ref` | m³/mol | Positive | `InvalidInput` |
| COSTALD `v_star` | m³/mol | Positive | `InvalidInput` |
| COSTALD `omega` | Dimensionless | Finite | `InvalidInput` |
| COSTALD `t` | K | Positive; `0.25 <= t / tc <= 0.95` | `InvalidInput` |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first argument that fails a domain check; correct it before retrying. `NoValue { reason }` covers negative, nonfinite, or nonzero subnormal volumes in the output type. Inspect the parameters and consider `f64` for representability failures. Propagate with `?`; include a fallback arm if matching non-exhaustive `Error`.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines scales and tolerances. Invented cases test numerical evaluation, not measured liquid density accuracy.

| Function | worst f64 | worst f32 |
|---|---|---|
| `rackett_volume` | 9.002e-1 | 2.622e-1 |
| `rackett_volume_ref` | 6.407e-1 | 4.193e-1 |
| `costald_volume` | 2.827e0 | 2.899e-1 |

## Avoid pitfalls near the domain edges

Use Pa for `pc`, not a pressure in another unit. `zra` is the Rackett factor; `v_star` is the COSTALD characteristic volume. Do not replace them with other critical parameters without justification. Rackett accepts `t = tc` and `t_ref = tc`; COSTALD accepts both reduced-temperature endpoints but excludes the critical point. Calculations use `f64`, then round once for `f32`; nonzero subnormal or overflowing volumes give `NoValue`. Underflow to zero in `f64` returns zero.

## Related functions and guides

See [density API and equations](../../src/density.rs) and [spec with Rackett, Spencer-Danner, Hankinson-Thomson citations](../../spec/density.yaml). To compute saturation pressure, [use vapor-pressure methods](vapor-pressure-and-saturation-temperature.md); for another density equation, [evaluate DIPPR form 105](dippr-equation-forms.md).
