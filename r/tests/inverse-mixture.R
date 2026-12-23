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

# Given the R page examples, when evaluated through the public wrappers, then
# each displayed result matches the actual value rounded to six places.
page <- readLines(file.path(root, "docs/r.md"))
examples <- which(page == "```r")
stopifnot(length(examples) == 14L)
for (line in examples) {
  call <- page[line + 1L]
  result_line <- grep("^Result \\(six decimal places\\):", page[(line + 3L):length(page)])[1L]
  expected <- sub(".*: `([^`]+)`.*", "\\1", page[line + 2L + result_line])
  actual <- sprintf("%.6f", eval(parse(text = call), envir = chemprops_test_env))
  stopifnot(identical(actual, expected))
}
cat("R: 14 documented examples pass\n")
