#!/usr/bin/env bash
# Swift gate: generator check, build with warnings as errors, XCTest tests, the example of the page.
# The only reason for SKIPPED is a missing swift tool. Every other fault is an error.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

step() { printf '\n== %s\n' "$*"; }
fail() { echo "swift/gate.sh: ERROR: $*" >&2; exit 1; }

ROOT="$PWD"
SCRATCH="$ROOT/target/swift"
LIB_DIR="$ROOT/target/release"
FLAGS=(--package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors
  -Xlinker -L"$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")

step "Swift: the generated files are up to date"
python3 -I tools/gen_swift.py --check

step "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-chem-props-capi
[ -f "$LIB_DIR/libricemath_chem_props_capi.so" ] || fail "the C library was not built"

step "Swift: build with warnings as errors"
mkdir -p "$SCRATCH"
swift build "${FLAGS[@]}" --product RiceMathChemPropsExample

step "Swift: tests (replay, header coverage, errors, 4 threads, uncertain)"
# The replay data is in tests/fixtures and tests/data (the files that the Java tests read).
swift test "${FLAGS[@]}" 2>&1 | tee "$SCRATCH/test.log"
count=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*/\1/p' "$SCRATCH/test.log" | tail -1)
[ -n "$count" ] || fail "no 'Executed N tests' line with 0 failures"
[ "$count" -gt 0 ] || fail "no test was executed"
if grep -Eqi 'skipped|XCTSkip' "$SCRATCH/test.log"; then fail "a test was skipped"; fi
echo "Swift: $count tests executed"

block() {
  awk -v want="$1" '/^## Example/ {ex=1} ex && $0 == ("```" want) {on=1; next} on && $0 == "```" {exit} on {print}' swift/README.md
}

step "Swift: the example of the page"
block swift > "$SCRATCH/page-example.swift"
block text > "$SCRATCH/page-output.txt"
[ -s "$SCRATCH/page-example.swift" ] || fail "swift/README.md has no example"
[ -s "$SCRATCH/page-output.txt" ] || fail "swift/README.md has no example output"
diff -u "$SCRATCH/page-example.swift" swift/Sources/RiceMathChemPropsExample/main.swift
"$SCRATCH/debug/RiceMathChemPropsExample" > "$SCRATCH/example-output.txt"
diff -u "$SCRATCH/page-output.txt" "$SCRATCH/example-output.txt"
echo "Swift: gate ok"
