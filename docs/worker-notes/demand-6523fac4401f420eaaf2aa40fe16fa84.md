I will resolve the retained XLL replay lint failure in the existing version implementation.
I will preserve the COBOL and XLL version behavior and the task scope.
I will run focused lint, replay, coverage and page checks; the factory runs the full gate.
Confirmed that version text is checked by the dedicated XLL harness; reproducing the unused writable replay-output warning before fixing its adapter.
Reproduced clang-tidy failure and changed the version adapter to initialize the existing text placeholder; focused XLL lint is running.
The language checker and page checker pass. Cppcheck also found a version local shadowing the text helper; renamed it without changing behavior. mw-test cannot route C tests (it passes pytest options to cargo), so using the declared focused native commands.
Cppcheck now passes, as do all gate generator checks and the page self-test. Windows C library build passes; building and running the XLL replay next.
All five XLL translation units pass clang-tidy; rerunning the source check after the local rename. The base diff removes only the requested version gap and adds no new gaps.
The native COBOL version contract passes (check ok), and C-export coverage passes. XLL compiles with all strict flags; Wine needs a shorter temporary runtime path because of its socket length limit.
COBOL fixture replay passes all 2228 rows; clang-tidy and cppcheck both pass. Re-running the XLL harness with a short task-specific temporary runtime directory.
The first Wine prefix initialization stalled; retrying with both a short temporary prefix and runtime directory, with a bounded timeout. No source or generator changes remain pending.
