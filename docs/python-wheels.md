# pyrmathchemprops wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux | x86_64 | `manylinux*_x86_64` | `cp311-abi3` |
| Linux | aarch64 | `manylinux*_aarch64` | `cp311-abi3` |
| Linux | i686 | `manylinux*_i686` | `cp311-abi3` |
| Linux | x86_64 | `musllinux*_x86_64` | `cp311-abi3` |
| Linux | aarch64 | `musllinux*_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` |
| Windows | x64 | `win_amd64` | `cp311-abi3` |
| Windows | arm64 | `win_arm64` | `cp311-abi3` |

The tag `cp311-abi3` means that one wheel serves CPython 3.11 and later.
The Linux wheels build inside the manylinux and musllinux images of the workflow.
The workflow and `pyproject.toml` set no minimum glibc or macOS version.
The workflow builds no `musllinux` wheel.

## Contents of a wheel

A wheel holds these parts:

- The compiled pyo3 module `pyrmathchemprops._native_pyo3`, which contains the Rust code.
- The Python files of the package, which include the `ctypes` layer.
- The marker file `py.typed` and the `.pyi` stub files for type checkers.

A wheel holds no separate C library.
The compiled module does not need one.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow builds wheels only.
It builds no source distribution.
To build from source, see the [install guide](python-install.md#build-from-source).

## How the workflow makes the wheels

A push of a tag that starts with `v` starts the workflow.
A person can also start it by hand.
For each platform, it builds the wheel with maturin and installs it in a new virtual environment.
Then it runs the fixture results again and stores the wheel as a workflow artifact.

The workflow has no publish step and uses no secret.
