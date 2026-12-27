Starting from the retained base, I will inspect the existing license packaging implementation and review findings.
I will preserve the row scope and leave the task plan and Petri state untouched.
I will make focused changes, then run only the checks for the changed notice, packaging, and test paths.
The NOTICE freshness check and shell syntax check pass; Go NOTICE now matches root bytes.
The npm test first failed because its ignored wasm build artifact was absent, so I am building it offline before rerunning the package test; Go tests are still running.
- 2026-12-27T05:43:08Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-dc2df46ae7b04ce4a6ebedd0c27a9895.md, go/NOTICE, tools/gate.sh, wasm/tests/package.mjs.
Go tests pass; the npm package test passes after rebuilding the ignored wasm artifact with CARGO_NET_OFFLINE=true, and the C archive staging parity check passes.
The first wheel command used the repository root manifest and correctly failed to detect bindings; the corrected pyo3 manifest build is running to exercise wheel licence contents next.
The offline wheel build succeeded and its LICENSE-MIT, LICENSE-APACHE, and NOTICE contents match the root byte-for-byte; focused lint, NOTICE freshness, and shell syntax checks all pass. I am stopping without running the full gate because this session explicitly limits verification to focused checks.
