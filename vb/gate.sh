#!/usr/bin/env bash
# Visual Basic: build the example and the tests over the C# assembly, run both, compare the page.
set -euo pipefail
here="${BASH_SOURCE[0]}"; case "$here" in */*) here="${here%/*}" ;; *) here=. ;; esac
cd "$here/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1

cargo build --release --offline --locked -p ricemath-chem-props-capi
lib="$PWD/target/release/libricemath_chem_props_capi.so"
test -f "$lib"

# The replay data is in tests/fixtures, the same files that the C# tests read.
rm -rf target/vb
mkdir -p target/vb/nosrc
for proj in vb/example/Example.vbproj vb/tests/RiceMath.ChemProps.Vb.Tests.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build --no-restore -c Release -warnaserror "$proj"
done

export RICEMATH_CHEM_PROPS_LIB="$lib"
dotnet target/vb/bin/RiceMath.ChemProps.Vb.Tests/Release/net10.0/RiceMath.ChemProps.Vb.Tests.dll
dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example.out

# The page: the output of the example must be the text of the page.
python3 -I - <<'PY'
import re, sys
page = open("vb/README.md", encoding="utf-8").read()
m = re.search(r"<!-- expected output of the example -->\s*```text\n(.*?)```", page, re.S)
got = open("target/vb/example.out", encoding="utf-8").read()
if not m or m.group(1) != got:
    sys.exit("vb/gate.sh: the output of the example differs from the page:\n" + got)
PY
echo "Visual Basic: tests and the example of the page passed"
