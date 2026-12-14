Plan: build the new README from docs/pages/functions.md and the src signatures with a scratch script outside the repo.
Examples are run with rustc and the printed output goes into the README. Tests extract and run the blocks.
Then update tests/readme_for_users.rs and tests/doc_examples.rs, PROVENANCE.md, and run tools/gate.sh.
