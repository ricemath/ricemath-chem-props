#!/usr/bin/env bash
# Kotlin package: generator check, compile with -Werror, tests, example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]}"; case "$here" in */*) here="${here%/*}" ;; *) here=. ;; esac
cd "$here/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { echo "kotlin/gate.sh: $tool is not installed" >&2; exit 1; }
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "kotlin/gate.sh: kotlin-stdlib.jar is not in ../lib beside kotlinc" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-chem-props-capi
lib="$PWD/target/release/libricemath_chem_props_capi.so"
test -f "$lib"

# The replay tests read the repository test files directly, as the Java tests do.
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java $(find java/src/main -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  $(find kotlin/src/main/kotlin -name '*.kt' | sort) $(find kotlin/src/test/kotlin -name '*.kt' | sort)

cp="target/kotlin/classes:target/kotlin/java:$stdlib"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.chem-props.lib="$lib" -cp "$cp" "$@"
}
for t in coverage replay errors page; do
  run TestMainKt "$t"
done
run ExampleKt > target/kotlin/example.out
echo "Kotlin: tests and the example of the page passed"
