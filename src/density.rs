//! Saturated liquid molar volume: Rackett (Spencer-Danner), Rackett with a reference point, COSTALD.
//!
//! Status: planned. Row `RACKETT-AND-COSTALD` writes this module and its test file `tests/density.rs`, and sets
//! `status: implemented` in `spec/density.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn rackett_volume<T: Float>(tc: T, pc: T, zra: T, t: T) -> Result<T, Error>
//! pub fn rackett_volume_ref<T: Float>(tc: T, zra: T, t_ref: T, v_ref: T, t: T) -> Result<T, Error>
//! pub fn costald_volume<T: Float>(tc: T, v_star: T, omega: T, t: T) -> Result<T, Error>
//! ```
//!
//! Units: K, Pa, m^3/mol. `zra` is the Rackett compressibility factor; `v_star` the COSTALD
//! characteristic volume; `omega` the (SRK) acentric factor.
//!
//! Input rules, in the order of the signature: every argument `positive`, except `omega`
//! `finite`; then `t_ref` with `at_most("t_ref", t_ref, tc)` right after its own check, and `t`
//! with `at_most("t", t, tc)`; `costald_volume`: `t / tc` must be in `[0.25, 0.95]`, else
//! `invalid("t", ..)`.
//!
//! Method (`R = crate::GAS_CONSTANT`, `e = 2.0 / 7.0`):
//!
//! ```text
//! rackett_volume     = ((R tc) / pc) * pow(zra, 1 + pow(w, e)),   w = (tc - t) / tc
//! rackett_volume_ref = v_ref * pow(zra, pow(w, e) - pow(wr, e)),  wr = (tc - t_ref) / tc
//! costald_volume     = (v_star * v0) * (1 - omega * vd)
//!   tr = t / tc, w = (tc - t) / tc, w13 = libm::cbrt(w), tr2 = tr tr
//!   v0 = (((1 + a w13) + b (w13 w13)) + c w) + d (w13 w)
//!        a = -1.52816, b = 1.43907, c = -0.81446, d = 0.190454
//!   vd = (((e0 + e1 tr) + e2 tr2) + e3 (tr2 tr)) / (tr - 1.00001)
//!        e0 = -0.296123, e1 = 0.386914, e2 = -0.0427258, e3 = -0.0480645
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: case fields named as the arguments, column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
