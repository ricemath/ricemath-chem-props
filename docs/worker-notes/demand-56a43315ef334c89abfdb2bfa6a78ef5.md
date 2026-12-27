Plan: (1) r/src/Makevars: link static lib lib..._capi.a with -ldl -lpthread -lm instead of shared lib + -rpath.
(2) Add one testthat test in r/tests/testthat/ that extracts runnable examples from r/README.md and runs them in order in a new env; fails if README missing.
Reason: installed package must load after C build folder is removed.
Done: Makevars static link by file path (-l name picked the .so). Installed with R CMD INSTALL --preclean; ldd shows no ricemath dependency.
Done: test-readme-examples.R; passes (2 expectations). Examples = r blocks followed by Output block.
Not run: whole gate and the other testthat files (need the fixture results file); not run here.
Last line: committing now; about 5 minutes left at this point is not reached.
