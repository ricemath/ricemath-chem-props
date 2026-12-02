# Estimate properties from group contributions

Estimate boiling, melting, and critical temperatures (K), critical pressure (Pa), critical molar volume (m³/mol), and other properties with Joback-Reid, Lydersen, or Constantinou-Gani group contributions. Supply your own method-specific contribution sums; the crate contains no group tables or structure parser.

## Compute a boiling point from caller group contributions

These invented contributions describe no molecule. Sum the count times each contribution, then pass the sum to Joback. Use a separate contribution set for each property and method.

```rust
use ricemath_chem_props::{Error, group_sum, joback_tb};

let counts = [2.0_f64, 1.0]; // Invented group counts
let contributions = [12.0_f64, 20.0]; // Invented Joback boiling contributions, K
let sum = group_sum(&counts, &contributions)?;
let tb = joback_tb(sum)?; // K
assert!(tb.is_finite() && tb > 0.0);
Ok::<(), Error>(())
```

Joback also supplies `joback_tm`, `joback_tc`, `joback_pc`, `joback_vc`, `joback_hf`, `joback_gf`, `joback_hvap`, `joback_hfus`, `joback_cp`, and `joback_viscosity`. Enthalpies and formation Gibbs energy use J/mol, heat capacity J/(mol K), and viscosity Pa s. Lydersen supplies `lydersen_tc`, `lydersen_pc`, and `lydersen_vc`. Constantinou-Gani supplies `cg_tc`, `cg_pc`, `cg_vc`, `cg_tb`, `cg_tm`, and dimensionless `cg_omega` (Constantinou, Gani and O'Connell).

## Check inputs before computing

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `group_sum` counts, contributions | Counts, method contribution units | Equal slice lengths; finite entries; counts nonnegative; empty gives zero | `InvalidInput` |
| Joback/Lydersen `sum`, Joback `sums` | Property-specific contribution units | Finite; heat-capacity array has four entries, viscosity two | `InvalidInput`; array length checked at compile time |
| Joback `tb`, `atoms`, `mw`, `t` | K, atom count, g/mol, K | Positive and finite | `InvalidInput` |
| Lydersen `tb`, `mw` | K, g/mol | Positive and finite | `InvalidInput` |
| CG `sum` | Method contribution units | Positive for `tc`, `tb`, `tm`, `omega`; finite for `pc`, `vc` | `InvalidInput` |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first failed input check. `NoValue { reason }` covers unrepresentable results and negative outputs where a nonnegative property is required. Joback formation enthalpy, formation Gibbs energy, fusion enthalpy, and heat capacity permit negative finite results. Check the chosen contributions and method applicability before using them.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines scales and tolerances. Invented cases test arithmetic, not physical accuracy or the correctness of group assignments.

See the [README function index](../../README.md#function-index) for each function’s measured f64 and f32 errors.

## Avoid pitfalls near the domain edges

Do not reuse a boiling-point sum for a critical-property estimate. Constantinou-Gani takes the first-order sum plus the weighted second-order sum prepared by the caller. Positive sums can still yield negative properties or singular results. The crate checks numerical domains, not chemical plausibility.

## Related functions and guides

Read the API equations and coefficient units for [group sums](../../src/groups.rs), [Joback](../../src/joback.rs), [Lydersen](../../src/lydersen.rs), and [Constantinou-Gani](../../src/constantinou_gani.rs). Citation status is in their specs: [groups](../../spec/groups.yaml), [Joback](../../spec/joback.yaml), [Lydersen](../../spec/lydersen.yaml), [CG](../../spec/constantinou_gani.yaml). Use estimated critical constants with [liquid-volume methods](saturated-liquid-molar-volume.md). Return to the [guide index](index.md).
