set -euo pipefail

repo="$PWD"
probe="$repo/target/language-gate-tools/bin"
mkdir -p "$probe"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$probe/$name"
done

failed=0
for entry in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
  set -- $entry
  language="$1"
  tool="$2"
  output="$repo/target/language-gate-tools/$language.out"
  set +e
  PATH="$probe" bash "$repo/$language/gate.sh" >"$output" 2>&1
  status=$?
  set -e
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    printf 'language gate tool check failed for %s (status %s)\n' "$language" "$status" >&2
    cat "$output" >&2
    failed=1
  fi
done

if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo 'language gate contains a skipped check' >&2
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo 'Language gate missing-tool checks passed'
