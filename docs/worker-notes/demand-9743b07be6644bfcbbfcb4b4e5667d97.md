# demand-9743b07b notes
Task PYRMCHEMPROPS-3: switch python/pyproject.toml to maturin+pyo3 abi3, wheels.yml to maturin-action, gate wheel step builds+installs wheel and runs replay via _native_pyo3, docs/python.md note.
Plan: read python/, tools/gate.sh wheel step, wheels.yml; edit; run gate.
- pyproject switched to maturin; setup.py removed; first maturin build: cargo not found on PATH, checking
- maturin wheel builds (cp311-abi3, 45 s): has _native_pyo3.abi3.so + ctypes layer. Next: replay backend test, gate step
- wheel replay via pyo3: 1092 status diffs (1 vs 1025); investigating status mapping
- cause: pyo3 status_of lacks argument position (C: 256*(pos+1)+kind). fixing in python/pyo3/src
