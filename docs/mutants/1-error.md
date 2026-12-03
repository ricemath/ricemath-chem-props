Mutants not caught before this row: 1; killed by this row: 1; listed as equivalent: 0.

The `value` check in `src/error.rs` compares the magnitude with the smallest normal value of the type. The function is not public, so its test is in the `#[cfg(test)]` module of `src/error.rs` (`value_at_smallest_normal_magnitude_is_a_value`).

| Location | Mutation | Status |
| --- | --- | --- |
| src/error.rs, `value`, `rf.abs() < T::MIN_POSITIVE_F64` | `<` to `<=` | Killed: a result exactly equal to the smallest normal value must be a value. |

No mutant is equivalent.
