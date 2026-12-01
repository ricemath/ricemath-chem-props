//! Viscosity and thermal conductivity estimates: Letsou-Stiel, Chapman-Enskog (Neufeld), Sato-Riedel, Eucken.
//!
//! Status: planned. Row `TRANSPORT-ESTIMATES` writes this module and its test file `tests/transport.rs`, and sets
//! `status: implemented` in `spec/transport.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn letsou_stiel_viscosity<T: Float>(tc: T, pc: T, omega: T, mw: T, t: T) -> Result<T, Error>
//! pub fn chapman_enskog_viscosity<T: Float>(mw: T, sigma: T, eps_k: T, t: T) -> Result<T, Error>
//! pub fn sato_riedel_conductivity<T: Float>(tc: T, tb: T, mw: T, t: T) -> Result<T, Error>
//! pub fn eucken_conductivity<T: Float>(mw: T, cv: T, eta: T) -> Result<T, Error>
//! pub fn eucken_modified_conductivity<T: Float>(mw: T, cv: T, eta: T) -> Result<T, Error>
//! ```
//!
//! Units: K, Pa, molar mass `mw` in g/mol, `sigma` in angstrom, `eps_k` (epsilon / k) in K, `cv`
//! in J/(mol K), viscosity in Pa s, conductivity in W/(m K).
//!
//! Input rules, in the order of the signature: every argument `positive`, except `omega`
//! `finite`; `sato_riedel_conductivity`: `tb` must be less than `tc` (`invalid("tb", ..)`, right
//! after the check of `tb`) and `at_most("t", t, tc)`.
//!
//! Method (`R = crate::GAS_CONSTANT`):
//!
//! ```text
//! letsou_stiel: tr = t / tc, tr2 = tr tr
//!   e0 = ((1.5174 - 2.135 tr) + 0.75 tr2) * 1e-5;  e1 = ((4.2552 - 7.674 tr) + 3.4 tr2) * 1e-5
//!   xi = ((2173.424 * pow(tc, 1.0 / 6.0)) / sqrt(mw)) / pow(pc, 2.0 / 3.0)
//!   eta = (e0 + omega e1) / xi
//! chapman_enskog: ts = t / eps_k
//!   om = (1.16145 pow(ts, -0.14874) + 0.52487 exp(-0.77320 ts)) + 2.16178 exp(-2.43787 ts)
//!   eta = (2.669e-6 * sqrt(mw t)) / ((sigma sigma) om)
//! sato_riedel: e = 2.0 / 3.0, w = (tc - t) / tc, wb = (tc - tb) / tc
//!   k = ((1.11 / sqrt(mw)) (3 + 20 pow(w, e))) / (3 + 20 pow(wb, e))
//! eucken:          k = (eta (cv + 2.25 R)) / (mw * 1e-3)
//! eucken_modified: k = (eta (1.32 cv + 1.77 R)) / (mw * 1e-3)
//! ```
//!
//! Results through `value_positive` (Letsou-Stiel gives `NoValue` above its range, where
//! `e0 + omega e1 < 0`).
//!
//! Fixture layout: case fields named as the arguments, column `t`; Eucken: case `mw`,
//! `x = [cv, eta]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
