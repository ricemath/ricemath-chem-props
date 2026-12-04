Mutants not caught before this row: 5; killed by this row: 5; listed as equivalent: 0.

| Location | Mutation | Test that kills it |
| --- | --- | --- |
| `rm_chemprops_error_kind_name`, arm `RM_CHEMPROPS_OK` | delete match arm | `kind_names_are_exact_for_every_kind` (name "ok" becomes "unknown") |
| same, arm `RM_CHEMPROPS_INVALID_INPUT` | delete match arm | same test |
| same, arm `RM_CHEMPROPS_NO_VALUE` | delete match arm | same test |
| same, arm `RM_CHEMPROPS_PANIC` | delete match arm | same test |
| same, arm `RM_CHEMPROPS_UNKNOWN_ERROR` | delete match arm | same test |

## Timeout

`copy_text`, `end -= 1` to `end /= 1`: with the changed line, `end` does not move, so the `while !text.is_char_boundary(end)` loop has no limit when the cut falls inside a multi-byte character. The real code stops because each step lowers `end` and byte 0 is always a boundary. The new test `copy_text_truncates_at_char_boundary_with_final_nul` (in `capi/src/lib.rs`, `#[cfg(test)]`) reaches that case, so the changed code hangs and the mutant is caught as a timeout. The real code is not changed.
