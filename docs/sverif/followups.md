KEY_TAIL: SVERIF-FIX-R3-1-EDGE-MATRICES
TITLE: Add per-argument edge matrix tests
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D3.1, D3.2, D3.5). No ignored test turns on. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Add tests that give every argument of every function -infinity, signed zero, a subnormal and the largest finite value, and probe the inverse singular values next to t+c=0.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each argument of each function, when it is -infinity, then the call returns the documented error.
2. Given each argument, when it is signed zero, subnormal or the largest finite value, then the result or error matches the documented rule.
3. Given the inverse vapor forms, when the input is next to a singular value, then the result is an error or a finite checked value.
KEY_TAIL: SVERIF-FIX-R3-2-CTYPES-ERRORS
TITLE: Check native error statuses in ctypes
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D5.9). No ignored test turns on. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Find a test-only way to make the native library return NullPointer, Panic and Unknown, or record why none exists.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a native status NullPointer, Panic or Unknown, when the Python wrapper maps it, then the exception class is the documented one.
2. Given no test-only way exists, when the report is read, then D5.9 states the reason.
