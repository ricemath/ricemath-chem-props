# Worker notes: CHEMPROPS-PYTHON-PYO3-PYRMCHEMPROPS-1
Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 pinned, abi3-py311 + extension-module, lint tables copied),
root workspace exclude, module pyrmchemprops._native_pyo3 with exception classes mirroring _errors.py,
Rust Error -> status -> class mapping, plain pytest tests in python/pyo3/tests (owner: no pytest-bdd, no Rust needed),
Rust test in tests/ for manifest/workspace criteria, gate step that builds with cargo offline and runs the tests.
- built pyo3 module, ruff clean, running pytest
- 29 pytest pass; added gate step; running gate
