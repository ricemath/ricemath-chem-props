Plan: fix NaN->0 in src/uncertain.rs variance sums via one private helper; add focused tests; run only focused tests (no gate).
- edited src/uncertain.rs: quad_sd helper + tests; next: run focused cargo test
- changelog written; tests pass (quad_sd x4, lin_sd, uncertain, plain_api). go/ada: no matching sum found by git grep; not changed. Finishing.
