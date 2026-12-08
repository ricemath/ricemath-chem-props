Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

All four locations are in `<impl Float for f32>::from_f64` in `src/float.rs`. No line of `src/` is
changed. No mutant shows a fault in the real code. The tests in `tests/mutants_4_float.rs` pin the
observable result at the places that the mutants touch (biased binary64 exponent 897, and the sign
bit for every magnitude branch); they pass with the real code and with each mutant, as an
equivalent mutant requires.

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| `src/float.rs:80:37` | `exponent < 897` to `exponent <= 897` in the shift selection | The two readings differ only at exponent 897, where both branches give shift 29, because `926 - 897 = 29`. |
| `src/float.rs:81:40` | `fraction \| (1_u64 << 52)` to `fraction ^ (1_u64 << 52)` | The mask `0x000f_ffff_ffff_ffff` clears bit 52 of `fraction`, so the operands share no set bit and OR equals XOR. |
| `src/float.rs:87:25` | `exponent < 897` to `exponent <= 897` in the result selection | At exponent 897 the normal branch returns `((897 - 897) << 23) + rounded`, which is `rounded`, the value of the subnormal branch. |
| `src/float.rs:95:38` | `sign \| magnitude` to `sign ^ magnitude` | `sign` can set only bit 31, and every magnitude branch stays below bit 31 (the largest is `0x7fc0_0000 \| (fraction >> 29)` for NaN, and a rounding carry at exponent 1150 gives at most `0x7f80_0000`), so OR equals XOR. |
