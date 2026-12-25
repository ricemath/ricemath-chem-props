#!/usr/bin/env bash
# Build and test the R package. Run from the repository root after the C library is built:
#   r/tests/run.sh <fixture-results.tsv>
# Offline. Needs R, Rscript and the testthat package.
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
RESULTS="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
LIB="$PWD/target/r/lib"
rm -rf "$LIB"
mkdir -p "$LIB"
RICEMATH_CHEM_PROPS_LIBDIR="$PWD/target/release" RICEMATH_CHEM_PROPS_INCLUDE="$PWD/capi/include" \
  R CMD INSTALL --no-docs -l "$LIB" r
RICEMATH_CHEM_PROPS_RESULTS="$RESULTS" R_LIBS="$LIB" Rscript -e '
library(testthat)
library(ricemathchemprops)
res <- as.data.frame(test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = FALSE))
if (sum(res$failed) > 0 || any(res$error)) quit(status = 1)
'
