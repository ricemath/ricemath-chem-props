//! Corresponding-states vapor pressure and acentric factor: Lee-Kesler, Ambrose-Walton.
//!
//! Status: implemented. Spec: `spec/vapor_cs.yaml`; tests: `tests/vapor_cs.rs`.
//!
//! Items (the spec file holds the citations and the routes):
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

use crate::error::{Error, at_most, finite, invalid, positive, value, value_positive};
use crate::float::Float;

/// 1 atm in Pa.
const ATM: f64 = 101_325.0;

/// The Lee-Kesler functions `(f0, f1)` at the reduced temperature `tr`.
fn lee_kesler_terms(tr: f64) -> (f64, f64) {
    let ln_tr = libm::log(tr);
    let tr6 = libm::pow(tr, 6.0);
    let f0 = ((5.92714 - 6.09648 / tr) - 1.28862 * ln_tr) + 0.169_347 * tr6;
    let f1 = ((15.2518 - 15.6875 / tr) - 13.4721 * ln_tr) + 0.43577 * tr6;
    (f0, f1)
}

/// The checks of the pressure functions, in the order of the signature; returns
/// `(tc, pc, omega, t)`.
fn pressure_args<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<(f64, f64, f64, f64), Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let omega = finite("omega", omega)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    Ok((tc, pc, omega, t))
}

/// It gives a rough vapor pressure when you know only the critical point and the acentric factor.
/// You need no fitted numbers.
///
/// The vapor pressure by the Lee-Kesler correlation: `p = pc exp(f0(tr) + omega f1(tr))`, with
/// `tr = t / tc` and `f0`, `f1` as in the module doc.
///
/// `tc` and `t` are in K; `pc` and the result are in Pa (any one pressure unit works). `omega`
/// is the acentric factor.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `tc`, `pc` (not finite or not greater than 0),
/// `omega` (not finite), `t` (not finite or not greater than 0), then `t` when it is greater
/// than `tc`. [`Error::NoValue`] when the result overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::lee_kesler_pressure;
/// // invented test numbers, not property data
/// let p = lee_kesler_pressure(560.0_f64, 4.5e6, 0.35, 300.0).unwrap();
/// assert!(p > 1e2 && p < 1e5);
/// ```
///
/// # How it fits
///
/// Use [`ambrose_walton_pressure`] for a second estimate from the same inputs. Get `omega` from
/// [`acentric_factor`] or [`lee_kesler_acentric`], and the critical point from
/// [`joback_tc`](crate::joback_tc) and [`joback_pc`](crate::joback_pc) when you have no data.
/// [`antoine_pressure`](crate::antoine_pressure) is better when you have a fit. Read more:
/// [Lee-Kesler method](https://en.wikipedia.org/wiki/Lee%E2%80%93Kesler_method).
///
/// # See also
///
/// [`ambrose_walton_pressure`] for a related calculation.
pub fn lee_kesler_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error> {
    let (tc, pc, omega, t) = pressure_args(tc, pc, omega, t)?;
    let (f0, f1) = lee_kesler_terms(t / tc);
    value_positive(pc * libm::exp(f0 + omega * f1))
}

/// It gives a rough vapor pressure from the critical point and the acentric factor. It is another
/// way to do what [`lee_kesler_pressure`] does.
///
/// The vapor pressure by the Ambrose-Walton correlation:
/// `p = pc exp(g0 + omega g1 + omega^2 g2)`, where each `g` is
/// `(q0 tau + q1 tau^1.5 + q2 tau^2.5 + q3 tau^5) / tr` with its row of the module doc,
/// `tau = (tc - t) / tc` and `tr = t / tc`.
///
/// `tc` and `t` are in K; `pc` and the result are in Pa (any one pressure unit works). `omega`
/// is the acentric factor. At `t = tc` the result is `pc`.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// As [`lee_kesler_pressure`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::ambrose_walton_pressure;
/// // invented test numbers, not property data
/// assert_eq!(ambrose_walton_pressure(560.0_f64, 4.5e6, 0.35, 560.0).unwrap(), 4.5e6);
/// ```
///
/// # How it fits
///
/// Use it beside [`lee_kesler_pressure`] to see how far two methods differ for your chemical. Get
/// `omega` from [`acentric_factor`] or [`lee_kesler_acentric`]. Read more about the [law of
/// corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states).
///
/// # See also
///
/// [`acentric_factor`] for a related calculation.
pub fn ambrose_walton_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error> {
    let (tc, pc, omega, t) = pressure_args(tc, pc, omega, t)?;
    let tr = t / tc;
    let tau = (tc - t) / tc;
    let p15 = libm::pow(tau, 1.5);
    let p25 = libm::pow(tau, 2.5);
    let p5 = libm::pow(tau, 5.0);
    let g = |[q0, q1, q2, q3]: [f64; 4]| (((q0 * tau + q1 * p15) + q2 * p25) + q3 * p5) / tr;
    let g0 = g([-5.97616, 1.29874, -0.60394, -1.06841]);
    let g1 = g([-5.03365, 1.11505, -5.41217, -7.46628]);
    let g2 = g([-0.64771, 2.41539, -4.26979, 3.25259]);
    value_positive(pc * libm::exp((g0 + omega * g1) + (omega * omega) * g2))
}

/// It tells you the acentric factor of a chemical. You need its critical pressure and its vapor
/// pressure at 0.7 times its critical temperature.
///
/// The acentric factor by its definition: `omega = -log10(psat / pc) - 1`.
///
/// `psat` is the vapor pressure at `t = 0.7 tc`, in the unit of `pc` (Pa). The result has no
/// unit and can be less than 0.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `pc`, `psat` (not finite or not greater than 0).
/// [`Error::NoValue`] when the result is not a value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::acentric_factor;
/// // Invented inputs, not property data.
/// let value = acentric_factor(3.2e6_f64, 32000.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`lee_kesler_acentric`] when you do not know `psat`. The result is the `omega` input of
/// [`lee_kesler_pressure`], [`ambrose_walton_pressure`],
/// [`pitzer_enthalpy`](crate::pitzer_enthalpy), [`costald_volume`](crate::costald_volume) and
/// [`letsou_stiel_viscosity`](crate::letsou_stiel_viscosity). Read more about the [acentric
/// factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # See also
///
/// [`lee_kesler_acentric`] for a related calculation.
pub fn acentric_factor<T: Float>(pc: T, psat: T) -> Result<T, Error> {
    let pc = positive("pc", pc)?;
    let psat = positive("psat", psat)?;
    value(-libm::log10(psat / pc) - 1.0)
}

/// It estimates the acentric factor when you know the critical point and the normal boiling point.
/// Use it when you have no vapor pressure at 0.7 times the critical temperature.
///
/// The Lee-Kesler estimate of the acentric factor from the normal boiling temperature:
/// `omega = (ln(101325 / pc) - f0(th)) / f1(th)`, with `th = tb / tc`.
///
/// `tc` and `tb` (the boiling temperature at 1 atm = 101325 Pa) are in K; `pc` is in Pa. The
/// result has no unit and can be less than 0.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `tc`, `pc`, `tb` (not finite or not greater than 0),
/// then `tb` when it is not less than `tc`. [`Error::NoValue`] when the result is not a value
/// of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::lee_kesler_acentric;
/// // Invented inputs, not property data.
/// let value = lee_kesler_acentric(640.0_f64, 3.2e6, 400.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It is the choice when you know `tb` but not the pressure at 0.7 `tc`. If you know that pressure,
/// use [`acentric_factor`]. You can get `tb` from [`joback_tb`](crate::joback_tb) or
/// [`cg_tb`](crate::cg_tb). Read more: [Lee-Kesler
/// method](https://en.wikipedia.org/wiki/Lee%E2%80%93Kesler_method).
///
/// # See also
///
/// [`lee_kesler_pressure`] for a related calculation.
pub fn lee_kesler_acentric<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let tb = positive("tb", tb)?;
    if tb >= tc {
        return Err(invalid("tb", "must be less than tc"));
    }
    let (f0, f1) = lee_kesler_terms(tb / tc);
    value((libm::log(ATM / pc) - f0) / f1)
}
