//! Corresponding-states vapor pressure and acentric factor: Lee-Kesler, Ambrose-Walton.
//!
//! Status: planned. Row `VAPOR-CORRESPONDING-STATES` writes this module and its test file `tests/vapor_cs.rs`, and sets
//! `status: implemented` in `spec/vapor_cs.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn lee_kesler_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error>
//! pub fn ambrose_walton_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error>
//! pub fn acentric_factor<T: Float>(pc: T, psat: T) -> Result<T, Error>
//! pub fn lee_kesler_acentric<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error>
//! ```
//!
//! Units: temperatures in K, pressures in Pa (`lee_kesler_acentric` uses 1 atm = 101325 Pa).
//!
//! Input rules, checked first in the order of the signature: `tc`, `pc`, `t`, `tb`, `psat`:
//! `positive`; `omega`: `finite`; then `t` with `at_most("t", t, tc)` (pressure functions) and,
//! in `lee_kesler_acentric`, `tb` must be less than `tc`, else
//! `invalid("tb", "must be less than tc")`.
//!
//! Method (`tr = t / tc`, `ln_tr = libm::log(tr)`, `tr6 = libm::pow(tr, 6.0)`):
//!
//! ```text
//! f0(tr) = ((5.92714 - 6.09648 / tr) - 1.28862 * ln_tr) + 0.169347 * tr6
//! f1(tr) = ((15.2518 - 15.6875 / tr) - 13.4721 * ln_tr) + 0.43577 * tr6
//! lee_kesler_pressure      = pc * exp(f0(tr) + omega * f1(tr))
//! lee_kesler_acentric      = (ln(101325 / pc) - f0(th)) / f1(th),  th = tb / tc
//! acentric_factor          = -log10(psat / pc) - 1     (psat at t = 0.7 tc)
//! ```
//!
//! Ambrose-Walton, with `tau = (tc - t) / tc`, `p15 = pow(tau, 1.5)`, `p25 = pow(tau, 2.5)`,
//! `p5 = pow(tau, 5.0)` and for each row `(q0, q1, q2, q3)` of the table
//! `g = (((q0 * tau + q1 * p15) + q2 * p25) + q3 * p5) / tr`:
//!
//! ```text
//! g0: -5.97616  1.29874 -0.60394 -1.06841
//! g1: -5.03365  1.11505 -5.41217 -7.46628
//! g2: -0.64771  2.41539 -4.26979  3.25259
//! ambrose_walton_pressure = pc * exp((g0 + omega * g1) + (omega * omega) * g2)
//! ```
//!
//! Results: the two pressures through `value_positive`; the two acentric factors through `value`.
//!
//! Fixture layout: pressures: case fields `tc`, `pc`, `omega`, column `t`; `acentric_factor`:
//! case `pc`, `x = [psat]`; `lee_kesler_acentric`: case `tc`, `pc`, `x = [tb]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
