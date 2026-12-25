# worker notes
- Plan: remove task names, 'plan row', private file names from 4 named lines (docs/python.md, src/compound.rs, src/inverse.rs, src/mixture.rs).
- Add tools/check_user_text.py with self-test; add step to tools/gate.sh.
- Gate review findings: lint ruff-baseline mismatch, maven_workflow test failure; fix those too if cheap.
- fixing PLAN.md name in src/compound.rs:3; other 3 named lines already fixed on head
- compound.rs fixed; ruff + lint_check pass; running maven_workflow test
- ran lint_standard, fn_docs tests
- last: committing; ~5 min left
