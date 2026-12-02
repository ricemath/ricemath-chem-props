# Evaluate DIPPR equation forms

Evaluate DIPPR forms 100, 101, 102, 104, 105, 106, and 107 for temperature-dependent properties using caller coefficients. Temperature is in K; output units follow the coefficient set. The crate supplies equations, without DIPPR property data or a fit-range selector.

## Compute a property from a polynomial fit

This invented form 100 heat-capacity fit describes no fluid. Its coefficients use units consistent with K and J/(mol K), in `[A, B, C, D, E]` order.

```rust
use ricemath_chem_props::dippr_100;
use std::io::Write;

let c = [30.0_f64, 0.01, 0.0, 0.0, 0.0]; // Invented heat-capacity fit
let t = 400.0_f64; // K
let cp = dippr_100(&c, t)?; // J/(mol K) for this fit
assert!(cp.is_finite() && cp > 0.0);
writeln!(std::io::stdout(), "heat capacity = {cp} J/(mol K)")?;
Ok::<(), Box<dyn core::error::Error>>(())
```

Choose `dippr_101` for the exponential form, `dippr_102` for the rational power form, `dippr_104` for inverse powers, `dippr_105` for the density form, `dippr_106` for the reduced-temperature power form, or `dippr_107` for the hyperbolic heat-capacity form. Match the equation as well as the coefficient order.

## Check inputs before computing

All coefficients and temperatures must be finite. Arrays have fixed lengths.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `c` | Each coefficient's fit units | Five entries; four for 102 and 105 | Wrong length is a compile error; nonfinite is `InvalidInput` |
| `t` | K | Positive; also within your fit interval | `InvalidInput` for nonpositive; fit interval unchecked |
| 105 `B`, `C` | Fit units; `C` in K | Both positive; `t <= C` | `InvalidInput` |
| 106 `tc`, `t` | K | `tc > 0`, `t <= tc` | `InvalidInput` |
| 107 `C`, `E` | K | Both positive | `InvalidInput` |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first failed input check; correct the temperature or coefficient set. `NoValue { reason }` means the numerical result cannot be represented as finite and normal-or-zero in the output type. Check singular denominators and extreme powers. Propagate with `?`; when matching non-exhaustive `Error`, include a fallback arm. Only form 101 enforces a nonnegative result; validate physical signs yourself for other forms.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines scales and tolerances. These invented cases measure arithmetic, not the physical accuracy of your coefficients.

| Function | worst f64 | worst f32 |
|---|---|---|
| `dippr_100` | 1.721e0 | 3.277e-1 |
| `dippr_101` | 2.149e1 | 2.462e-1 |
| `dippr_102` | 1.600e1 | 3.555e-1 |
| `dippr_104` | 6.872e-1 | 3.399e-1 |
| `dippr_105` | 9.840e-1 | 4.262e-1 |
| `dippr_106` | 4.169e0 | 2.863e-1 |
| `dippr_107` | 6.957e-1 | 4.601e-1 |

## Avoid pitfalls near the domain edges

Do not assume coefficients for one form fit another, or that a density output uses SI units. At `t = tc`, form 106's result depends on its exponent; a positive exponent gives zero. Form 105 accepts `t = C`. In form 107, overflowing hyperbolic terms use the limiting zero ratio. Computation uses `f64`, then rounds once to `f32` if requested; nonzero subnormal or overflowing results give `NoValue`. Underflow to zero in `f64` returns zero. API domain checks do not enforce your coefficient fit interval.

## Related functions and guides

See [DIPPR API, coefficient order, and equations](../../src/dippr.rs) and [spec and citation status](../../spec/dippr.yaml). For named pressure fits, [compute vapor pressure](vapor-pressure-and-saturation-temperature.md); for NASA and Shomate polynomials, [compute ideal-gas properties](ideal-gas-heat-capacity-enthalpy-entropy.md).
