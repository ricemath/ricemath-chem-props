#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
# Missing prerequisites fail before any build or test runs.
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/opt/gnatcheck/gate-bin:$JS_TOOLS/node_modules/.bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }; }

# Report all absent executables, targets, components and modules in one preflight.
require_tools() {
  local missing=0 tool installed target module component cobol_dir cobol_output
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  AARCH64_QEMU=qemu-aarch64
  if ! command -v "$AARCH64_QEMU" >/dev/null 2>&1; then
    AARCH64_QEMU=qemu-aarch64-static
    if ! command -v "$AARCH64_QEMU" >/dev/null 2>&1; then
      printf 'MISSING TOOL: qemu-aarch64 or qemu-aarch64-static\n' >&2
      missing=1
    fi
  fi
  if command -v rustup >/dev/null 2>&1; then
    if installed="$(rustup target list --installed 2>/dev/null)"; then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
        case $'\n'"$installed"$'\n' in
          *$'\n'"$target"$'\n'*) ;;
          *) printf 'MISSING TOOL: Rust target %s\n' "$target" >&2; missing=1 ;;
        esac
      done
    else
      printf 'MISSING TOOL: rustup target list --installed\n' >&2
      missing=1
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      if ! cargo "$component" --version >/dev/null 2>&1; then
        printf 'MISSING TOOL: Rust component %s\n' "${component/fmt/rustfmt}" >&2
        missing=1
      fi
    done
  fi
  # cobc also needs the C headers and linker library to compile its generated C.
  if command -v cobc >/dev/null 2>&1; then
    cobol_dir="$(mktemp -d)" || return 1
    if ! cobol_output="$(cobc -x -free -o "$cobol_dir/probe" - 2>&1 <<'COBOL_PREFLIGHT'
identification division.
program-id. probe.
procedure division.
    stop run.
COBOL_PREFLIGHT
    )"; then
      printf 'MISSING TOOL: GnuCOBOL C toolchain (libcob headers and library)\n%s\n' "$cobol_output" >&2
      missing=1
    fi
    rm -rf "$cobol_dir"
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl -M"$module" -e1 >/dev/null 2>&1; then
        printf 'MISSING TOOL: Perl module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest pip venv; do
      if ! python3 -c "import $module" >/dev/null 2>&1; then
        printf 'MISSING TOOL: Python module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "library($module)" >/dev/null 2>&1; then
        printf 'MISSING TOOL: R module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v gprls >/dev/null 2>&1 && ! gprls -P aunit >/dev/null 2>&1; then
    printf 'MISSING TOOL: AUnit\n' >&2
    missing=1
  fi
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);' >/dev/null 2>&1; then
    printf 'MISSING TOOL: PHP extension ffi\n' >&2
    missing=1
  fi
  for module in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$module" ]; then
      printf 'MISSING TOOL: Node package %s\n' "$module" >&2
      missing=1
    fi
  done
  if [ "$missing" -ne 0 ]; then return 1; fi
}
# End prerequisite helpers.

require_tools \
  aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck dotnet eslint fpm \
  g++ gcc gfortran gnatcheck gnatformat gnatprove go gofmt gofumpt goimports golangci-lint gprbuild gprls \
  jar java javac javadoc kotlinc make maturin mh_lint mh_metric mh_style mkoctfile nm node octave \
  perl perlcritic perltidy php podchecker prettier prove python3 R Rscript ruff rustup \
  staticcheck swift tsc wine x86_64-w64-mingw32-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$AARCH64_QEMU -L /usr/aarch64-linux-gnu"

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
python3 -I tools/bibliography.py --write

step "repository basics: files, one version, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "user pages: no internal work words (plan rows, task names)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-actions
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "wheels workflow: py-v tag publish job with trusted publishing"
python3 -I - <<'WHEELS_PUBLISH'
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise ValueError(message)


try:
    text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
    require(re.search(r'^  push:\n    tags: \["py-v\*"\]$', text, re.M), "push trigger must be tags py-v*")
    require(not re.search(r'tags: \["v\*"\]', text), "wheels.yml must not trigger on the v* tag")
    require(re.search(r"^  workflow_dispatch:$", text, re.M), "workflow_dispatch trigger is missing")
    jobs = dict(re.findall(r"^  ([a-z][a-z-]*):\n((?:    .*\n|\n)*)", text, re.M))
    require("publish" in jobs, "wheels.yml has no publish job")
    publish = jobs["publish"]
    require(re.search(r"^    needs: wheels$", publish, re.M), "publish must need the wheels build job")
    require(re.search(r"^    if: startsWith\(github\.ref, 'refs/tags/py-v'\)$", publish, re.M),
            "publish must run only on refs/tags/py-v")
    require(re.search(r"^    environment:\n      name: pypi\n      url: https://pypi\.org/p/pyrmathchemprops$", publish, re.M),
            "publish environment must be pypi with the pyrmathchemprops url")
    require(re.search(r"^    permissions:\n      id-token: write\n      contents: read$", publish, re.M),
            "publish permissions must be id-token write and contents read")
    for name, body in jobs.items():
        if name != "publish":
            require("id-token" not in body, f"job {name} must not use id-token")
    require("python/pyproject.toml" in publish and "does not match the tag" in publish,
            "publish must check the version against the tag")
    require("pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3" in publish,
            "publish must use pinned pypa/gh-action-pypi-publish")
    require("packages-dir: dist" in publish, "publish must pass packages-dir: dist")
    for line in text.splitlines():
        if re.match(r"^\s*(?:-\s*)?uses:", line):
            require(re.fullmatch(r"\s*(?:-\s*)?uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40} # v\S+", line),
                    f"unpinned action: {line.strip()}")
except (OSError, ValueError, KeyError) as error:
    raise SystemExit(f"gate: ERROR: wheels publish: {error}") from error
WHEELS_PUBLISH

step "npm workflow: publish only on tag npm-v*, from environment npm; manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "Python: python/pyproject.toml has the version of the root Cargo.toml"
python3 -I - <<'PY_VERSION'
from pathlib import Path
import tomllib

try:
    crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
except (OSError, ValueError, KeyError) as error:
    raise SystemExit(f"gate: ERROR: Python version: {error!r}") from error
if python != crate:
    raise SystemExit(f"gate: ERROR: Python version: python/pyproject.toml has {python}, Cargo.toml has {crate}")
PY_VERSION

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'RELEASE_FILES'
import json
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise ValueError(message)


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    fields = {}
    for line in citation.splitlines():
        match = re.fullmatch(r"([a-z-]+):\s*(.*?)\s*", line)
        if match:
            key, value = match.groups()
            require(key not in fields, f"CITATION.cff: duplicate {key}")
            fields[key] = value
        owner = re.fullmatch(r'\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*?)\s*', line)
        if owner:
            require(owner[2] == '""', f"CITATION.cff: {owner[1]} must be empty")
    require(fields.get("cff-version") == "1.2.0", "CITATION.cff: cff-version must be 1.2.0")
    require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff: invalid license")
    title = fields.get("title", "")
    if title.startswith('"'):
        title = json.loads(title)
    elif title.startswith("'") and title.endswith("'"):
        title = title[1:-1].replace("''", "'")
    require(bool(title), "CITATION.cff: title must not be empty")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    require(zenodo.get("title") == title, ".zenodo.json: title must match CITATION.cff")
    require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json: invalid license")
    for key in ("doi", "publication_date"):
        require(zenodo.get(key) == "", f".zenodo.json: {key} must be empty")
    creators = zenodo.get("creators")
    require(isinstance(creators, list) and bool(creators), ".zenodo.json: creators must not be empty")
    for creator in creators:
        require(creator.get("orcid") == "", ".zenodo.json: creator orcid must be empty")
except (OSError, ValueError, AttributeError, TypeError) as error:
    raise SystemExit(f"gate: ERROR: release files: {error}") from error
RELEASE_FILES

step "crates.io package: file list and size"
python3 -I - <<'CRATE_PACKAGE'
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list that a test or example reads; a path ending in
# "/" holds each file below it.
EXTRA = (
    "PLAN.md", "spec/", "docs/metadata.toml", "docs/guide/", "docs/validation-report.json",
    "docs/c-api.md", "docs/excel-xll.md", "docs/excel.md", "docs/go.md", "docs/matlab.md",
    "docs/perl.md", "docs/python.md", "docs/wasm.md", "docs/sverif/report.md",
    "docs/sverif/dod.md", "python/pyrmathchemprops/_errors.py",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


def fail(message):
    raise SystemExit(f"gate: ERROR: crates.io package: {message}")


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive).stat().st_size
finally:
    Path(archive).unlink()
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
CRATE_PACKAGE

step "vendored shared number crate matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "crates.io package: unpack and run its tests with no python3, node or git"
PKG_TMP="$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="pkgtest-"))')"
PKG_REPO="$PWD"
PKG_DIR="${CARGO_TARGET_DIR:-$PKG_REPO/target}"
# The shared number crate is not published yet: the patch of the checked copy also applies to the package.
cargo package --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path='$PKG_REPO/vendor/generated/num-core'"
PKG_STATUS=0
python3 -I - "$PKG_REPO" "$PKG_TMP" "$PKG_DIR" <<'PACKAGE_TEST' || PKG_STATUS=$?
import glob
import os
import re
import shutil
import stat
import subprocess
import sys
import tarfile
from pathlib import Path

repo, tmp, target = sys.argv[1:4]
crates = glob.glob(os.path.join(target, "package", "ricemath-chem-props-*.crate"))
if len(crates) != 1:
    raise SystemExit(f"gate: ERROR: package test: expected exactly one .crate file, found {crates}")
unpacked = Path(tmp, "unpacked")
unpacked.mkdir()
with tarfile.open(crates[0]) as tar:
    tar.extractall(unpacked, filter="data")
(crate_dir,) = [p for p in unpacked.iterdir() if p.is_dir()]
bin_dir = Path(tmp, "bin")
bin_dir.mkdir()
for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
    for folder in os.environ["PATH"].split(os.pathsep):
        found = Path(folder, tool)
        if found.is_file() and os.access(found, os.X_OK):
            (bin_dir / tool).symlink_to(found)
            break
for tool in ("python3", "node", "git"):
    script = bin_dir / tool
    script.write_text(f"#!/bin/sh\necho 'gate: {tool} is not available in the package test' >&2\nexit 127\n")
    script.chmod(script.stat().st_mode | stat.S_IXUSR)
env = dict(os.environ, PATH=str(bin_dir), CARGO_TARGET_DIR=os.path.join(repo, "target", "package-test"))
env.setdefault("HOME", str(Path.home()))
env.pop("RICEMATH_REPO_TESTS", None)
env["RICEMATH_CORE_PATCH_DIR"] = os.path.join(repo, "vendor", "generated", "num-core")
# Test binaries hold the folder of the unpacked package, so each run starts with a clean target folder.
shutil.rmtree(env["CARGO_TARGET_DIR"], ignore_errors=True)
result = subprocess.run(
    [str(bin_dir / "cargo"), "test", "--offline", "--no-fail-fast",
     "--config", f"patch.crates-io.ricemath-core.path='{repo}/vendor/generated/num-core'"], cwd=crate_dir, env=env,
    capture_output=True, text=True, check=False,
)
passed = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
if result.returncode != 0:
    print(result.stdout[-20000:])
    print(result.stderr[-5000:])
    raise SystemExit(f"gate: ERROR: package test: cargo test failed (exit {result.returncode})")
print(f"package test: {passed} tests passed")
if passed == 0:
    raise SystemExit("gate: ERROR: package test: no test ran")
PACKAGE_TEST
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_TMP"
test "$PKG_STATUS" -eq 0

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "sources and methods of the public functions (standard-library check)"
python3 -I tools/bibliography.py --check

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "Not applicable: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "Not applicable: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "Ada uncertainty coverage"
cargo test --offline --locked $J --test ada_uncertain_coverage

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed measurements"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo clippy and test with --features simd"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd

step "ARM64 NEON: clippy and batch tests with --features simd"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || { echo 'Go module must use only the standard library'; exit 1; }
(cd go && go build ./... && go vet ./...)
for f in go/testdata/fixtures/*; do
  cmp "$f" "tests/fixtures/$(basename "$f")" || { echo "fixture copy differs: $f tests/fixtures/$(basename "$f")"; exit 1; }
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
# ~/.cache/staticcheck is not writable in every sandbox. target/ is gitignored.
lint_cache="$PWD/target/lint-cache"
mkdir -p "$lint_cache"
(cd go && XDG_CACHE_HOME="$lint_cache" staticcheck ./...)
(cd go && XDG_CACHE_HOME="$lint_cache" golangci-lint run ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
# Cross builds do not use cgo: the host cc cannot link those GOOS/GOARCH pairs.
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
require_tool go
(
  tmp=$(mktemp -d)
  git archive --format=tar --output="$tmp/go.tar" HEAD go
  tar -xf "$tmp/go.tar" -C "$tmp"
  (
    cd "$tmp/go"
    unset RICEMATH_REPO_TESTS
    export CGO_ENABLED=0
    export GOFLAGS="${GOFLAGS:+$GOFLAGS }-buildvcs=false"
    test "$(go list -m)" = ricemath.com/chem-props
    go build ./...
    go vet ./...
    go test -count=1 ./...
    go mod tidy -diff
  )
  rm -rf "$tmp"
)

export RICEMATH_ADA_BUILD="$PWD/target/ada"
step "Ada: gate regression tests"
node --input-type=module <<'ADA_GATE_TEST'
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const gate = readFileSync('tools/gate.sh', 'utf8');
const start = gate.indexOf('\nada_tool()');
const end = gate.indexOf('step "C library: header is generated"', start);
assert.ok(start >= 0 && end > start, 'Ada gate steps must exist');
const steps = gate.slice(start, end);

test('Given no gprbuild, when Ada gate steps run, then gate fails and names the tool', () => {
  const bin = mkdtempSync(join(tmpdir(), 'chemprops-ada-gate-'));
  // Other Ada tools must not run when the project builder is absent.
  for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove', 'gprls']) {
    writeFileSync(join(bin, tool), '#!/bin/bash\nexit 79\n', { mode: 0o755 });
  }
  const result = spawnSync('/bin/bash', ['-c',
    `set -euo pipefail\nstep() { :; }\nfail() { echo "ERROR: $*" >&2; exit 1; }\nrequire_tool() { command -v "$1" >/dev/null 2>&1 || fail "MISSING TOOL: $1"; }\n${steps}\necho 'GATE GREEN'\n`,
  ], { env: { PATH: bin }, encoding: 'utf8', timeout: 1000 });
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stderr, /gprbuild/);
});
ADA_GATE_TEST

# The gnatcheck tool is in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
ada_tool() { command -v "$1" >/dev/null 2>&1; }
ada_aunit() {
  gprls -P aunit >/dev/null 2>&1
}

step "Ada: build with warnings as errors (ada/)"
if ada_tool gprbuild; then
  gprbuild -j2 -p -q -P ada/ricemath_chem_props.gpr
else
  require_tool gprbuild
fi

step "Ada: gnatformat --check"
if ada_tool gprbuild && ada_tool gnatformat; then
  (cd ada && gnatformat --check -P ricemath_chem_props.gpr)
else
  require_tool gprbuild
  require_tool gnatformat
fi

step "Ada: gnatcheck"
if ada_tool gprbuild && ada_tool gnatcheck; then
  # gnatcheck -q prints nothing on a finding; its findings are in gnatcheck.out.
  # Remove an old file first so that no earlier run can be printed.
  ada_check_out="$RICEMATH_ADA_BUILD/obj/gnatcheck-out/gnatcheck.out"
  rm -f "$ada_check_out"
  ada_check_rc=0
  ada_check_text=$( (cd ada && gnatcheck -q -P ricemath_chem_props.gpr --subdirs=gnatcheck-out -rules -from=gnatcheck.rules) 2>&1) || ada_check_rc=$?
  if [ "$ada_check_rc" -ne 0 ]; then
    ada_findings=""
    if [ -f "$ada_check_out" ]; then
      ada_findings=$(grep -E '^[^[:space:]].*:[0-9]+:[0-9]+' "$ada_check_out" || true)
    fi
    if [ -n "$ada_findings" ]; then
      printf 'gnatcheck findings (file:line:column: rule), from %s:\n%s\n' "$ada_check_out" "$ada_findings"
    else
      printf 'gnatcheck output:\n%s\n' "$ada_check_text"
      printf 'no finding line with file, line and column in: %s\n' "$ada_check_out"
    fi
    fail "gnatcheck failed with exit code $ada_check_rc"
  fi
else
  require_tool gprbuild
  require_tool gnatcheck
fi

step "Ada: gnatprove level 2 (silver) on the SPARK units"
if ada_tool gprbuild && ada_tool gnatprove; then
  (cd ada && gnatprove -P ricemath_chem_props.gpr --level=2 --mode=silver --report=fail --checks-as-errors=on --warnings=error -j2)
else
  require_tool gprbuild
  require_tool gnatprove
fi

step "Ada: AUnit tests for Float and Long_Float"
if ada_tool gprbuild && ! ada_aunit; then
  printf 'MISSING TOOL: AUnit\n' >&2; exit 1
elif ada_tool gprbuild; then
  gprbuild -j2 -p -q -P ada/ricemath_chem_props.gpr -XRICEMATH_ADA_MODE=tests --implicit-with=aunit
  RICEMATH_CARGO_TOML="$PWD/Cargo.toml" "$RICEMATH_ADA_BUILD/tests-bin/test_runner"
else
  require_tool gprbuild
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-chem-props-capi
mkdir -p target/capi
# Stage the C archive with its notices and compare every copied licence file to the root.
mkdir -p target/capi/package
cp LICENSE-MIT LICENSE-APACHE NOTICE target/capi/package/
cp target/release/libricemath_chem_props_capi.a target/capi/package/
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$name" "target/capi/package/$name"; done

step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_chem_props_capi.so | awk '{print $3}' | grep '^rm_chemprops_' | sort > target/capi/exported.txt
grep -ohE 'rm_chemprops_[a-z0-9_]+\(' capi/include/ricemath_chemprops.h capi/include/ricemath_chemprops_uncertain.h | tr -d '(' | sort > target/capi/declared.txt
diff -u target/capi/declared.txt target/capi/exported.txt

step "languages: each language has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_chem_props_capi.so

step "C library: header is valid C99 and C++11"
echo '#include "capi/include/ricemath_chemprops.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c -
echo '#include "capi/include/ricemath_chemprops.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c++ -
echo '#include "capi/include/ricemath_chemprops_uncertain.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c -
echo '#include "capi/include/ricemath_chemprops_uncertain.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c++ -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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

step "C library: parts list and pkg-config file of the C archive"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-chem-props-capi "$sbom_dir/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$sbom_dir/capi.cdx.json"
pc_dir=$(mktemp -d)
mkdir -p "$pc_dir/include" "$pc_dir/lib"
cp capi/include/*.h "$pc_dir/include/"
cp target/release/libricemath_chem_props_capi.so "$pc_dir/lib/"
python3 -I tools/c_pkg_config.py "$pc_dir" ricemath_chem_props_capi
PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --exists ricemath_chem_props_capi
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_chem_props_capi) \
  -Wl,-rpath,"$pc_dir/lib" -o "$pc_dir/example"
"$pc_dir/example" > "$pc_dir/example.txt"
diff -u target/capi/example-expected.txt "$pc_dir/example.txt"

step "Java: javac -Xlint:all -Werror, javadoc -Xdoclint:all with no warning (java/)"
rm -rf target/java
mkdir -p target/java/classes target/java/test-classes
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test-classes $(find java/src/test -name '*.java' | sort)
javadoc -quiet -Xdoclint:all -Werror --release 22 -d target/java/doc -sourcepath java/src/main/java com.ricemath.chemprops > target/java/javadoc.log 2>&1 || { cat target/java/javadoc.log; exit 1; }
if grep -qi 'warning' target/java/javadoc.log; then cat target/java/javadoc.log; exit 1; fi

step "Java: tests (replay, header coverage, errors, 4 threads, page)"
for t in ReplayTest CoverageTest ErrorTest ThreadTest ReadmeTest PropagateTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.chem-props.lib="$PWD/target/release/libricemath_chem_props_capi.so" \
    -cp target/java/classes:target/java/test-classes "$t"
done

step "C#: dotnet build with no package source, dotnet format, tests (replay, header coverage, errors, 4 threads, page)"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
rm -rf target/csharp
dotnet restore csharp/tests/RiceMath.ChemProps.Tests.csproj --configfile csharp/nuget.config
dotnet build --no-restore -warnaserror csharp/tests/RiceMath.ChemProps.Tests.csproj
dotnet format csharp/src/RiceMath.ChemProps.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.ChemProps.Tests.csproj --verify-no-changes --no-restore
RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" \
  dotnet target/csharp/bin/RiceMath.ChemProps.Tests/Debug/net10.0/RiceMath.ChemProps.Tests.dll

step "C#: bash csharp/pack.sh packs the package, checks it and replays the fixtures from it with no other source and no library variable"
bash csharp/pack.sh

step "Java: pom.xml is well formed with the Central fields and the Cargo.toml version; jar with the library replays with no property"
python3 -I - java/pom.xml Cargo.toml <<'PY'
import re
import sys
import xml.etree.ElementTree as ET

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse(sys.argv[1]).getroot()
need = ["groupId", "artifactId", "version", "name", "description", "url", "licenses", "developers", "scm"]
for tag in need:
    assert root.find("m:" + tag, ns) is not None, "pom.xml lacks " + tag
assert root.find("m:groupId", ns).text == "com.ricemath"
assert root.find("m:artifactId", ns).text == "ricemath-chem-props"
assert len(root.findall("m:licenses/m:license", ns)) == 2, "two licences"
assert root.findall("m:dependencies/m:dependency", ns) == [], "no dependency"
plugins = " ".join(p.text for p in root.iter("{%s}artifactId" % ns["m"]))
assert "maven-source-plugin" in plugins and "maven-javadoc-plugin" in plugins
cargo = re.search(r'^version = "([^"]*)"', open(sys.argv[2]).read(), re.M).group(1)
assert root.find("m:version", ns).text == cargo, "pom.xml version differs from Cargo.toml"
PY
rm -rf target/java-jar
mkdir -p target/java-jar/stage
case "$(uname -m)" in
  x86_64) jar_platform=linux-x86_64 ;;
  aarch64|arm64) jar_platform=linux-aarch64 ;;
  *) echo "gate: unsupported machine for the Java jar" >&2; exit 1 ;;
esac
mkdir -p "target/java-jar/stage/native/$jar_platform"
cp target/release/libricemath_chem_props_capi.so "target/java-jar/stage/native/$jar_platform/"
jar --create --file target/java-jar/ricemath-chem-props.jar -C target/java/classes . -C target/java-jar/stage native
for t in ReplayTest CoverageTest ErrorTest; do
  env -u RICEMATH_CHEM_PROPS_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
    -cp "target/java-jar/ricemath-chem-props.jar:target/java/test-classes" "$t"
done

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-chem-props-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm target/wasm/chem-props.wasm
node wasm/tests/check-types.mjs target/wasm/chem-props.wasm
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/chem-props.wasm target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
node wasm/js/example.mjs target/wasm/chem-props.wasm > target/wasm/example-actual.txt
diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyo3 package python/pyo3 (fmt, clippy, build, pytest)"
(cd python/pyo3 && cargo fmt --check)
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
mkdir -p target/pyo3/pkg
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/pkg/_native_pyo3.abi3.so
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" RICEMATH_CHEM_PROPS_PYO3_DIR="$PWD/target/pyo3/pkg" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests

step "Python: inverse and mixture reference replay, ctypes and pyo3"
node python/tests/inverse-mixture.mjs

step "third-party notices: NOTICE is current (third_party_notices --check)"
python3 -I tools/third_party_notices.py --check

# The wheel carries the licence files and NOTICE (copies, kept out of git).
cp LICENSE-MIT LICENSE-APACHE NOTICE python/

step "Python: maturin wheel (pyo3 module and ctypes layer), install and replay"
python3 -I -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/wheels", "target/wheel-venv", "target/wheel-run")]'
REPO=$PWD
(cd python && CARGO_TARGET_DIR="$REPO/target/pyo3" maturin build --release --offline --locked -q -o "$REPO/target/wheels")
WHEELS=$(find target/wheels -name 'pyrmathchemprops-0.1.2-cp311-abi3-*.whl')
[ "$(printf '%s\n' "$WHEELS" | grep -c .)" = 1 ] || fail "expected exactly one pyrmathchemprops abi3 wheel: $WHEELS"
# List to a file first: `grep -q` stops reading at the first match, which gives the
# lister a broken pipe, and `set -o pipefail` then fails the check.
python3 -m zipfile -l "$WHEELS" > target/wheels/listing.txt
for member in pyrmathchemprops/_native_pyo3.abi3.so pyrmathchemprops/_native.py pyrmathchemprops/_functions.py \
  pyrmathchemprops/__init__.py pyrmathchemprops/py.typed; do
  grep -q "^$member " target/wheels/listing.txt || fail "the wheel holds no $member: $WHEELS"
done
python3 -I - "$WHEELS" <<'WHEEL_LICENCES'
import sys
import zipfile
from pathlib import Path

wheel = Path(sys.argv[1])
with zipfile.ZipFile(wheel) as archive:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [member for member in archive.namelist() if member.rsplit("/", 1)[-1] == name]
        if not matches:
            raise SystemExit(f"gate: ERROR: wheel holds no {name}")
        expected = Path(name).read_bytes()
        if any(archive.read(member) != expected for member in matches):
            raise SystemExit(f"gate: ERROR: wheel {name} differs from the root file")
WHEEL_LICENCES
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEELS"
mkdir -p target/wheel-run
(cd target/wheel-run && env -u RICEMATH_CHEM_PROPS_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_CHEM_PROPS_RESULTS="$REPO/target/python/fixture_results.tsv" RICEMATH_CHEM_PROPS_EXPECT_PYO3=1 \
  "$REPO/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir . \
  "$REPO/python/tests/test_replay.py")
(cd target/wheel-run && env -u RICEMATH_CHEM_PROPS_LIB -u PYTHONPATH \
  "$REPO/target/wheel-venv/bin/python" -c 'import pyrmathchemprops, sys; n = sys.modules["pyrmathchemprops._native_pyo3"].__file__; p = pyrmathchemprops.__file__; sys.exit(0 if "wheel-venv" in p and "wheel-venv" in n else f"imported from {p} and {n}")')

step "Python: keep.rs lists every C function; free-threaded build checks"
python3 -I tools/gen_keep.py --check
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

step "Python: source package holds the sources and no built file; install it with no C library and replay"
python3 -I -c 'import shutil; shutil.rmtree("target/sdist-out", ignore_errors=True)'
CARGO_TARGET_DIR="$REPO/target/pyo3" bash tools/python/build_sdist.sh target/sdist-out
python3 -I - target/sdist-out <<'SDIST_LISTING'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"gate: ERROR: expected one source package: {archives}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
for needed in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "python/pyo3/Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE",
               "vendor/generated/num-core/Cargo.toml"):
    if needed not in names:
        raise SystemExit(f"gate: ERROR: the source package holds no {needed}")
built = [name for name in names if name.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if built:
    raise SystemExit(f"gate: ERROR: the source package holds built files: {built}")
SDIST_LISTING
bash tools/python/sdist_install_check.sh target/sdist-out "$REPO/target/python/fixture_results.tsv"

PERL_FILES=$(find perl \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
PERL_PMS=$(find perl -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $PERL_PMS; do
  if ! podchecker -warnings -warnings "$f" > target/podchecker.out 2>&1; then cat target/podchecker.out; exit 1; fi
  if grep -E '^\*\*\* (ERROR|WARNING)' target/podchecker.out; then exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if grep -nE '##[[:space:]]*no critic' -r perl --include='*.pm' --include='*.t' --include='*.pl' --include='Makefile.PL' | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "a no critic line lacks a named policy and a reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-chem-props-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so" RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "R: build and install r/ into a temporary library, run testthat (r/tests)"
PATH_BEFORE_R="$PATH"
export PATH="$PATH:$HOME/.local/rlang/bin"
require_tool R
require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "MISSING TOOL: R module testthat"
cargo build --offline --locked $J --release -p ricemath-chem-props-capi
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/r/fixture_results.tsv
bash r/tests/run.sh target/r/fixture_results.tsv
PATH="$PATH_BEFORE_R"

step "Fortran: build and run all tests of fortran/ against the C library (fpm, gfortran)"
PATH_BEFORE_FORTRAN="$PATH"
export PATH="$PATH:$HOME/.local/rlang/bin"
require_tool fpm
if [ -z "${FPM_FC:-}" ]; then
  require_tool gfortran
fi
cargo build --offline --locked $J --release -p ricemath-chem-props-capi
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/fortran/fixture_results.tsv
bash fortran/run_tests.sh target/release target/fortran/fixture_results.tsv
PATH="$PATH_BEFORE_FORTRAN"

step "COBOL: build and run all tests of cobol/ against the C library (cobc, GnuCOBOL 3 or later)"
require_tool cobc
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/cobol/fixture_results.tsv
bash cobol/run_tests.sh target/release target/cobol/fixture_results.tsv

step "Perl: standalone tarball smoke (copy, dist, unpack outside the repository, make test)"
PERL_LIB_FILE="$PWD/target/release/libricemath_chem_props_capi.so"
PERL_SRC_TMP=$(mktemp -d)
PERL_UNPACK_TMP=$(mktemp -d)
cp -R perl/. "$PERL_SRC_TMP/"
(cd "$PERL_SRC_TMP" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_SRC_TMP/Math-RiceMath-ChemProps-v0.1.2.tar.gz" -C "$PERL_UNPACK_TMP"
(cd "$PERL_UNPACK_TMP/Math-RiceMath-ChemProps-v0.1.2" && perl Makefile.PL && RICEMATH_CHEM_PROPS_LIB="$PERL_LIB_FILE" make test)
rm -rf "$PERL_SRC_TMP" "$PERL_UNPACK_TMP"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
# --single avoids a POSIX semaphore. Some sandboxes deny multiprocessing.SemLock.
mh_metric --single --ci matlab
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+'; then
  echo "an mh:ignore_style line lacks a reason"; exit 1
fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([a-z_]+, "[^"]+", "[^"]+"\)'; then
  echo "a pragma Justify line lacks a reason"; exit 1
fi

step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
# Octave headers are C++. cppcheck --std=c99 stops on syntaxError and
# internalAstError in that system tree. gcc and clang-tidy still use M_INC.
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet --max-configs=1 --suppress="*:$OCT_INC/*" -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-chem-props-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_chemprops_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-chem-props-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CHEM_PROPS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "Not applicable: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
if [ ! -d "$JS_TOOLS/node_modules/@types/node" ]; then
  fail "MISSING TOOL: Node package @types/node"
fi
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  fail "MISSING TOOL: Node package typescript-eslint"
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
  echo "Not applicable: excel/manifest.xml or excel/tools/addin.mjs is not present"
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
  echo "Not applicable: excel/tools/addin.mjs is not present"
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
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: functions page, languages line, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "lint of the other languages (tools/lint.sh)"
sh tools/lint.sh --all

printf '\nGATE GREEN\n'

