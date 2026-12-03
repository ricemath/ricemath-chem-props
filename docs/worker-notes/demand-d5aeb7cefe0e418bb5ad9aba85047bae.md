Will read the C interface, existing Rust tests, and gate requirements before editing.
Will add a C99 smoke test covering exported functions, layouts, and complete error details.
Will add the gate step, demonstrate a field-order failure, restore the source, and run the gate.
The launcher owns commits; these notes will record the check count and mutation result.
Read the exported interface, layout assertions, gate, and fixture rules; proceeding with paired type checks and hard-coded ABI offsets independent of the generated header.
Created the smoke source with all exports exercised through null-output checks and exact integer/zero results extracted from generated fixture rows; adding module failures and loader round trips next.
Completed smoke checks and added the cc-conditional gate step; the first focused release build and smoke run are in progress.
Focused smoke run passed 2233 checks. Strict GCC flagged double promotion in VALUE comparisons; changed the helper to explicit double comparisons and started the full gate.
The gate passed fixture integrity, specs, Rust formatting, Clippy, and lint-standard checks; C analysis and optional C linters are now running.
First gate reached clang-tidy: it rejected do/while assertion macro complexity and a whole-record memcmp. Replaced the macros with sequenced comma expressions and compare record members individually, with no suppressions.
Clang-tidy and cppcheck now pass. Member-by-member preservation checks bring the focused smoke count to 2253; performing the single requested layout mutation with guaranteed source/header restoration.
Mutation result: swapped RmChempropsRecord tmin/tmax in Rust, regenerated the header, rebuilt and ran smoke: exit 1 with both offsetof(tmin)==16 and offsetof(tmax)==24 failures. Restored source/header byte-for-byte and rebuilt: 2253 checks pass. No C boundary fault found.
Suggested commit message: Add C99 ABI smoke test (2253 checks); confirmed swapped tmin/tmax causes both offset checks to fail, then restored source/header.
Verified the exact new gate tail under PATH=/nonexistent: prints SKIPPED: cc is not installed and ends GATE GREEN. The full gate passed all C lint checks, ASan/UBSan, clang-tidy and cppcheck and is running Rust tests.
Confirmed the final diff is 318 C lines, five gate lines, and required worker notes; Rust source/header match the authorized base. Waiting for the full gate's initial Rust test compilation.
- 2026-12-03T10:32:17Z launcher: no commit for 60 s; 457 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-d5aeb7cefe0e418bb5ad9aba85047bae.md, tools/gate.sh.
Full gate passed Rust workspace tests, fixture report comparison, no_std tests, documentation, and the microcontroller build; Go checks are running next.
Gate stopped in Go staticcheck because its default cache is outside the writable checkout. Rerunning unchanged gate with XDG_CACHE_HOME directed to target/cache; this is an environment workaround, not a repository change.
- 2026-12-03T10:34:23Z launcher: no commit for 61 s; 584 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-d5aeb7cefe0e418bb5ad9aba85047bae.md, tools/gate.sh.
With XDG_CACHE_HOME inside target/, staticcheck and golangci-lint pass (0 issues); the rerun has reached Go race tests and benchmarks. All earlier gate steps passed again.
Go race tests and benchmark invocation passed; the gate is performing its cross-platform and big-endian Go builds before the final C checks.
DONE: XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh exited 0, final smoke printed 2253 checks, and last line was GATE GREEN. All requested code and validation are complete; only smoke.c, gate.sh, and required worker notes differ from the base.
