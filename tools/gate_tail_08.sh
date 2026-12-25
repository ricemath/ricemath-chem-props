#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
# A missing prerequisite tool or Rust target is an error. SKIPPED is only for a
# repository file that is not in the tree yet: no C files, no JavaScript files,
# excel/manifest.xml, excel/tools/addin.mjs.
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$JS_TOOLS/node_modules/.bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() {
  printf 'gate: ERROR: %s\n' "$*" >&2
  exit 1
}

require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}

require_target() {
  local installed
  if ! installed="$(rustup target list --installed 2>/dev/null)"; then
    fail "cannot list installed Rust targets"
  fi
  grep -Fxq "$1" <<<"$installed" || fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in \
  c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint \
  java javac javadoc maturin mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy \
  prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc
do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
require_target x86_64-pc-windows-gnu
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed (rustup component add rustfmt)"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed (rustup component add clippy)"

# ARM64 tools are required, including when the host uses another architecture.
AARCH64_QEMU=qemu-aarch64
if ! command -v "$AARCH64_QEMU" >/dev/null 2>&1; then
  AARCH64_QEMU=qemu-aarch64-static
fi
for tool in "$AARCH64_QEMU" aarch64-linux-gnu-gcc
do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu
do
  require_target "$target"
done
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$AARCH64_QEMU -L /usr/aarch64-linux-gnu"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
if [ ! -d "$JS_TOOLS/node_modules/@types/node" ]; then
  fail "required Node package @types/node is missing"
fi
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  fail "required Node package typescript-eslint is missing"
fi
require_tool eslint
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_tool prettier
prettier --config excel/package.json --check excel
python3 -I - <<'EXCEL_LINT'
from pathlib import Path
import re

rule = r"(?:@[a-z0-9_-]+/)?(?:[a-z0-9_-]+/)?[a-z][a-z0-9_-]*"
valid = re.compile(rf"// eslint-disable-next-line {rule}(?:, ?{rule})* -- \S.*")
failed = False
for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not valid.fullmatch(line.strip()):
            print(f"{path}:{number}: eslint-disable requires a named rule and -- reason")
            failed = True
if failed:
    raise SystemExit(1)
EXCEL_LINT

step "Excel: manifest check"
if [ -f excel/manifest.xml ] && [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml or excel/tools/addin.mjs is not present"
fi

step "Excel: custom functions under Node over the wasm module"
cp target/wasm/chem-props.wasm target/wasm/ricemath_chem_props_wasm.wasm
RICEMATH_CHEM_PROPS_WASM="$PWD/target/wasm/ricemath_chem_props_wasm.wasm" \
  RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# Keep the TLS runtime inside the XLL so Wine and Excel need no MinGW DLL.
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-chem-props-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-chem-props-capi --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$XLL_NATIVE_OUTPUT"; exit 1; }
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_chem_props_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_chemprops.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INC="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c -- -std=c11 --target=x86_64-w64-mingw32 -isystem "$XLL_INC" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c
step "XLL: UDF harness under wine"
mkdir -p target/xll/run
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/xll/fixture_results.tsv
# /run/user is not writable in every sandbox. wineserver needs a private runtime directory.
XDG_RUNTIME_DIR="$PWD/target/xll/run" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_chemprops.xll target/xll/fixture_results.tsv tests/fixtures

printf '\nGATE GREEN\n'
