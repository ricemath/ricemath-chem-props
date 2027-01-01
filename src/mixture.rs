//! Mixture rules: mole-fraction averages (Kay) of critical temperature, critical pressure and
//! acentric factor, and the Lorentz-Berthelot combining rules for a pair of unlike molecules.
//!
//! The specification is in `spec/mixture.yaml` and the tests are in `tests/mixture.rs`.
//!
//! ```text
//! pub fn kay_tc<T: Float>(x: &[T], tc: &[T]) -> Result<T, Error>
//! pub fn kay_pc<T: Float>(x: &[T], pc: &[T]) -> Result<T, Error>
//! pub fn kay_omega<T: Float>(x: &[T], omega: &[T]) -> Result<T, Error>
//! pub fn lorentz_sigma<T: Float>(sigma_i: T, sigma_j: T) -> Result<T, Error>
//! pub fn berthelot_epsilon<T: Float>(eps_i: T, eps_j: T, k_ij: T) -> Result<T, Error>
//! ```
//!
//! Methods (the definitions of the rules; no paper read, no constant):
//!
//! ```text
//! kay:        y = sum_i x_i v_i,  sum_i x_i = 1,  x_i >= 0
//! lorentz:    sigma_ij = (sigma_i + sigma_j) / 2
//! berthelot:  eps_ij = (1 - k_ij) sqrt(eps_i eps_j)
//! ```
//!
//! Input rules: `x` and the property slice have the same non-zero length; each `x_i` is finite and
//! at least 0 and the sum differs from 1 by at most `1e-9` (else `invalid("x", ..)`); each property
//! value is finite (`tc`, `pc` greater than 0; `omega` any finite value); `sigma` greater than 0;
//! `eps` at least 0; `k_ij` finite and less than 1 (so the energy is not negative).

use crate::error::{Error, finite, invalid, non_negative, positive, value};
use crate::float::Float;
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, near, run_propagate, run_u,
};

/// The largest allowed distance of the sum of the mole fractions from 1.
const SUM_TOL: f64 = 1e-9;

/// The mole-fraction weighted sum; `check` validates each property value.
fn kay<T: Float>(
    x: &[T],
    v: &[T],
    name: &'static str,
    check: fn(&'static str, f64) -> Result<f64, Error>,
) -> Result<T, Error> {
    if x.is_empty() || x.len() != v.len() {
        return Err(invalid(
            "x",
            "must be non-empty and as long as the property slice",
        ));
    }
    let mut sum = 0.0;
    for &xi in x {
        sum += non_negative("x", xi)?;
    }
    if (sum - 1.0).abs() > SUM_TOL {
        return Err(invalid("x", "must sum to 1"));
    }
    let mut y = 0.0;
    for (&xi, &vi) in x.iter().zip(v.iter()) {
        y += xi.to_f64() * check(name, vi.to_f64())?;
    }
    value(y)
}

fn gt0(name: &'static str, v: f64) -> Result<f64, Error> {
    positive(name, v)
}

fn any(name: &'static str, v: f64) -> Result<f64, Error> {
    finite(name, v)
}

/// The Kay mixture critical temperature, the mole-fraction average of `tc`.
///
/// # Usage
///
/// `x` holds mole fractions (finite, at least 0, sum 1 within `1e-9`); `tc` holds the critical
/// temperatures in K of the same components, in the same order. The result is in K. The rule is
/// a simple average and is a pseudo-critical value, not a true mixture critical point.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `x` (empty, length different from `tc`, an entry not
/// finite or less than 0, sum not 1), then `tc` (an entry not finite or not greater than 0).
/// [`Error::NoValue`] when the result is not a finite normal value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::mixture::kay_tc;
/// // invented test values, not property data
/// let t = kay_tc(&[0.25_f64, 0.75], &[400.0, 600.0]).unwrap();
/// assert!((t - 550.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Get the values of each component from your own data, or from [`joback_tc`](crate::joback_tc) and [`cg_tc`](crate::cg_tc). As a rough step, you can pass the mixture values to [`lee_kesler_pressure`](crate::lee_kesler_pressure), as if the mixture were one fluid. Read about the [mole fractions](https://en.wikipedia.org/wiki/Mole_fraction).
///
/// # See also
///
/// - [`kay_pc`]: the same rule for the critical pressure.
/// - [`kay_omega`]: the same rule for the acentric factor.
pub fn kay_tc<T: Float>(x: &[T], tc: &[T]) -> Result<T, Error> {
    kay(x, tc, "tc", gt0)
}

/// The Kay mixture critical pressure, the mole-fraction average of `pc`.
///
/// # Usage
///
/// As [`kay_tc`], with critical pressures in one unit (for example Pa); the result has that unit.
///
/// # Errors
///
/// As [`kay_tc`], with `pc` in place of `tc`.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::mixture::kay_pc;
/// // invented test values, not property data
/// let p = kay_pc(&[0.5_f64, 0.5], &[4.0e6, 6.0e6]).unwrap();
/// assert!((p - 5.0e6).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// Get the values of each component from your own data, or from [`joback_tc`](crate::joback_tc) and [`cg_tc`](crate::cg_tc). As a rough step, you can pass the mixture values to [`lee_kesler_pressure`](crate::lee_kesler_pressure), as if the mixture were one fluid. Read about the [mole fractions](https://en.wikipedia.org/wiki/Mole_fraction).
///
/// # See also
///
/// - [`kay_tc`]: the same rule for the critical temperature.
pub fn kay_pc<T: Float>(x: &[T], pc: &[T]) -> Result<T, Error> {
    kay(x, pc, "pc", gt0)
}

/// The Kay mixture acentric factor, the mole-fraction average of `omega`.
///
/// # Usage
///
/// As [`kay_tc`], with dimensionless acentric factors (any finite value).
///
/// # Errors
///
/// As [`kay_tc`], except that an `omega` entry only has to be finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::mixture::kay_omega;
/// // invented test values, not property data
/// let w = kay_omega(&[0.5_f64, 0.5], &[0.1, 0.3]).unwrap();
/// assert!((w - 0.2).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Get the values of each component from your own data, or from [`joback_tc`](crate::joback_tc) and [`cg_tc`](crate::cg_tc). As a rough step, you can pass the mixture values to [`lee_kesler_pressure`](crate::lee_kesler_pressure), as if the mixture were one fluid. Read about the [mole fractions](https://en.wikipedia.org/wiki/Mole_fraction).
///
/// # See also
///
/// - [`kay_tc`]: the same rule for the critical temperature.
pub fn kay_omega<T: Float>(x: &[T], omega: &[T]) -> Result<T, Error> {
    kay(x, omega, "omega", any)
}

/// The Lorentz combining rule for the collision diameter of an unlike pair.
///
/// # Usage
///
/// `sigma_i` and `sigma_j` are diameters greater than 0 in one length unit; the result is their
/// arithmetic mean in that unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `sigma_i`, then `sigma_j` not finite or not greater than 0.
/// [`Error::NoValue`] when the result is not a finite normal value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::mixture::lorentz_sigma;
/// assert_eq!(lorentz_sigma(3.0_f64, 4.0).unwrap(), 3.5);
/// ```
///
/// # How it fits
///
/// Use it with [`berthelot_epsilon`]. Read about the [Lennard-Jones potential](https://en.wikipedia.org/wiki/Lennard-Jones_potential).
///
/// # See also
///
/// - [`berthelot_epsilon`]: the rule for the energy parameter.
pub fn lorentz_sigma<T: Float>(sigma_i: T, sigma_j: T) -> Result<T, Error> {
    let a = positive("sigma_i", sigma_i)?;
    let b = positive("sigma_j", sigma_j)?;
    value(f64::midpoint(a, b))
}

/// The Berthelot combining rule for the energy parameter of an unlike pair, with an
/// interaction parameter.
///
/// # Usage
///
/// `eps_i` and `eps_j` are energies at least 0 in one unit (for example K as `eps/k`); `k_ij` is
/// the caller's dimensionless interaction parameter, finite and less than 1 (0 gives the plain
/// geometric mean). The result is `(1 - k_ij) sqrt(eps_i eps_j)` in the unit of the inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `eps_i`, `eps_j` (not finite or less than 0), `k_ij`
/// (not finite or not less than 1). [`Error::NoValue`] when the result is not a finite normal
/// value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::mixture::berthelot_epsilon;
/// let e = berthelot_epsilon(100.0_f64, 400.0, 0.0).unwrap();
/// assert!((e - 200.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Use it with [`lorentz_sigma`]. Both functions give the values for a pair. Read about the [combining rules](https://en.wikipedia.org/wiki/Combining_rules).
///
/// # See also
///
/// - [`lorentz_sigma`]: the rule for the diameter.
pub fn berthelot_epsilon<T: Float>(eps_i: T, eps_j: T, k_ij: T) -> Result<T, Error> {
    let a = non_negative("eps_i", eps_i)?;
    let b = non_negative("eps_j", eps_j)?;
    let k = finite("k_ij", k_ij)?;
    if k >= 1.0 {
        return Err(invalid("k_ij", "must be less than 1"));
    }
    value((1.0 - k) * libm::sqrt(a * b))
}

fn grad_lorentz(_x: [f64; 2]) -> [f64; 2] {
    [0.5, 0.5]
}

fn limits_lorentz(x: [f64; 2], u: [f64; 2], _r: [[f64; 2]; 2]) -> Limits {
    let ([x0, x1], [u0, u1]) = (x, u);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("sigma_i")
            .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("sigma_j")),
        pole: None,
    }
}

const LORENTZ_SIGMA_SPEC: Spec<2> = Spec {
    names: ["sigma_i", "sigma_j"],
    noslope: [
        "the slope for input `sigma_i` is not finite here",
        "the slope for input `sigma_j` is not finite here",
    ],
    grad: grad_lorentz,
    limits: limits_lorentz,
};

/// Uncertain form of [`lorentz_sigma`]: combined collision diameter
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range is within 2 standard deviations. See
/// `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the slope is not finite or a pole is within 2 standard deviations.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::mixture::lorentz_sigma_u;
/// // Invented inputs, not property data.
/// let r = lorentz_sigma_u(
///     Measured::new(3.0, 0.1).unwrap(),
///     Measured::new(3.5, 0.1).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lorentz_sigma_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`lorentz_sigma_propagate`] for arrays, correlation and the gradient.
pub fn lorentz_sigma_u<T: Float>(
    sigma_i: Measured<T>,
    sigma_j: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &LORENTZ_SIGMA_SPEC,
        lorentz_sigma(sigma_i.value(), sigma_j.value()),
        [sigma_i, sigma_j],
    )
}

/// Lower-level form of [`lorentz_sigma_u`]: arrays of values and standard deviations, an optional
/// correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] when any slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::mixture::lorentz_sigma_propagate;
/// // Invented inputs, not property data.
/// let p = lorentz_sigma_propagate([3.0, 3.5], [0.1, 0.1], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lorentz_sigma_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`lorentz_sigma_u`] for the form with one measured number per input.
pub fn lorentz_sigma_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [xv0, xv1] = x;
    run_propagate(&LORENTZ_SIGMA_SPEC, lorentz_sigma(xv0, xv1), x, u, r)
}

fn grad_berthelot(x: [f64; 3]) -> [f64; 3] {
    let [a, b, k] = x;
    let c = 1.0 - k;
    [
        c * 0.5 * libm::sqrt(b / a),
        c * 0.5 * libm::sqrt(a / b),
        -libm::sqrt(a * b),
    ]
}

/// The slope of an energy is infinite at 0 (a square-root edge of the range): a nominal point
/// inside the range near 0 gives the normal result with the warning.
fn limits_berthelot(x: [f64; 3], u: [f64; 3], _r: [[f64; 3]; 3]) -> Limits {
    let ([a, b, k], [ua, ub, uk]) = (x, u);
    Limits {
        warning: near(a, ua, 0.0, f64::INFINITY)
            .then_some("eps_i")
            .or_else(|| near(b, ub, 0.0, f64::INFINITY).then_some("eps_j"))
            .or_else(|| near(k, uk, f64::NEG_INFINITY, 1.0).then_some("k_ij")),
        pole: None,
    }
}

const BERTHELOT_EPSILON_SPEC: Spec<3> = Spec {
    names: ["eps_i", "eps_j", "k_ij"],
    noslope: [
        "the slope for input `eps_i` is not finite here",
        "the slope for input `eps_j` is not finite here",
        "the slope for input `k_ij` is not finite here",
    ],
    grad: grad_berthelot,
    limits: limits_berthelot,
};

/// Uncertain form of [`berthelot_epsilon`]: combined well depth
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range is within 2 standard deviations. See
/// `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the slope is not finite or a pole is within 2 standard deviations.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::mixture::berthelot_epsilon_u;
/// // Invented inputs, not property data.
/// let r = berthelot_epsilon_u(
///     Measured::new(100.0, 2.0).unwrap(),
///     Measured::new(120.0, 2.0).unwrap(),
///     Measured::new(0.1, 0.01).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`berthelot_epsilon_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`berthelot_epsilon_propagate`] for arrays, correlation and the gradient.
pub fn berthelot_epsilon_u<T: Float>(
    eps_i: Measured<T>,
    eps_j: Measured<T>,
    k_ij: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &BERTHELOT_EPSILON_SPEC,
        berthelot_epsilon(eps_i.value(), eps_j.value(), k_ij.value()),
        [eps_i, eps_j, k_ij],
    )
}

/// Lower-level form of [`berthelot_epsilon_u`]: arrays of values and standard deviations, an optional
/// correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] when any slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::mixture::berthelot_epsilon_propagate;
/// // Invented inputs, not property data.
/// let p = berthelot_epsilon_propagate([100.0, 120.0, 0.1], [2.0, 2.0, 0.01], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`berthelot_epsilon_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`berthelot_epsilon_u`] for the form with one measured number per input.
pub fn berthelot_epsilon_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [xv0, xv1, xv2] = x;
    run_propagate(
        &BERTHELOT_EPSILON_SPEC,
        berthelot_epsilon(xv0, xv1, xv2),
        x,
        u,
        r,
    )
}

#[rustfmt::skip]
#[path = "generated/mixture.rs"]
mod forms;
pub use crate::measured_forms::{kay_omega_u, kay_pc_u, kay_tc_u};
pub use forms::*;

#[rustfmt::skip]
#[path = "generated/mixture.rs"]
mod forms;
pub use forms::*;
