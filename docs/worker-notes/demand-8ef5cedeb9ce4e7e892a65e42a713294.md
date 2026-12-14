Plan: add c-release.yml, a docs section in docs/c-api.md, and capi/tests/c_release_workflow.rs.
The gate runs cargo test --workspace, so the new test runs in the gate.
Wrote all three files. Next: insert the docs section, run the test, commit.
