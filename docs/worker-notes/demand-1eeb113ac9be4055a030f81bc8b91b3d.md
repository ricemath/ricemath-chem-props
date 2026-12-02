Will reduce the four Go port files to the requested 400-line budget.
Preserve API behavior and fixture/property coverage; simplify shared test setup where possible.
Run focused Go tests and the declared project gate; no git writes.
Existing port totals 423 lines; CodeGraph index has no symbols, so inspected the four files directly.
Looking for shared validation helpers to cut duplication without removing coverage.
Reused transportInputs for ordered finite/positive checks and made Watson endpoints table-driven; retained every test.
Four Go files now total 398 lines (was 423); focused race tests pass, including all 392 replay rows and 60 exports.
Running the full project gate to verify all importers, lint, and cross-builds.
Gate passed Rust checks and Go build/vet/formatting, then staticcheck failed because its default cache is read-only.
Retrying the unchanged gate with XDG_CACHE_HOME in the permitted temporary directory.
Temporary cache resolved staticcheck; golangci-lint reports 0 issues. Full race suite and cross-builds are running.
Complete: 398 Go lines, no tests removed; focused race tests and full gate pass (last line GATE GREEN).
