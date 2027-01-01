Review the repository rules and the reported generator lint finding.
Replace the membership list with a tuple without changing generated behavior.
Run focused lint and generation checks; whole-gate execution is excluded by this attempt.
Replaced the temporary membership list with a tuple; refurb, Ruff and generator freshness checks pass. All five number-form Node tests pass.
Final: generator output unchanged; Refurb, Ruff, cargo fmt, workspace Clippy and lint checks pass. Five number-form tests pass; direct Node replay confirms 2228 identical fixture rows after mw-test rejected script arguments. Whole gate deferred to merge tests as instructed.
