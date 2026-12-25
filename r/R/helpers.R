# Shared helpers: input checks, the error condition, and the hand-shaped functions.

.chem_condition <- function(res, call = NULL) {
  msg <- sprintf("%s (status %d)%s%s", res$kind, res$status,
                 if (nzchar(res$field)) paste0(", input '", res$field, "'") else "",
                 if (nzchar(res$reason)) paste0(": ", res$reason) else "")
  structure(class = c("chemprops_error", "error", "condition"),
            list(message = msg, call = call, status = res$status, kind = res$kind,
                 field = res$field, reason = res$reason))
}

.chem_value <- function(res) {
  if (res$status != 0L) stop(.chem_condition(res, sys.call(-1L)))
  res$value
}

.input_error <- function(name, message, call) {
  stop(.chem_condition(list(status = 1L, kind = "invalid_input", field = name, reason = message), call))
}

.reject_uncertain <- function(x, name, call) {
  if (inherits(x, "uncertain")) {
    .input_error(name, "uncertain numbers are not accepted here: use plain numbers", call)
  }
}

.num <- function(x, n, name) {
  .reject_uncertain(x, name, sys.call(-2L))
  if (!is.numeric(x) || length(x) != n) {
    .input_error(name, if (n == 1) "must be one number" else paste("must be", n, "numbers"), sys.call(-2L))
  }
  as.numeric(x)
}

.text <- function(x, name) {
  if (!is.character(x) || length(x) != 1L || is.na(x)) {
    .input_error(name, "must be one string", sys.call(-2L))
  }
  x
}

chemprops_version <- function() .Call(C_chemprops_version)

chemprops_function_names <- function() .Call(C_chemprops_names)

is_inchikey <- function(key) {
  .chem_value(.Call(C_chemprops_is_inchikey, .text(key, "key"))) == 1
}

group_sum <- function(counts, values) {
  .reject_uncertain(counts, "counts", sys.call())
  .reject_uncertain(values, "values", sys.call())
  if (!is.numeric(counts)) .input_error("counts", "must be numbers", sys.call())
  if (!is.numeric(values)) .input_error("values", "must be numbers", sys.call())
  .chem_value(.Call(C_chemprops_group_sum, as.numeric(counts), as.numeric(values)))
}

parse_record <- function(line) {
  out <- .Call(C_chemprops_parse_record, .text(line, "line"))
  .chem_value(out[[1L]])
  v <- out[[2L]]
  structure(list(present = v[1L], form = v[2L], count = v[3L], tmin = v[4L], tmax = v[5L],
                 coefficients = v[6:13]), class = "chemprops_record")
}

record_eval <- function(record, t) {
  if (!inherits(record, "chemprops_record")) {
    .input_error("record", "must come from parse_record", sys.call())
  }
  flat <- c(record$present, record$form, record$count, record$tmin, record$tmax, record$coefficients)
  .chem_value(.Call(C_chemprops_record_eval, as.numeric(flat), .num(t, 1, "t")))
}
