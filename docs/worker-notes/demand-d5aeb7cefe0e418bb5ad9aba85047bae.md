Will read the C interface, existing Rust tests, and gate requirements before editing.
Will add a C99 smoke test covering exported functions, layouts, and complete error details.
Will add the gate step, demonstrate a field-order failure, restore the source, and run the gate.
The launcher owns commits; these notes will record the check count and mutation result.
Read the exported interface, layout assertions, gate, and fixture rules; proceeding with paired type checks and hard-coded ABI offsets independent of the generated header.
Created the smoke source with all exports exercised through null-output checks and exact integer/zero results extracted from generated fixture rows; adding module failures and loader round trips next.
Completed smoke checks and added the cc-conditional gate step; the first focused release build and smoke run are in progress.
Focused smoke run passed 2233 checks. Strict GCC flagged double promotion in VALUE comparisons; changed the helper to explicit double comparisons and started the full gate.
The gate passed fixture integrity, specs, Rust formatting, Clippy, and lint-standard checks; C analysis and optional C linters are now running.
First gate reached clang-tidy: it rejected do/while assertion macro complexity and a whole-record memcmp. Replaced the macros with sequenced comma expressions and compare record members individually, with no suppressions.
Clang-tidy and cppcheck now pass. Member-by-member preservation checks bring the focused smoke count to 2253; performing the single requested layout mutation with guaranteed source/header restoration.
