#!/usr/bin/env bash
# Run from the repository root; needs the built C library, R, fpm, gfortran and cobc.
set -euo pipefail
fail() { printf "%s\n" "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is missing"; }
# The R package metadata has no maintainer email. Exercise its registered C boundary
# and public wrappers directly, without substituting contact information.
R_BINDING_HOME="${RICEMATH_R_HOME:-$HOME/.local/rlang}"
R_BINDING_SCRIPT="$R_BINDING_HOME/bin/Rscript"
[ -x "$R_BINDING_SCRIPT" ] || fail "required Rscript is missing"
require_tool gfortran
require_tool fpm
require_tool cobc
mkdir -p target/r target/cobol
cc -shared -fPIC -std=c99 -I"$R_BINDING_HOME/lib/R/include" -Icapi/include   r/src/chemprops_r.c -Ltarget/release -Wl,-rpath,"$PWD/target/release"   -lricemath_chem_props_capi -L"$R_BINDING_HOME/lib/R/lib" -lR -o target/r/ricemathchemprops.so
"$R_BINDING_SCRIPT" r/tests/inverse-mixture.R
REPO=$PWD
(cd fortran && fpm test --compiler gfortran --target inverse_mixture   --flag "-Wall -Wextra -Werror -std=f2018"   --link-flag "-L$REPO/target/release -Wl,-rpath,$REPO/target/release")
cc -std=c99 -Wall -Wextra -Werror -Icapi/include -c cobol/src/f32.c -o target/cobol/f32.o
COB_CC=/usr/bin/gcc cobc -x -free -Wall -fstatic-call -Icobol/copy -o target/cobol/inverse-mixture   cobol/test/inverse-mixture.cob target/cobol/f32.o -Ltarget/release -lricemath_chem_props_capi   -Q "-Wl,-rpath,$PWD/target/release"
target/cobol/inverse-mixture


node tests/binding_page_examples.mjs
