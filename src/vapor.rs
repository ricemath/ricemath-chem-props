//! Vapor pressure correlations with caller coefficients: Antoine (and its inverse) and the
//! Wagner equation in the 2.5-5 and 3-6 forms.
//!
//! Status: implemented (seed). Spec: `spec/vapor.yaml`. Design points G2, G3 and G5 of
//! `PLAN.md`. The model of every other function module: the checks, the operation order
//! and the docs.
//!
//! Antoine, base 10, in the units of the caller's coefficients (for the natural-log form,
//! divide `a` and `b` by `ln 10` first):
//!
//! ```text
//! log10(p) = a - b / (t + c)            t = b / (a - log10(p)) - c
//! ```
//!
//! Wagner, with `tau = (tc - t) / tc` (this form keeps the accuracy of `tau` near `tc`;
//! `1 - t / tc` loses it):
//!
//! ```text
//! ln(p / pc) = (tc / t) (A tau + B tau^1.5 + C tau^2.5 + D tau^5)     (2.5-5 form)
//! ln(p / pc) = (tc / t) (A tau + B tau^1.5 + C tau^3 + D tau^6)       (3-6 form)
//! ```
//!
//! Each power is one call of `libm::pow`; the sum adds the terms from left to right; each term
//! is computed in the order shown, in `f64`. The tolerance factors of the fixtures were
//! measured for this order with a float mirror (`tools/oracle/formulas.py`).

use crate::error::{
    Error, at_most, finite, finite_array, invalid, positive, value, value_positive,
};
use crate::float::Float;

/// The vapor pressure by the Antoine equation, base 10: `p = 10^(a - b / (t + c))`.
///
/// `a`, `b`, `c` are the caller's coefficients; `t` and the result are in their units (for
/// example K and Pa, or degrees Celsius and mmHg).
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `a`, `b`, `c`, `t` (each not finite), then `t`
/// when `t + c` is not greater than 0. [`Error::NoValue`] when the result overflows or
/// underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor::antoine_pressure;
/// // test coefficients, not property data
/// let p = antoine_pressure(4.5_f64, 1500.0, -60.0, 360.0).unwrap();
/// assert!((p - 0.316_227_766_016_837_94).abs() < 1e-15); // 10^-0.5
/// ```
pub fn antoine_pressure<T: Float>(a: T, b: T, c: T, t: T) -> Result<T, Error> {
    let a = finite("a", a)?;
    let b = finite("b", b)?;
    let c = finite("c", c)?;
    let t = finite("t", t)?;
    let d = t + c;
    if d <= 0.0 {
        return Err(invalid("t", "t + c must be greater than 0"));
    }
    value_positive(libm::exp10(a - b / d))
}

/// The temperature at which the Antoine equation gives `p`: `t = b / (a - log10(p)) - c`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `a`, `b`, `c` (each not finite), `p` (not finite or
/// not greater than 0). [`Error::NoValue`] when `b / (a - log10(p))` is not greater than 0 (no
/// temperature with `t + c > 0` gives `p`) or the result is not a value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor::antoine_temperature;
/// let t = antoine_temperature(4.5_f64, 1500.0, -60.0, 0.316_227_766_016_837_94).unwrap();
/// assert!((t - 360.0).abs() < 1e-10);
/// ```
pub fn antoine_temperature<T: Float>(a: T, b: T, c: T, p: T) -> Result<T, Error> {
    let a = finite("a", a)?;
    let b = finite("b", b)?;
    let c = finite("c", c)?;
    let p = positive("p", p)?;
    let q = b / (a - libm::log10(p));
    if q.is_nan() || q <= 0.0 {
        return Err(Error::NoValue {
            reason: "no temperature of the Antoine equation gives this pressure",
        });
    }
    value(q - c)
}

/// The shared Wagner method: the exponents of the third and fourth terms are `e3` and `e4`.
fn wagner<T: Float>(coef: &[T; 4], tc: T, pc: T, t: T, e3: f64, e4: f64) -> Result<T, Error> {
    let [ca, cb, cc, cd] = finite_array("coef", coef)?;
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let tau = (tc - t) / tc;
    let s =
        ((ca * tau + cb * libm::pow(tau, 1.5)) + cc * libm::pow(tau, e3)) + cd * libm::pow(tau, e4);
    value_positive(pc * libm::exp((tc / t) * s))
}

/// The vapor pressure by the Wagner equation in the 2.5-5 form.
///
/// `coef` holds `[A, B, C, D]`; `tc` is the critical temperature and `pc` the critical
/// pressure; `t` is in the unit of `tc` (K) and the result in the unit of `pc`. At `t = tc`
/// the result is `pc`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `coef` (an entry not finite), `tc`, `pc`, `t` (not
/// finite or not greater than 0), then `t` when it is greater than `tc`. [`Error::NoValue`]
/// when the result overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor::wagner_pressure;
/// let coef = [-7.8_f64, 1.6, -2.1, -2.9]; // test coefficients, not property data
/// assert_eq!(wagner_pressure(&coef, 560.0, 4.5e6, 560.0).unwrap(), 4.5e6);
/// let p = wagner_pressure(&coef, 560.0, 4.5e6, 300.0).unwrap();
/// assert!(p > 1e3 && p < 1e5);
/// ```
pub fn wagner_pressure<T: Float>(coef: &[T; 4], tc: T, pc: T, t: T) -> Result<T, Error> {
    wagner(coef, tc, pc, t, 2.5, 5.0)
}

/// The vapor pressure by the Wagner equation in the 3-6 form.
///
/// The arguments, the result and the checks are those of [`wagner_pressure`]; the third and
/// fourth terms use `tau^3` and `tau^6`.
///
/// # Errors
///
/// As [`wagner_pressure`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor::wagner36_pressure;
/// let coef = [-7.8_f64, 1.6, -2.1, -2.9];
/// assert!(wagner36_pressure(&coef, 560.0, 4.5e6, 600.0).is_err());
/// ```
pub fn wagner36_pressure<T: Float>(coef: &[T; 4], tc: T, pc: T, t: T) -> Result<T, Error> {
    wagner(coef, tc, pc, t, 3.0, 6.0)
}
