# Given generated reference rows, when the named R binding is called, then its value agrees.
test_that("inverse and mixture bindings replay reference rows and reject invalid inputs", {
  root <- normalizePath("../../..")
  parse_numbers <- function(s) scan(text = s, quiet = TRUE)
  seen <- character()
  for (file in c("inverse", "mixture")) {
    rows <- read.delim(file.path(root, "tests", "data", paste0(file, ".tsv")),
                       header = FALSE, comment.char = "#", colClasses = "character")
    for (i in seq_len(nrow(rows))) {
      row <- as.character(rows[i, ])
      name <- row[1]
      f <- getExportedValue("ricemathchemprops", name)
      a <- parse_numbers(row[2])
      if (file == "inverse") {
        n <- if (grepl("^wagner|^dippr_10[25]_", name)) 4L else 5L
        args <- c(list(a[seq_len(n)]), as.list(a[-seq_len(n)]), as.list(as.numeric(row[4:6])))
        expected <- as.numeric(row[3])
        tolerance <- 1e-8 * expected
        bad <- args
        bad[[length(bad)]] <- bad[[length(bad) - 1L]]
      } else {
        b <- parse_numbers(row[3])
        args <- if (startsWith(name, "kay_")) list(a, b) else as.list(c(a, b))
        if (row[4] != "-") args <- c(args, as.list(as.numeric(row[4])))
        expected <- as.numeric(row[5])
        tolerance <- 4 * .Machine$double.eps * max(abs(expected), 1e-300)
        bad <- args
        bad[[1]] <- if (startsWith(name, "kay_")) numeric() else -1
      }
      expect_lte(abs(do.call(f, args) - expected), tolerance, info = name)
      expect_error(do.call(f, bad), class = "chemprops_error", info = name)
      seen <- union(seen, name)
    }
  }
  expect_length(seen, 14L)
})
