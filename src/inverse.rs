//! The temperature for a given value: the inverse of the Wagner vapor pressure forms and of the
//! DIPPR forms 100, 101, 102, 104, 105, 106 and 107, with caller coefficients.
//!
//! The specification is in `spec/inverse.yaml` and the tests are in `tests/inverse.rs`.
//!
//! ```text
//! pub fn wagner_temperature<T: Float>(coef: &[T; 4], tc: T, pc: T, p: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn wagner36_temperature<T: Float>(coef: &[T; 4], tc: T, pc: T, p: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn dippr_100_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn dippr_101_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn dippr_102_temperature<T: Float>(c: &[T; 4], y: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn dippr_104_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn dippr_105_temperature<T: Float>(c: &[T; 4], y: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn dippr_106_temperature<T: Float>(c: &[T; 5], tc: T, y: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! pub fn dippr_107_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error>
//! ```
//!
//! Method (derived, no paper read): a forward function `f(t)` that is continuous and strictly
//! monotone on `[t_lo, t_hi]` takes each value between `f(t_lo)` and `f(t_hi)` exactly once
//! (intermediate value theorem). The module evaluates the present forward function (in `f64`) at
//! `N + 1` equally spaced points, `N = 64`. When the differences of consecutive values do not all
//! have one strict sign, the function is not monotone on the range (as far as the grid shows):
//! `NoValue`. When the target lies outside the values at the two ends: `NoValue`. Otherwise the
//! module bisects the grid interval that holds the target (sign change of `f(t) - y`) until the
//! interval is no longer split by `f64` (at most 200 steps). The result is the midpoint.
//! A forward function that gives an error at a grid point gives that error.
//!
//! Input rules, in this order: the coefficients (and `tc`), `y` finite, `t_lo` and `t_hi`
//! positive, `t_lo < t_hi`. The Wagner forms take `p` positive and need `t_hi <= tc`.

use crate::dippr::{dippr_100, dippr_101, dippr_102, dippr_104, dippr_105, dippr_106, dippr_107};
use crate::error::{Error, finite, invalid, positive, value};
use crate::float::Float;
use crate::vapor::{wagner_pressure, wagner36_pressure};

/// Number of grid intervals of the monotone check.
const GRID: u32 = 64;
/// Maximum bisection steps.
const STEPS: usize = 200;

/// Finds `t` in `[lo, hi]` with `f(t) = y` for a strictly monotone `f` (grid check).
fn solve<F: Fn(f64) -> Result<f64, Error>>(f: F, y: f64, lo: f64, hi: f64) -> Result<f64, Error> {
    let h = (hi - lo) / f64::from(GRID);
    let mut prev_t = lo;
    let mut prev = f(lo)?;
    let mut dir = 0_i8;
    let mut bracket = None;
    let mut k = 1;
    while k <= GRID {
        let t = if k == GRID { hi } else { lo + h * f64::from(k) };
        let v = f(t)?;
        let d = if v > prev {
            1_i8
        } else if v < prev {
            -1_i8
        } else {
            0_i8
        };
        if d == 0 || (dir != 0 && d != dir) {
            return Err(Error::NoValue {
                reason: "the function is not strictly monotone on the temperature range",
            });
        }
        dir = d;
        if bracket.is_none() && (prev - y) * (v - y) <= 0.0 {
            bracket = Some((prev_t, prev, t));
        }
        prev_t = t;
        prev = v;
        k += 1;
    }
    let Some((mut a, fa, mut b)) = bracket else {
        return Err(Error::NoValue {
            reason: "the value is outside the range of the function on the temperature range",
        });
    };
    let ga = fa - y;
    if ga == 0.0 {
        return Ok(a);
    }
    let mut n = 0;
    while n < STEPS {
        let m = f64::midpoint(a, b);
        if m <= a || m >= b {
            break;
        }
        let g = f(m)? - y;
        if g == 0.0 {
            return Ok(m);
        }
        if g * ga > 0.0 {
            a = m;
        } else {
            b = m;
        }
        n += 1;
    }
    Ok(f64::midpoint(a, b))
}

/// Checks the common arguments and returns `(y, t_lo, t_hi)`.
fn range<T: Float>(y: T, t_lo: T, t_hi: T) -> Result<(f64, f64, f64), Error> {
    let y = finite("y", y)?;
    let lo = positive("t_lo", t_lo)?;
    let hi = positive("t_hi", t_hi)?;
    if lo < hi {
        Ok((y, lo, hi))
    } else {
        Err(invalid("t_hi", "must be greater than t_lo"))
    }
}

/// Maps a forward result to `f64` for the solver.
fn to64<T: Float>(r: Result<T, Error>) -> Result<f64, Error> {
    r.map(Float::to_f64)
}

/// The shared Wagner inverse; `f` is the forward function.
fn wagner_inv<T: Float>(
    coef: &[T; 4],
    tc: T,
    pc: T,
    p: T,
    t_lo: T,
    t_hi: T,
    f: fn(&[f64; 4], f64, f64, f64) -> Result<f64, Error>,
) -> Result<T, Error> {
    let k = crate::error::finite_array("coef", coef)?;
    let tcv = positive("tc", tc)?;
    let pcv = positive("pc", pc)?;
    let pv = positive("p", p)?;
    let (_, lo, hi) = range(p, t_lo, t_hi)?;
    if hi > tcv {
        return Err(invalid("t_hi", "must not exceed the critical temperature"));
    }
    value(solve(|t| f(&k, tcv, pcv, t), pv, lo, hi)?)
}

/// The temperature for a vapor pressure by the Wagner equation in the 2.5-5 form.
///
/// # Usage
///
/// `coef`, `tc` (K) and `pc` are as for [`wagner_pressure`]; `p` is a pressure in the unit of
/// `pc`; `t_lo` and `t_hi` (K, `0 < t_lo < t_hi <= tc`) bound the search. The pressure must be
/// strictly monotone in `t` on the range (checked on a grid of 64 intervals) and `p` must lie
/// between the pressures at the two ends. The result `t` satisfies `wagner_pressure(.., t) = p`
/// to about `f64` accuracy of the root search.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `coef`, `tc`, `pc`, `p` (not finite or not greater
/// than 0), `t_lo`, `t_hi`, `t_hi <= t_lo`, `t_hi > tc`. [`Error::NoValue`] when the function is
/// not monotone on the range or the range holds no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::wagner_temperature;
/// use ricemath_chem_props::wagner_pressure;
/// let coef = [-7.8_f64, 1.6, -2.1, -2.9]; // test coefficients, not property data
/// let p = wagner_pressure(&coef, 560.0, 4.5e6, 400.0).unwrap();
/// let t = wagner_temperature(&coef, 560.0, 4.5e6, p, 300.0, 500.0).unwrap();
/// assert!((t - 400.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`wagner_pressure`]. For a 3-6 fit use [`wagner36_temperature`]. For an Antoine fit, [`antoine_temperature`](crate::antoine_temperature) gives the answer in one step. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`wagner36_temperature`]: the inverse of the 3-6 form.
/// - [`wagner_pressure`]: the forward function.
pub fn wagner_temperature<T: Float>(
    coef: &[T; 4],
    tc: T,
    pc: T,
    p: T,
    t_lo: T,
    t_hi: T,
) -> Result<T, Error> {
    wagner_inv(coef, tc, pc, p, t_lo, t_hi, |k, tc, pc, t| {
        to64(wagner_pressure(k, tc, pc, t))
    })
}

/// The temperature for a vapor pressure by the Wagner equation in the 3-6 form.
///
/// # Usage
///
/// As [`wagner_temperature`], with the coefficients of a 3-6 fit.
///
/// # Errors
///
/// As [`wagner_temperature`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::wagner36_temperature;
/// use ricemath_chem_props::wagner36_pressure;
/// let coef = [-7.8_f64, 1.6, -2.1, -2.9]; // test coefficients, not property data
/// let p = wagner36_pressure(&coef, 560.0, 4.5e6, 400.0).unwrap();
/// let t = wagner36_temperature(&coef, 560.0, 4.5e6, p, 300.0, 500.0).unwrap();
/// assert!((t - 400.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`wagner36_pressure`]. For a 2.5-5 fit use [`wagner_temperature`]. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`wagner_temperature`]: the inverse of the 2.5-5 form.
/// - [`wagner36_pressure`]: the forward function.
pub fn wagner36_temperature<T: Float>(
    coef: &[T; 4],
    tc: T,
    pc: T,
    p: T,
    t_lo: T,
    t_hi: T,
) -> Result<T, Error> {
    wagner_inv(coef, tc, pc, p, t_lo, t_hi, |k, tc, pc, t| {
        to64(wagner36_pressure(k, tc, pc, t))
    })
}

/// The temperature at which DIPPR form 100 has the value `y`.
///
/// # Usage
///
/// `c` holds the caller coefficients of the form; `y` is a value in the units of the form;
/// `t_lo` and `t_hi` (K, `0 < t_lo < t_hi`) bound the search. The form must be strictly
/// monotone in `t` on the range (checked on a grid of 64 intervals) and `y` must lie between
/// its values at the two ends.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `c`, `y` (not finite), `t_lo`, `t_hi` (not finite or
/// not greater than 0), `t_hi <= t_lo`; also the input errors of the forward function.
/// [`Error::NoValue`] when the form is not monotone on the range or the range holds no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::dippr_100_temperature;
/// use ricemath_chem_props::dippr::dippr_100;
/// // invented test coefficients, not property data
/// let c: [f64; 5] = [2.0, 0.5, 0.0, 0.0, 0.0];
/// let y = dippr_100(&c, 300.0).unwrap();
/// let t = dippr_100_temperature(&c, y, 200.0, 400.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`dippr_100`]. The forward function and its coefficients must be the same. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`dippr_100`]: the forward function.
pub fn dippr_100_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error> {
    let k = crate::error::finite_array("c", c)?;
    let (y, lo, hi) = range(y, t_lo, t_hi)?;
    value(solve(|t| to64(dippr_100::<f64>(&k, t)), y, lo, hi)?)
}

/// The temperature at which DIPPR form 101 has the value `y`.
///
/// # Usage
///
/// `c` holds the caller coefficients of the form; `y` is a value in the units of the form;
/// `t_lo` and `t_hi` (K, `0 < t_lo < t_hi`) bound the search. The form must be strictly
/// monotone in `t` on the range (checked on a grid of 64 intervals) and `y` must lie between
/// its values at the two ends.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `c`, `y` (not finite), `t_lo`, `t_hi` (not finite or
/// not greater than 0), `t_hi <= t_lo`; also the input errors of the forward function.
/// [`Error::NoValue`] when the form is not monotone on the range or the range holds no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::dippr_101_temperature;
/// use ricemath_chem_props::dippr::dippr_101;
/// // invented test coefficients, not property data
/// let c: [f64; 5] = [1.0, -100.0, 0.0, 0.0, 0.0];
/// let y = dippr_101(&c, 300.0).unwrap();
/// let t = dippr_101_temperature(&c, y, 200.0, 400.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`dippr_101`]. The forward function and its coefficients must be the same. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`dippr_101`]: the forward function.
pub fn dippr_101_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error> {
    let k = crate::error::finite_array("c", c)?;
    let (y, lo, hi) = range(y, t_lo, t_hi)?;
    value(solve(|t| to64(dippr_101::<f64>(&k, t)), y, lo, hi)?)
}

/// The temperature at which DIPPR form 102 has the value `y`.
///
/// # Usage
///
/// `c` holds the caller coefficients of the form; `y` is a value in the units of the form;
/// `t_lo` and `t_hi` (K, `0 < t_lo < t_hi`) bound the search. The form must be strictly
/// monotone in `t` on the range (checked on a grid of 64 intervals) and `y` must lie between
/// its values at the two ends.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `c`, `y` (not finite), `t_lo`, `t_hi` (not finite or
/// not greater than 0), `t_hi <= t_lo`; also the input errors of the forward function.
/// [`Error::NoValue`] when the form is not monotone on the range or the range holds no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::dippr_102_temperature;
/// use ricemath_chem_props::dippr::dippr_102;
/// // invented test coefficients, not property data
/// let c: [f64; 4] = [1.0, 1.0, 0.0, 0.0];
/// let y = dippr_102(&c, 300.0).unwrap();
/// let t = dippr_102_temperature(&c, y, 200.0, 400.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`dippr_102`]. The forward function and its coefficients must be the same. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`dippr_102`]: the forward function.
pub fn dippr_102_temperature<T: Float>(c: &[T; 4], y: T, t_lo: T, t_hi: T) -> Result<T, Error> {
    let k = crate::error::finite_array("c", c)?;
    let (y, lo, hi) = range(y, t_lo, t_hi)?;
    value(solve(|t| to64(dippr_102::<f64>(&k, t)), y, lo, hi)?)
}

/// The temperature at which DIPPR form 104 has the value `y`.
///
/// # Usage
///
/// `c` holds the caller coefficients of the form; `y` is a value in the units of the form;
/// `t_lo` and `t_hi` (K, `0 < t_lo < t_hi`) bound the search. The form must be strictly
/// monotone in `t` on the range (checked on a grid of 64 intervals) and `y` must lie between
/// its values at the two ends.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `c`, `y` (not finite), `t_lo`, `t_hi` (not finite or
/// not greater than 0), `t_hi <= t_lo`; also the input errors of the forward function.
/// [`Error::NoValue`] when the form is not monotone on the range or the range holds no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::dippr_104_temperature;
/// use ricemath_chem_props::dippr::dippr_104;
/// // invented test coefficients, not property data
/// let c: [f64; 5] = [1.0, 100.0, 0.0, 0.0, 0.0];
/// let y = dippr_104(&c, 300.0).unwrap();
/// let t = dippr_104_temperature(&c, y, 200.0, 400.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`dippr_104`]. The forward function and its coefficients must be the same. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`dippr_104`]: the forward function.
pub fn dippr_104_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error> {
    let k = crate::error::finite_array("c", c)?;
    let (y, lo, hi) = range(y, t_lo, t_hi)?;
    value(solve(|t| to64(dippr_104::<f64>(&k, t)), y, lo, hi)?)
}

/// The temperature at which DIPPR form 105 has the value `y`.
///
/// # Usage
///
/// `c` holds the caller coefficients of the form; `y` is a value in the units of the form;
/// `t_lo` and `t_hi` (K, `0 < t_lo < t_hi`) bound the search. The form must be strictly
/// monotone in `t` on the range (checked on a grid of 64 intervals) and `y` must lie between
/// its values at the two ends.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `c`, `y` (not finite), `t_lo`, `t_hi` (not finite or
/// not greater than 0), `t_hi <= t_lo`; also the input errors of the forward function.
/// [`Error::NoValue`] when the form is not monotone on the range or the range holds no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::dippr_105_temperature;
/// use ricemath_chem_props::dippr::dippr_105;
/// // invented test coefficients, not property data
/// let c: [f64; 4] = [1.0, 0.25, 600.0, 0.3];
/// let y = dippr_105(&c, 300.0).unwrap();
/// let t = dippr_105_temperature(&c, y, 200.0, 400.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`dippr_105`]. The forward function and its coefficients must be the same. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`dippr_105`]: the forward function.
pub fn dippr_105_temperature<T: Float>(c: &[T; 4], y: T, t_lo: T, t_hi: T) -> Result<T, Error> {
    let k = crate::error::finite_array("c", c)?;
    let (y, lo, hi) = range(y, t_lo, t_hi)?;
    value(solve(|t| to64(dippr_105::<f64>(&k, t)), y, lo, hi)?)
}

/// The temperature at which DIPPR form 107 has the value `y`.
///
/// # Usage
///
/// `c` holds the caller coefficients of the form; `y` is a value in the units of the form;
/// `t_lo` and `t_hi` (K, `0 < t_lo < t_hi`) bound the search. The form must be strictly
/// monotone in `t` on the range (checked on a grid of 64 intervals) and `y` must lie between
/// its values at the two ends.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `c`, `y` (not finite), `t_lo`, `t_hi` (not finite or
/// not greater than 0), `t_hi <= t_lo`; also the input errors of the forward function.
/// [`Error::NoValue`] when the form is not monotone on the range or the range holds no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::dippr_107_temperature;
/// use ricemath_chem_props::dippr::dippr_107;
/// // invented test coefficients, not property data
/// let c: [f64; 5] = [1.0, 100.0, 500.0, 0.0, 300.0];
/// let y = dippr_107(&c, 300.0).unwrap();
/// let t = dippr_107_temperature(&c, y, 200.0, 400.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`dippr_107`]. The forward function and its coefficients must be the same. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`dippr_107`]: the forward function.
pub fn dippr_107_temperature<T: Float>(c: &[T; 5], y: T, t_lo: T, t_hi: T) -> Result<T, Error> {
    let k = crate::error::finite_array("c", c)?;
    let (y, lo, hi) = range(y, t_lo, t_hi)?;
    value(solve(|t| to64(dippr_107::<f64>(&k, t)), y, lo, hi)?)
}

/// The temperature at which DIPPR form 106 has the value `y`.
///
/// # Usage
///
/// As the other DIPPR inverses; `tc` (K) is the critical temperature of the form and
/// `t_hi <= tc` is required.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `c`, `tc`, `y`, `t_lo`, `t_hi`, `t_hi <= t_lo`,
/// `t_hi > tc`. [`Error::NoValue`] when the form is not monotone on the range or the range holds
/// no root.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::inverse::dippr_106_temperature;
/// use ricemath_chem_props::dippr::dippr_106;
/// let c = [0.5_f64, 0.3, 0.0, 0.0, 0.0]; // invented test coefficients, not property data
/// let y = dippr_106(&c, 600.0, 300.0).unwrap();
/// let t = dippr_106_temperature(&c, 600.0, y, 200.0, 500.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`dippr_106`]. The forward function and its coefficients must be the same. Read about the [bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`dippr_106`]: the forward function.
pub fn dippr_106_temperature<T: Float>(
    c: &[T; 5],
    tc: T,
    y: T,
    t_lo: T,
    t_hi: T,
) -> Result<T, Error> {
    let k = crate::error::finite_array("c", c)?;
    let tcv = positive("tc", tc)?;
    let (y, lo, hi) = range(y, t_lo, t_hi)?;
    if hi > tcv {
        return Err(invalid("t_hi", "must not exceed the critical temperature"));
    }
    value(solve(|t| to64(dippr_106::<f64>(&k, tcv, t)), y, lo, hi)?)
}

#[rustfmt::skip]
#[path = "generated/inverse.rs"]
mod forms;
pub use forms::*;

use crate::uncertain::{Measured, Uncertain, UncertainError};

/// Independent first-order uncertainty of [`wagner_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::wagner_temperature_u, uncertain::Measured};
/// let r = wagner_temperature_u(&[-1.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(600.0, 0.01).unwrap(), Measured::new(1.0, 0.01).unwrap(), Measured::new(1.0, 0.01).unwrap(), 300.0, 600.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`wagner_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`wagner_temperature`] for the model, range and units.
pub fn wagner_temperature_u<T: Float>(coef: &[Measured<T>; 4], tc: Measured<T>, pc: Measured<T>, p: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner_temperature(&coef.map(|m| m.value()), tc.value(), pc.value(), p.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [coef[0], coef[1], coef[2], coef[3], tc, pc, p],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "p"],
        |x: &[f64; 7]| wagner_temperature(&[x[0], x[1], x[2], x[3]], x[4], x[5], x[6], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`wagner36_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::wagner36_temperature_u, uncertain::Measured};
/// let r = wagner36_temperature_u(&[-1.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(600.0, 0.01).unwrap(), Measured::new(1.0, 0.01).unwrap(), Measured::new(1.0, 0.01).unwrap(), 300.0, 600.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`wagner36_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`wagner36_temperature`] for the model, range and units.
pub fn wagner36_temperature_u<T: Float>(coef: &[Measured<T>; 4], tc: Measured<T>, pc: Measured<T>, p: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner36_temperature(&coef.map(|m| m.value()), tc.value(), pc.value(), p.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [coef[0], coef[1], coef[2], coef[3], tc, pc, p],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "p"],
        |x: &[f64; 7]| wagner36_temperature(&[x[0], x[1], x[2], x[3]], x[4], x[5], x[6], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_100_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::dippr_100_temperature_u, uncertain::Measured};
/// let r = dippr_100_temperature_u(&[0.0, 1.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(400.0, 0.01).unwrap(), 300.0, 500.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_100_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_100_temperature`] for the model, range and units.
pub fn dippr_100_temperature_u<T: Float>(c: &[Measured<T>; 5], y: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_100_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| dippr_100_temperature(&[x[0], x[1], x[2], x[3], x[4]], x[5], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_101_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::dippr_101_temperature_u, uncertain::Measured};
/// let r = dippr_101_temperature_u(&[0.0, 0.0, 1.0, 0.0, 1.0].map(Measured::exact), Measured::new(400.0, 0.01).unwrap(), 300.0, 500.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_101_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_101_temperature`] for the model, range and units.
pub fn dippr_101_temperature_u<T: Float>(c: &[Measured<T>; 5], y: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_101_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| dippr_101_temperature(&[x[0], x[1], x[2], x[3], x[4]], x[5], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_102_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::dippr_102_temperature_u, uncertain::Measured};
/// let r = dippr_102_temperature_u(&[1.0, 1.0, 0.0, 0.0].map(Measured::exact), Measured::new(400.0, 0.01).unwrap(), 300.0, 500.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_102_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_102_temperature`] for the model, range and units.
pub fn dippr_102_temperature_u<T: Float>(c: &[Measured<T>; 4], y: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_102_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], y],
        &["c.0", "c.1", "c.2", "c.3", "y"],
        |x: &[f64; 5]| dippr_102_temperature(&[x[0], x[1], x[2], x[3]], x[4], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_104_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::dippr_104_temperature_u, uncertain::Measured};
/// let r = dippr_104_temperature_u(&[0.0, 300.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(0.75, 0.01).unwrap(), 300.0, 600.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_104_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_104_temperature`] for the model, range and units.
pub fn dippr_104_temperature_u<T: Float>(c: &[Measured<T>; 5], y: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_104_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| dippr_104_temperature(&[x[0], x[1], x[2], x[3], x[4]], x[5], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_105_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::dippr_105_temperature_u, uncertain::Measured};
/// let r = dippr_105_temperature_u(&[4.0, 2.0, 600.0, 1.0].map(Measured::exact), Measured::new(1.5, 0.01).unwrap(), 100.0, 500.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_105_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_105_temperature`] for the model, range and units.
pub fn dippr_105_temperature_u<T: Float>(c: &[Measured<T>; 4], y: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_105_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], y],
        &["c.0", "c.1", "c.2", "c.3", "y"],
        |x: &[f64; 5]| dippr_105_temperature(&[x[0], x[1], x[2], x[3]], x[4], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_107_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::dippr_107_temperature_u, uncertain::Measured};
/// let r = dippr_107_temperature_u(&[0.0, 1.0, 1.0, 0.0, 1.0].map(Measured::exact), Measured::new(0.9, 0.01).unwrap(), 1.0, 10.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_107_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_107_temperature`] for the model, range and units.
pub fn dippr_107_temperature_u<T: Float>(c: &[Measured<T>; 5], y: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_107_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| dippr_107_temperature(&[x[0], x[1], x[2], x[3], x[4]], x[5], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`dippr_106_temperature`], in the plain result's units.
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
/// use ricemath_chem_props::{inverse::dippr_106_temperature_u, uncertain::Measured};
/// let r = dippr_106_temperature_u(&[2.0, 1.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(600.0, 0.01).unwrap(), Measured::new(1.0, 0.01).unwrap(), 200.0, 400.0).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_106_temperature`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_106_temperature`] for the model, range and units.
pub fn dippr_106_temperature_u<T: Float>(c: &[Measured<T>; 5], tc: Measured<T>, y: Measured<T>, t_lo: T, t_hi: T) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_106_temperature(&c.map(|m| m.value()), tc.value(), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], tc, y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "tc", "y"],
        |x: &[f64; 7]| dippr_106_temperature(&[x[0], x[1], x[2], x[3], x[4]], x[5], x[6], t_lo.to_f64(), t_hi.to_f64()).ok().map(|v| [v]))
}
