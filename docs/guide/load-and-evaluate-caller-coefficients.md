# Load and evaluate caller coefficients

Load caller-owned correlation coefficients from semicolon-separated text records and evaluate a property within its temperature bounds (K). Output units follow the selected Antoine, Wagner, DIPPR, NASA, or Shomate form. The crate borrows each line and embeds no property data.

## Compute a property from one text record

This invented DIPPR 100 record describes no fluid. The caller owns the text for the record's lifetime. A blank or comment line returns `None`.

```rust
use ricemath_chem_props::{Error, parse_record, record_eval};

let line = "example;;;cp J/(mol K);dippr100;200;400;30 0.01 0 0 0";
let record = parse_record(line)?.ok_or("invented record is not blank")?;
let cp = record_eval(&record, 300.0_f64)?; // J/(mol K) for this invented fit
assert!(cp.is_finite() && cp > 0.0);
assert!(matches!(
    record_eval(&record, 401.0_f64),
    Err(Error::InvalidInput { .. })
));
assert!(parse_record("# caller comment")?.is_none());
Ok::<(), Box<dyn core::error::Error>>(())
```

The format is `name;inchikey;cid;property;form;tmin;tmax;coefficients`. Fields are trimmed; coefficients are separated by whitespace. `property` is a caller label, not a unit converter or function selector. The caller reads any file and passes one line at a time.

## Check inputs before computing

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Record fields | Text | Exactly eight semicolon-separated fields; valid compound key | `InvalidInput` |
| `inchikey`, `cid` | Identifier, integer | May be empty; otherwise key shape and positive integer CID | `InvalidInput` |
| `tmin`, `tmax` | K | Finite; `0 < tmin < tmax` | `InvalidInput` |
| Coefficients | Selected form's units | Finite; exact form count and order below | `InvalidInput` |
| Evaluation `t` | K | Finite, positive; `tmin <= t <= tmax`; selected form's domain | `InvalidInput` |

| Form text | Coefficient order |
|---|---|
| `antoine` | `a b c` |
| `wagner25`, `wagner36` | `A B C D tc pc` |
| `dippr100`, `dippr101`, `dippr104`, `dippr107` | `A B C D E` |
| `dippr102`, `dippr105` | `A B C D` |
| `dippr106` | `A B C D E tc` |
| `nasa7` | Seven NASA coefficients; evaluates `cp/R` |
| `shomate` | `A B C D E F G H`; evaluates `cp` in J/(mol K) |

## Handle errors at the call site

`InvalidInput { name, reason }` identifies the first malformed field or failed evaluation check. Parsing checks shape and finite coefficients; equation-specific checks occur at evaluation. `NoValue { reason }` propagates numerical failures from the selected correlation or output conversion. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy against oracle cases

[Validation report](../validation-report.json): `worst = |result - oracle| / (epsilon * scale)`, not percent error. The [plan](../../PLAN.md#sources-and-validation-routes) defines scales and tolerances. These invented records test parsing and numerical evaluation, not physical accuracy.

| Function | worst f64 | worst f32 |
|---|---|---|
| `parse_record` | 0.000e0 | 0.000e0 |
| `record_eval` | 2.599e1 | 3.555e-1 |

## Avoid pitfalls near the domain edges

Both temperature bounds are included. The record's interval cannot override a form's mathematical domain. NASA records return dimensionless heat capacity `cp/R`, not molar heat capacity; they do not evaluate enthalpy or entropy. NASA 9-term records are not supported. Keep the input line alive while using its borrowed record. Compound keys use names, InChIKeys, and PubChem CIDs, without CAS lookup.

## Related functions and guides

See [loader API and record rules](../../src/loader.rs), [compound key rules](../../src/compound.rs), and [loader spec](../../spec/loader.yaml). For coefficient units and equations, read [DIPPR forms](dippr-equation-forms.md), [NASA and Shomate](ideal-gas-heat-capacity-enthalpy-entropy.md), or [vapor pressure](vapor-pressure-and-saturation-temperature.md). Return to the [guide index](index.md).
