Implement the first WebAssembly call layer using the existing C API and core functions.
Read the repository plan, provenance, ABI, and function signatures before editing.
Write native tests first, preserve the numbered function order, and document the ABI.
Build the wasm target, inspect imports and size, then run the project gate.
Confirmed all 60 C exports already exist, with this row occupying numbers 0–28. Added the first native test; the focused command fails because the wasm package is absent, as expected.
Added the workspace member, lockfile entry, generic core dispatcher, thread-local buffers, and ABI exports. The first focused build is running; next add all direct-core bit comparisons and ABI documentation.
Added direct-core tests for all 29 calls in both precisions, C error-code/detail checks for each fallible module, and export-order checks. Oversized allocation requests remain rejected until the caller requests a valid argument buffer.
All core comparison tests passed. Clippy found exact-float comparison style and a large macro-expanded test; changed integer encoding checks to bit comparisons and split the generated tests by function, without lint exceptions.
Clippy passes and the release wasm target builds. Inspected the binary with WebAssembly.Module; next verify its import list and exercise the exported ABI in Node while finishing documentation.
Documented every numbered function, memory lifetime, C detail offsets, precision conversion, and reserved calls. The full gate is running; final ABI checks will cover malformed shapes and allocation-limit recovery.
Expanded native bad-call tests to cover missing/extra values, reserved/unknown numbers, malformed slice lengths and bytes, and allocation-limit recovery with cleared error details. No C exports or protected core files needed changes.
The 32 focused native tests pass in 0.03 seconds, including all required calls and error cases. The gate has passed workspace tests and is continuing through no_std and cross-language checks.
A compacting edit temporarily referred to an absent helper; restored the exact integer comparison and added a NoValue case. Re-running native tests, rebuilding wasm, and checking live linear-memory calls against the linked C ABI in Node.
Core, C API, wasm, documentation, fixture, and no_std checks have passed so far. The gate is continuing through Go checks; no gate or lint configuration changes have been needed.
Final wasm: 262794 bytes; WebAssembly.Module.imports is []; Node ABI checks pass, including f32/f64 equality with C exports. Gate stopped only because staticcheck tried a read-only home cache; rerunning unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/.
The unchanged gate is running again with writable tool caches. Final native checks cover 32 tests in 0.01 seconds; wasm and Node checks remain green.
The final-source gate has passed Rust formatting, clippy, all workspace and no_std tests, documentation, fixtures, and microcontroller build. Writable-cache Go static analysis is in progress; no source changes remain planned.
Go static analysis reports zero issues, and race tests and benchmarks pass. The gate is compiling its cross-platform Go targets before the final C checks.
Complete: the unchanged tools/gate.sh exited 0 with final line GATE GREEN using writable tool caches. All 32 wasm native tests pass; release wasm is 262794 bytes with imports []; Node ABI checks pass. No signatures or named core functions changed or were omitted. Work is ready for launcher snapshot; no git write or publication was performed.
