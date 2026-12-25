/* .Call wrappers over the C library (capi/include/ricemath_chemprops.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_chemprops.h"
#include "ricemath_chemprops_uncertain.h"

typedef RmChempropsErrorDetail Det;
typedef int32_t (*SC1)(double, double *, Det *);
typedef int32_t (*SC2)(double, double, double *, Det *);
typedef int32_t (*SC3)(double, double, double, double *, Det *);
typedef int32_t (*SC4)(double, double, double, double, double *, Det *);
typedef int32_t (*SC5)(double, double, double, double, double, double *, Det *);
typedef int32_t (*SA1)(const double *, double, double *, Det *);
typedef int32_t (*SA2)(const double *, double, double, double *, Det *);
typedef int32_t (*SA3)(const double *, double, double, double, double *, Det *);
typedef int32_t (*SA4)(const double *, double, double, double, double, double *, Det *);
typedef int32_t (*SA5)(const double *, double, double, double, double, double, double *, Det *);
typedef int32_t (*SMA)(double, const double *, double, double *, Det *);

typedef struct {
  const char *name;
  int shape;
  int arr_len;
  int total;
  union {
    SC1 c1; SC2 c2; SC3 c3; SC4 c4; SC5 c5;
    SA1 a1; SA2 a2; SA3 a3; SA4 a4; SA5 a5; SMA ma;
  } f;
} Entry;

enum { K_SC1 = 1, K_SC2, K_SC3, K_SC4, K_SC5, K_SA1, K_SA2, K_SA3, K_SA4, K_SA5, K_SMA };

static const Entry TABLE[] = {
  { "cg_tc", K_SC1, 0, 1, { .c1 = rm_chemprops_cg_tc } },
  { "cg_pc", K_SC1, 0, 1, { .c1 = rm_chemprops_cg_pc } },
  { "cg_vc", K_SC1, 0, 1, { .c1 = rm_chemprops_cg_vc } },
  { "cg_tb", K_SC1, 0, 1, { .c1 = rm_chemprops_cg_tb } },
  { "cg_tm", K_SC1, 0, 1, { .c1 = rm_chemprops_cg_tm } },
  { "cg_omega", K_SC1, 0, 1, { .c1 = rm_chemprops_cg_omega } },
  { "rackett_volume", K_SC4, 0, 4, { .c4 = rm_chemprops_rackett_volume } },
  { "rackett_volume_ref", K_SC5, 0, 5, { .c5 = rm_chemprops_rackett_volume_ref } },
  { "costald_volume", K_SC4, 0, 4, { .c4 = rm_chemprops_costald_volume } },
  { "dippr_100", K_SA1, 5, 6, { .a1 = rm_chemprops_dippr_100 } },
  { "dippr_101", K_SA1, 5, 6, { .a1 = rm_chemprops_dippr_101 } },
  { "dippr_104", K_SA1, 5, 6, { .a1 = rm_chemprops_dippr_104 } },
  { "dippr_107", K_SA1, 5, 6, { .a1 = rm_chemprops_dippr_107 } },
  { "dippr_102", K_SA1, 4, 5, { .a1 = rm_chemprops_dippr_102 } },
  { "dippr_105", K_SA1, 4, 5, { .a1 = rm_chemprops_dippr_105 } },
  { "dippr_106", K_SA2, 5, 7, { .a2 = rm_chemprops_dippr_106 } },
  { "joback_tb", K_SC1, 0, 1, { .c1 = rm_chemprops_joback_tb } },
  { "joback_tm", K_SC1, 0, 1, { .c1 = rm_chemprops_joback_tm } },
  { "joback_vc", K_SC1, 0, 1, { .c1 = rm_chemprops_joback_vc } },
  { "joback_hf", K_SC1, 0, 1, { .c1 = rm_chemprops_joback_hf } },
  { "joback_gf", K_SC1, 0, 1, { .c1 = rm_chemprops_joback_gf } },
  { "joback_hvap", K_SC1, 0, 1, { .c1 = rm_chemprops_joback_hvap } },
  { "joback_hfus", K_SC1, 0, 1, { .c1 = rm_chemprops_joback_hfus } },
  { "joback_tc", K_SC2, 0, 2, { .c2 = rm_chemprops_joback_tc } },
  { "joback_pc", K_SC2, 0, 2, { .c2 = rm_chemprops_joback_pc } },
  { "joback_cp", K_SA1, 4, 5, { .a1 = rm_chemprops_joback_cp } },
  { "joback_viscosity", K_SMA, 2, 4, { .ma = rm_chemprops_joback_viscosity } },
  { "lydersen_tc", K_SC2, 0, 2, { .c2 = rm_chemprops_lydersen_tc } },
  { "lydersen_pc", K_SC2, 0, 2, { .c2 = rm_chemprops_lydersen_pc } },
  { "lydersen_vc", K_SC1, 0, 1, { .c1 = rm_chemprops_lydersen_vc } },
  { "nasa7_cp_r", K_SA1, 7, 8, { .a1 = rm_chemprops_nasa7_cp_r } },
  { "nasa7_h_rt", K_SA1, 7, 8, { .a1 = rm_chemprops_nasa7_h_rt } },
  { "nasa7_s_r", K_SA1, 7, 8, { .a1 = rm_chemprops_nasa7_s_r } },
  { "nasa9_cp_r", K_SA1, 9, 10, { .a1 = rm_chemprops_nasa9_cp_r } },
  { "nasa9_h_rt", K_SA1, 9, 10, { .a1 = rm_chemprops_nasa9_h_rt } },
  { "nasa9_s_r", K_SA1, 9, 10, { .a1 = rm_chemprops_nasa9_s_r } },
  { "shomate_cp", K_SA1, 8, 9, { .a1 = rm_chemprops_shomate_cp } },
  { "shomate_enthalpy", K_SA1, 8, 9, { .a1 = rm_chemprops_shomate_enthalpy } },
  { "shomate_entropy", K_SA1, 8, 9, { .a1 = rm_chemprops_shomate_entropy } },
  { "letsou_stiel_viscosity", K_SC5, 0, 5, { .c5 = rm_chemprops_letsou_stiel_viscosity } },
  { "chapman_enskog_viscosity", K_SC4, 0, 4, { .c4 = rm_chemprops_chapman_enskog_viscosity } },
  { "sato_riedel_conductivity", K_SC4, 0, 4, { .c4 = rm_chemprops_sato_riedel_conductivity } },
  { "eucken_conductivity", K_SC3, 0, 3, { .c3 = rm_chemprops_eucken_conductivity } },
  { "eucken_modified_conductivity", K_SC3, 0, 3, { .c3 = rm_chemprops_eucken_modified_conductivity } },
  { "antoine_pressure", K_SC4, 0, 4, { .c4 = rm_chemprops_antoine_pressure } },
  { "antoine_temperature", K_SC4, 0, 4, { .c4 = rm_chemprops_antoine_temperature } },
  { "wagner_pressure", K_SA3, 4, 7, { .a3 = rm_chemprops_wagner_pressure } },
  { "wagner36_pressure", K_SA3, 4, 7, { .a3 = rm_chemprops_wagner36_pressure } },
  { "lee_kesler_pressure", K_SC4, 0, 4, { .c4 = rm_chemprops_lee_kesler_pressure } },
  { "ambrose_walton_pressure", K_SC4, 0, 4, { .c4 = rm_chemprops_ambrose_walton_pressure } },
  { "acentric_factor", K_SC2, 0, 2, { .c2 = rm_chemprops_acentric_factor } },
  { "lee_kesler_acentric", K_SC3, 0, 3, { .c3 = rm_chemprops_lee_kesler_acentric } },
  { "riedel_enthalpy", K_SC3, 0, 3, { .c3 = rm_chemprops_riedel_enthalpy } },
  { "chen_enthalpy", K_SC3, 0, 3, { .c3 = rm_chemprops_chen_enthalpy } },
  { "watson_enthalpy", K_SC5, 0, 5, { .c5 = rm_chemprops_watson_enthalpy } },
  { "pitzer_enthalpy", K_SC3, 0, 3, { .c3 = rm_chemprops_pitzer_enthalpy } },
  { "wagner_temperature", K_SA5, 4, 9, { .a5 = rm_chemprops_wagner_temperature } },
  { "wagner36_temperature", K_SA5, 4, 9, { .a5 = rm_chemprops_wagner36_temperature } },
  { "dippr_100_temperature", K_SA3, 5, 8, { .a3 = rm_chemprops_dippr_100_temperature } },
  { "dippr_101_temperature", K_SA3, 5, 8, { .a3 = rm_chemprops_dippr_101_temperature } },
  { "dippr_102_temperature", K_SA3, 4, 7, { .a3 = rm_chemprops_dippr_102_temperature } },
  { "dippr_104_temperature", K_SA3, 5, 8, { .a3 = rm_chemprops_dippr_104_temperature } },
  { "dippr_105_temperature", K_SA3, 4, 7, { .a3 = rm_chemprops_dippr_105_temperature } },
  { "dippr_106_temperature", K_SA4, 5, 9, { .a4 = rm_chemprops_dippr_106_temperature } },
  { "dippr_107_temperature", K_SA3, 5, 8, { .a3 = rm_chemprops_dippr_107_temperature } },
  { "lorentz_sigma", K_SC2, 0, 2, { .c2 = rm_chemprops_lorentz_sigma } },
  { "berthelot_epsilon", K_SC3, 0, 3, { .c3 = rm_chemprops_berthelot_epsilon } },
};
#define NENTRY ((int)(sizeof TABLE / sizeof TABLE[0]))

static SEXP make_result(int32_t code, double value, const Det *d) {
  SEXP res = PROTECT(allocVector(VECSXP, 5));
  SEXP names = PROTECT(allocVector(STRSXP, 5));
  const char *nm[5] = {"status", "kind", "value", "field", "reason"};
  for (int i = 0; i < 5; i++) SET_STRING_ELT(names, i, mkChar(nm[i]));
  setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, ScalarInteger((int)code));
  SET_VECTOR_ELT(res, 1, mkString(rm_chemprops_error_kind_name(code)));
  SET_VECTOR_ELT(res, 2, ScalarReal(value));
  SET_VECTOR_ELT(res, 3, mkString(d->field));
  SET_VECTOR_ELT(res, 4, mkString(d->reason));
  UNPROTECT(2);
  return res;
}

static int bad_args(SEXP x, R_xlen_t n) { return TYPEOF(x) != REALSXP || XLENGTH(x) != n; }

/* Numeric functions: id is the 0-based table index, args one flat double vector. */
SEXP chemprops_call(SEXP id, SEXP args) {
  Det d;
  double out = 0.0;
  int32_t code;
  if (TYPEOF(id) != INTSXP || XLENGTH(id) != 1) error("bad function id");
  int k = INTEGER(id)[0];
  if (k < 0 || k >= NENTRY) error("bad function id");
  const Entry *e = &TABLE[k];
  if (bad_args(args, e->total)) error("wrong number of numeric inputs for %s", e->name);
  const double *a = REAL(args);
  int n = e->arr_len;
  memset(&d, 0, sizeof d);
  switch (e->shape) {
  case K_SC1: code = e->f.c1(a[0], &out, &d); break;
  case K_SC2: code = e->f.c2(a[0], a[1], &out, &d); break;
  case K_SC3: code = e->f.c3(a[0], a[1], a[2], &out, &d); break;
  case K_SC4: code = e->f.c4(a[0], a[1], a[2], a[3], &out, &d); break;
  case K_SC5: code = e->f.c5(a[0], a[1], a[2], a[3], a[4], &out, &d); break;
  case K_SA1: code = e->f.a1(a, a[n], &out, &d); break;
  case K_SA2: code = e->f.a2(a, a[n], a[n + 1], &out, &d); break;
  case K_SA3: code = e->f.a3(a, a[n], a[n + 1], a[n + 2], &out, &d); break;
  case K_SA4: code = e->f.a4(a, a[n], a[n + 1], a[n + 2], a[n + 3], &out, &d); break;
  case K_SA5: code = e->f.a5(a, a[n], a[n + 1], a[n + 2], a[n + 3], a[n + 4], &out, &d); break;
  default: code = e->f.ma(a[0], a + 1, a[1 + n], &out, &d); break;
  }
  return make_result(code, out, &d);
}

/* Propagation entries (capi/include/ricemath_chemprops_uncertain.h): name, input count, call. */
typedef int32_t (*PropFn)(const double *, const double *, const double *, rm_measured_out *, double *, Det *);
typedef struct { const char *name; int n; PropFn f; } PropEntry;
static const PropEntry PROPS[] = {
  { "cg_tc", 1, rm_chemprops_cg_tc_propagate },
  { "cg_pc", 1, rm_chemprops_cg_pc_propagate },
  { "cg_vc", 1, rm_chemprops_cg_vc_propagate },
  { "cg_tb", 1, rm_chemprops_cg_tb_propagate },
  { "cg_tm", 1, rm_chemprops_cg_tm_propagate },
  { "cg_omega", 1, rm_chemprops_cg_omega_propagate },
  { "rackett_volume", 4, rm_chemprops_rackett_volume_propagate },
  { "rackett_volume_ref", 5, rm_chemprops_rackett_volume_ref_propagate },
  { "costald_volume", 4, rm_chemprops_costald_volume_propagate },
  { "joback_tb", 1, rm_chemprops_joback_tb_propagate },
  { "joback_tm", 1, rm_chemprops_joback_tm_propagate },
  { "joback_tc", 2, rm_chemprops_joback_tc_propagate },
  { "joback_pc", 2, rm_chemprops_joback_pc_propagate },
  { "joback_vc", 1, rm_chemprops_joback_vc_propagate },
  { "joback_hf", 1, rm_chemprops_joback_hf_propagate },
  { "joback_gf", 1, rm_chemprops_joback_gf_propagate },
  { "joback_hvap", 1, rm_chemprops_joback_hvap_propagate },
  { "joback_hfus", 1, rm_chemprops_joback_hfus_propagate },
  { "lydersen_tc", 2, rm_chemprops_lydersen_tc_propagate },
  { "lydersen_pc", 2, rm_chemprops_lydersen_pc_propagate },
  { "lydersen_vc", 1, rm_chemprops_lydersen_vc_propagate },
  { "letsou_stiel_viscosity", 5, rm_chemprops_letsou_stiel_viscosity_propagate },
  { "chapman_enskog_viscosity", 4, rm_chemprops_chapman_enskog_viscosity_propagate },
  { "sato_riedel_conductivity", 4, rm_chemprops_sato_riedel_conductivity_propagate },
  { "eucken_conductivity", 3, rm_chemprops_eucken_conductivity_propagate },
  { "eucken_modified_conductivity", 3, rm_chemprops_eucken_modified_conductivity_propagate },
  { "antoine_pressure", 4, rm_chemprops_antoine_pressure_propagate },
  { "antoine_temperature", 4, rm_chemprops_antoine_temperature_propagate },
  { "lee_kesler_pressure", 4, rm_chemprops_lee_kesler_pressure_propagate },
  { "ambrose_walton_pressure", 4, rm_chemprops_ambrose_walton_pressure_propagate },
  { "acentric_factor", 2, rm_chemprops_acentric_factor_propagate },
  { "lee_kesler_acentric", 3, rm_chemprops_lee_kesler_acentric_propagate },
  { "watson_enthalpy", 5, rm_chemprops_watson_enthalpy_propagate },
  { "pitzer_enthalpy", 3, rm_chemprops_pitzer_enthalpy_propagate },
  { "riedel_enthalpy", 3, rm_chemprops_riedel_enthalpy_propagate },
  { "chen_enthalpy", 3, rm_chemprops_chen_enthalpy_propagate },
  { "lorentz_sigma", 2, rm_chemprops_lorentz_sigma_propagate },
  { "berthelot_epsilon", 3, rm_chemprops_berthelot_epsilon_propagate },
};
#define NPROP ((int)(sizeof PROPS / sizeof PROPS[0]))

SEXP chemprops_propagate_names(void) {
  SEXP r = PROTECT(allocVector(STRSXP, NPROP));
  for (int i = 0; i < NPROP; i++) SET_STRING_ELT(r, i, mkChar(PROPS[i].name));
  UNPROTECT(1);
  return r;
}

/* id: 0-based PROPS index; x, u: n nominals and deviations; r: NULL or n*n row-major correlation.
 * Returns list(status, kind, field, reason, value, std_dev, note, note_text, gradient). */
SEXP chemprops_propagate(SEXP id, SEXP x, SEXP u, SEXP r) {
  Det d;
  rm_measured_out out;
  if (TYPEOF(id) != INTSXP || XLENGTH(id) != 1) error("bad function id");
  int k = INTEGER(id)[0];
  if (k < 0 || k >= NPROP) error("bad function id");
  const PropEntry *e = &PROPS[k];
  if (bad_args(x, e->n) || bad_args(u, e->n)) error("wrong number of inputs for %s", e->name);
  int has_r = r != R_NilValue;
  if (has_r && bad_args(r, (R_xlen_t)e->n * e->n)) error("correlation must be %d numbers", e->n * e->n);
  memset(&d, 0, sizeof d);
  memset(&out, 0, sizeof out);
  SEXP grad = PROTECT(allocVector(REALSXP, e->n));
  for (int i = 0; i < e->n; i++) REAL(grad)[i] = 0.0;
  int32_t code = e->f(REAL(x), REAL(u), has_r ? REAL(r) : NULL, &out, REAL(grad), &d);
  SEXP res = PROTECT(allocVector(VECSXP, 9));
  SEXP names = PROTECT(allocVector(STRSXP, 9));
  const char *nm[9] = {"status", "kind", "field", "reason", "value", "std_dev", "note", "note_text", "gradient"};
  for (int i = 0; i < 9; i++) SET_STRING_ELT(names, i, mkChar(nm[i]));
  setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, ScalarInteger((int)code));
  SET_VECTOR_ELT(res, 1, mkString(rm_chemprops_error_kind_name(code)));
  SET_VECTOR_ELT(res, 2, mkString(d.field));
  SET_VECTOR_ELT(res, 3, mkString(d.reason));
  SET_VECTOR_ELT(res, 4, ScalarReal(out.value));
  SET_VECTOR_ELT(res, 5, ScalarReal(out.std_dev));
  SET_VECTOR_ELT(res, 6, ScalarInteger((int)out.note));
  SET_VECTOR_ELT(res, 7, mkString(rm_chemprops_note_text(out.note)));
  SET_VECTOR_ELT(res, 8, grad);
  UNPROTECT(3);
  return res;
}

SEXP chemprops_names(void) {
  SEXP r = PROTECT(allocVector(STRSXP, NENTRY + 3));
  for (int i = 0; i < NENTRY; i++) SET_STRING_ELT(r, i, mkChar(TABLE[i].name));
  SET_STRING_ELT(r, NENTRY, mkChar("kay_tc"));
  SET_STRING_ELT(r, NENTRY + 1, mkChar("kay_pc"));
  SET_STRING_ELT(r, NENTRY + 2, mkChar("kay_omega"));
  UNPROTECT(1);
  return r;
}

SEXP chemprops_version(void) { return mkString(rm_chemprops_version()); }

SEXP chemprops_group_sum(SEXP counts, SEXP values) {
  Det d;
  double out = 0.0;
  if (TYPEOF(counts) != REALSXP || TYPEOF(values) != REALSXP) error("counts and values must be numeric");
  memset(&d, 0, sizeof d);
  int32_t code = rm_chemprops_group_sum(REAL(counts), (size_t)XLENGTH(counts), REAL(values),
                                        (size_t)XLENGTH(values), &out, &d);
  return make_result(code, out, &d);
}

SEXP chemprops_is_inchikey(SEXP key) {
  Det d;
  int32_t flag = 0;
  if (TYPEOF(key) != STRSXP || XLENGTH(key) != 1 || STRING_ELT(key, 0) == NA_STRING) error("key must be one string");
  const char *s = CHAR(STRING_ELT(key, 0));
  memset(&d, 0, sizeof d);
  int32_t code = rm_chemprops_is_inchikey(s, strlen(s), &flag, &d);
  return make_result(code, (double)flag, &d);
}

/* Returns list(result, 13 record numbers: present, form, count, tmin, tmax, 8 coefficients). */
SEXP chemprops_parse_record(SEXP line) {
  Det d;
  RmChempropsRecord rec;
  if (TYPEOF(line) != STRSXP || XLENGTH(line) != 1 || STRING_ELT(line, 0) == NA_STRING) error("line must be one string");
  const char *s = CHAR(STRING_ELT(line, 0));
  memset(&d, 0, sizeof d);
  memset(&rec, 0, sizeof rec);
  int32_t code = rm_chemprops_parse_record(s, strlen(s), &rec, &d);
  SEXP res = PROTECT(allocVector(VECSXP, 2));
  SEXP v = PROTECT(allocVector(REALSXP, 13));
  double *p = REAL(v);
  p[0] = (double)rec.present;
  p[1] = (double)rec.form;
  p[2] = (double)rec.count;
  p[3] = rec.tmin;
  p[4] = rec.tmax;
  for (int i = 0; i < 8; i++) p[5 + i] = rec.coefficients[i];
  SET_VECTOR_ELT(res, 0, make_result(code, 0.0, &d));
  SET_VECTOR_ELT(res, 1, v);
  UNPROTECT(2);
  return res;
}

SEXP chemprops_record_eval(SEXP record, SEXP t) {
  Det d;
  RmChempropsRecord rec;
  double out = 0.0;
  if (bad_args(record, 13) || bad_args(t, 1)) error("record must be 13 numbers and t one number");
  const double *p = REAL(record);
  memset(&d, 0, sizeof d);
  memset(&rec, 0, sizeof rec);
  rec.present = (int32_t)p[0];
  rec.form = (int32_t)p[1];
  rec.count = (uint64_t)p[2];
  rec.tmin = p[3];
  rec.tmax = p[4];
  for (int i = 0; i < 8; i++) rec.coefficients[i] = p[5 + i];
  int32_t code = rm_chemprops_record_eval(&rec, REAL(t)[0], &out, &d);
  return make_result(code, out, &d);
}

SEXP chemprops_kay(SEXP id, SEXP x, SEXP values) {
  Det d;
  double out = 0.0;
  if (TYPEOF(id) != INTSXP || XLENGTH(id) != 1) error("bad Kay id");
  if (TYPEOF(x) != REALSXP || TYPEOF(values) != REALSXP) error("inputs must be numeric");
  int k = INTEGER(id)[0];
  if (k < 0 || k > 2) error("bad Kay id");
  typedef int32_t (*Kay)(const double *, size_t, const double *, size_t, double *, Det *);
  const Kay calls[] = {rm_chemprops_kay_tc, rm_chemprops_kay_pc, rm_chemprops_kay_omega};
  memset(&d, 0, sizeof d);
  int32_t code = calls[k](REAL(x), (size_t)XLENGTH(x), REAL(values), (size_t)XLENGTH(values), &out, &d);
  return make_result(code, out, &d);
}

static const R_CallMethodDef CALLS[] = {
  {"chemprops_kay", (DL_FUNC)&chemprops_kay, 3},
  {"chemprops_call", (DL_FUNC)&chemprops_call, 2},
  {"chemprops_propagate", (DL_FUNC)&chemprops_propagate, 4},
  {"chemprops_propagate_names", (DL_FUNC)&chemprops_propagate_names, 0},
  {"chemprops_names", (DL_FUNC)&chemprops_names, 0},
  {"chemprops_version", (DL_FUNC)&chemprops_version, 0},
  {"chemprops_group_sum", (DL_FUNC)&chemprops_group_sum, 2},
  {"chemprops_is_inchikey", (DL_FUNC)&chemprops_is_inchikey, 1},
  {"chemprops_parse_record", (DL_FUNC)&chemprops_parse_record, 1},
  {"chemprops_record_eval", (DL_FUNC)&chemprops_record_eval, 2},
  {NULL, NULL, 0}};

void R_init_ricemathchemprops(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
