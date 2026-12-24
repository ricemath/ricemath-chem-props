# Uncertain (S3 class "uncertain") inputs for the functions that have a C `_propagate` entry.
# The caller supplies the class, the accessors `nominal()` and `std_dev()`, the optional
# `covariance(x, y)` and the operators `-`, `*`, `+`. Nothing here imports another package.

.propagate_names <- NULL

.chem_accessor <- function(name, env) {
  get0(name, envir = env, mode = "function", inherits = TRUE)
}

.any_uncertain <- function(args) {
  for (a in args) if (inherits(a, "uncertain")) return(TRUE)
  FALSE
}

.near_limit <- function(message, input, call) {
  structure(class = c("near_limit", "chemprops_warning", "warning", "condition"),
            list(message = message, call = call, input = input))
}

# Printable reasons of unavailable fields: a named list, one text per unavailable field.
.unavailable_reasons <- function(fields, reason) {
  out <- rep(list(reason), length(fields))
  names(out) <- fields
  out
}

.chem_uncertain <- function(name, id, args, env, call) {
  params <- names(args)
  n <- length(args)
  nominal <- numeric(n)
  sigma <- numeric(n)
  measured <- logical(n)
  get_nominal <- .chem_accessor("nominal", env)
  get_sd <- .chem_accessor("std_dev", env)
  for (i in seq_len(n)) {
    a <- args[[i]]
    if (inherits(a, "uncertain")) {
      if (is.null(get_nominal) || is.null(get_sd)) {
        .input_error(params[i], "the nominal and std_dev accessors of uncertain are not found", call)
      }
      s <- get_sd(a)
      v <- get_nominal(a)
      if (!is.numeric(s) || length(s) != 1L || is.na(s) || !is.finite(s) || s < 0) {
        .input_error("std_dev", paste0("std_dev of ", params[i], " must be finite and not negative"), call)
      }
      if (!is.numeric(v) || length(v) != 1L) {
        .input_error(params[i], "the nominal must be one number", call)
      }
      nominal[i] <- as.numeric(v)
      sigma[i] <- as.numeric(s)
      measured[i] <- TRUE
    } else {
      if (!is.numeric(a) || length(a) != 1L) {
        .input_error(params[i], "must be one number", call)
      }
      nominal[i] <- as.numeric(a)
    }
  }
  corr <- NULL
  get_cov <- .chem_accessor("covariance", env)
  if (!is.null(get_cov)) {
    m <- diag(n)
    found <- FALSE
    for (i in seq_len(n - 1L)) {
      for (j in (i + 1L):n) {
        if (!measured[i] || !measured[j] || sigma[i] == 0 || sigma[j] == 0) next
        cv <- as.numeric(get_cov(args[[i]], args[[j]]))
        if (length(cv) != 1L || is.na(cv)) next
        found <- TRUE
        m[i, j] <- m[j, i] <- cv / (sigma[i] * sigma[j])
      }
    }
    if (found) corr <- as.numeric(t(m))
  }
  out <- .Call(C_chemprops_propagate, as.integer(id), nominal, sigma, corr)
  if (out$status != 0L) {
    cond <- .chem_condition(out, call)
    if (out$status %% 256L == 2L) cond$unavailable <- .unavailable_reasons(name, out$reason)
    stop(cond)
  }
  kind <- out$note %% 256L
  position <- out$note %/% 256L
  who <- if (position >= 1L && position <= n) params[position] else NA_character_
  if (kind == 2L || is.na(out$value)) {
    reason <- if (nzchar(out$note_text)) out$note_text else "unavailable"
    field <- if (is.na(who)) name else who
    cond <- .chem_condition(list(status = 2L, kind = "unavailable", field = field, reason = reason), call)
    cond$unavailable <- .unavailable_reasons(name, reason)
    stop(cond)
  }
  if (kind == 1L) {
    input <- if (is.na(who)) "an input" else who
    warning(.near_limit(sprintf("%s: input %s is within two standard deviations of its limit",
                                name, input), input, call))
  }
  result <- out$value
  for (i in seq_len(n)) {
    if (measured[i] && sigma[i] != 0) {
      result <- result + out$gradient[i] * (args[[i]] - nominal[i])
    }
  }
  result
}

.wrap_uncertain <- function(name, plain) {
  id <- match(name, .propagate_names) - 1L
  params <- names(formals(plain))
  syms <- lapply(params, as.name)
  names(syms) <- params
  listing <- as.call(c(as.name("list"), syms))
  body(plain) <- bquote({
    .chem_args <- .(listing)
    if (.any_uncertain(.chem_args)) {
      return(.chem_uncertain(.(name), .(id), .chem_args, parent.frame(), sys.call()))
    }
    .(body(plain))
  })
  plain
}

# Wrap the functions with a `_propagate` entry once the native routines are loaded.
.onLoad <- function(libname, pkgname) {
  ns <- environment(.wrap_uncertain)
  names_c <- .Call(C_chemprops_propagate_names)
  assign(".propagate_names", names_c, envir = ns)
  for (nm in names_c) assign(nm, .wrap_uncertain(nm, get(nm, envir = ns)), envir = ns)
}
