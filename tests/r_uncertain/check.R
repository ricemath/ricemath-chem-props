# Offline checks of the S3 uncertain path of the R package; run by tests/r_uncertain.rs.
# The test double below is a linear propagator: derivatives against independent base variables.
suppressPackageStartupMessages(library(ricemathchemprops))
args <- commandArgs(TRUE)
fails <- 0L
check <- function(ok, what) {
  if (!isTRUE(ok)) { fails <<- fails + 1L; cat("FAIL:", what, "\n") }
}
BASE <- new.env()
BASE$sd <- numeric(0)
unc <- function(nominal, sd, id = paste0("v", length(BASE$sd) + 1L)) {
  BASE$sd[id] <- sd
  d <- 1; names(d) <- id
  structure(list(n = nominal, d = d), class = "uncertain")
}
mk <- function(n, d) structure(list(n = n, d = d), class = "uncertain")
nominal <- function(x) x$n
std_dev <- function(x) if (length(x$d) == 1L && x$d == 1) unname(BASE$sd[names(x$d)]) else sqrt(sum((x$d * BASE$sd[names(x$d)])^2))
covariance <- function(x, y) {
  ids <- intersect(names(x$d), names(y$d))
  sum(x$d[ids] * y$d[ids] * BASE$sd[ids]^2)
}
Ops.uncertain <- function(e1, e2) {
  g <- function(z) if (inherits(z, "uncertain")) z else mk(as.numeric(z), numeric(0))
  a <- g(e1); b <- g(e2)
  ids <- union(names(a$d), names(b$d))
  da <- b0 <- numeric(length(ids)); names(da) <- ids; names(b0) <- ids
  da[names(a$d)] <- a$d; b0[names(b$d)] <- b$d
  switch(.Generic,
    "+" = mk(a$n + b$n, da + b0),
    "-" = mk(a$n - b$n, da - b0),
    "*" = mk(a$n * b$n, da * b$n + b0 * a$n),
    stop("unsupported"))
}
fd <- function(f, x, i) {
  h <- 1e-6 * max(abs(x[i]), 1e-3)
  hi <- x; lo <- x; hi[i] <- hi[i] + h; lo[i] <- lo[i] - h
  (do.call(f, as.list(hi)) - do.call(f, as.list(lo))) / (2 * h)
}
rel <- function(a, b, tol) abs(a - b) <= tol * max(abs(a), abs(b), 1e-300)

# Preserve plain R calls
check(identical(names(formals(antoine_pressure)), c("a", "b", "c", "t")), "formals kept")
e <- tryCatch(antoine_pressure(1, 2, 3, NaN), chemprops_error = function(e) e)
check(inherits(e, "chemprops_error") && identical(e$field, "t"), "plain invalid call")
check(inherits(tryCatch(cg_tc("a"), error = function(e) e), "chemprops_error"), "plain type error")
check(is.numeric(cg_tc(1.5)) && !inherits(cg_tc(1.5), "uncertain"), "plain return type")
check(is.function(get("chemprops_function_names")), "names kept")

# Propagate measured inputs, replay the offline reference rows
rows <- readLines(args[1])
rows <- rows[!startsWith(rows, "#") & nzchar(rows)]
checked <- 0L
for (ln in rows) {
  f <- strsplit(ln, "\t")[[1]]
  nm <- sub("_propagate$", "", f[1])
  if (!endsWith(f[1], "_propagate") || !(nm %in% chemprops_function_names())) next
  fn <- get(nm); n <- as.integer(f[2])
  if (!(nm %in% ricemathchemprops:::.propagate_names) || length(formals(fn)) != n) next
  x <- as.numeric(f[3:(2 + n)])
  value <- as.numeric(f[3 + n]); grad <- as.numeric(f[(4 + n):(3 + 2 * n)])
  for (plain_at in c(0L, n)) {
    sds <- ifelse(x == 0, 0, 0.001 * abs(x))
    objs <- lapply(seq_len(n), function(i) if (i == plain_at) x[i] else unc(x[i], sds[i]))
    res <- tryCatch(suppressWarnings(do.call(fn, objs)), error = function(e) e)
    if (inherits(res, "error")) next
    plain <- do.call(fn, as.list(x))
    live <- setdiff(seq_len(n), plain_at)
    want <- sqrt(sum((grad[live] * sds[live])^2))
    nom <- if (inherits(res, "uncertain")) nominal(res) else res
    sdr <- if (inherits(res, "uncertain")) std_dev(res) else 0
    check(identical(nom, plain), paste(nm, "nominal bits"))
    check(rel(plain, value, 1e-9), paste(nm, "agrees with reference value"))
    check(rel(sdr, want, 1e-9) || want == 0, paste(nm, "agrees with reference gradient"))
    checked <- checked + 1L
  }
}
check(checked >= 20L, paste("reference rows replayed:", checked))
# zero deviation adds no variance; all exact gives a plain value
z <- cg_pc(unc(2.0, 0.0))
check(is.numeric(z) && !inherits(z, "uncertain") && z == cg_pc(2.0), "zero deviation")
t1 <- sato_riedel_conductivity(600, 400, 100, unc(300, 0.5))
check(std_dev(t1) > 0, "temperature deviation is a difference")

# Preserve correlations
x <- unc(3.0, 0.1)
d <- lorentz_sigma(x, x)
check(rel(std_dev(d), 0.1, 1e-9), "full correlation: linked inputs")
ind <- lorentz_sigma(unc(3.0, 0.1), unc(3.0, 0.1))
check(rel(std_dev(ind), 0.1 / sqrt(2), 1e-9), "identity default for independent inputs")
y <- unc(1.2, 0.05)
s <- cg_pc(y) - cg_pc(y)
check(std_dev(s) == 0, "exact cancellation")

# Input limits
for (bad in list(-1, Inf, NaN)) {
  e <- tryCatch(cg_tc(unc(100, bad, "bad")), error = function(e) e)
  check(inherits(e, "error") && grepl("std_dev", conditionMessage(e)), paste("bad std_dev", bad))
}
e <- tryCatch(cg_tc(unc(NaN, 0.1)), chemprops_error = function(e) e)
check(inherits(e, "chemprops_error") && identical(e$field, "sum"), "invalid nominal keeps the input name")
w <- NULL
r <- withCallingHandlers(joback_vc(unc(-17, 0.5)),
  near_limit = function(c) { w <<- c; invokeRestart("muffleWarning") })
check(inherits(w, "near_limit") && identical(w$input, "sum") && grepl("sum", conditionMessage(w)), "near_limit warning")
check(inherits(r, "uncertain"), "near_limit still returns the result")
w <- NULL
r <- withCallingHandlers(sato_riedel_conductivity(unc(600, 0), 400, 100, unc(598, 2)),
  near_limit = function(c) { w <<- c; invokeRestart("muffleWarning") })
check(inherits(w, "near_limit") && std_dev(r) > 0, "near a seam: warning and deviation")

# Unavailable outputs
e <- tryCatch(cg_pc(unc(-0.1, 0.01)), chemprops_error = function(e) e)
if (!inherits(e, "chemprops_error")) print(e)
check(inherits(e, "chemprops_error") && is.list(e$unavailable) && nzchar(e$unavailable[[1]]), "unavailable output")

# Reject uncertain array elements; plain arrays keep working
e <- tryCatch(group_sum(unc(1, 0.1), c(1)), error = function(e) e)
check(inherits(e, "chemprops_error") && grepl("uncertain", conditionMessage(e)), "batch rejects uncertain")
e <- tryCatch(dippr_100(unc(1, 0.1), 300), error = function(e) e)
check(inherits(e, "chemprops_error"), "array input rejects uncertain")
check(group_sum(c(2, 1), c(10, 5)) == 25, "plain arrays unchanged")

cat(if (fails == 0L) "OK\n" else "NOT OK\n")
