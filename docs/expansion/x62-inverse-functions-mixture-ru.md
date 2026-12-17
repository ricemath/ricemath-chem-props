# X62: inverse functions and mixture rules

Status on 2026-12-15: nothing built. A recorded decision in `PLAN.md` leaves these functions out of release 0.1.

## Evidence

- `PLAN.md` line 75 (design item 5): "Not in 0.1: the Chung and Lucas transport methods, mixture rules, surface tension, the inverse of Wagner and of the DIPPR forms, the choice of a NASA temperature range by the crate."
- `PLAN.md` section "Later, not in 0.1": "inverse functions; mixture rules".
- Search of `src/` and `spec/` by name (inverse, mix, Wagner, Kay, Lucas): the only inverse is `antoine_temperature` (already present, in `src/vapor.rs`). No mixture rule exists.
- `AGENTS.md` section 1: only sources in `PROVENANCE.md` may be read, and no paper for a mixture rule or a Wagner inverse is listed or on disk. A function row edits only its own module, so a new module would also need a plan row.

## List

| Function | State | Reason |
| --- | --- | --- |
| `antoine_temperature` | already present | `src/vapor.rs`, spec `spec/vapor.yaml` |
| inverse of Wagner (`wagner_temperature`) | left out | `PLAN.md` decision: not in 0.1; no read source |
| inverse of the DIPPR forms | left out | same decision |
| mixture rules (for example Kay, Lorentz-Berthelot type combining rules) | left out | same decision; no read source; tests need independent reference values with a source, none on disk |

## To build later

The owner must change `PLAN.md` to put the rows in scope, add the source papers to `PROVENANCE.md` and put them on disk. Then a row can write each function with a named test source.

C and wasm/TypeScript part (2026-12-15): this file lists no function as built by this row (`antoine_temperature` predates it and is not part of it), so no C ABI or wasm export is added.

Python part (2026-12-16): this file lists no function as built by this row, so no ctypes or pyo3 binding is added.

Go part (2026-12-16): this file lists no function as built by this row (`antoine_temperature` predates it and is not part of it), so no Go port is added.

MATLAB/Octave and Excel (Office.js and XLL) part (2026-12-16): this file lists no function as built by this row (`antoine_temperature` predates it and is not part of it), so no MATLAB, Office.js or XLL function is added.

Ada and Perl part (2026-12-16): this file lists no function as built by this row (`antoine_temperature` predates it and is not part of it), so no Ada port and no Perl binding is added.
