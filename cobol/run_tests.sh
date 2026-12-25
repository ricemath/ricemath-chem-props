#!/usr/bin/env bash
# Build and run the COBOL tests against the C library (GnuCOBOL 3 or later).
# Usage: cobol/run_tests.sh LIBRARY_DIR RESULTS_FILE
#   LIBRARY_DIR  folder of libricemath_chem_props_capi.so (for example target/release)
#   RESULTS_FILE native fixture results (one R line per row, END line last)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
lib="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
command -v cobc >/dev/null 2>&1 || { echo "required tool cobc (GnuCOBOL 3 or later) is not installed"; exit 1; }
version="$(cobc --version | head -n 1 | grep -oE '[0-9]+\.[0-9]+(\.[0-9]+)?' | head -n 1)"
[ "${version%%.*}" -ge 3 ] || { echo "cobc $version is too old: GnuCOBOL 3 or later is required"; exit 1; }
build="$(mktemp -d)"
trap 'rm -rf "$build"' EXIT
# New f32 bindings use a typed bridge because CALL promotes scalar COMP-1 values.
cc -std=c99 -Wall -Wextra -Werror -I"$here/../capi/include" -c "$here/src/f32.c" -o "$build/f32.o"
for prog in check replay; do
  cobc -x -free -Wall -fstatic-call -I "$here/copy" -o "$build/$prog" "$here/test/$prog.cob" "$build/f32.o" \
    -L"$lib" -lricemath_chem_props_capi -Q "-Wl,-rpath,$lib"
done
"$build/check"
RICEMATH_CHEM_PROPS_RESULTS="$results" "$build/replay"

cobc -x -free -Wall -fstatic-call -I "$here/copy" -o "$build/inverse-mixture"   "$here/test/inverse-mixture.cob" "$build/f32.o" -L"$lib" -lricemath_chem_props_capi   -Q "-Wl,-rpath,$lib"
(cd "$here/.." && "$build/inverse-mixture")

# Measured numbers: the -U paragraphs and the note example (run from the repository root).
for prog in uncertain uncertain-note; do
  cobc -x -free -Wall -fstatic-call -I "$here/copy" -o "$build/$prog" "$here/test/$prog.cob" \
    -L"$lib" -lricemath_chem_props_capi -Q "-Wl,-rpath,$lib"
  (cd "$here/.." && "$build/$prog")
done
