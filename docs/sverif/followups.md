KEY_TAIL: SVERIF-FIX-1-GROUPS-D45-DOCS
TITLE: Apply D45 caller arithmetic and reconcile its documentation
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1/F2 in src/groups.rs, tests/groups.rs, tests/sverif.rs, spec/groups.yaml and associated shared docs in src/float.rs and PLAN.md with owner authorization for the G2/G4 contract edits. Turn on group_sum_uses_caller_arithmetic. Retain density endpoint behavior until the owner resolves the contradictory prose. Do not change the Petri net or add dependencies/data.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given f32 cancellation inputs, when group_sum runs, then caller arithmetic returns zero and tests/sverif.rs::group_sum_uses_caller_arithmetic passes without ignore.
2. Given G2/G4 and D45, when the owner-approved docs are read, then arithmetic and reference-temperature rules agree with tests/groups.rs and tests/density.rs.
KEY_TAIL: SVERIF-FIX-2-VALIDATION-GAPS
TITLE: Close the skipped verification routes and edge matrices
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 in tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, matlab/tests/test_pkg.m and docs/sverif/report.md. Reconcile the MATLAB package test external-output rule with the required checkout-local TMPDIR without weakening path checks. Limits: tests only. No ignored C/D/F test belongs to this row. Generate fresh points for all functions after supplying local mpmath; cover range ends and regimes in both types, verify no rounded duplicate, and complete edge, binding-inventory and published-source checks only from permitted provenance. Keep unavailable sources explicitly SKIPPED; do not install or read forbidden property-library code. Retain every passing test.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given local oracle packages, when the generator and tests/sverif.rs::generated_status_and_fresh_replay run, then every scoped function has 3–6 distinct fresh input points and both types meet existing route bounds.
2. Given each float argument, when signed zeros, subnormals, extremes and both infinities run through tests/sverif.rs, then the documented value or named error is checked independently.
3. Given each present binding and available original source, when its inventory/constants are audited, then docs/sverif/report.md records exact evidence and retains justified SKIPPED entries; given checkout-local TMPDIR, when the gate runs, then MATLAB packaging passes without weakening external-output checks.
