Review gate scope against the five acceptance criteria.
Add focused Rust regression coverage before changing scope classification.
Keep merge behavior intact; run focused checks only, as required by this packet.
Initial inspection found unknown-path fallback for tests, language tooling and ordinary documentation; regression coverage will exercise selection and retained repository checks.
Added four Rust Given/When/Then regressions. mw-test default selection passed an unsupported collect-only flag to cargo; rerunning the explicitly named target with --full.
All four new regressions failed on the base as expected. Implemented tests-only Rust scope, neutral documents, language-owned tooling, and retention of repository Python lint; expanded the built-in self-test.
Focused tests exposed PATH assignments retaining unrelated Ada, R and Fortran test steps. Preserve their PATH setup separately, including saved-path variables, and filter language-specific gate parts without changing the merge gate.
Added a small executable-shell regression for saved PATH restoration and language-specific gate-part filtering. Focused Rust target and formatter/lint checks are running; merge gate remains unchanged.
Final focused Rust run passed all six tests in 10.84 seconds, including the built-in self-test. Ruff, rustfmt and whitespace checks pass. Scoped runs omit C binding tests while keeping the shared C build required by repository export checks; whole merge gate is untouched and was not run, per packet.
Clippy initially found raw-string delimiters and a format argument style issue in the new tests; fixed all four, and focused clippy now passes with warnings denied.
Work complete: review scope rules, Rust regressions and executable-shell coverage are written. Merge gate file and behavior remain unchanged. Final validation uses only the named Rust target, scope self-test, focused clippy, Ruff and rustfmt; no whole gate or network access.
