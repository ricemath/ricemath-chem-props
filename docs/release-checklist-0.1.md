# Release 0.1 owner checklist

Release 0.1.0 is prepared for the owner's decision and is not published.

1. Confirm the package name `ricemath-chem-props` and the reduced scope of plan file 32:
   no embedded property data; all coefficients and group contributions are caller inputs.
2. Check each recalled method constant in the module docs against its original paper.
   Every citation is `read: none`, with locator `missing`. Record the actual source review;
   a wrong recalled constant cannot be found by fixtures that share the same formula.
3. Review the package contents and fixture sizes below; decide whether to include fixtures
   and tools. Resolve the open points required for release.
4. Remove `publish = false` from Cargo.toml only after approving the first publish.
5. Run `tools/gate.sh`; require exit 0 and final line `GATE GREEN`.
6. Run `cargo package --offline --locked --list` and review the final file list again.
7. Run `cargo publish --dry-run` and inspect its result.
8. Run `cargo publish` (the owner performs the first publish).
9. Tag `v0.1.0`.

## Open points

From PLAN.md, "Not measured or not done in the seed" and "Later, not in 0.1":

- Original papers, reports and books were not read; recalled constants await the review above.
  There is no independent route X comparison. Route S checks evaluation, not constants.
- No data tables: Joback, Lydersen and Constantinou-Gani group contributions await the original
  papers on disk; CoolProp constants and own Wagner, Rackett and transport fits await CoolProp
  in the oracle environment; NASA Glenn coefficients await NASA/TP-2002-211556 on disk.
  Each table first needs a provenance row and the required notices/citations.
  IUPAC atomic weights await an owner decision under data rule 2.
- A named-compound API over those tables, route X when the owner installs a permitted reference,
  inverse functions, mixture rules, C/WebAssembly/Go/Python bindings, calculator pages and units
  remain later work. Chung/Lucas transport, surface tension, inverse Wagner/DIPPR forms and
  automatic NASA range selection remain outside 0.1.
- MSRV 1.85 is declared and checked by clippy but has no actual 1.85 toolchain build recorded.
- CI workflow setup is an owner step; speed has not been measured.
- The seed's unmet stub tolerances are historical: implemented modules now replay the fixtures;
  the release gate verifies this, along with the replay guard and committed validation report.

## Package contents

Output of `cargo package --offline --locked --list --allow-dirty` (local release preparation):

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/guide/dippr-equation-forms.md`
- `docs/guide/ideal-gas-heat-capacity-enthalpy-entropy.md`
- `docs/guide/saturated-liquid-molar-volume.md`
- `docs/guide/vapor-pressure-and-saturation-temperature.md`
- `docs/metadata.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-4ae1d6f6c41c46298093bacfd4b3aaf0.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/constantinou_gani.yaml`
- `spec/density.yaml`
- `spec/dippr.yaml`
- `spec/groups.yaml`
- `spec/joback.yaml`
- `spec/loader.yaml`
- `spec/lydersen.yaml`
- `spec/nasa.yaml`
- `spec/transport.yaml`
- `spec/vapor.yaml`
- `spec/vapor_cs.yaml`
- `spec/vaporization.yaml`
- `src/compound.rs`
- `src/constantinou_gani.rs`
- `src/density.rs`
- `src/dippr.rs`
- `src/error.rs`
- `src/float.rs`
- `src/groups.rs`
- `src/joback.rs`
- `src/lib.rs`
- `src/loader.rs`
- `src/lydersen.rs`
- `src/nasa.rs`
- `src/transport.rs`
- `src/vapor.rs`
- `src/vapor_cs.rs`
- `src/vaporization.rs`
- `tests/common/mod.rs`
- `tests/constantinou_gani.rs`
- `tests/density.rs`
- `tests/dippr.rs`
- `tests/doc_examples.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/records.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/groups.rs`
- `tests/joback.rs`
- `tests/loader.rs`
- `tests/lydersen.rs`
- `tests/nasa.rs`
- `tests/replay_guard.rs`
- `tests/transport.rs`
- `tests/vapor.rs`
- `tests/vapor_cs.rs`
- `tests/vaporization.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`

Both `tests/fixtures/` and `tools/` are included, as listed above.
Fixture files total 174,643 bytes (uncompressed):

| Fixture file | Bytes |
|---|---:|
| `tests/fixtures/MANIFEST` | 640 |
| `tests/fixtures/cases.tsv` | 34,767 |
| `tests/fixtures/records.tsv` | 2,369 |
| `tests/fixtures/values.tsv` | 68,682 |
| `tests/fixtures/values_f32.tsv` | 68,185 |

The owner decides whether the package should hold these fixtures and tools.
The list includes Cargo-generated metadata and this run's required worker notes;
repeat the listing for the final owner-approved tree before publishing.

## crates.io package

Output line of the gate step `crates.io package: file list and size`:

    crates.io package: 88 files, archive 187667 bytes

Extra paths of the `include` list (outside `src/`, `tests/`, `examples/` and the release
files), and the test or build that reads each:

| Extra path | Read by |
|---|---|
| `PLAN.md` | `tests/doc_examples.rs` (`include_str!`; link target of `README.md`) |
| `spec/**` | `tests/doc_examples.rs` (`include_str!` of `spec/density.yaml`; links of `README.md` to `spec/` and each spec file) |
| `docs/metadata.toml` | `tests/doc_examples.rs`, `search_metadata_meets_limits` |
| `docs/guide/**` | `tests/doc_examples.rs` (guide checks, `readme_and_guide_links_resolve`) |
| `docs/validation-report.json` | `examples/validation_report.rs` (`include_str!`, build) |
| `docs/c-api.md`, `docs/excel-xll.md`, `docs/excel.md`, `docs/go.md`, `docs/matlab.md`, `docs/perl.md`, `docs/python.md`, `docs/wasm.md` | `tests/doc_examples.rs`, `readme_and_guide_links_resolve` (link targets) |
| `docs/sverif/report.md`, `docs/sverif/dod.md` | `tests/sverif.rs` (`include_str!`) |
| `python/ricemath_chem_props/_errors.py` | `tests/sverif.rs` (`include_str!`) |

The `include` list leaves out two tests, `!/tests/lint_standard.rs` and `!/tests/fn_docs.rs`.
These tests check the repository and not the crate: they read `tools/gate.sh` and run
`tools/lint/`. `tests/lint_standard.rs` also needs the workspace lint tables and
`.cargo/config.toml`, but cargo removes the workspace lint tables when it packs `Cargo.toml`.
Inside a packed copy these two tests cannot pass. They still run in the gate. Because of this,
the package holds no file under `tools/`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-chem-props`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-chem-props-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: create the environment `crates-io` with required
   reviewers.
3. Release: set `version` in `Cargo.toml`, merge, then push the tag `v<version>`.
   `.github/workflows/release.yml` checks, then publishes only when crates.io does not have the
   version yet.

Proof, run once (2026-12-07). The last line of each command:

- `cargo package --allow-dirty --offline`:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.30s``
- `cargo test --offline` in a copy of `package/ricemath-chem-props-0.1.0/` in a new temporary
  folder outside the repository (all test results `ok`, 0 failed):
  `all doctests ran in 0.86s; merged doctests compilation took 0.74s`

The temporary folders are under the temporary folder of the worker session. The worker had no
permission to delete them.
