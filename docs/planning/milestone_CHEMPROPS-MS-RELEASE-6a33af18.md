# Milestone CHEMPROPS-MS-RELEASE-6a33af18: Release: the next version

- CHEMPROPS-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/chem-props: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 56af5ee9aae53cd243fa30957499648565e8c32c
- CHEMPROPS-PYTHON-PYO3-PYRMATHCHEMPROPS | Python pyrmathchemprops by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - CHEMPROPS-PYTHON-PYO3-PYRMATHCHEMPROPS-1 | pyo3 Cargo package python/pyo3 with module pyrmathchemprops._native_pyo3 and the exception classes of _errors.py | 6405ae03037cd6cdc130314bd95247cd2e9ee560
    - CHEMPROPS-PYTHON-WHEEL-PYRMATHCHEMPROPS | Python wheel pyrmathchemprops: the Rust C library inside a platform wheel, import package pyrmathchemprops, gate step, wheel workflow | 902891f3d386d8257388be604ae0ca4ef819948f
  - CHEMPROPS-PYTHON-PYO3-PYRMATHCHEMPROPS-2 | pyo3 module: every public function of the ctypes package with the same names, parameters and defaults, plus parity test and .pyi stubs | 797362a3d2a8c9824bb17a0122b4fda4a550f611
  - CHEMPROPS-PYTHON-PYO3-PYRMATHCHEMPROPS-3 | pyo3 replay with equal bits, maturin wheel with abi3, wheels workflow, gate wheel step and docs/python.md | dde79b11d0dcd51d1e4856f35240d19e2e95356c
