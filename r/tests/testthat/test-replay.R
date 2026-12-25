# Given the native fixture results of the repository, when each f64 line is replayed through the R
# functions, then status, result bits and detail field equal the native ones.

NAMES <- c("is_inchikey", "cg_tc", "cg_pc", "cg_vc", "cg_tb", "cg_tm", "cg_omega", "rackett_volume",
  "rackett_volume_ref", "costald_volume", "dippr_100", "dippr_101", "dippr_102", "dippr_104", "dippr_105",
  "dippr_106", "dippr_107", "group_sum", "joback_tb", "joback_tm", "joback_tc", "joback_pc", "joback_vc",
  "joback_hf", "joback_gf", "joback_hvap", "joback_hfus", "joback_cp", "joback_viscosity", "lydersen_tc",
  "lydersen_pc", "lydersen_vc", "nasa7_cp_r", "nasa7_h_rt", "nasa7_s_r", "nasa9_cp_r", "nasa9_h_rt",
  "nasa9_s_r", "shomate_cp", "shomate_enthalpy", "shomate_entropy", "letsou_stiel_viscosity",
  "chapman_enskog_viscosity", "sato_riedel_conductivity", "eucken_conductivity",
  "eucken_modified_conductivity", "antoine_pressure", "antoine_temperature", "wagner_pressure",
  "wagner36_pressure", "lee_kesler_pressure", "ambrose_walton_pressure", "acentric_factor",
  "lee_kesler_acentric", "watson_enthalpy", "pitzer_enthalpy", "riedel_enthalpy", "chen_enthalpy",
  "parse_record", "record_eval")

# Array length of the first array argument, and its place, for the functions that take one.
ARRAYS <- list(dippr_100 = c(0, 5), dippr_101 = c(0, 5), dippr_104 = c(0, 5), dippr_107 = c(0, 5),
  dippr_102 = c(0, 4), dippr_105 = c(0, 4), dippr_106 = c(0, 5), joback_cp = c(0, 4),
  joback_viscosity = c(1, 2), nasa7_cp_r = c(0, 7), nasa7_h_rt = c(0, 7), nasa7_s_r = c(0, 7),
  nasa9_cp_r = c(0, 9), nasa9_h_rt = c(0, 9), nasa9_s_r = c(0, 9), shomate_cp = c(0, 8),
  shomate_enthalpy = c(0, 8), shomate_entropy = c(0, 8), wagner_pressure = c(0, 4),
  wagner36_pressure = c(0, 4))

hex_to_double <- function(h) {
  readBin(as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L)), "double", endian = "big")
}
double_to_hex <- function(x) paste(as.character(writeBin(x, raw(), endian = "big")), collapse = "")

call_row <- function(name, flat) {
  f <- get(name, envir = asNamespace("ricemathchemprops"))
  if (name == "parse_record") {
    return(f(rawToChar(as.raw(as.integer(flat)))))
  }
  if (name == "record_eval") {
    rec <- structure(list(present = flat[1], form = flat[2], count = flat[3], tmin = flat[4],
                          tmax = flat[5], coefficients = flat[6:13]), class = "chemprops_record")
    return(f(rec, flat[14]))
  }
  if (name == "group_sum") {
    n <- as.integer(flat[1])
    return(f(flat[1 + seq_len(n)], flat[-seq_len(1 + n)]))
  }
  arr <- ARRAYS[[name]]
  if (is.null(arr)) return(do.call(f, as.list(flat)))
  pos <- arr[1]
  len <- arr[2]
  args <- c(as.list(flat[seq_len(pos)]), list(flat[pos + seq_len(len)]), as.list(flat[-seq_len(pos + len)]))
  do.call(f, args)
}

result_bits <- function(name, value) {
  if (name == "parse_record") {
    value <- c(value$present, value$form, value$count, value$tmin, value$tmax, value$coefficients)
  }
  paste(vapply(value, double_to_hex, ""), collapse = ",")
}

test_that("every f64 line of the native results gives the same status, bits and detail field", {
  path <- Sys.getenv("RICEMATH_CHEM_PROPS_RESULTS")
  skip_if(path == "", "RICEMATH_CHEM_PROPS_RESULTS is not set")
  lines <- readLines(path)
  end <- lines[length(lines)]
  expect_match(end, "^END [0-9]+$")
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  count <- 0L
  differences <- character()
  for (r in rows) {
    if (r[1] != "R" || r[2] != "f64") next
    count <- count + 1L
    name <- NAMES[as.integer(r[3]) + 1L]
    flat <- if (r[5] == "-") numeric() else vapply(strsplit(r[5], ",", fixed = TRUE)[[1]], hex_to_double, 0, USE.NAMES = FALSE)
    got <- tryCatch(list(0L, result_bits(name, call_row(name, flat)), "-"), chemprops_error = function(e) {
      list(e$status, "-", if (nzchar(e$field)) e$field else "-")
    })
    if (got[[1]] != as.integer(r[7]) || got[[2]] != r[6] || got[[3]] != r[8]) {
      differences <- c(differences, sprintf("%s case %s: native %s %s %s; R %s %s %s", name, r[4], r[7], r[6],
                                            r[8], got[[1]], got[[2]], got[[3]]))
    }
  }
  expect_gt(count, 100L)
  expect_identical(head(differences, 10L), character())
})
