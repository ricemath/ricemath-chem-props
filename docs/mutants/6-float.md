Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

All four mutants are in `<impl Float for f32>::from_f64` in `src/float.rs`. Each gives the same
result as the real code for every input, so this row adds no test file. They are the mutants that
`docs/mutants/5-float.md` lists. No line of `src/` is changed. No mutant shows a fault in the code.

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| `src/float.rs:80:37` | `exponent < 897` to `exponent <= 897` in the shift selection | The two forms differ only at exponent 897, where both branches give shift 29 because `926 - 897 = 29`. |
| `src/float.rs:81:40` | `fraction \| (1_u64 << 52)` to `fraction ^ (1_u64 << 52)` | The mask `0x000f_ffff_ffff_ffff` on line 64 clears bit 52 of `fraction`, so the operands share no set bit. |
| `src/float.rs:87:25` | `exponent < 897` to `exponent <= 897` in the result selection | At exponent 897 the normal branch returns `((897 - 897) << 23) + rounded`, which equals `rounded`, the value of the other branch. |
| `src/float.rs:95:38` | `sign \| magnitude` to `sign ^ magnitude` | `sign` can set only bit 31, while `magnitude` is always below bit 31 (NaN adds less than `1 << 23` to `0x7fc0_0000`, and a rounding carry at exponent 1150 reaches at most `0x7f80_0000`). |
