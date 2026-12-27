I will revise the seven language pages so installation and use come before technical notes.
I will preserve code blocks, commands, values, function names, and footer text.
I will update wording expectations where necessary and run the focused page and documentation checks.
The full gate is reserved for the factory, as required by the session budget.
Baseline page checker passes, but a focused Node layout assertion fails on text after the C footer; I will move trailing exclusions before technical notes and reorganize the XLL and Java sections.
All seven pages are revised. The page checker and its self-test pass. I am checking preservation against the pinned base and running existing documentation tests; no wording expectation has needed a change.
Existing page/link tests pass. The full base comparison now uses the system Git binary because the display shim shortens large blobs. The literal banned phrase also matches “the gateway”; I changed those three MATLAB phrases without changing their meaning.
The Node assertions pass for all seven pages: prohibited public wording, section/footer placement, and unchanged code blocks, table rows, function identifiers, release notes and existing footers. Excel docs (4 tests), JavaScript README (4 tests), and focused Rust docs checks pass.
Final review shows only the seven authorized pages and this required work note changed. The page checker still reports no faults; the remaining focused C and Go example runs are in progress.
Go README examples pass. No test expectations or generators required changes; the XLL code blocks and harness output remain byte-for-byte intact. The factory will run the full gate as directed by the session rules.
Complete: all focused checks passed, including all three C page-example tests and the final MATLAB page-order test. The full gate was not run, per the session instruction; no implementation, command, example output, fixture or test was changed.
