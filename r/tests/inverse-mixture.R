# Run from the repository root after building target/r/ricemathchemprops.so.
library(testthat)
root <- normalizePath(".")
Sys.setenv(RICEMATH_CHEMPROPS_ROOT = root)
dll <- dyn.load(file.path(root, "target/r/ricemathchemprops.so"))
chemprops_test_env <- new.env(parent = globalenv())
for (name in names(getDLLRegisteredRoutines(dll)$.Call)) {
  assign(paste0("C_", name), getNativeSymbolInfo(name, dll), envir = chemprops_test_env)
}
sys.source("r/R/helpers.R", envir = chemprops_test_env)
sys.source("r/R/functions.R", envir = chemprops_test_env)
test_file("r/tests/testthat/test-inverse-mixture.R", stop_on_failure = TRUE)
