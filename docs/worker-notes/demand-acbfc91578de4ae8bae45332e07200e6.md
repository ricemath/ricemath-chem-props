I will add a compiling INCHIKEY_LEN example and document numerical versus predictive accuracy.
I will keep changes within the authorized documentation and test paths, plus this required record.
I will inspect the repository rules and existing documentation tests before editing.
I will run focused Rust documentation tests and the declared project gate.
Added acceptance tests first; accuracy notes will attach to inlined root exports because module files are outside the allowed-path list.
Both new tests failed before the documentation changes and now pass; all 20 documentation acceptance tests pass in 0.03 s. Running doctests, rendered-document verification, and the gate next.
All 70 doctests and warning-free rustdoc passed; rendered HTML confirms both accuracy notes on 55 correlation pages. Fixed the gate's doc-markdown lint on the new test comment and rerunning the gate.
The rerun passed Rust clippy, lint baselines, fixture/spec checks, and JavaScript/Python/shell lint; the gate is now building and testing the workspace.
Workspace tests and all doctests passed; validation-report measurements are unchanged. The gate is checking no_std mode and the binding/toolchain checks next.
- 2026-12-07T02:53:52Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-acbfc91578de4ae8bae45332e07200e6.md, src/compound.rs, src/lib.rs, tests/doc_examples.rs.
no_std tests, warning-free workspace rustdoc, and the microcontroller build passed. Go validation and the remaining binding checks are running; no further source edits are needed.
Go lint and race tests passed; the gate is performing cross builds before C, WebAssembly, and the remaining binding checks.
Go cross builds and C checks passed, including 2253 smoke checks and static/shared examples. The gate is building WebAssembly for fixture replay next.
- 2026-12-07T02:56:54Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: docs/worker-notes/demand-acbfc91578de4ae8bae45332e07200e6.md, src/compound.rs, src/lib.rs, tests/doc_examples.rs.
WebAssembly replay matched 2228 rows; Python passed 99 tests and Perl passed 737 checks. MATLAB lint and fixture replay passed; waiting for the remaining gate steps.
All checks through Excel passed. Wine could not create its runtime server directory in read-only /run/user/1000; retrying the unchanged gate with XDG_RUNTIME_DIR in target/xll/runtime.
The gate already supplies a local Wine runtime directory; it had permissive mode 775. Set that generated directory to private mode 700 while the cached gate rerun proceeds.
- 2026-12-07T02:59:56Z launcher: no commit for 60 s; 606 s elapsed. Files changed so far: docs/worker-notes/demand-acbfc91578de4ae8bae45332e07200e6.md, src/compound.rs, src/lib.rs, tests/doc_examples.rs.
The cached rerun again passed Rust, Go, C, WebAssembly, and Python checks. Waiting for MATLAB/Excel and the Wine harness after the runtime-directory permission adjustment.
The rerun passed Perl and MATLAB, including zero differences across all 2228 replay rows. Excel checks are running before the final Wine retry.
Final: documentation and tests are complete; all 20 documentation tests and 70 doctests pass, and rendered notes cover all 55 root correlation pages. Two full gate attempts passed through XLL compilation/lint but could not run the final Wine harness: wineserver tries to create /run/user/1000/wine/server-802-1686108 on a read-only filesystem despite a private local XDG_RUNTIME_DIR. No gate checks were weakened or skipped; GATE GREEN could not be obtained in this environment.
