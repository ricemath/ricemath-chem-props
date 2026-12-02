# Estimate enthalpy of vaporization

Estimate molar enthalpy of vaporization (latent heat, J/mol) with Watson scaling, Pitzer corresponding states, or Riedel and Chen at the normal boiling point. Watson returns the units of your reference enthalpy. Supply all fluid parameters.

## Compute latent heat at another temperature

These invented inputs describe no fluid. Watson scales a reference enthalpy to the target temperature using a caller exponent.

```rust
use ricemath_chem_props::watson_enthalpy;

let tc = 560.0_f64; // K; invented critical temperature
let t_ref = 300.0_f64; // K
let h_ref = 30_000.0_f64; // J/mol; invented reference enthalpy
let n = 0.38_f64; // Dimensionless caller exponent
let h = watson_enthalpy(tc, t_ref, h_ref, n, 400.0)?; // J/mol
assert!(h > 0.0 && h < h_ref);
assert_eq!(watson_enthalpy(tc, t_ref, h_ref, n, tc)?, 0.0);
Ok::<(), ricemath_chem_props::Error>(())
```

Use `pitzer_enthalpy(tc, omega, t)` when you have critical temperature and acentric factor. `riedel_enthalpy(tc, pc, tb)` and `chen_enthalpy(tc, pc, tb)` estimate enthalpy at the normal boiling point, rather than at an arbitrary target temperature.

## Check inputs before computing

All inputs must be finite.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `tc`, `t` | K | Positive; `t <= tc` | `InvalidInput` |
| Watson `t_ref` | K | `0 < t_ref < tc` | `InvalidInput` |
| Watson `h_ref`, `n` | Reference enthalpy units, dimensionless | Positive | `InvalidInput` |
| Pitzer `omega` | Dimensionless | Finite | `InvalidInput` |
| Riedel/Chen `pc`, `tb` | Pa, K | Positive; `tb < tc` | `InvalidInput` |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first failed check. Correct the temperature, pressure, or reference input. `NoValue { reason }` means the estimate is negative, nonfinite, or nonzero subnormal in the requested type; inspect the parameters and method domain.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines scales and tolerances. These invented cases test equation evaluation, not physical accuracy.

| Function | worst f64 | worst f32 |
|---|---|---|
| `watson_enthalpy` | 8.471e-1 | 3.283e-1 |
| `pitzer_enthalpy` | 6.951e0 | 2.398e-1 |
| `riedel_enthalpy` | 2.340e0 | 2.615e-1 |
| `chen_enthalpy` | 6.671e0 | 3.543e-1 |

## Avoid pitfalls near the domain edges

Watson and Pitzer give zero at `t = tc`; they reject `t > tc`. Watson rejects `t_ref = tc`. Riedel and Chen require Pa for critical pressure and reject `tb = tc`. Molar latent heat is not mass-specific latent heat; conversion requires molar mass and consistent units.

## Related functions and guides

See [vaporization API and equations](../../src/vaporization.rs) and [spec and citations](../../spec/vaporization.yaml). To estimate a normal boiling temperature, [use group contributions](properties-from-group-contributions.md). To compute saturation pressure, [use vapor-pressure methods](vapor-pressure-and-saturation-temperature.md). Return to the [guide index](index.md).
