#!/usr/bin/env bash
# Builds the npm package folder wasm/js/: the wasm32-unknown-unknown module as
# wasm/js/chem-props.wasm (the file that load() with no argument reads) and the licence
# files of the repository root. The copied files are git-ignored. Publishes nothing.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm wasm/js/chem-props.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/chem-props.wasm and the licence files are in place"
