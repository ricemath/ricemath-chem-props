KEY_TAIL: SVERIF-FIX-R2-1-PUBLIC-DOCS
TITLE: Add INCHIKEY_LEN example and accuracy notes
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 (D6.3, D6.4). No ignored test turns on. Files it may change: src/compound.rs, src/lib.rs, rustdoc of the correlation modules under src/, tests/doc_examples.rs. Add a compiling example for INCHIKEY_LEN and, for each public correlation, one line that separates numerical equation accuracy from physical predictive accuracy.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public item INCHIKEY_LEN, when the doctests run, then a compiling example checks its value 27.
2. Given each public correlation, when its rustdoc is read, then it states numerical accuracy and predictive-accuracy limits apart.
KEY_TAIL: SVERIF-FIX-R2-2-FRESH-ORACLE
TITLE: Generate fresh oracle points with mpmath
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D1.15, D2.1 to D2.12, D3.1, D3.2, D3.5, D4.6, D7.2, D7.3). No ignored test turns on. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Run the generator where mpmath imports, then replay the points in both types.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given mpmath imports, when the generator runs, then every key has 3 to 6 distinct fresh points.
2. Given the generated table, when tests/sverif.rs::generated_status_and_fresh_replay runs, then f32 and f64 results meet the fixture bounds.
KEY_TAIL: SVERIF-FIX-R2-3-BINDING-ERRORS
TITLE: Record the ctypes native error gap
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D5.9, D7.5). No ignored test turns on. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Check that the gate passes with the run-local temporary folders, and record the result for D7.5 and the ctypes gap for D5.9.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given run-local TMPDIR and XDG_CACHE_HOME, when the gate runs, then the last line is GATE GREEN.
2. Given the report, when read, then D5.9 states what the public-call replay forces and what it does not.
