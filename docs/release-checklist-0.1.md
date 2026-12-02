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

Pending the local package-list inspection.
