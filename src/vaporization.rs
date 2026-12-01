//! Enthalpy of vaporization: Watson scaling, Pitzer corresponding states, Riedel and Chen at the normal boiling point.
//!
//! Status: planned. Row `ENTHALPY-OF-VAPORIZATION` writes this module and its test file `tests/vaporization.rs`, and sets
//! `status: implemented` in `spec/vaporization.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn watson_enthalpy<T: Float>(tc: T, t_ref: T, h_ref: T, n: T, t: T) -> Result<T, Error>
//! pub fn pitzer_enthalpy<T: Float>(tc: T, omega: T, t: T) -> Result<T, Error>
//! pub fn riedel_enthalpy<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error>
//! pub fn chen_enthalpy<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error>
//! ```
//!
//! Units: K, Pa, J/mol (`watson_enthalpy`: the unit of `h_ref`). The Watson exponent `n` is a
//! caller argument (0.38 is the common value).
//!
//! Input rules, in the order of the signature: every argument `positive`, except `omega`
//! `finite`; `t_ref` must be less than `tc` (`invalid("t_ref", ..)`, right after its check);
//! `tb` must be less than `tc` (`invalid("tb", ..)`); `t` with `at_most("t", t, tc)`.
//!
//! Method (`R = crate::GAS_CONSTANT`):
//!
//! ```text
//! watson = h_ref * pow((tc - t) / (tc - t_ref), n)
//! pitzer = (R tc) * (7.08 pow(w, 0.354) + (10.95 omega) pow(w, 0.456)),  w = (tc - t) / tc
//! riedel = (((1.093 R) tc) tbr) * ((ln(pc / 1e5) - 1.013) / (0.930 - tbr)),  tbr = tb / tc
//! chen   = ((R tc) tbr) * (((3.978 tbr - 3.958) + 1.555 ln(pc / 1e5)) / (1.07 - tbr))
//! ```
//!
//! Results through `value_positive` (a result less than 0 is outside the range of the method).
//!
//! Fixture layout: case fields named as the arguments, column `t`; Riedel and Chen: case `tc`,
//! `pc`, `x = [tb]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
