# demand-9743b07b notes
Task PYRMCHEMPROPS-3: switch python/pyproject.toml to maturin+pyo3 abi3, wheels.yml to maturin-action, gate wheel step builds+installs wheel and runs replay via _native_pyo3, docs/python.md note.
Plan: read python/, tools/gate.sh wheel step, wheels.yml; edit; run gate.
- pyproject switched to maturin; setup.py removed; first maturin build: cargo not found on PATH, checking
- maturin wheel builds (cp311-abi3, 45 s): has _native_pyo3.abi3.so + ctypes layer. Next: replay backend test, gate step
- wheel replay via pyo3: 1092 status diffs (1 vs 1025); investigating status mapping
- cause: pyo3 status_of lacks argument position (C: 256*(pos+1)+kind). fixing in python/pyo3/src
- 2026-12-07T22:28:47Z launcher: no commit for 60 s; 337 s elapsed. Files changed so far: docs/worker-notes/demand-9743b07be6644bfcbbfcb4b4e5667d97.md, python/pyo3/src/functions.rs, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:29:49Z launcher: no commit for 60 s; 399 s elapsed. Files changed so far: docs/worker-notes/demand-9743b07be6644bfcbbfcb4b4e5667d97.md, python/pyo3/src/functions.rs, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:30:55Z launcher: no commit for 60 s; 465 s elapsed. Files changed so far: docs/worker-notes/demand-9743b07be6644bfcbbfcb4b4e5667d97.md, python/pyo3/src/functions.rs, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- replay passes via pyo3 wheel and via ctypes. next: wheels.yml, packaging test, docs, overhead
- wheels.yml (maturin-action), test_packaging.py, docs done; next full gate
