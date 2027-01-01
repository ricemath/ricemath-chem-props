//! The DIPPR equation forms 100, 101, 102, 104, 105, 106 and 107 with caller coefficients.
//!
//! Status: implemented. Row `DIPPR-EQUATION-FORMS` writes this module and its test file `tests/dippr.rs`, and sets
//! `status: implemented` in `spec/dippr.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn dippr_100<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! pub fn dippr_101<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! pub fn dippr_102<T: Float>(c: &[T; 4], t: T) -> Result<T, Error>
//! pub fn dippr_104<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! pub fn dippr_105<T: Float>(c: &[T; 4], t: T) -> Result<T, Error>
//! pub fn dippr_106<T: Float>(c: &[T; 5], tc: T, t: T) -> Result<T, Error>
//! pub fn dippr_107<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! ```
//!
//! `c` holds the coefficients `[A, B, C, D, E]` (or `[A, B, C, D]`) in the caller's units; `t` is
//! the temperature in K. The crate holds no DIPPR coefficients (they are licensed data: scope cut
//! 1 of `PLAN.md`); the caller loads its own.
//!
//! Input rules, in this order: `c` with `finite_array("c", c)`; `dippr_105`: `c[1] > 0` and
//! `c[2] > 0`, else `invalid("c", ..)`; `dippr_107`: `c[2] > 0` and `c[4] > 0`, else
//! `invalid("c", ..)`; `dippr_106`: `tc` `positive`; `t` `positive`; then `dippr_105`:
//! `at_most("t", t, c[2])`, `dippr_106`: `at_most("t", t, tc)`. Destructure the array
//! (`let [a, b, cc, d, e] = finite_array("c", c)?;`): library code may not index.
//!
//! Method:
//!
//! ```text
//! 100: (((E t + D) t + C) t + B) t + A
//! 101: exp(((A + B / t) + C ln t) + D pow(t, E))
//! 102: (A pow(t, B)) / ((1 + C / t) + D / (t t))
//! 104: (((A + B / t) + C / t3) + D / t8) + E / t9,  t3 = (t t) t, t8 = (t3 t3)(t t), t9 = t8 t
//! 105: A / pow(B, 1 + pow(w, D)),  w = (C - t) / C
//! 106: A pow(w, e),  w = (tc - t) / tc, tr = t / tc, tr2 = tr tr, e = ((B + C tr) + D tr2) + E (tr2 tr)
//! 107: (A + B (u / sinh u)^2) + D (v / cosh v)^2,  u = C / t, v = E / t, x^2 = x * x
//! ```
//!
//! Results: `dippr_101` through `value_positive`; the others through `value` (the sign of `A`
//! is the caller's). An overflow of `sinh` or `cosh` gives the limit 0 of the ratio.
//!
//! Fixture layout: case field `c` (and `tc` for 106), column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, at_most, finite_array, invalid, positive, value, value_positive};
use crate::float::Float;

// only a paid standard; closed by the owner's decision of 2026-12-25
/// Form 100: `A + B t + C t^2 + D t^3 + E t^4`, evaluated in Horner order.
///
/// `c` holds caller coefficients; `t` is in K and the result uses their units.
///
/// # Usage
///
/// Supply coefficients in form order and a temperature within their fitted range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `c`, then nonfinite or nonpositive `t`.
/// [`Error::NoValue`] for a result outside the type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr::dippr_100;
/// // Invented test coefficients, not property data.
/// let y = dippr_100(&[2.0_f64, 0.5, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!((y - 152.0).abs() <= f64::EPSILON * 152.0);
/// ```
///
/// # How it fits
///
/// Use [`dippr_100_batch`](crate::dippr_100_batch) for many temperatures, and [`dippr_100_temperature`](crate::inverse::dippr_100_temperature) to find the temperature for a value. [`record_eval`](crate::record_eval) calls this function for records of the form `dippr100`. Read about the [polynomial](https://en.wikipedia.org/wiki/Polynomial).
///
/// # See also
///
/// [`dippr_101`] for a related calculation.
pub fn dippr_100<T: Float>(c: &[T; 5], t: T) -> Result<T, Error> {
    let [a, b, cc, d, e] = finite_array("c", c)?;
    let t = positive("t", t)?;
    value((((e * t + d) * t + cc) * t + b) * t + a)
}

// only a paid standard; closed by the owner's decision of 2026-12-25
/// Form 101: `exp(A + B/t + C ln(t) + D t^E)`.
///
/// `c` holds caller coefficients; `t` is in K and the result uses their units.
///
/// # Usage
///
/// Supply coefficients in form order and a temperature within their fitted range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `c`, then nonfinite or nonpositive `t`.
/// [`Error::NoValue`] for a result outside the type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr::dippr_101;
/// // Invented inputs, not property data.
/// let value = dippr_101(&[1.0_f64, 0.0, 0.0, 0.0, 1.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`dippr_101_temperature`](crate::inverse::dippr_101_temperature) to find the temperature for a given value. For vapor pressure you can also use [`antoine_pressure`](crate::antoine_pressure) or [`wagner_pressure`](crate::wagner_pressure), if your source gives those numbers. Read about the [viscosity](https://en.wikipedia.org/wiki/Viscosity).
///
/// # See also
///
/// [`dippr_102`] for a related calculation.
pub fn dippr_101<T: Float>(c: &[T; 5], t: T) -> Result<T, Error> {
    let [a, b, cc, d, e] = finite_array("c", c)?;
    let t = positive("t", t)?;
    value_positive(libm::exp(
        ((a + b / t) + cc * libm::log(t)) + d * libm::pow(t, e),
    ))
}

// only a paid standard; closed by the owner's decision of 2026-12-25
/// Form 102: `A t^B / (1 + C/t + D/t^2)`.
///
/// `c` holds caller coefficients; `t` is in K and the result uses their units.
///
/// # Usage
///
/// Supply coefficients in form order and a temperature within their fitted range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `c`, then nonfinite or nonpositive `t`.
/// [`Error::NoValue`] for a result outside the type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr::dippr_102;
/// // Invented inputs, not property data.
/// let value = dippr_102(&[1.0_f64, 0.5, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`dippr_102_temperature`](crate::inverse::dippr_102_temperature) for the reverse. For a gas you can also estimate viscosity with [`chapman_enskog_viscosity`](crate::chapman_enskog_viscosity) when you have no fit. Read about the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity).
///
/// # See also
///
/// [`dippr_104`] for a related calculation.
pub fn dippr_102<T: Float>(c: &[T; 4], t: T) -> Result<T, Error> {
    let [a, b, cc, d] = finite_array("c", c)?;
    let t = positive("t", t)?;
    value((a * libm::pow(t, b)) / ((1.0 + cc / t) + d / (t * t)))
}

// only a paid standard; closed by the owner's decision of 2026-12-25
/// Form 104: `A + B/t + C/t^3 + D/t^8 + E/t^9`.
///
/// `c` holds caller coefficients; `t` is in K and the result uses their units.
///
/// # Usage
///
/// Supply coefficients in form order and a temperature within their fitted range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `c`, then nonfinite or nonpositive `t`.
/// [`Error::NoValue`] for a result outside the type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr::dippr_104;
/// // Invented inputs, not property data.
/// let value = dippr_104(&[1.0_f64, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`dippr_104_temperature`](crate::inverse::dippr_104_temperature) for the reverse. [`dippr_100`] is the form with positive powers. Read about the [second virial coefficient](https://en.wikipedia.org/wiki/Virial_expansion).
///
/// # See also
///
/// [`dippr_105`] for a related calculation.
pub fn dippr_104<T: Float>(c: &[T; 5], t: T) -> Result<T, Error> {
    let [a, b, cc, d, e] = finite_array("c", c)?;
    let t = positive("t", t)?;
    let t3 = (t * t) * t;
    let t8 = (t3 * t3) * (t * t);
    let t9 = t8 * t;
    value((((a + b / t) + cc / t3) + d / t8) + e / t9)
}

// only a paid standard; closed by the owner's decision of 2026-12-25
/// Form 105: `A / B^(1 + ((C - t)/C)^D)`.
///
/// `c` holds caller coefficients; `t` and `C` are in K, and the result uses their units.
///
/// # Usage
///
/// Supply coefficients in form order and a temperature within their fitted range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `c`, then `B <= 0` or `C <= 0`, then
/// nonfinite or nonpositive `t`, then `t > C`.
/// [`Error::NoValue`] for a result outside the type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr::dippr_105;
/// // Invented inputs, not property data.
/// let value = dippr_105(&[1.0_f64, 2.0, 600.0, 0.3], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`dippr_105_temperature`](crate::inverse::dippr_105_temperature) for the reverse. [`rackett_volume`](crate::rackett_volume) and [`costald_volume`](crate::costald_volume) give a molar volume, not a density, from the critical point.
///
/// # See also
///
/// [`dippr_106`] for a related calculation.
pub fn dippr_105<T: Float>(c: &[T; 4], t: T) -> Result<T, Error> {
    let [a, b, cc, d] = finite_array("c", c)?;
    if b <= 0.0 || cc <= 0.0 {
        return Err(invalid("c", "B and C must be greater than 0"));
    }
    let t = at_most("t", positive("t", t)?, cc)?;
    let w = (cc - t) / cc;
    value(a / libm::pow(b, 1.0 + libm::pow(w, d)))
}

// only a paid standard; closed by the owner's decision of 2026-12-25
/// Form 106: `A w^(B + C tr + D tr^2 + E tr^3)`, `w = (tc - t)/tc`, `tr = t/tc`.
///
/// `c` holds caller coefficients; `tc` and `t` are in K, and the result uses their units.
///
/// # Usage
///
/// Supply coefficients in form order and a temperature within their fitted range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `c`, then nonfinite or nonpositive `tc`, then
/// nonfinite or nonpositive `t`, then `t > tc`.
/// [`Error::NoValue`] for a result outside the type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr::dippr_106;
/// // Invented inputs, not property data.
/// let value = dippr_106(&[2.0_f64, 0.5, 0.0, 0.0, 0.0], 600.0, 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`dippr_106_temperature`](crate::inverse::dippr_106_temperature) for the reverse. [`watson_enthalpy`](crate::watson_enthalpy) and [`pitzer_enthalpy`](crate::pitzer_enthalpy) are estimates of the same property when you have no fit. Read about the [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization).
///
/// # See also
///
/// [`dippr_107`] for a related calculation.
pub fn dippr_106<T: Float>(c: &[T; 5], tc: T, t: T) -> Result<T, Error> {
    let [a, b, cc, d, e] = finite_array("c", c)?;
    let tc = positive("tc", tc)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let w = (tc - t) / tc;
    let tr = t / tc;
    let tr2 = tr * tr;
    let exponent = ((b + cc * tr) + d * tr2) + e * (tr2 * tr);
    value(a * libm::pow(w, exponent))
}

// only a paid standard; closed by the owner's decision of 2026-12-25
/// Form 107: `A + B (u/sinh(u))^2 + D (v/cosh(v))^2`, `u = C/t`, `v = E/t`.
///
/// `c` holds caller coefficients; `t` is in K and the result uses their units.
/// Overflow of either hyperbolic function gives the zero limit of its ratio.
///
/// # Usage
///
/// Supply coefficients in form order and a temperature within their fitted range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `c`, then `C <= 0` or `E <= 0`, then
/// nonfinite or nonpositive `t`.
/// [`Error::NoValue`] for a result outside the type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr::dippr_107;
/// // Invented inputs, not property data.
/// let value = dippr_107(&[1.0_f64, 1.0, 1.0, 1.0, 1.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`dippr_107_temperature`](crate::inverse::dippr_107_temperature) for the reverse. [`nasa7_cp_r`](crate::nasa7_cp_r), [`nasa9_cp_r`](crate::nasa9_cp_r) and [`shomate_cp`](crate::shomate_cp) give the same property from other kinds of fit. Read about the [sinh and cosh](https://en.wikipedia.org/wiki/Hyperbolic_functions).
///
/// # See also
///
/// [`dippr_100`] for a related calculation.
pub fn dippr_107<T: Float>(c: &[T; 5], t: T) -> Result<T, Error> {
    let [a, b, cc, d, e] = finite_array("c", c)?;
    if cc <= 0.0 || e <= 0.0 {
        return Err(invalid("c", "C and E must be greater than 0"));
    }
    let t = positive("t", t)?;
    let u = cc / t;
    let v = e / t;
    let sh = libm::sinh(u);
    let ch = libm::cosh(v);
    let r = if sh.is_infinite() { 0.0 } else { u / sh };
    let s = if ch.is_infinite() { 0.0 } else { v / ch };
    value((a + b * (r * r)) + d * (s * s))
}

#[rustfmt::skip]
#[path = "generated/dippr.rs"]
mod forms;
pub use forms::*;

use crate::uncertain::{Measured, Uncertain, UncertainError};

/// Independent first-order uncertainty of [`dippr_100`], in the plain result's units.
///
/// # Usage
/// Supply a measured number for each coefficient and physical input. Zero deviation is exact.
/// Solver bounds, when present, remain plain settings. Correlations are not represented.
///
/// Precision: the nominal value is the plain call bit for bit; slopes use converged central
/// differences in f64, then the standard deviation rounds to T. This is a local linear estimate.
///
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// input has no single finite slope or the standard deviation cannot be represented.
/// A range boundary within two standard deviations gives a near-limit warning.
///
/// # Examples
/// ```
/// use ricemath_chem_props::{dippr::dippr_100_u, uncertain::Measured};
/// let r = dippr_100_u(&[2.0_f64, 0.5, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_100`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_100`] for the model, range and units.
pub fn dippr_100_u<T: Float>(c: &[Measured<T>; 5], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_100(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| dippr_100(&[x[0], x[1], x[2], x[3], x[4]], x[5]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_101`], in the plain result's units.
///
/// # Usage
/// Supply a measured number for each coefficient and physical input. Zero deviation is exact.
/// Solver bounds, when present, remain plain settings. Correlations are not represented.
///
/// Precision: the nominal value is the plain call bit for bit; slopes use converged central
/// differences in f64, then the standard deviation rounds to T. This is a local linear estimate.
///
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// input has no single finite slope or the standard deviation cannot be represented.
/// A range boundary within two standard deviations gives a near-limit warning.
///
/// # Examples
/// ```
/// use ricemath_chem_props::{dippr::dippr_101_u, uncertain::Measured};
/// let r = dippr_101_u(&[1.0_f64, 0.0, 0.0, 0.0, 1.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_101`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_101`] for the model, range and units.
pub fn dippr_101_u<T: Float>(c: &[Measured<T>; 5], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_101(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| dippr_101(&[x[0], x[1], x[2], x[3], x[4]], x[5]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_102`], in the plain result's units.
///
/// # Usage
/// Supply a measured number for each coefficient and physical input. Zero deviation is exact.
/// Solver bounds, when present, remain plain settings. Correlations are not represented.
///
/// Precision: the nominal value is the plain call bit for bit; slopes use converged central
/// differences in f64, then the standard deviation rounds to T. This is a local linear estimate.
///
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// input has no single finite slope or the standard deviation cannot be represented.
/// A range boundary within two standard deviations gives a near-limit warning.
///
/// # Examples
/// ```
/// use ricemath_chem_props::{dippr::dippr_102_u, uncertain::Measured};
/// let r = dippr_102_u(&[1.0_f64, 0.5, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_102`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_102`] for the model, range and units.
pub fn dippr_102_u<T: Float>(c: &[Measured<T>; 4], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_102(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], t],
        &["c.0", "c.1", "c.2", "c.3", "t"],
        |x: &[f64; 5]| dippr_102(&[x[0], x[1], x[2], x[3]], x[4]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_104`], in the plain result's units.
///
/// # Usage
/// Supply a measured number for each coefficient and physical input. Zero deviation is exact.
/// Solver bounds, when present, remain plain settings. Correlations are not represented.
///
/// Precision: the nominal value is the plain call bit for bit; slopes use converged central
/// differences in f64, then the standard deviation rounds to T. This is a local linear estimate.
///
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// input has no single finite slope or the standard deviation cannot be represented.
/// A range boundary within two standard deviations gives a near-limit warning.
///
/// # Examples
/// ```
/// use ricemath_chem_props::{dippr::dippr_104_u, uncertain::Measured};
/// let r = dippr_104_u(&[1.0_f64, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_104`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_104`] for the model, range and units.
pub fn dippr_104_u<T: Float>(c: &[Measured<T>; 5], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_104(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| dippr_104(&[x[0], x[1], x[2], x[3], x[4]], x[5]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_105`], in the plain result's units.
///
/// # Usage
/// Supply a measured number for each coefficient and physical input. Zero deviation is exact.
/// Solver bounds, when present, remain plain settings. Correlations are not represented.
///
/// Precision: the nominal value is the plain call bit for bit; slopes use converged central
/// differences in f64, then the standard deviation rounds to T. This is a local linear estimate.
///
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// input has no single finite slope or the standard deviation cannot be represented.
/// A range boundary within two standard deviations gives a near-limit warning.
///
/// # Examples
/// ```
/// use ricemath_chem_props::{dippr::dippr_105_u, uncertain::Measured};
/// let r = dippr_105_u(&[1.0_f64, 2.0, 600.0, 0.3].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_105`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_105`] for the model, range and units.
pub fn dippr_105_u<T: Float>(c: &[Measured<T>; 4], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_105(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], t],
        &["c.0", "c.1", "c.2", "c.3", "t"],
        |x: &[f64; 5]| dippr_105(&[x[0], x[1], x[2], x[3]], x[4]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_106`], in the plain result's units.
///
/// # Usage
/// Supply a measured number for each coefficient and physical input. Zero deviation is exact.
/// Solver bounds, when present, remain plain settings. Correlations are not represented.
///
/// Precision: the nominal value is the plain call bit for bit; slopes use converged central
/// differences in f64, then the standard deviation rounds to T. This is a local linear estimate.
///
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// input has no single finite slope or the standard deviation cannot be represented.
/// A range boundary within two standard deviations gives a near-limit warning.
///
/// # Examples
/// ```
/// use ricemath_chem_props::{dippr::dippr_106_u, uncertain::Measured};
/// let r = dippr_106_u(&[2.0_f64, 0.5, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(600.0, 0.01).unwrap(), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_106`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_106`] for the model, range and units.
pub fn dippr_106_u<T: Float>(c: &[Measured<T>; 5], tc: Measured<T>, t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_106(&c.map(|m| m.value()), tc.value(), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], tc, t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "tc", "t"],
        |x: &[f64; 7]| dippr_106(&[x[0], x[1], x[2], x[3], x[4]], x[5], x[6]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_107`], in the plain result's units.
///
/// # Usage
/// Supply a measured number for each coefficient and physical input. Zero deviation is exact.
/// Solver bounds, when present, remain plain settings. Correlations are not represented.
///
/// Precision: the nominal value is the plain call bit for bit; slopes use converged central
/// differences in f64, then the standard deviation rounds to T. This is a local linear estimate.
///
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// input has no single finite slope or the standard deviation cannot be represented.
/// A range boundary within two standard deviations gives a near-limit warning.
///
/// # Examples
/// ```
/// use ricemath_chem_props::{dippr::dippr_107_u, uncertain::Measured};
/// let r = dippr_107_u(&[1.0_f64, 1.0, 1.0, 1.0, 1.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_107`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_107`] for the model, range and units.
pub fn dippr_107_u<T: Float>(c: &[Measured<T>; 5], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_107(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| dippr_107(&[x[0], x[1], x[2], x[3], x[4]], x[5]).ok().map(|v| [v]))
}
