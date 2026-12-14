Plan: build the new README from docs/pages/functions.md and the src signatures with a scratch script outside the repo.
Examples are run with rustc and the printed output goes into the README. Tests extract and run the blocks.
Then update tests/readme_for_users.rs and tests/doc_examples.rs, PROVENANCE.md, and run tools/gate.sh.
- 2026-12-14T09:14:57Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-ab05ce89bccf4a1fafbf2a80aad74b10.md.
- tests pass; running gate
