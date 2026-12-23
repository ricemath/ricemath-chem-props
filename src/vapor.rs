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

/// It tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine
/// numbers of the liquid.
///
/// The vapor pressure by the Antoine equation, base 10: `p = 10^(a - b / (t + c))`.
///
/// # Usage
///
/// Use this with base-10 coefficients; use [`antoine_temperature`] to find `t`
/// from pressure, or [`wagner_pressure`] with a Wagner fit and critical constants.
/// `a`, `b`, `c`, `t` must be finite and `t + c > 0`; negative `b` is allowed.
/// Temperature and pressure units follow the coefficients (e.g. K and Pa, or
/// degrees Celsius and mmHg). Do not mix units or use natural-log coefficients.
/// Stay within the caller's fit range; the crate checks no fit interval.
/// Prefer `f64` for pressures outside the normal `f32` range, especially near `t + c = 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `a`, `b`, `c`, `t` (each not finite), then `t`
/// when `t + c` is not greater than 0. [`Error::NoValue`] when the computed result
/// is not finite in the result type, or its rounded magnitude is below the type's
/// smallest normal value and the `f64` result is nonzero. `f64` underflow to 0 is accepted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::antoine_pressure;
/// // test coefficients, not property data
/// let p = antoine_pressure(4.5_f64, 1500.0, -60.0, 360.0).unwrap();
/// assert!((p - 0.316_227_766_016_837_94).abs() < 1e-15); // 10^-0.5
/// ```
///
/// # How it fits
///
/// Use [`antoine_temperature`] to go from a pressure back to a temperature. Use [`wagner_pressure`]
/// when you have a Wagner fit, or [`lee_kesler_pressure`](crate::lee_kesler_pressure) when you know
/// only the critical point and the acentric factor. [`record_eval`](crate::record_eval) calls this
/// function for a loaded Antoine record. Read more: [Antoine
/// equation](https://en.wikipedia.org/wiki/Antoine_equation).
///
/// # See also
///
/// - [`antoine_temperature`]: invert the same base-10 fit.
/// - [`wagner_pressure`]: use a Wagner 2.5-5 fit with critical constants.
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

/// It tells you at which temperature a liquid has a given vapor pressure. It is the reverse of
/// [`antoine_pressure`]. You need the same three Antoine numbers.
///
/// The temperature at which the Antoine equation gives `p`: `t = b / (a - log10(p)) - c`.
///
/// # Usage
///
/// Use this to invert a base-10 Antoine fit; use [`antoine_pressure`] for pressure
/// at a known temperature. Coefficients must be finite and `p` finite and positive.
/// Pressure must use the fit's pressure unit; the result uses its temperature unit.
/// A solution requires `b / (a - log10(p)) > 0` and must lie in the caller's fit range.
/// Avoid `p` near `10^a`, where the denominator approaches 0, and natural-log coefficients.
/// Prefer `f64` when the result is outside the normal `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `a`, `b`, `c` (each not finite), `p` (not finite or
/// not greater than 0). [`Error::NoValue`] when `b / (a - log10(p))` is not greater than 0 (no
/// temperature with `t + c > 0` gives `p`), the computation produces NaN, or the
/// result is not finite in the result type or has a rounded magnitude below its
/// smallest normal value while the `f64` result is nonzero. A `f64` result of 0 is accepted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::antoine_temperature;
/// use ricemath_chem_props::antoine_pressure;
/// // Test coefficients, not property data; pressure uses the fit's units.
/// let p = antoine_pressure(4.5_f64, 1500.0, -60.0, 360.0).unwrap();
/// let t = antoine_temperature(4.5_f64, 1500.0, -60.0, p).unwrap();
/// assert!((t - 360.0).abs() <= 256.0 * f64::EPSILON * 360.0);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`antoine_pressure`] and uses the same three numbers. For a Wagner or DIPPR
/// fit, use [`wagner_temperature`](crate::inverse::wagner_temperature) or
/// [`dippr_101_temperature`](crate::inverse::dippr_101_temperature) instead. Read more: [Antoine
/// equation](https://en.wikipedia.org/wiki/Antoine_equation).
///
/// # See also
///
/// - [`antoine_pressure`]: evaluate pressure with the same coefficients.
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

/// It tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use
/// it when you have a Wagner fit and not an Antoine fit.
///
/// The vapor pressure by the Wagner equation in the 2.5-5 form.
///
/// # Usage
///
/// Use this with a 2.5-5 fit; use [`wagner36_pressure`] for a 3-6 fit, or
/// [`antoine_pressure`] when supplied Antoine coefficients instead.
/// `coef` holds finite, dimensionless `[A, B, C, D]`; `tc` and `pc` must be finite
/// and positive. Temperatures `t` and `tc` are in K with `0 < t <= tc`.
/// The result uses the unit of `pc` (normally Pa); at `t = tc` it is `pc`.
/// Do not use Celsius or evaluate above `tc`. Prefer `f64` for low-temperature
/// pressures below the normal `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `coef` (an entry not finite), `tc`, `pc`, `t` (not
/// finite or not greater than 0), then `t` when it is greater than `tc`. [`Error::NoValue`]
/// when the computed result is not finite in the result type, or its rounded
/// magnitude is below the type's smallest normal value and the `f64` result is
/// nonzero. `f64` underflow to 0 is accepted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::wagner_pressure;
/// let coef = [-7.8_f64, 1.6, -2.1, -2.9]; // test coefficients, not property data
/// assert_eq!(wagner_pressure(&coef, 560.0, 4.5e6, 560.0).unwrap(), 4.5e6);
/// let p = wagner_pressure(&coef, 560.0, 4.5e6, 300.0).unwrap();
/// assert!(p > 1e3 && p < 1e5);
/// ```
///
/// # How it fits
///
/// Use [`wagner36_pressure`] when your fit has the powers 3 and 6 and not 2.5 and 5. Never swap the
/// numbers of the two forms. Use [`antoine_pressure`] when you have an Antoine fit, and
/// [`wagner_temperature`](crate::inverse::wagner_temperature) to find the temperature for a given
/// pressure. Read more about the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure).
///
/// # See also
///
/// - [`wagner36_pressure`]: use the 3-6 exponents with their own fitted coefficients.
/// - [`antoine_pressure`]: use a base-10 Antoine fit without critical constants.
pub fn wagner_pressure<T: Float>(coef: &[T; 4], tc: T, pc: T, t: T) -> Result<T, Error> {
    wagner(coef, tc, pc, t, 2.5, 5.0)
}

/// It tells you the vapor pressure from the critical point and four Wagner numbers of the second
/// form. Use it when your Wagner fit is of the 3-6 form.
///
/// The vapor pressure by the Wagner equation in the 3-6 form.
///
/// # Usage
///
/// Use this with a 3-6 fit (`tau^3`, `tau^6` in the last terms); use
/// [`wagner_pressure`] with a 2.5-5 fit. Do not interchange their coefficients.
/// `coef` holds finite, dimensionless `[A, B, C, D]`; `tc` and `pc` must be finite
/// and positive. Temperatures `t` and `tc` are in K with `0 < t <= tc`.
/// The result uses the unit of `pc` (normally Pa); at `t = tc` it is `pc`.
/// Do not use Celsius or evaluate above `tc`. Prefer `f64` for low-temperature
/// pressures below the normal `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `coef` (an entry not finite), `tc`,
/// `pc`, `t` (not finite or not greater than 0), then `t` when greater than `tc`.
/// [`Error::NoValue`] when the computed result is not finite in the result type,
/// or its rounded magnitude is below the type's smallest normal value and the
/// `f64` result is nonzero. `f64` underflow to 0 is accepted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::wagner36_pressure;
/// let coef = [-7.8_f64, 1.6, -2.1, -2.9]; // test coefficients, not property data
/// assert_eq!(wagner36_pressure(&coef, 560.0, 4.5e6, 560.0).unwrap(), 4.5e6);
/// ```
///
/// # How it fits
///
/// It is the partner of [`wagner_pressure`]. The reverse function is
/// [`wagner36_temperature`](crate::inverse::wagner36_temperature). [`antoine_pressure`] is the
/// choice when your source gives Antoine numbers. Read more about the [vapor
/// pressure](https://en.wikipedia.org/wiki/Vapor_pressure).
///
/// # See also
///
/// - [`wagner_pressure`]: use the 2.5-5 exponents with their own fitted coefficients.
/// - [`antoine_pressure`]: use a base-10 Antoine fit without critical constants.
pub fn wagner36_pressure<T: Float>(coef: &[T; 4], tc: T, pc: T, t: T) -> Result<T, Error> {
    wagner(coef, tc, pc, t, 3.0, 6.0)
}
