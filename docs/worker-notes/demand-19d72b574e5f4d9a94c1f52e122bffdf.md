# demand-19d72b57 worker notes
Fix post-check: pyright str|None in python/pyo3/tests/test_pyo3_errors.py lines 75,117; cut diff from 471 to <=400 lines.
Plan: guard None values, trim test file and lib.rs repetition, keep all DoD tests.
- Rewrote lib.rs (merged status/detail, export loop over module dict, dropped core_statuses) and tests (None guards); diff 355 lines. Next: build + pytest.
- 2026-12-07T20:27:02Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
- clippy/build/pytest of pyo3 green (29 passed). Running full gate.
- 2026-12-07T20:28:33Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:30:03Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:31:03Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
