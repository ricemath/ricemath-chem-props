Port the eight corresponding-states and vaporization functions to Go.
Write failing replay and property tests first, preserving Rust error order.
Limit implementation changes to four Go files; keep this required progress record.
Run focused race tests and the configured project gate.
Read Rust formulas and fixture layout; CodeGraph index has zero nodes, using direct source fallback.
- 2026-12-02T19:59:12Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-1eeb113ac9be4055a030f81bc8b91b3d.md.
Added replay, property, input-order, rounding, and public-export parity tests before implementation; checking expected missing-function failure.
Confirmed tests fail on absent functions; added all eight ports using float64 math and ordered validation.
Focused race tests and full gate are running; implementation and test files total 402 lines before any formatting expansion.
Focused compilation found no shared gas constant in earlier Go ports; added the Rust SI constant locally and reran race tests.
All 392 fixture rows and 60-function parity pass under race detection. Gate passed Rust checks but staticcheck cache was read-only; rerun with temporary lint caches.
Added explicit vaporization validation-order edge tests. Changes total 423 Go lines; all Rust property-test ports fit, with none omitted.
Final focused race tests pass; full gate reports zero lint issues and all Go tests pass. Waiting for cross-platform builds.
Cross-platform Go builds still running; no new failures. Final diff contains only four task Go files and the mandatory worker notes.
Complete: full configured gate exited 0 with GATE GREEN using temporary lint caches. All 392 fixture rows, all Rust property ports, validation edge cases, and 60-function parity pass; no tests omitted.
