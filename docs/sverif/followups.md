KEY_TAIL: SVERIF-FIX-1-GROUPS-D45
TITLE: Apply D45 caller arithmetic to group sums
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 and the groups portion of F2. May change src/groups.rs, tests/groups.rs, tests/sverif.rs, spec/groups.yaml and the arithmetic documentation in src/float.rs and PLAN.md. Implement the owner D45 caller-type rule and turn on tests/sverif.rs::group_sum_uses_caller_arithmetic. Preserve correlation f64 computation. No other ignored tests to enable.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given f32 cancellation inputs [2^24,1,-2^24], when group_sum sums unit counts, then caller arithmetic returns zero in tests/sverif.rs::group_sum_uses_caller_arithmetic without ignore.
2. Given well-conditioned f32/f64 inputs, when tests/groups.rs runs, then index order, empty input and named errors satisfy the revised D45 contract.
KEY_TAIL: SVERIF-FIX-2-PUBLIC-DOCS
TITLE: Complete public item contracts and examples
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the documentation portion of F2. May change src/ public rustdoc, PLAN.md density reference-temperature wording, tests/doc_examples.rs and tests/sverif.rs. Add item units, source-read status, applicable f32 rule, predictive-accuracy limits and examples for Float and public constants. Reconcile density t_ref equality with its explicit spec and existing tests. No ignored numerical tests to enable.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public item, when Rust doctests and tests/doc_examples.rs run, then its compiling example and documented units/range/source status are verified.
2. Given t_ref=tc, when tests/density.rs::input_check_order_and_reference_endpoint runs, then acceptance agrees with PLAN.md and spec/density.yaml.
KEY_TAIL: SVERIF-FIX-3-VALIDATION-GAPS
TITLE: Close fresh oracle and special-value verification gaps
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 within tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv and docs/sverif/report.md. Obtain permitted local oracle prerequisites and original sources through an authorized environment; preserve all provenance restrictions. Complete fresh-point and argument edge matrices, record unsupported route X explicitly and audit ctypes exception-construction gaps. No ignored C/D/F tests to enable. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given local oracle packages, when generation and tests/sverif.rs::generated_status_and_fresh_replay run, then every scoped function has 3–6 distinct fresh points and both types meet existing route bounds.
2. Given every float argument, when a new tests/sverif.rs::argument_edges test runs, then signed zeros, subnormals, extremes and both infinities return independently specified values or named errors.
3. Given permitted original sources, when a new tests/sverif.rs::source_audit_status test checks the report, then every recalled constant has an actual-read locator or an explicit unresolved record.
KEY_TAIL: SVERIF-FIX-4-MATLAB-TEMP
TITLE: Allow isolated MATLAB package tests with local temporary folders
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D7.5 gate blocker recorded with F3. May change matlab/tests/test_pkg.m and matlab/pkg/build_pkg.m only. Retain rejection of output into source paths and through checkout aliases while supporting the required run-local test workspace. No ignored SVERIF tests to enable.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given checkout-local TMPDIR, when matlab/tests/test_pkg.m installs its isolated package, then package build/load succeeds without modifying source files.
2. Given source-directory or symlink-alias output, when matlab/tests/test_pkg.m probes build_pkg, then output is rejected before directories are created.
