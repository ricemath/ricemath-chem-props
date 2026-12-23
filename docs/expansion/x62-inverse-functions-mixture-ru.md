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

## Rust part (2026-12-22): built

The owner approved the work. The modules `src/inverse.rs` and `src/mixture.rs` (specs `spec/inverse.yaml` and `spec/mixture.yaml`, tests `tests/inverse.rs` and `tests/mixture.rs`) are built. The methods are derived (bracketed bisection; the definitions of the rules), so each citation is `read: none`, `locator: missing`. The reference rows come from `tools/oracle/gen_inverse.py` and `tools/oracle/gen_mixture.py` into `tests/data/`. `antoine_temperature` stays in `src/vapor.rs`. Nothing is left out. The `capi/` and other language folders are not changed: the next tasks bind these signatures.

Signatures (`T: Float`; `Result<T, Error>`):

```text
pub fn wagner_temperature<T: Float>(coef: &[T; 4], tc: T, pc: T, p: T, t_lo: T, t_hi: T)
pub fn wagner36_temperature<T: Float>(coef: &[T; 4], tc: T, pc: T, p: T, t_lo: T, t_hi: T)
pub fn dippr_100_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T)
pub fn dippr_101_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T)
pub fn dippr_102_temperature<T: Float>(c: &[T; 4], y: T, t_lo: T, t_hi: T)
pub fn dippr_104_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T)
pub fn dippr_105_temperature<T: Float>(c: &[T; 4], y: T, t_lo: T, t_hi: T)
pub fn dippr_106_temperature<T: Float>(c: &[T; 5], tc: T, y: T, t_lo: T, t_hi: T)
pub fn dippr_107_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T)
pub fn kay_tc<T: Float>(x: &[T], tc: &[T])
pub fn kay_pc<T: Float>(x: &[T], pc: &[T])
pub fn kay_omega<T: Float>(x: &[T], omega: &[T])
pub fn lorentz_sigma<T: Float>(sigma_i: T, sigma_j: T)
pub fn berthelot_epsilon<T: Float>(eps_i: T, eps_j: T, k_ij: T)
```

Native ports part (2026-12-22): Go has all 14 functions (`go/inverse.go`, `go/mixture.go`, tests `go/inverse_test.go` and `go/mixture_test.go`, README sections). Ada, WebAssembly and the Excel add-in do not have them yet.

C, Java, WebAssembly and MATLAB/Octave now expose all 14 functions in both precisions. Their reference tests read tests/data/ in place. Python, Perl, R, Fortran, COBOL and Excel XLL bindings remain to be completed; Ada and the Excel add-in belong to the subsequent task.

Binding completion (2026-12-22): all 14 functions are now exposed in C, Java, WebAssembly/JavaScript, Python (ctypes and pyo3), Perl, MATLAB/Octave, R, Fortran, COBOL and Excel XLL. R and Excel XLL use their native double numeric type; their pages explain the absence of f32 twins. COBOL has a typed f32 bridge for promoted scalar arguments. Ada and the Office.js Excel add-in remain in the separate follow-up task.

Office.js completion (2026-12-22): all 14 functions are available in excel/ with generated metadata, reference and invalid-input tests, and checked worksheet examples in docs/excel.md. Office.js uses Excel double precision. Ada remains a separate task.
