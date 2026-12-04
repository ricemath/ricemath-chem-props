#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed measurements"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || { echo 'Go module must use only the standard library'; exit 1; }
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  # ~/.cache/staticcheck is not writable in every sandbox. target/ is gitignored.
  lint_cache="$PWD/target/lint-cache"
  mkdir -p "$lint_cache"
  if have staticcheck; then (cd go && XDG_CACHE_HOME="$lint_cache" staticcheck ./...); fi
  if have golangci-lint; then (cd go && XDG_CACHE_HOME="$lint_cache" golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-chem-props-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
if have nm; then
  nm -D --defined-only target/release/libricemath_chem_props_capi.so | awk '{print $3}' | grep '^rm_chemprops_' | sort > target/capi/exported.txt
  grep -oE 'rm_chemprops_[a-z0-9_]+\(' capi/include/ricemath_chemprops.h | tr -d '(' | sort > target/capi/declared.txt
  diff -u target/capi/declared.txt target/capi/exported.txt
fi

step "C library: header is valid C99 and C++11"
if have cc; then
  echo '#include "capi/include/ricemath_chemprops.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c -
fi
if have c++; then
  echo '#include "capi/include/ricemath_chemprops.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c++ -
fi

step "C library: C99 smoke test"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/capi/example-static
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_chem_props_capi -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example-expected.txt
  test -s target/capi/example-expected.txt
  target/capi/example-static > target/capi/example-static.txt
  target/capi/example-shared > target/capi/example-shared.txt
  diff -u target/capi/example-expected.txt target/capi/example-static.txt
  diff -u target/capi/example-expected.txt target/capi/example-shared.txt
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
have_wasm_target() { [ -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ] || { echo "SKIPPED: target wasm32-unknown-unknown is not installed"; return 1; }; }
if have node && have_wasm_target; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-chem-props-wasm
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm target/wasm/chem-props.wasm
  node wasm/tests/check-types.mjs target/wasm/chem-props.wasm
  cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/chem-props.wasm target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if have node && have_wasm_target; then
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example-expected.txt
  test -s target/wasm/example-expected.txt
  node wasm/js/example.mjs target/wasm/chem-props.wasm > target/wasm/example-actual.txt
  diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml --select ALL python
  ruff format --config tools/lint/ruff.toml --check python
fi

step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
PERL_PMS=$(find perl -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $PERL_PMS; do
  if ! podchecker -warnings -warnings "$f" > target/podchecker.out 2>&1; then cat target/podchecker.out; exit 1; fi
  if grep -E '^\*\*\* (ERROR|WARNING)' target/podchecker.out; then exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if have perlcritic; then
  for f in $PERL_FILES; do perlcritic --profile perl/.perlcriticrc "$f"; done
fi
if grep -nE '##[[:space:]]*no critic' -r perl --include='*.pm' --include='*.t' --include='*.pl' --include='Makefile.PL' | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "a no critic line lacks a named policy and a reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then echo "SKIPPED: FFI::Platypus 2.00 is not installed"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then echo "SKIPPED: Test2::V0 is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-chem-props-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
# --single avoids a POSIX semaphore. Some sandboxes deny multiprocessing.SemLock.
for t in mh_style mh_lint; do if have "$t"; then "$t" --single matlab; fi; done
if have mh_metric; then mh_metric --single --ci matlab; fi
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+'; then
  echo "an mh:ignore_style line lacks a reason"; exit 1
fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([a-z_]+, "[^"]+", "[^"]+"\)'; then
  echo "a pragma Justify line lacks a reason"; exit 1
fi

step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC; fi
  # Octave headers are C++. cppcheck --std=c99 stops on syntaxError and
  # internalAstError in that system tree. gcc and clang-tidy still use M_INC.
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet --max-configs=1 --suppress="*:$OCT_INC/*" -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if ! have octave || ! have mkoctfile; then :
else
  cargo build --offline --locked $J --release -p ricemath-chem-props-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_chemprops_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
      --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
      --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test types"
  fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  if have eslint; then eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests; fi
else
  echo "SKIPPED: typescript-eslint is not installed; eslint"
fi
if have prettier; then prettier --config excel/package.json --check excel; fi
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
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else
  echo "SKIPPED: excel/manifest.xml or excel/tools/addin.mjs is not present"
fi

step "Excel: custom functions under Node over the wasm module"
if have node && have_wasm_target; then
  cp target/wasm/chem-props.wasm target/wasm/ricemath_chem_props_wasm.wasm
  RICEMATH_CHEM_PROPS_WASM="$PWD/target/wasm/ricemath_chem_props_wasm.wasm" \
    RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
    node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
have_xll() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "SKIPPED: $XLL_CC is not installed; $1"; return 1; fi
  if [ ! -d "$(rustc --print sysroot)/lib/rustlib/$XLL_TARGET" ]; then echo "SKIPPED: Rust target $XLL_TARGET is not installed; $1"; return 1; fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if have_xll "capi static library"; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-chem-props-capi
fi
step "XLL: cross build with -Werror"
if have_xll "cross build"; then
  mkdir -p target/xll
  XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-chem-props-capi --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$XLL_NATIVE_OUTPUT"; exit 1; }
  NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_chem_props_capi.a"
  $XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_chemprops.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if have_xll "clang-tidy and cppcheck"; then
  XLL_INC="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -isystem "$XLL_INC" -Icapi/include -Iexcel-xll/src
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if have_xll "UDF harness" && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_chemprops.xll target/xll/fixture_results.tsv tests/fixtures
fi

printf '\nGATE GREEN\n'
