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
examples <- grep("^\\| `", page, value = TRUE)
stopifnot(length(examples) == 14L)
for (row in examples) {
  cells <- strsplit(row, " | ", fixed = TRUE)[[1]]
  call <- sub("^`(.*)`$", "\\1", cells[4L])
  expected <- sub("^`(.*)` \\|$", "\\1", cells[5L])
  actual <- sprintf("%.6f", eval(parse(text = call), envir = chemprops_test_env))
  stopifnot(identical(actual, expected))
}
cat("R: 14 documented examples pass\n")
