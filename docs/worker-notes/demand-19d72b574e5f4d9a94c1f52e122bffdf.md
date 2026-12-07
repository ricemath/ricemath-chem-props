# demand-19d72b57 worker notes
Fix post-check: pyright str|None in python/pyo3/tests/test_pyo3_errors.py lines 75,117; cut diff from 471 to <=400 lines.
Plan: guard None values, trim test file and lib.rs repetition, keep all DoD tests.
- Rewrote lib.rs (merged status/detail, export loop over module dict, dropped core_statuses) and tests (None guards); diff 355 lines. Next: build + pytest.
