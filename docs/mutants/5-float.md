Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

All four locations are in `<impl Float for f32>::from_f64` in `src/float.rs`. They are the same four
mutants that `docs/mutants/4-float.md` lists. No line of `src/` is changed. No mutant shows a fault
in the real code. The tests in `tests/mutants_5_float.rs` compare the result bit for bit with the
standard library parse of the exact decimal text of the input (round to nearest, ties to even) for inputs at and around biased binary64
exponent 897 (the binary32 boundary 2^-126) and for both signs; they pass with the real code and
with each mutant, as an equivalent mutant requires.

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| `src/float.rs:80:37` | `exponent < 897` to `exponent <= 897` in the shift selection | The two readings differ only at exponent 897, where both branches give shift 29, because `926 - 897 = 29`. |
| `src/float.rs:81:40` | `fraction \| (1_u64 << 52)` to `fraction ^ (1_u64 << 52)` | The mask `0x000f_ffff_ffff_ffff` on line 64 clears bit 52 of `fraction`, so the operands share no set bit and OR equals XOR. |
| `src/float.rs:87:25` | `exponent < 897` to `exponent <= 897` in the result selection | At exponent 897 the normal branch returns `((897 - 897) << 23) + rounded`, which is `rounded`, the value of the subnormal branch. |
| `src/float.rs:95:38` | `sign \| magnitude` to `sign ^ magnitude` | `sign` can set only bit 31, and every magnitude branch stays below bit 31 (at most `0x7fc0_0000 \| (fraction >> 29)` for NaN, and at most `(253 << 23) + (1 << 24) = 0x7f80_0000` for a rounding carry at exponent 1150), so OR equals XOR. |
