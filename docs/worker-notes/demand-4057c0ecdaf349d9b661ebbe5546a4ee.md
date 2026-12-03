Implement Python fixture replay in python/tests/test_replay.py only, plus this required work record.
Read the Rust emitter and JavaScript replay to preserve argument layouts and exact bits.
Expose decoding and single-call comparison helpers for the later thread tests.
Run focused Python checks, ruff, and the declared project gate; record line count and elapsed time.
Confirmed empty CodeGraph index; read emitter, dispatch layouts, package API, and gate directly.
