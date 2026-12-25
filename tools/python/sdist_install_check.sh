#!/usr/bin/env bash
# Install the Python source package into a new environment with no built C library, check that the
# ctypes layer loads the C functions from the file of the pyo3 module, and run the replay test.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <folder with the .tar.gz> <results file>" >&2
  exit 2
fi
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
archives=("$sdist_dir"/*.tar.gz)
if [ "${#archives[@]}" -ne 1 ] || [ ! -f "${archives[0]}" ]; then
  echo "sdist_install_check: expected exactly one .tar.gz in $sdist_dir" >&2
  exit 1
fi
archive="${archives[0]}"

work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
unset RICEMATH_CHEM_PROPS_LIB PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install -q --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program here: unpack, build the wheel and install it.
  mkdir "$work/unpacked"
  tar -xzf "$archive" -C "$work/unpacked"
  src=("$work/unpacked"/*/)
  (cd "${src[0]}" && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install -q --no-deps --no-index --find-links "$work/wheels" pyrmathchemprops
fi

mkdir "$work/run"
cd "$work/run"
"$py" - <<'PY'
import importlib
import sys
from pathlib import Path

import pyrmathchemprops

package = Path(pyrmathchemprops.__file__).resolve().parent
if (package / "_lib").exists():
    sys.exit(f"the install holds a _lib folder: {package / '_lib'}")
native = importlib.import_module("pyrmathchemprops._native")
module = importlib.import_module("pyrmathchemprops._native_pyo3")
loaded = Path(native.LIB._name).resolve()
expected = Path(module.__file__).resolve()
if loaded != expected:
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file {expected}")
PY

RICEMATH_CHEM_PROPS_RESULTS="$results" RICEMATH_CHEM_PROPS_EXPECT_PYO3=1 \
  "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir . \
  "$repo/python/tests/test_replay.py"
echo "sdist install check: ok"
