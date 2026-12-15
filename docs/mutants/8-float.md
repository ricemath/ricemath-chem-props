Mutants not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

| Location (`<impl Float for f32>::from_f64`) | Mutation | Why it is equal |
|---|---|---|
| shift line, `exponent < 897` | `<` to `<=` | At exponent 897 both branches give shift 29 (926 - 897 = 29). |
| significand line, `fraction \| (1_u64 << 52)` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set and OR equals XOR. |
| result line, `if exponent < 897` | `<` to `<=` | At exponent 897 the result `((897 - 897) << 23) + rounded` equals `rounded`. |
| final line, `sign \| magnitude` | `\|` to `^` | `sign` only has bit 31 and `magnitude` is at most 0x7f80_0000, so the bits never overlap. |

The tests in `tests/mutants_8_float.rs` also guard the neighbouring operators (the `exponent < 873` limit and the NaN payload `|`).
