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
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, lin_sd, near, run_propagate,
    run_u,
};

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
/// Use [`antoine_temperature`] to go from a pressure back to a temperature. Use [`wagner_pressure`] when you have a Wagner fit, or [`lee_kesler_pressure`](crate::lee_kesler_pressure) when you know only the critical point and the acentric factor. [`record_eval`](crate::record_eval) calls this function for a loaded Antoine record. Read about the [Antoine equation](https://en.wikipedia.org/wiki/Antoine_equation).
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
/// It is the reverse of [`antoine_pressure`] and uses the same three numbers. For a Wagner or DIPPR fit, use [`wagner_temperature`](crate::inverse::wagner_temperature) or [`dippr_101_temperature`](crate::inverse::dippr_101_temperature) instead. Read about the [Antoine equation](https://en.wikipedia.org/wiki/Antoine_equation).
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
/// Use [`wagner36_pressure`] when your fit has the powers 3 and 6 and not 2.5 and 5. Never swap the numbers of the two forms. Use [`antoine_pressure`] when you have an Antoine fit, and [`wagner_temperature`](crate::inverse::wagner_temperature) to find the temperature for a given pressure. Read about the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29).
///
/// # See also
///
/// - [`wagner36_pressure`]: use the 3-6 exponents with their own fitted coefficients.
/// - [`antoine_pressure`]: use a base-10 Antoine fit without critical constants.
pub fn wagner_pressure<T: Float>(coef: &[T; 4], tc: T, pc: T, t: T) -> Result<T, Error> {
    wagner(coef, tc, pc, t, 2.5, 5.0)
}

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
/// It is the partner of [`wagner_pressure`]. The reverse function is [`wagner36_temperature`](crate::inverse::wagner36_temperature). [`antoine_pressure`] is the choice when your source gives Antoine numbers.
///
/// # See also
///
/// - [`wagner_pressure`]: use the 2.5-5 exponents with their own fitted coefficients.
/// - [`antoine_pressure`]: use a base-10 Antoine fit without critical constants.
pub fn wagner36_pressure<T: Float>(coef: &[T; 4], tc: T, pc: T, t: T) -> Result<T, Error> {
    wagner(coef, tc, pc, t, 3.0, 6.0)
}

fn grad_antoine_pressure(x: [f64; 4]) -> [f64; 4] {
    let [a, b, c, t] = x;
    let d = t + c;
    let p = libm::exp10(a - b / d);
    let k = p * core::f64::consts::LN_10;
    [k, -k / d, (k * b) / (d * d), (k * b) / (d * d)]
}

fn limits_antoine_pressure(x: [f64; 4], u: [f64; 4], r: [[f64; 4]; 4]) -> Limits {
    let ([_, _, x2, x3], [_, _, _, u3]) = (x, u);
    let sd_d = lin_sd(&[0.0, 0.0, 1.0, 1.0], u, r);
    Limits {
        warning: (near(x3, u3, 0.0, f64::INFINITY) || near(x3 + x2, sd_d, 0.0, f64::INFINITY))
            .then_some("t"),
        pole: None,
    }
}

const ANTOINE_PRESSURE_SPEC: Spec<4> = Spec {
    names: ["a", "b", "c", "t"],
    noslope: [
        "the slope for input `a` is not finite here",
        "the slope for input `b` is not finite here",
        "the slope for input `c` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_antoine_pressure,
    limits: limits_antoine_pressure,
};

/// Uncertain form of [`antoine_pressure`]: vapor pressure in the unit of the fit
///
/// # Usage
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names `t` when `t` or `t + c` is within 2 standard deviations of 0. See
/// `docs/uncertainty-scope.md` for the limits.
/// # Errors
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::BadStdDev`] for a bad
/// standard deviation.
/// # Examples
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::vapor::antoine_pressure_u;
/// // Invented inputs, not property data.
/// let r = antoine_pressure_u(
///     Measured::new(5.0, 0.01).unwrap(),
///     Measured::new(1200.0, 5.0).unwrap(),
///     Measured::new(-40.0, 0.5).unwrap(),
///     Measured::new(350.0, 0.5).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # How it fits
/// [`antoine_pressure_propagate`] for arrays, correlation and the gradient.
/// # See also
/// [`antoine_pressure_propagate`] for arrays, correlation and the gradient.
pub fn antoine_pressure_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &ANTOINE_PRESSURE_SPEC,
        antoine_pressure(a.value(), b.value(), c.value(), t.value()),
        [a, b, c, t],
    )
}

/// Lower-level form of [`antoine_pressure_u`]: arrays of values and standard deviations, an
/// optional correlation matrix, and the full gradient (also of an exact input).
/// # Usage
/// `r` is the correlation matrix (identity when `None`).
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`].
/// # Examples
/// ```
/// use ricemath_chem_props::vapor::antoine_pressure_propagate;
/// // Invented inputs, not property data.
/// let p = antoine_pressure_propagate([5.0, 1200.0, -40.0, 350.0], [0.01, 5.0, 0.5, 0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
/// # How it fits
/// [`antoine_pressure_u`] for the form with one measured number per input.
/// # See also
/// [`antoine_pressure_u`] for the form with one measured number per input.
pub fn antoine_pressure_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &ANTOINE_PRESSURE_SPEC,
        antoine_pressure(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

fn grad_antoine_temperature(x: [f64; 4]) -> [f64; 4] {
    let [a, b, _c, p] = x;
    let s = a - libm::log10(p);
    let q = b / s;
    [
        -q / s,
        1.0 / s,
        -1.0,
        q / (s * p * core::f64::consts::LN_10),
    ]
}

fn limits_antoine_temperature(x: [f64; 4], u: [f64; 4], r: [[f64; 4]; 4]) -> Limits {
    let ([x0, x1, _, x3], [_, u1, _, u3]) = (x, u);
    let s = x0 - libm::log10(x3);
    let sd_s = lin_sd(
        &[1.0, 0.0, 0.0, -1.0 / (x3 * core::f64::consts::LN_10)],
        u,
        r,
    );
    Limits {
        warning: near(x3, u3, 0.0, f64::INFINITY)
            .then_some("p")
            .or_else(|| (x1.abs() <= 2.0 * u1).then_some("b")),
        pole: (s.abs() <= 2.0 * sd_s).then_some(
            "a - log10(p) is within 2 standard deviations of 0: the slope is not finite",
        ),
    }
}

const ANTOINE_TEMPERATURE_SPEC: Spec<4> = Spec {
    names: ["a", "b", "c", "p"],
    noslope: [
        "the slope for input `a` is not finite here",
        "the slope for input `b` is not finite here",
        "the slope for input `c` is not finite here",
        "the slope for input `p` is not finite here",
    ],
    grad: grad_antoine_temperature,
    limits: limits_antoine_temperature,
};

/// Uncertain form of [`antoine_temperature`]: the temperature in the unit of the fit
///
/// # Usage
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names `p` when `p` is within 2 standard deviations of 0, and `b` when `b` is
/// within 2 standard deviations of 0. See `docs/uncertainty-scope.md` for the limits.
/// # Errors
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// `a - log10(p)` is within 2 standard deviations of 0 (a pole).
/// # Examples
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::vapor::antoine_temperature_u;
/// // Invented inputs, not property data.
/// let r = antoine_temperature_u(
///     Measured::new(5.0, 0.01).unwrap(),
///     Measured::new(1200.0, 5.0).unwrap(),
///     Measured::new(-40.0, 0.5).unwrap(),
///     Measured::new(1.0e3, 10.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # How it fits
/// [`antoine_temperature_propagate`] for arrays, correlation and the gradient.
/// # See also
/// [`antoine_temperature_propagate`] for arrays, correlation and the gradient.
pub fn antoine_temperature_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &ANTOINE_TEMPERATURE_SPEC,
        antoine_temperature(a.value(), b.value(), c.value(), p.value()),
        [a, b, c, p],
    )
}

/// Lower-level form of [`antoine_temperature_u`]: arrays of values and standard deviations, an
/// optional correlation matrix, and the full gradient (also of an exact input).
/// # Usage
/// `r` is the correlation matrix (identity when `None`).
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] at a pole.
/// # Examples
/// ```
/// use ricemath_chem_props::vapor::antoine_temperature_propagate;
/// // Invented inputs, not property data.
/// let p = antoine_temperature_propagate([5.0, 1200.0, -40.0, 1.0e3], [0.01, 5.0, 0.5, 10.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
/// # How it fits
/// [`antoine_temperature_u`] for the form with one measured number per input.
/// # See also
/// [`antoine_temperature_u`] for the form with one measured number per input.
pub fn antoine_temperature_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &ANTOINE_TEMPERATURE_SPEC,
        antoine_temperature(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

#[rustfmt::skip]
#[path = "generated/vapor.rs"]
mod forms;
pub use forms::*;

/// Independent first-order uncertainty of [`wagner_pressure`], in the plain result's units.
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
/// use ricemath_chem_props::{vapor::wagner_pressure_u, uncertain::Measured};
/// let r = wagner_pressure_u(&[-1.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(600.0, 0.01).unwrap(), Measured::new(100000.0, 0.01).unwrap(), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`wagner_pressure`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`wagner_pressure`] for the model, range and units.
pub fn wagner_pressure_u<T: Float>(coef: &[Measured<T>; 4], tc: Measured<T>, pc: Measured<T>, t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner_pressure(&coef.map(|m| m.value()), tc.value(), pc.value(), t.value())?;
    crate::numeric_slope::propagate(plain, [coef[0], coef[1], coef[2], coef[3], tc, pc, t],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "t"],
        |x: &[f64; 7]| wagner_pressure(&[x[0], x[1], x[2], x[3]], x[4], x[5], x[6]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`wagner36_pressure`], in the plain result's units.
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
/// use ricemath_chem_props::{vapor::wagner36_pressure_u, uncertain::Measured};
/// let r = wagner36_pressure_u(&[-1.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(600.0, 0.01).unwrap(), Measured::new(100000.0, 0.01).unwrap(), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`wagner36_pressure`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`wagner36_pressure`] for the model, range and units.
pub fn wagner36_pressure_u<T: Float>(coef: &[Measured<T>; 4], tc: Measured<T>, pc: Measured<T>, t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner36_pressure(&coef.map(|m| m.value()), tc.value(), pc.value(), t.value())?;
    crate::numeric_slope::propagate(plain, [coef[0], coef[1], coef[2], coef[3], tc, pc, t],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "t"],
        |x: &[f64; 7]| wagner36_pressure(&[x[0], x[1], x[2], x[3]], x[4], x[5], x[6]).ok().map(|v| [v]))
}
