#!/usr/bin/env bash
# The PHP package: generator check, build of the C library, syntax check, tests and the example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }

echo "PHP: generated files are up to date"
python3 -I tools/gen_php.py --check

echo "PHP: build the C library"
nice -n 10 cargo build --release --offline --locked -p ricemath-chem-props-capi -j 2
lib="$PWD/target/release/libricemath_chem_props_capi.so"
case "$(uname -s)" in
  Darwin) lib="$PWD/target/release/libricemath_chem_props_capi.dylib" ;;
esac
test -f "$lib" || { echo "PHP: the C library was not built: $lib" >&2; exit 1; }
# The replay data is the data that the Java tests read: tests/fixtures/ and tests/data/ of the repository.
# No command of the Java step writes it, so nothing is made here.
mkdir -p target/php

echo "PHP: syntax check"
find php/src php/tests -name '*.php' | sort | while read -r f; do php -l "$f" >/dev/null; done

echo "PHP: tests and the example of the page"
export RICEMATH_CHEM_PROPS_LIB="$lib"
for t in coverage replay errors loader page; do
  out="target/php/$t.out"
  php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$t.php" > "$out" 2>&1 || { cat "$out"; echo "PHP: test $t failed" >&2; exit 1; }
  if grep -Eq 'Deprecated|Warning|Notice' "$out"; then cat "$out"; echo "PHP: test $t printed a message" >&2; exit 1; fi
  cat "$out"
done
php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 php/tests/example.php > target/php/example.out
echo "PHP: OK"
