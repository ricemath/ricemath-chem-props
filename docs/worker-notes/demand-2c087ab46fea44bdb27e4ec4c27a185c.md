# demand-2c087ab4 worker notes
Plan: add --config patch.crates-io.ricemath-core.path to cargo package/test in release-ci.yml (native, Alpine, emulated).
Copy vendor/generated/num-core into unpacked folder; comment line; gate test checks all 3 jobs.
Also gate.sh package step, docs/ci-template.md if present, CHANGELOG.
Why: crate ricemath-core 0.1.3 not on crates.io yet; cargo package ignores [patch].
- workflow + template edited; test run next
- tests green (4 passed), fmt/clippy clean; gate.sh already has the --config; committing
