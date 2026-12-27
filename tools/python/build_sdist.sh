#!/usr/bin/env bash
# Build source distribution without duplicate copies of the root licence files.
# Usage: tools/python/build_sdist.sh <output folder>
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <output folder>" >&2
  exit 2
fi
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="$1"
if [[ "$out" != /* ]]; then
  out="$repo/$out"
fi
stage="$(mktemp -d "${TMPDIR:-/tmp}/chemprops-sdist-licences.XXXXXX")"
restore() {
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -f "$stage/$name" ]; then
      mv "$stage/$name" "$repo/python/$name"
    fi
  done
  rmdir "$stage"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -f "$repo/python/$name" ]; then
    mv "$repo/python/$name" "$stage/$name"
  fi
done
(cd "$repo/python" && CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$repo/target/pyo3}" \
  "${MATURIN:-maturin}" sdist --out "$out")
