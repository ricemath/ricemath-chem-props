SVERIF release 0.1 audit, 2026-12-06, base b96b9fd5599dc7db86905fefdd6e2dbc9afefe5d.
Grade C: F1 is a reproducible D45 arithmetic conflict; no main-range correlation failure was demonstrated. Skipped checks are not correctness claims.
| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | `src/lib.rs` reexports; `spec/vapor.yaml`; `tests/vapor.rs` compiles both types in the gate. |
| D1.2 | yes | `src/lib.rs` reexports; `spec/groups.yaml`; `tests/groups.rs` compiles both types in the gate. |
| D1.3 | yes | `src/lib.rs` reexports; `spec/vapor_cs.yaml`; `tests/vapor_cs.rs` compiles both types in the gate. |
| D1.4 | yes | `src/lib.rs` reexports; `spec/dippr.yaml`; `tests/dippr.rs` compiles both types in the gate. |
| D1.5 | yes | `src/lib.rs` reexports; `spec/nasa.yaml`; `tests/nasa.rs` compiles both types in the gate. |
| D1.6 | yes | `src/lib.rs` reexports; `spec/density.yaml`; `tests/density.rs` compiles both types in the gate. |
| D1.7 | yes | `src/lib.rs` reexports; `spec/transport.yaml`; `tests/transport.rs` compiles both types in the gate. |
| D1.8 | yes | `src/lib.rs` reexports; `spec/vaporization.yaml`; `tests/vaporization.rs` compiles both types in the gate. |
| D1.9 | yes | `src/lib.rs` reexports; `spec/joback.yaml`; `tests/joback.rs` compiles both types in the gate. |
| D1.10 | yes | `src/lib.rs` reexports; `spec/lydersen.yaml`; `tests/lydersen.rs` compiles both types in the gate. |
| D1.11 | yes | `src/lib.rs` reexports; `spec/constantinou_gani.yaml`; `tests/constantinou_gani.rs` compiles both types in the gate. |
| D1.12 | yes | `src/lib.rs` reexports; `spec/loader.yaml`; `tests/loader.rs` compiles both types in the gate. |
| D1.13 | yes | `src/float.rs` private seal; `src/compound.rs`, `src/error.rs`; Rust doctests and unit tests. |
| D1.14 | yes | `rg -n 'todo!|unimplemented!|panic!' src/`: no matches (exit 1); check_specs: 59 implemented. |
| D1.15 | SKIPPED | F3: upstream inventory unavailable; property-library code forbidden by AGENTS.md and PROVENANCE.md. |
| D1.16 | yes | PLAN.md scope/exclusions compared with src/lib.rs exports; no excluded numerical API exported. |
| D1.17 | yes | Cargo.toml: libm only; src/lib.rs forbids unsafe; no_std host and embedded-target gate steps. |
| D2.1 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/vapor.rs` replays O/S fixtures; not new-point evidence. |
| D2.2 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/groups.rs` replays O/S fixtures; not new-point evidence. |
| D2.3 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/vapor_cs.rs` replays O/S fixtures; not new-point evidence. |
| D2.4 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/dippr.rs` replays O/S fixtures; not new-point evidence. |
| D2.5 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/nasa.rs` replays O/S fixtures; not new-point evidence. |
| D2.6 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/density.rs` replays O/S fixtures; not new-point evidence. |
| D2.7 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/transport.rs` replays O/S fixtures; not new-point evidence. |
| D2.8 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/vaporization.rs` replays O/S fixtures; not new-point evidence. |
| D2.9 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/joback.rs` replays O/S fixtures; not new-point evidence. |
| D2.10 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/lydersen.rs` replays O/S fixtures; not new-point evidence. |
| D2.11 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/constantinou_gani.rs` replays O/S fixtures; not new-point evidence. |
| D2.12 | SKIPPED | F3: fresh route O unavailable (mpmath missing). Existing `tests/loader.rs` replays O/S fixtures; not new-point evidence. |
| D2.13 | SKIPPED | F3: no original source text available/read; every spec citation remains read:none with locator:missing. |
| D2.14 | SKIPPED | F3: route X forbidden/unavailable under current provenance; no download attempted (network forbidden). |
| D3.1 | SKIPPED | F3: fixtures test NaN/+infinity, but gen_fixtures.bad_args tests only first/last array entries; exhaustive independent -infinity coverage is absent. |
| D3.2 | SKIPPED | F3: no complete per-argument signed-zero, subnormal and largest-finite matrix; existing fixtures are not exhaustive. |
| D3.3 | yes | tests/sverif.rs::special_values_and_error_details; error reasons, subnormal rejection and exact f64 underflow-to-zero checked. |
| D3.4 | yes | Each module has rounded-f64 tests; src/float.rs boundary tests; f32 overflow checked in sverif. |
| D3.5 | SKIPPED | F3: existing vapor fixtures cover near-zero t+c; all adjacent inverse singular values not independently checked. |
| D3.6 | yes | tests/vapor.rs critical-point tests; tests/vapor_cs.rs replay includes equality rejection/acceptance rules. |
| D3.7 | yes | tests/sverif.rs::costald_adjacent_boundaries; tests/density.rs reference equality accepted. F2 records G4/spec disagreement. |
| D3.8 | yes | tests/dippr.rs replays domain and NoValue rows; src/dippr.rs handles overflowing hyperbolic ratios by their zero limit. |
| D3.9 | yes | tests/nasa.rs::input_check_order and replay_all_polynomials; caller selects coefficients, no band-selection API. |
| D3.10 | yes | tests/transport.rs input_check_order and replay error rows; positive fields and signed omega checks. |
| D3.11 | yes | tests/vaporization.rs replay_* and watson_end_points/pitzer_end_point_and_order. |
| D3.12 | yes | tests/groups.rs::input_checks, permutation_scale_and_empty and fixture replay. |
| D3.13 | yes | tests/joback.rs::checks_follow_signature_order; tests/lydersen.rs::input_order; signed energy fixture rows. |
| D3.14 | yes | tests/constantinou_gani.rs::logarithmic_boundary_and_proportions and replay_*. |
| D3.15 | yes | tests/loader.rs::ordered_errors_and_temperature_bounds; replay_parse_record and replay_record_eval. |
| D3.16 | yes | src/compound.rs unit tests cover name/key/CID checks; no CAS lookup API in src/lib.rs. |
| D4.1 | yes | `tests/vapor.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.2 | yes | `tests/groups.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.3 | yes | `tests/vapor_cs.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.4 | yes | `tests/dippr.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.5 | yes | `tests/nasa.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.6 | yes | `tests/density.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.7 | yes | `tests/transport.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.8 | yes | `tests/vaporization.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.9 | yes | `tests/joback.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.10 | yes | `tests/lydersen.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.11 | yes | `tests/constantinou_gani.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D4.12 | yes | `tests/loader.rs` route P tests, executed by the gate; properties are restricted to their test coefficient domain. |
| D5.1 | yes | capi/include/ricemath_chemprops.h, capi/tests/replay.rs function table and C export-symbol gate comparison. |
| D5.2 | yes | capi/tests/mutants_1_error_kind.rs: exact kinds, low byte and every kind name; replay checks encoded positions. |
| D5.3 | yes | capi/src/lib.rs boundary unit tests and capi/tests/replay.rs: caller detail, unchanged outputs and concurrent snapshots. |
| D5.4 | yes | wasm/js/chem-props.d.ts Functions; wasm/tests/check-types.mjs and replay.mjs in gate. |
| D5.5 | yes | wasm/tests/replay.mjs error/load checks, native replay and JS loader contracts. |
| D5.6 | yes | go/*_test.go replay every numerical module in both types; loader replay is in go/vapor_test.go. |
| D5.7 | yes | go/compound_test.go, chemprops_test.go and loader_test.go check shared types and errors. |
| D5.8 | yes | python/tests/test_replay.py FUNCTIONS includes all 59 names plus key syntax; test_part1.py/test_part2.py API checks. |
| D5.9 | yes | python/tests/test_part1.py/test_part2.py error-category tests and library-loading tests. |
| D5.10 | yes | Gate C/wasm/Go/Python replay steps; C compares core bits (binding evidence), core O/S fixtures provide equation evidence. |
| D5.11 | SKIPPED | F3: perl/, matlab/, excel/, excel-xll/ present; their additional API inventories were not audited. No absent-chain finding. |
| D6.1 | no | F2: src/groups.rs group_sum docs omit citation status and explicit caller-type D45 rule; is_inchikey lacks explicit units-inapplicable text. |
| D6.2 | no | F1/F2: src/groups.rs explicitly says f64 index-order accumulation; conflicts with owner D45 caller-type arithmetic. |
| D6.3 | SKIPPED | F3: check_fn_docs passes function sections/examples; public types/constants do not all have individual examples verified. |
| D6.4 | SKIPPED | F3: caller units and invented-input comments present; no exhaustive per-item predictive-accuracy wording check completed. |
| D6.5 | yes | PROVENANCE.md, PLAN.md validation routes and spec citations retain unread status and no-data scope. |
| D7.1 | yes | python3 -I tools/check_fixtures.py: 6 files match MANIFEST; oracle imports no crate code. |
| D7.2 | SKIPPED | F3: generator implements O=60/S=120 agreement threshold; no fresh O/S execution without mpmath. |
| D7.3 | SKIPPED | F3: existing replay helper uses k*epsilon*scale without floor; complete fresh-point/property-bound audit unavailable. |
| D7.4 | yes | F1 ignored test explicitly run separately and failed; generated table contains zero oracle rows, counted as SKIPPED. |
| D7.5 | SKIPPED | Gate rerun pending; final result must be recorded before completion. |
| D7.6 | yes | dod.md has 81 unique statement IDs, source/check columns and dated base header. |

F1 (C), D6.2: group_sum caller-type rule conflicts with G2 implementation. Inputs counts=[1,1,1], values=[2^24,1,-2^24], f32. Expected 0 from explicitly typed f32 index-order arithmetic; actual 1 (bits 1065353216). No external numeric reference or property data is used. Ignored test: group_sum_uses_caller_arithmetic.
Command: cargo test --offline --locked -j 2 --test sverif -- --ignored. Output: running 1 test; group_sum_uses_caller_arithmetic FAILED; assertion left 1065353216 right 0; 0 passed, 1 failed, finished in 0.00s; exit 101. This is the sole ignored test, not a passing check.
F2 (B), D6.1/D6.2 and D3.7 clarification: per-item docs do not fully specify citation status/D45; PLAN G4 says reference t<tc, density spec/docs/code accept t_ref=tc. tests/density.rs::input_check_order_and_reference_endpoint proves acceptance. Preserve this behavior until the owner reconciles the contract; do not call it a numerical defect solely from the conflicting prose.
F3 (B), all SKIPPED rows above: missing mpmath prevents fresh O/S checks; system NumPy 2.3.5 is present. Created target/sverif-venv, checked local package/cache locations, found no mpmath. No network/download permitted. The generated TSV explicitly says mpmath unavailable and has zero values; freshness is vacuous and is not credited as D2 evidence. Exhaustive edge matrices, original-source constants, upstream inventory/route X and additional binding inventories remain unresolved. cargo public-api is absent (fallback: src/lib.rs reexports and check_specs). Coverage is supplementary, never correctness evidence.
Binding coverage: present C/wasm/Go/Python replay tables name all scoped functions and both core error variants; no missing function found in those tables. Fixed C kind tests cover kinds 0–5 and unknown names. Additional present bindings remain SKIPPED rather than presumed covered. Native-vs-binding replay alone cannot verify the recalled equations.
Tools: python3 -I tools/lint/check_fn_docs.py => function rustdoc sections: ok; check_specs => 12 specs, 59 functions, 59 implemented, all consistent; check_fixtures => 6 files match. cargo-public-api absent; mpmath absent; upstream/original source unavailable; llvm-cov installed, execution pending.
SVERIF: C 2026-12-06 b96b9fd5599dc7db86905fefdd6e2dbc9afefe5d
