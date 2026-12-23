//! Enthalpy of vaporization: Watson scaling, Pitzer corresponding states, Riedel and Chen at the normal boiling point.
//!
//! Status: implemented. Spec: `spec/vaporization.yaml`.
//!
//! Items (the spec file holds the citations and the routes):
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

use crate::GAS_CONSTANT;
use crate::error::{Error, at_most, finite, invalid, positive, value_positive};
use crate::float::Float;
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, lin_sd, near, run_propagate,
    run_u,
};

/// The enthalpy of vaporization by Watson scaling:
/// `h = h_ref * ((tc - t) / (tc - t_ref))^n`.
///
/// `tc` and `t`, `t_ref` are in K; the result is in the unit of `h_ref`. The result is
/// `h_ref` at `t = t_ref` and 0 at `t = tc`.
///
/// # Usage
///
/// Use caller critical and reference properties in K, Pa and J/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `tc`, `t_ref` (not positive, then not less than
/// `tc`), `h_ref`, `n`, `t` (not positive, then greater than `tc`). [`Error::NoValue`] when
/// the result is less than 0 or not a value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::watson_enthalpy;
/// // invented test numbers, not property data
/// let h = watson_enthalpy(560.0_f64, 300.0, 3.0e4, 0.38, 300.0).unwrap();
/// assert_eq!(h, 3.0e4);
/// ```
///
/// # How it fits
///
/// Get `h_ref` from [`riedel_enthalpy`] or [`chen_enthalpy`]: they give the value at the normal boiling point, so pass `tb` as `t_ref`. Use [`pitzer_enthalpy`] when you have no known value. Read about the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29).
///
/// # See also
///
/// [`pitzer_enthalpy`] for a related calculation.
pub fn watson_enthalpy<T: Float>(tc: T, t_ref: T, h_ref: T, n: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let t_ref = positive("t_ref", t_ref)?;
    if t_ref >= tc {
        return Err(invalid("t_ref", "t_ref must be less than tc"));
    }
    let h_ref = positive("h_ref", h_ref)?;
    let n = positive("n", n)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    value_positive(h_ref * libm::pow((tc - t) / (tc - t_ref), n))
}

/// The enthalpy of vaporization by Pitzer corresponding states:
/// `h = R tc (7.08 w^0.354 + 10.95 omega w^0.456)`, `w = (tc - t) / tc`.
///
/// Units: K and J/mol. The result is 0 at `t = tc`.
///
/// # Usage
///
/// Use caller critical and reference properties in K, Pa and J/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `tc`, `omega` (not finite), `t` (not positive,
/// then greater than `tc`). [`Error::NoValue`] when the result is less than 0.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::pitzer_enthalpy;
/// // invented test numbers, not property data
/// assert_eq!(pitzer_enthalpy(560.0_f64, 0.3, 560.0).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// Use [`watson_enthalpy`] when you know the value at one temperature. [`riedel_enthalpy`] and [`chen_enthalpy`] give the value at the normal boiling point only. Read about the [law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states).
///
/// # See also
///
/// [`riedel_enthalpy`] for a related calculation.
pub fn pitzer_enthalpy<T: Float>(tc: T, omega: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let omega = finite("omega", omega)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let w = (tc - t) / tc;
    let s = 7.08 * libm::pow(w, 0.354) + (10.95 * omega) * libm::pow(w, 0.456);
    value_positive((GAS_CONSTANT * tc) * s)
}

/// The enthalpy of vaporization at the normal boiling point by Riedel:
/// `h = 1.093 R tc tbr (ln(pc / 1e5) - 1.013) / (0.930 - tbr)`, `tbr = tb / tc`.
///
/// Units: K, Pa, J/mol.
///
/// # Usage
///
/// Use caller critical and reference properties in K, Pa and J/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `tc`, `pc`, `tb` (not positive, then not less
/// than `tc`). [`Error::NoValue`] when the result is less than 0 or not a value.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::riedel_enthalpy;
/// // invented test numbers, not property data
/// let h = riedel_enthalpy(560.0_f64, 4.5e6, 336.0).unwrap();
/// assert!(h > 1e4 && h < 1e5);
/// ```
///
/// # How it fits
///
/// [`chen_enthalpy`] does the same job with another equation, so you can compare the two. Pass the result to [`watson_enthalpy`] to move it to other temperatures. Read about the [gas constant](https://en.wikipedia.org/wiki/Gas_constant).
///
/// # See also
///
/// [`chen_enthalpy`] for a related calculation.
pub fn riedel_enthalpy<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error> {
    let (tc, pc, tb) = boiling_inputs(tc, pc, tb)?;
    let tbr = tb / tc;
    let k = ((1.093 * GAS_CONSTANT) * tc) * tbr;
    value_positive(k * ((libm::log(pc / 1e5) - 1.013) / (0.930 - tbr)))
}

/// The enthalpy of vaporization at the normal boiling point by Chen:
/// `h = R tc tbr (3.978 tbr - 3.958 + 1.555 ln(pc / 1e5)) / (1.07 - tbr)`, `tbr = tb / tc`.
///
/// Units, errors and checks as [`riedel_enthalpy`].
///
/// # Usage
///
/// Use caller critical and reference properties in K, Pa and J/mol.
///
/// # Errors
///
/// As [`riedel_enthalpy`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::chen_enthalpy;
/// // invented test numbers, not property data
/// let h = chen_enthalpy(560.0_f64, 4.5e6, 336.0).unwrap();
/// assert!(h > 1e4 && h < 1e5);
/// ```
///
/// # How it fits
///
/// Compare it with [`riedel_enthalpy`]. To get the value at another temperature, pass the result to [`watson_enthalpy`]. You can get `tb` from [`joback_tb`](crate::joback_tb). Read about the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point).
///
/// # See also
///
/// [`watson_enthalpy`] for a related calculation.
pub fn chen_enthalpy<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error> {
    let (tc, pc, tb) = boiling_inputs(tc, pc, tb)?;
    let tbr = tb / tc;
    let k = (GAS_CONSTANT * tc) * tbr;
    let num = (3.978 * tbr - 3.958) + 1.555 * libm::log(pc / 1e5);
    value_positive(k * (num / (1.07 - tbr)))
}

/// The checked `tc`, `pc`, `tb` of the two boiling-point methods.
fn boiling_inputs<T: Float>(tc: T, pc: T, tb: T) -> Result<(f64, f64, f64), Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let tb = positive("tb", tb)?;
    if tb >= tc {
        return Err(invalid("tb", "tb must be less than tc"));
    }
    Ok((tc, pc, tb))
}

fn grad_watson(x: [f64; 5]) -> [f64; 5] {
    let [tc, t_ref, h_ref, n, t] = x;
    let w = (tc - t) / (tc - t_ref);
    let h = h_ref * libm::pow(w, n);
    [
        h * n * (1.0 / (tc - t) - 1.0 / (tc - t_ref)),
        (h * n) / (tc - t_ref),
        h / h_ref,
        h * libm::log(w),
        -(h * n) / (tc - t),
    ]
}

fn limits_watson(x: [f64; 5], u: [f64; 5], r: [[f64; 5]; 5]) -> Limits {
    let ([x0, x1, x2, x3, x4], [u0, u1, u2, u3, u4]) = (x, u);
    let gap_ref = lin_sd(&[-1.0, 1.0, 0.0, 0.0, 0.0], u, r);
    let gap_t = lin_sd(&[-1.0, 0.0, 0.0, 0.0, 1.0], u, r);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("tc")
            .or_else(|| {
                (near(x1, u1, 0.0, f64::INFINITY) || near(x1 - x0, gap_ref, f64::NEG_INFINITY, 0.0))
                    .then_some("t_ref")
            })
            .or_else(|| near(x2, u2, 0.0, f64::INFINITY).then_some("h_ref"))
            .or_else(|| near(x3, u3, 0.0, f64::INFINITY).then_some("n"))
            .or_else(|| {
                (near(x4, u4, 0.0, f64::INFINITY) || near(x4 - x0, gap_t, f64::NEG_INFINITY, 0.0))
                    .then_some("t")
            }),
        pole: None,
    }
}

const WATSON_ENTHALPY_SPEC: Spec<5> = Spec {
    names: ["tc", "t_ref", "h_ref", "n", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `t_ref` is not finite here",
        "the slope for input `h_ref` is not finite here",
        "the slope for input `n` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_watson,
    limits: limits_watson,
};

/// Uncertain form of [`watson_enthalpy`]: enthalpy of vaporization, J/mol
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range (`t_ref < tc`, `t <= tc`, all above 0) is within 2
/// standard deviations. See `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::BadStdDev`] for a bad
/// standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::vaporization::watson_enthalpy_u;
/// // Invented inputs, not property data.
/// let r = watson_enthalpy_u(
///     Measured::new(560.0, 1.0).unwrap(),
///     Measured::new(350.0, 0.5).unwrap(),
///     Measured::new(30000.0, 100.0).unwrap(),
///     Measured::new(0.38, 0.01).unwrap(),
///     Measured::new(300.0, 0.5).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`watson_enthalpy_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`watson_enthalpy_propagate`] for arrays, correlation and the gradient.
pub fn watson_enthalpy_u<T: Float>(
    tc: Measured<T>,
    t_ref: Measured<T>,
    h_ref: Measured<T>,
    n: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &WATSON_ENTHALPY_SPEC,
        watson_enthalpy(
            tc.value(),
            t_ref.value(),
            h_ref.value(),
            n.value(),
            t.value(),
        ),
        [tc, t_ref, h_ref, n, t],
    )
}

/// Lower-level form of [`watson_enthalpy_u`]: arrays of values and standard deviations, an
/// optional correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::watson_enthalpy_propagate;
/// // Invented inputs, not property data.
/// let p = watson_enthalpy_propagate([560.0, 350.0, 30000.0, 0.38, 300.0], [1.0, 0.5, 100.0, 0.01, 0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`watson_enthalpy_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`watson_enthalpy_u`] for the form with one measured number per input.
pub fn watson_enthalpy_propagate<T: Float>(
    x: [T; 5],
    u: [T; 5],
    r: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [xv0, xv1, xv2, xv3, xv4] = x;
    run_propagate(
        &WATSON_ENTHALPY_SPEC,
        watson_enthalpy(xv0, xv1, xv2, xv3, xv4),
        x,
        u,
        r,
    )
}

fn grad_pitzer(x: [f64; 3]) -> [f64; 3] {
    let [tc, omega, t] = x;
    let w = (tc - t) / tc;
    let s = 7.08 * libm::pow(w, 0.354) + (10.95 * omega) * libm::pow(w, 0.456);
    let ds = (7.08 * 0.354) * libm::pow(w, 0.354 - 1.0)
        + ((10.95 * omega) * 0.456) * libm::pow(w, 0.456 - 1.0);
    [
        GAS_CONSTANT * s + (GAS_CONSTANT * tc) * ds * (t / (tc * tc)),
        (GAS_CONSTANT * tc) * 10.95 * libm::pow(w, 0.456),
        -GAS_CONSTANT * ds,
    ]
}

fn limits_pitzer(x: [f64; 3], u: [f64; 3], r: [[f64; 3]; 3]) -> Limits {
    let ([x0, _, x2], [u0, _, u2]) = (x, u);
    let gap = lin_sd(&[-1.0, 0.0, 1.0], u, r);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("tc")
            .or_else(|| {
                (near(x2, u2, 0.0, f64::INFINITY) || near(x2 - x0, gap, f64::NEG_INFINITY, 0.0))
                    .then_some("t")
            }),
        pole: None,
    }
}

const PITZER_ENTHALPY_SPEC: Spec<3> = Spec {
    names: ["tc", "omega", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `omega` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_pitzer,
    limits: limits_pitzer,
};

/// Uncertain form of [`pitzer_enthalpy`]: enthalpy of vaporization, J/mol
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range (`t <= tc`, all above 0) is within 2 standard
/// deviations: the slope at the edge `t = tc` is infinite, so a nominal point inside the range
/// gives the normal result with the warning. See `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when a
/// slope of an input with a `std_dev` above 0 is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::vaporization::pitzer_enthalpy_u;
/// // Invented inputs, not property data.
/// let r = pitzer_enthalpy_u(
///     Measured::new(560.0, 1.0).unwrap(),
///     Measured::new(0.35, 0.01).unwrap(),
///     Measured::new(300.0, 0.5).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`pitzer_enthalpy_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`pitzer_enthalpy_propagate`] for arrays, correlation and the gradient.
pub fn pitzer_enthalpy_u<T: Float>(
    tc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &PITZER_ENTHALPY_SPEC,
        pitzer_enthalpy(tc.value(), omega.value(), t.value()),
        [tc, omega, t],
    )
}

/// Lower-level form of [`pitzer_enthalpy_u`]: arrays of values and standard deviations, an
/// optional correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::pitzer_enthalpy_propagate;
/// // Invented inputs, not property data.
/// let p = pitzer_enthalpy_propagate([560.0, 0.35, 300.0], [1.0, 0.01, 0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`pitzer_enthalpy_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`pitzer_enthalpy_u`] for the form with one measured number per input.
pub fn pitzer_enthalpy_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [xv0, xv1, xv2] = x;
    run_propagate(
        &PITZER_ENTHALPY_SPEC,
        pitzer_enthalpy(xv0, xv1, xv2),
        x,
        u,
        r,
    )
}

fn grad_riedel(x: [f64; 3]) -> [f64; 3] {
    let [tc, pc, tb] = x;
    let d = 0.930 - tb / tc;
    let a = libm::log(pc / 1e5) - 1.013;
    let h = ((1.093 * GAS_CONSTANT) * tb * a) / d;
    [
        -(h / d) * (tb / (tc * tc)),
        ((1.093 * GAS_CONSTANT) * tb) / (d * pc),
        h / tb + h / (d * tc),
    ]
}

fn grad_chen(x: [f64; 3]) -> [f64; 3] {
    let [tc, pc, tb] = x;
    let tbr = tb / tc;
    let d = 1.07 - tbr;
    let num = (3.978 * tbr - 3.958) + 1.555 * libm::log(pc / 1e5);
    let h = (GAS_CONSTANT * tb * num) / d;
    [
        (GAS_CONSTANT * tb) * (-(3.978 * tb) / (tc * tc * d) - (num * tb) / (tc * tc * d * d)),
        ((GAS_CONSTANT * tb) * 1.555) / (pc * d),
        h / tb + (GAS_CONSTANT * tb) * (3.978 / (tc * d)) + h / (d * tc),
    ]
}

fn warn_boiling(x: [f64; 3], u: [f64; 3], r: [[f64; 3]; 3]) -> Option<&'static str> {
    let ([x0, x1, x2], [u0, u1, u2]) = (x, u);
    let gap = lin_sd(&[-1.0, 0.0, 1.0], u, r);
    near(x0, u0, 0.0, f64::INFINITY)
        .then_some("tc")
        .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("pc"))
        .or_else(|| {
            (near(x2, u2, 0.0, f64::INFINITY) || near(x2 - x0, gap, f64::NEG_INFINITY, 0.0))
                .then_some("tb")
        })
}

fn limits_riedel(x: [f64; 3], u: [f64; 3], r: [[f64; 3]; 3]) -> Limits {
    let [tc, _, tb] = x;
    let d = 0.930 - tb / tc;
    let sd_d = lin_sd(&[tb / (tc * tc), 0.0, -1.0 / tc], u, r);
    Limits {
        warning: warn_boiling(x, u, r),
        pole: (d.abs() <= 2.0 * sd_d).then_some(
            "0.930 - tb / tc is within 2 standard deviations of 0: the slope is not finite",
        ),
    }
}

fn limits_chen(x: [f64; 3], u: [f64; 3], r: [[f64; 3]; 3]) -> Limits {
    Limits {
        warning: warn_boiling(x, u, r),
        pole: None,
    }
}

const RIEDEL_ENTHALPY_SPEC: Spec<3> = Spec {
    names: ["tc", "pc", "tb"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `pc` is not finite here",
        "the slope for input `tb` is not finite here",
    ],
    grad: grad_riedel,
    limits: limits_riedel,
};

const CHEN_ENTHALPY_SPEC: Spec<3> = Spec {
    names: ["tc", "pc", "tb"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `pc` is not finite here",
        "the slope for input `tb` is not finite here",
    ],
    grad: grad_chen,
    limits: limits_chen,
};

/// Uncertain form of [`riedel_enthalpy`]: enthalpy of vaporization at `tb`, J/mol
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range (`tb < tc`, all above 0) is within 2 standard
/// deviations. See `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// `0.930 - tb / tc` is within 2 standard deviations of 0 (a pole).
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::vaporization::riedel_enthalpy_u;
/// // Invented inputs, not property data.
/// let r = riedel_enthalpy_u(
///     Measured::new(560.0, 1.0).unwrap(),
///     Measured::new(4.5e6, 1.0e4).unwrap(),
///     Measured::new(350.0, 0.5).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`riedel_enthalpy_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`riedel_enthalpy_propagate`] for arrays, correlation and the gradient.
pub fn riedel_enthalpy_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    tb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &RIEDEL_ENTHALPY_SPEC,
        riedel_enthalpy(tc.value(), pc.value(), tb.value()),
        [tc, pc, tb],
    )
}

/// Lower-level form of [`riedel_enthalpy_u`]: arrays of values and standard deviations, an
/// optional correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] at a pole.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::riedel_enthalpy_propagate;
/// // Invented inputs, not property data.
/// let p = riedel_enthalpy_propagate([560.0, 4.5e6, 350.0], [1.0, 1.0e4, 0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`riedel_enthalpy_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`riedel_enthalpy_u`] for the form with one measured number per input.
pub fn riedel_enthalpy_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [xv0, xv1, xv2] = x;
    run_propagate(
        &RIEDEL_ENTHALPY_SPEC,
        riedel_enthalpy(xv0, xv1, xv2),
        x,
        u,
        r,
    )
}

/// Uncertain form of [`chen_enthalpy`]: enthalpy of vaporization at `tb`, J/mol
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range (`tb < tc`, all above 0) is within 2 standard
/// deviations. See `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::BadStdDev`] for a bad
/// standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::vaporization::chen_enthalpy_u;
/// // Invented inputs, not property data.
/// let r = chen_enthalpy_u(
///     Measured::new(560.0, 1.0).unwrap(),
///     Measured::new(4.5e6, 1.0e4).unwrap(),
///     Measured::new(350.0, 0.5).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`chen_enthalpy_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`chen_enthalpy_propagate`] for arrays, correlation and the gradient.
pub fn chen_enthalpy_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    tb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &CHEN_ENTHALPY_SPEC,
        chen_enthalpy(tc.value(), pc.value(), tb.value()),
        [tc, pc, tb],
    )
}

/// Lower-level form of [`chen_enthalpy_u`]: arrays of values and standard deviations, an
/// optional correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vaporization::chen_enthalpy_propagate;
/// // Invented inputs, not property data.
/// let p = chen_enthalpy_propagate([560.0, 4.5e6, 350.0], [1.0, 1.0e4, 0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`chen_enthalpy_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`chen_enthalpy_u`] for the form with one measured number per input.
pub fn chen_enthalpy_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [xv0, xv1, xv2] = x;
    run_propagate(&CHEN_ENTHALPY_SPEC, chen_enthalpy(xv0, xv1, xv2), x, u, r)
}
