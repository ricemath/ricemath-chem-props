I will fix the reported Python replay test type errors within the assigned test file.
I will preserve fixture decoding and exact-bit comparison behavior.
I will run focused replay tests, available lint/type checks, and the project gate.
The launcher manages commits; no git writes will be made.
Reproduced five Pyright errors; explicit guards and a ctypes array cast resolve them. All 95 Python tests passed in 0.31 s (0.59 s wall). Ruff identified type-only imports and exception style; corrected before the gate.
Ruff check and format pass for all Python files; Pyright reports zero errors. Native fixture results contain 2228 replay rows. The full project gate is running.
The gate passed Rust checks but stopped at staticcheck because its default cache is read-only. I will rerun with process-local XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp; no repository configuration changes.
