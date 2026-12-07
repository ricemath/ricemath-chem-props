Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

All four locations are in `<impl Float for f32>::from_f64` in `src/float.rs`. No line of `src/`
is changed. cargo-mutants 27.1.0 tested 65 mutants of `src/float.rs`: 61 caught, 4 missed (the four
equivalent mutants below), no timeouts.

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| `src/float.rs:80:37` | `exponent < 897` to `exponent <= 897` in the shift selection | At exponent 897 both branches give shift 29, because `926 - 897 = 29`. |
| `src/float.rs:81:40` | `fraction \| (1_u64 << 52)` to `fraction ^ (1_u64 << 52)` | The mask `0x000f_ffff_ffff_ffff` clears bit 52 of `fraction`, so the two operands share no set bit and OR equals XOR. |
| `src/float.rs:87:25` | `exponent < 897` to `exponent <= 897` in the result selection | At exponent 897 the normal branch returns `((897 - 897) << 23) + rounded`, which is `rounded`, the value of the subnormal branch. |
| `src/float.rs:95:38` | `sign \| magnitude` to `sign ^ magnitude` | `sign` can set only bit 31, and every branch of `magnitude` is at most `0x7fff_ffff` (the largest is `0x7f80_0000` after a rounding carry or the NaN value below `0x8000_0000`), so the operands share no set bit. |

`tests/mutants_3_float.rs` adds tests at the boundary these mutants touch (binary64 biased
exponents 896, 897 and 898, both signs, ties to even and the carry into the next exponent). Their
expected bits come from the binary32 encoding, not from the code under test. They pass with the
real code and with each of the four mutants, as the table says they must.
