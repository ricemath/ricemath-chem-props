KEY_TAIL: SVERIF-FIX-R4-1-CTYPES-STATUS-CLASSES
TITLE: Test the ctypes status to exception classes
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D5.9). No ignored test turns on. Files it may change: python/tests/test_part2.py, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. The Rust tests cannot load the capi library, but the Python package tests can call `check` of python/ricemath_chem_props/_errors.py with a status of kind 3, 4 and an unknown kind (for example 99) and a detail, and so check each exception class, its status, kind, kind_name and position without a native panic.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a status of kind 3, when `check` runs, then it raises NullPointerError with that status and kind 3.
2. Given a status of kind 4, when `check` runs, then it raises PanicError with that status and kind 4.
3. Given a status of a kind with no class (for example 99), when `check` runs, then it raises UnknownError with that status.
4. Given a status with a position byte, when `check` raises, then the position attribute is the encoded position minus one.
5. Given the new tests pass, when docs/sverif/report.md is read, then D5.9 is yes with the test names as evidence.
KEY_TAIL: SVERIF-FIX-R4-2-SOURCE-AUDIT-RECORD
TITLE: Record the source audit limits of D1.15 D2.13 D2.14
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D1.15, D2.13, D2.14) as far as the provenance rules allow. No ignored test turns on. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Add a test that reads each spec/*.yaml citation and checks that it has a read status and a locator field, and that no citation with read:none has a locator other than missing. Record in the report, for each of D1.15, D2.13 and D2.14, which check is possible under PROVENANCE.md and AGENTS.md and which needs an owner decision (source text or upstream access).
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec/*.yaml file, when the new test reads its citations, then each citation has a read field and a locator field.
2. Given a citation with read:none, when the test checks it, then its locator is missing.
3. Given docs/sverif/report.md, when the rows D1.15, D2.13 and D2.14 are read, then each names the check that was done and the owner decision that it still needs.
