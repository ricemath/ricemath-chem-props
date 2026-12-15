Mutants not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs:80 `from_f64` | `<` to `<=` | At exponent 897 the expression `926 - exponent` is 29, the same as the other branch. |
| src/float.rs:81 `from_f64` | `\|` to `^` | `fraction` has only the lower 52 bits, so it never has bit 52 that `1_u64 << 52` sets. |
| src/float.rs:87 `from_f64` | `<` to `<=` | At exponent 897 the term `(exponent - 897) << 23` is 0, so both branches return `rounded`. |
| src/float.rs:95 `from_f64` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is below 2^31, so the bits never overlap. |
