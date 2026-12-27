Plan: (1) r/src/Makevars: link static lib lib..._capi.a with -ldl -lpthread -lm instead of shared lib + -rpath.
(2) Add one testthat test in r/tests/testthat/ that extracts runnable examples from r/README.md and runs them in order in a new env; fails if README missing.
Reason: installed package must load after C build folder is removed.
