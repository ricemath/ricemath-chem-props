# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` use the template at commit
`15fc77b485c44db343662499f8178473234f911f` of `ricemath/ricemath-roots`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. This library uses these values.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-chem-props` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-chem-props-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_chem_props_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_chemprops.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-chem-props-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathchemprops` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Keep its package name `pyrmathchemprops` and URL `https://pypi.org/p/pyrmathchemprops`.

The wheel checks run `python/tests/test_replay.py` with `fixture_results.tsv`.
They require the installed PyO3 extension. The template catalog replay does not apply here.

## Package test

Each job of `release-ci.yml` tests the core crate from the unpacked `.crate` file (`cargo package`, then `cargo test` or `cross test` in the unpacked folder), not from the repository. Until ricemath-core 0.1.3 is on crates.io, each job packs and tests with the local copy in `vendor/generated/num-core` (a `--config` patch, copied into the unpacked folder). A test that reads a file outside the package or starts another program is left out of `include` in `Cargo.toml`; the gate runs it in the repository.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, `ri/ce/ricemath-chem-props`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
