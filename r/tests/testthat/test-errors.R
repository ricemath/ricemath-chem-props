# Given input the C library rejects, when a function is called, then R signals a chemprops_error
# with the status and field, and the session goes on.

test_that("a rejected input gives a catchable error with status, kind and field", {
  e <- tryCatch(antoine_pressure(1, 2, 3, NaN), chemprops_error = function(e) e)
  expect_s3_class(e, "chemprops_error")
  expect_gt(e$status, 0L)
  expect_identical(e$status %% 256L, 1L)
  expect_identical(e$field, "t")
  expect_match(conditionMessage(e), "invalid_input")
})

test_that("a wrong length or type is an error of the same class", {
  expect_error(dippr_100(c(1, 2), 300), class = "chemprops_error")
  expect_error(cg_tc("a"), class = "chemprops_error")
  expect_error(cg_tc(c(1, 2)), class = "chemprops_error")
  expect_error(is_inchikey(1), class = "chemprops_error")
  expect_error(record_eval(list(), 300), class = "chemprops_error")
  expect_error(group_sum(c(1, 2), c(1)), class = "chemprops_error")
})

test_that("the session continues after an error", {
  try(cg_tc(NaN), silent = TRUE)
  expect_true(is.finite(cg_tc(0)))
  expect_true(nzchar(chemprops_version()))
})

test_that("the table lists every numeric function and is_inchikey works", {
  expect_length(chemprops_function_names(), 56L)
  expect_false(is_inchikey("not a key"))
  expect_true(is_inchikey("BSYNRYMUTXBXSQ-UHFFFAOYSA-N"))
})

test_that("a result agrees with the C library for one call", {
  expect_equal(group_sum(c(2, 1), c(10, 5)), 25)
})
