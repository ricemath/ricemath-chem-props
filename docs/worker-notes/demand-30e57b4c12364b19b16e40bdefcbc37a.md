# Worker notes: CHEMPROPS-PERL-REPLAY-SKIPS-WITHOUT-RESULTS

- Plan: make perl/t/10-replay.t skip (with a reason) when RICEMATH_CHEM_PROPS_RESULTS is unset, instead of dying in read_results.
- Gate (tools/gate.sh line 565) already sets RICEMATH_CHEM_PROPS_RESULTS for `prove -r perl/t`, so the replay still runs there; no gate change expected.
- Read perl/t/10-replay.t and tools/gate.sh; the skip condition also checks for a repo Cargo.toml, which is the cause of the in-repo die.
- Edited perl/t/10-replay.t: skip_all whenever RICEMATH_CHEM_PROPS_RESULTS is unset, with a reason. Ran prove with it unset: reported as skipped (NOTESTS).
- Not run: the set-variable path (needs the native results file from cargo run; env-prefixed commands needed approval here). Gate line 565 still sets it.
- Last line: change is committed; gate not run here.
