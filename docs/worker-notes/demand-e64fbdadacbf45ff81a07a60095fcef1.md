Implement the JavaScript number forms from the existing number-form registry.
Read repository and wasm rules, preserve plain bindings, and generate wrappers and types.
Add focused coverage and boundary tests; run focused checks without the whole gate.
Confirmed registry and C ratio prerequisites. Added the initial failing Node test; implementing generation from registry and binding signatures next.
- 2027-01-01T16:36:26Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-e64fbdadacbf45ff81a07a60095fcef1.md, wasm/tests/number-forms.mjs.
Generated F32 and Ratio methods and declarations; plain bindings stay intact. Initial focused test and type/lint checks are running against the locally built wasm module.
Expanded registry-wide Node tests and boundary cases. Added one-rounding bigint fraction conversion, page examples, package assets, and Excel coverage reasons; removing resolved language gaps.
Registry and boundary tests pass (5 tests, under one second), and language coverage passes. Cargo fmt, workspace Clippy, Ruff, and lint checker pass; mw-test Rust dispatch failed on an unsupported --collect-only option, so focused cargo invocation is needed.
Fixture replay passes all 2228 rows with equal bits. Fixed consumer regressions found by focused tests: package-copy test omitted new runtime assets, README had an existing Number types section, and installer needed a declaration in its generated .d.ts.
All 14 focused Node number-form/README/uncertainty tests pass, along with three Rust wrapper checks. Fixture replay is unchanged (2228 equal-bit rows); checking the installed npm package and Excel replay consumer next.
