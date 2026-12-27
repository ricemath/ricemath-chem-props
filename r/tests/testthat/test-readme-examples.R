# Given the R page r/README.md, when its examples run in order in one new environment, then each
# example runs without an error. An example is an r block that is followed by an Output block;
# install commands (sh blocks) and call-form blocks without an output are left out.
# Given no R page, when the test runs, then the test fails.

read_page_examples <- function(lines) {
  examples <- character(0)
  i <- 1L
  n <- length(lines)
  while (i <= n) {
    if (identical(lines[i], "```r")) {
      start <- i + 1L
      end <- start
      while (end <= n && !identical(lines[end], "```")) end <- end + 1L
      code <- paste(lines[start:(end - 1L)], collapse = "\n")
      j <- end + 1L
      while (j <= n && !nzchar(lines[j])) j <- j + 1L
      has_output <- FALSE
      if (j <= n && identical(lines[j], "Output:")) {
        k <- j + 1L
        while (k <= n && !nzchar(lines[k])) k <- k + 1L
        has_output <- k <= n && identical(lines[k], "```")
      }
      if (has_output) examples <- c(examples, code)
      i <- end + 1L
    } else {
      i <- i + 1L
    }
  }
  examples
}

test_that("the examples of r/README.md run in order in one new environment", {
  page <- testthat::test_path("..", "..", "README.md")
  if (!file.exists(page)) fail("r/README.md is missing")
  examples <- read_page_examples(readLines(page, warn = FALSE))
  expect_gte(length(examples), 1L)
  env <- new.env(parent = globalenv())
  for (k in seq_along(examples)) {
    err <- tryCatch({
      utils::capture.output(eval(parse(text = examples[[k]]), envir = env))
      NULL
    }, error = function(e) conditionMessage(e))
    if (!is.null(err)) fail(sprintf("example %d of r/README.md stopped: %s", k, err))
  }
  expect_true(TRUE)
})
