Implement the remaining MATLAB slice wrappers using the existing C header and generator.
Write shape and Rust-bit parity tests before implementation, then verify their initial failure.
Preserve the gateway conventions and regenerate tracked wrappers; run focused checks and the project gate.
Only the named task files and this required worker note will change.
Base already has 20 named wrappers; group_sum alone needs a dynamic slice binding.
Shell execution is currently blocked before commands start: sandbox mount creation reports no space left on device. Tests and implementation have not run.
Wrote tests first; initial build hit full temporary storage. Redirected compiler temporary files into target/matlab/tmp and disabled the locked compiler cache for validation. Implemented dynamic vectors with per-parameter pointers, preserved fixed arrays and broadcasting, and regenerated wrappers.
Focused tests exposed the Rust replay length prefix for group_sum; corrected the replay decoder. Existing test_part1 also reports a syntax error in its native_rows helper; investigating without changing that protected file.
All five new Octave test blocks pass in 6.05 seconds, including exact f64/f32 Rust parity for all 21 wrappers. MATLAB style, lint, and metric checks pass. Running the full gate; the unchanged part1 helper has a parse failure at its cell-contained split_args call.
Confirmed test_part1.m is byte-identical to the dependency base. The new suite fails against the base gateway as required. A temporary diagnostic copy isolates the existing Octave ambiguity: remove the space in {split_args (...)} to make the helper parse; the protected source remains unchanged.
The diagnostic one-character fix makes all seven existing part1 tests pass. The actual protected test remains untouched. Generator --check and empty --list-skipped pass; full gate has passed initial repository lint stages and is running Rust checks.
C lint required extracting vector validation to meet the complexity limit; gcc and clang-tidy now pass. Cppcheck fails on installed Octave headers for both base and changed gateways. Final focused suite passes 5/5 in 8.9 seconds; Rust workspace tests pass in the running gate. Temporary storage exhaustion recurs intermittently.
C lint found shape_of complexity above the threshold; extracted vector validation to a helper. Cppcheck also cannot parse an installed Octave header (__has_builtin); checking the unchanged base gateway to separate that external failure from this change.
