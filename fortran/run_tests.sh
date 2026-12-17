#!/usr/bin/env bash
# Build and test the Fortran module against the C library.
# Usage: fortran/run_tests.sh LIBRARY_DIR RESULTS_FILE
#   LIBRARY_DIR  folder of libricemath_chem_props_capi.so (for example target/release)
#   RESULTS_FILE native fixture results (one R line per row, END line last)
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
here="$(cd "$(dirname "$0")" && pwd)"
lib="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
if [ -z "${FPM_FC:-}" ]; then
  if command -v gfortran >/dev/null 2>&1; then
    FPM_FC=gfortran
  else
    FPM_FC=x86_64-conda-linux-gnu-gfortran
  fi
fi
export FPM_FC
export RICEMATH_CHEM_PROPS_RESULTS="$results"
cd "$here"
fpm test --compiler "$FPM_FC" --c-compiler "${FPM_CC:-cc}" \
  --flag "-Wall -Wextra -Werror -std=f2018" \
  --link-flag "-L$lib -Wl,-rpath,$lib"
