# Install pyrmathchemprops

## Install with pip

```sh
pip install pyrmathchemprops
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
A wheel uses the stable ABI of CPython (tag `cp311-abi3`).
One wheel for each platform serves all these Python versions.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathchemprops
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathchemprops
```

In the Windows command prompt, use `.venv\Scripts\activate.bat` to activate the environment.

## Check the installation

Run this command:

```sh
python -c "import pyrmathchemprops as chem; print(chem.antoine_pressure(4.5, 1500.0, -60.0, 400.0))"
```

The command prints a number that starts with `1.22527`.
The coefficients are invented test numbers and describe no fluid.

## Build from source

Do this when no wheel matches your platform.
The wheel workflow builds no source distribution, so you need a copy of the
[repository](https://github.com/ricemath/ricemath-chem-props).

You need these tools:

- Python 3.11 or later.
- The `stable` Rust toolchain, as `rust-toolchain.toml` selects. The extension needs Rust 1.85 or later.
- maturin, version 1.9 or later and earlier than 2.

Run these commands from the root of the repository:

```sh
cd python
maturin build --release --offline --locked -q -o ../target/wheels
python -m pip install --no-deps --no-index --find-links ../target/wheels pyrmathchemprops
```

The option `--offline` needs the Rust dependencies in your local Cargo cache.
Remove `--offline` to let Cargo download them.

## Use a C library that you built

The package normally uses its compiled module.
It uses a `ctypes` layer only when Python cannot import that module.
This occurs, for example, when you run the package from the source folder `python/`.
The `ctypes` layer needs the C library.

Build the C library from the root of the repository:

```sh
cargo build --offline --locked --release -p ricemath-chem-props-capi
```

Remove `--offline` if Cargo must download dependencies.
The file is in `target/release/`.

| System | File name |
|---|---|
| Linux | `libricemath_chem_props_capi.so` |
| macOS | `libricemath_chem_props_capi.dylib` |
| Windows | `ricemath_chem_props_capi.dll` |

Set `RICEMATH_CHEM_PROPS_LIB` to the full path of this file before you import the package.
On Linux, run these commands from the root of the repository:

```sh
export RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so"
PYTHONPATH=python python3 python/examples/example.py
```

When the variable is set, the package tries only that path.
Without the variable, it looks in `_lib/` next to the package code.
Then it looks in `target/release/` of the source copy.
The compiled module does not read this variable.

If the package finds no library, the import fails with this error:

```text
LibraryNotFoundError: C library not found: RICEMATH_CHEM_PROPS_LIB=..., wheel path ..., default path ...
```

`LibraryNotFoundError` is a subclass of `OSError`.

## Uninstall

```sh
python -m pip uninstall pyrmathchemprops
```

## More information

- [Notes for Python users](python-notes.md)
- [Python guide](python.md)
