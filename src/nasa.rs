//! Ideal-gas heat capacity, enthalpy and entropy polynomials: NASA 7-term, NASA 9-term, Shomate.
//!
//! Status: planned. Row `NASA-AND-SHOMATE-POLYNOMIALS` writes this module and its test file `tests/nasa.rs`, and sets
//! `status: implemented` in `spec/nasa.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn nasa7_cp_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>
//! pub fn nasa7_h_rt<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>
//! pub fn nasa7_s_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>
//! pub fn nasa9_cp_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>
//! pub fn nasa9_h_rt<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>
//! pub fn nasa9_s_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>
//! pub fn shomate_cp<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>
//! pub fn shomate_enthalpy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>
//! pub fn shomate_entropy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>
//! ```
//!
//! `a` holds the coefficients of one temperature range (the caller picks the range); NASA 7:
//! `a0..a6` (`a5`, `a6`: the enthalpy and entropy constants); NASA 9: `a0..a6`, then `b1 = a7`,
//! `b2 = a8`. Results without unit: `cp / R`, `h / (R t)`, `s / R`. Shomate: `c` holds
//! `[A, B, C, D, E, F, G, H]`, `s = t / 1000`; results `cp` in J/(mol K), `H - H(298.15 K)` in
//! kJ/mol, `S` in J/(mol K) (the units of the form).
//!
//! Input rules, in this order: the array with `finite_array` (name `"a"` or `"c"`), `t`
//! `positive`. Results through `value`.
//!
//! Method (`ln = libm::log`):
//!
//! ```text
//! nasa7_cp_r = (((a4 t + a3) t + a2) t + a1) t + a0
//! nasa7_h_rt = (((((a4 / 5) t + a3 / 4) t + a2 / 3) t + a1 / 2) t + a0) + a5 / t
//! nasa7_s_r  = (a0 ln t + ((((a4 / 4) t + a3 / 3) t + a2 / 2) t + a1) t) + a6
//! q(d0, d1, d2, d3) = t (a3/d0 + t (a4/d1 + t (a5/d2 + t (a6/d3))))
//! nasa9_cp_r = ((a0 / t + a1) / t + a2) + q(1, 1, 1, 1)
//! nasa9_h_rt = (((-a0 / t + a1 ln t) / t + a2) + q(2, 3, 4, 5)) + a7 / t
//! nasa9_s_r  = (((-a0 / (2 t) - a1) / t + a2 ln t) + q(1, 2, 3, 4)) + a8
//! shomate_cp       = (A + s (B + s (C + s D))) + E / (s s)
//! shomate_enthalpy = ((s (A + s (B/2 + s (C/3 + s (D/4)))) - E / s) + F) - H
//! shomate_entropy  = ((A ln s + s (B + s (C/2 + s (D/3)))) - E / (2 (s s))) + G
//! ```
//!
//! A quotient such as `a4 / 5` is one `f64` division by the literal (`a4 / 5.0`).
//!
//! Fixture layout: case field `a` (NASA) or `c` (Shomate), column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
