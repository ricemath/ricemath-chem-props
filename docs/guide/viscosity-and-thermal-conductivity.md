# Estimate viscosity and thermal conductivity

Estimate liquid or gas viscosity (Pa s) and thermal conductivity (W/(m K)) with Letsou-Stiel, Chapman-Enskog with the Neufeld collision integral, Sato-Riedel, or Eucken. Supply all fluid parameters; the crate includes no property data.

## Compute gas viscosity and conductivity

These invented inputs describe no fluid. Use Chapman-Enskog for gas viscosity, then Eucken for gas conductivity from molar constant-volume heat capacity.

```rust
use ricemath_chem_props::{chapman_enskog_viscosity, eucken_conductivity};

let mw = 44.0_f64; // g/mol; invented molar mass
let sigma = 3.5_f64; // angstrom; invented collision diameter
let eps_k = 200.0_f64; // K; invented Lennard-Jones epsilon/k
let t = 400.0_f64; // K
let cv = 25.0_f64; // J/(mol K); invented molar constant-volume heat capacity
let eta = chapman_enskog_viscosity(mw, sigma, eps_k, t)?; // Pa s
let conductivity = eucken_conductivity(mw, cv, eta)?; // W/(m K)
assert!(eta.is_finite() && eta > 0.0);
assert!(conductivity.is_finite() && conductivity > 0.0);
Ok::<(), ricemath_chem_props::Error>(())
```

Use `letsou_stiel_viscosity(tc, pc, omega, mw, t)` for liquid viscosity and `sato_riedel_conductivity(tc, tb, mw, t)` for liquid conductivity. `eucken_modified_conductivity` is the modified Eucken gas relation with the same inputs as Eucken.

## Check inputs before computing

All inputs must be finite. These checks do not establish the method's applicability to your fluid.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `tc`, `tb`, `t`, `eps_k` | K | Positive; Sato-Riedel also requires `tb < tc`, `t <= tc` | `InvalidInput` |
| `pc` | Pa | Positive | `InvalidInput` |
| `mw`, `sigma` | g/mol, angstrom | Positive | `InvalidInput` |
| `cv`, `eta` | J/(mol K), Pa s | Positive | `InvalidInput` |
| `omega` | Dimensionless acentric factor | Finite | `InvalidInput` |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first failed argument check. Correct that input. `NoValue { reason }` covers negative, nonfinite, or nonzero subnormal results in the output type. Letsou-Stiel can give a negative estimate outside its method range; do not replace that error with zero.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines scales and tolerances. Invented cases measure numerical evaluation, not physical accuracy.

| Function | worst f64 | worst f32 |
|---|---|---|
| `letsou_stiel_viscosity` | 8.609e0 | 3.426e-1 |
| `chapman_enskog_viscosity` | 7.733e-1 | 4.268e-1 |
| `sato_riedel_conductivity` | 1.702e0 | 4.107e-1 |
| `eucken_conductivity` | 6.948e-1 | 2.705e-1 |
| `eucken_modified_conductivity` | 7.007e-1 | 1.762e-1 |

## Avoid pitfalls near the domain edges

Pass molar mass in g/mol, not kg/mol. Eucken needs constant-volume heat capacity `cv`, not constant-pressure heat capacity `cp`. A successful call does not establish a fluid validity interval. Sato-Riedel accepts the critical temperature; it rejects temperatures above it.

## Related functions and guides

See [transport API and equations](../../src/transport.rs) and [spec and citation status](../../spec/transport.yaml). For heat-capacity fits, [use NASA or Shomate](ideal-gas-heat-capacity-enthalpy-entropy.md). For Joback liquid viscosity, [use group contributions](properties-from-group-contributions.md). Return to the [guide index](index.md).
