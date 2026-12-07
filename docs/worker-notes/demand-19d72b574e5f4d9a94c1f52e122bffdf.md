# Worker notes: CHEMPROPS-PYTHON-PYO3-PYRMCHEMPROPS-1
Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 pinned, abi3-py311 + extension-module, lint tables copied),
root workspace exclude, module pyrmchemprops._native_pyo3 with exception classes mirroring _errors.py,
Rust Error -> status -> class mapping, plain pytest tests in python/pyo3/tests (owner: no pytest-bdd, no Rust needed),
Rust test in tests/ for manifest/workspace criteria, gate step that builds with cargo offline and runs the tests.
- built pyo3 module, ruff clean, running pytest
- 29 pytest pass; added gate step; running gate
- 2026-12-07T20:08:22Z launcher: no commit for 60 s; 372 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:09:29Z launcher: no commit for 60 s; 438 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:10:37Z launcher: no commit for 63 s; 506 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:11:39Z launcher: no commit for 60 s; 568 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:12:47Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-19d72b574e5f4d9a94c1f52e122bffdf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/__init__.py, python/pyo3/tests/test_pyo3_errors.py, tools/gate.sh.
