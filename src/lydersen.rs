//! The Lydersen critical-property estimates from caller sums of contributions.
//!
//! Status: implemented. Row `LYDERSEN-AND-CONSTANTINOU-GANI` writes this module and its test file `tests/lydersen.rs`, and sets
//! `status: implemented` in `spec/lydersen.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn lydersen_tc<T: Float>(tb: T, sum: T) -> Result<T, Error>
//! pub fn lydersen_pc<T: Float>(mw: T, sum: T) -> Result<T, Error>
//! pub fn lydersen_vc<T: Float>(sum: T) -> Result<T, Error>
//! ```
//!
//! `sum` as in `crate::joback` (the Lydersen contributions of one property); `tb` in K, `mw` in
//! g/mol; results in K, Pa, m^3/mol. The crate holds no Lydersen table.
//!
//! Input rules, in the order of the signature: `tb`, `mw` `positive`; `sum` `finite`.
//!
//! Method:
//!
//! ```text
//! lydersen_tc = tb / ((0.567 + sum) - sum sum)
//! lydersen_pc = (101325 mw) / (d d),  d = 0.34 + sum
//! lydersen_vc = (40 + sum) * 1e-6
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: `x = [tb, sum]`, `[mw, sum]`, `[sum]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, finite, positive, value_positive};
use crate::float::Float;
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, near, run_propagate, run_u,
};

/// Critical temperature in K: `tb / ((0.567 + sum) - sum * sum)`.
///
/// `tb` is the boiling temperature in K, finite and positive; `sum` is finite.
///
/// # Usage
///
/// Pass the caller-computed Lydersen sum and any required boiling point or molar mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `tb`, then `sum`. [`Error::NoValue`]
/// for a negative, nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::lydersen::lydersen_tc;
/// // Invented test inputs, not property data.
/// let tc = lydersen_tc(300.0_f64, 0.25).unwrap();
/// assert!(tc > 390.0 && tc < 400.0);
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tc`](crate::joback_tc) and [`cg_tc`](crate::cg_tc). Get `tb` from [`joback_tb`](crate::joback_tb) or from your own data. Read about the [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`lydersen_pc`] for a related calculation.
pub fn lydersen_tc<T: Float>(tb: T, sum: T) -> Result<T, Error> {
    let tb = positive("tb", tb)?;
    let sum = finite("sum", sum)?;
    value_positive(tb / ((0.567 + sum) - sum * sum))
}

/// Critical pressure in Pa: `(101325 * mw) / (d * d)`, with `d = 0.34 + sum`.
///
/// `mw` is the molar mass in g/mol, finite and positive; `sum` is finite.
///
/// # Usage
///
/// Pass the caller-computed Lydersen sum and any required boiling point or molar mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `mw`, then `sum`. [`Error::NoValue`]
/// for a negative, nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::lydersen::lydersen_pc;
/// // Invented inputs, not property data.
/// let value = lydersen_pc(44.0_f64, 0.2).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_pc`](crate::joback_pc) and [`cg_pc`](crate::cg_pc). It goes with [`lydersen_tc`]. Read about the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29).
///
/// # See also
///
/// [`lydersen_vc`] for a related calculation.
pub fn lydersen_pc<T: Float>(mw: T, sum: T) -> Result<T, Error> {
    let mw = positive("mw", mw)?;
    let sum = finite("sum", sum)?;
    let d = 0.34 + sum;
    value_positive((101_325.0 * mw) / (d * d))
}

/// Critical volume in m^3/mol: `(40 + sum) * 1e-6`, for finite `sum`.
///
/// # Usage
///
/// Pass the caller-computed Lydersen sum and any required boiling point or molar mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::lydersen::lydersen_vc;
/// // Invented inputs, not property data.
/// let value = lydersen_vc(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`lydersen_tc`] and [`lydersen_pc`]. [`joback_vc`](crate::joback_vc) and [`cg_vc`](crate::cg_vc) are other estimates. Read about the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29).
///
/// # See also
///
/// [`lydersen_tc`] for a related calculation.
pub fn lydersen_vc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive((40.0 + sum) * 1e-6)
}

fn grad_ly_tc(x: [f64; 2]) -> [f64; 2] {
    let [tb, s] = x;
    let q = (0.567 + s) - s * s;
    [1.0 / q, -tb * (1.0 - 2.0 * s) / (q * q)]
}

/// Poles at the zeros of `q = 0.567 + sum - sum^2`; `q` is concave, so it is positive on the
/// interval when it is positive at both ends.
fn limits_ly_tc(x: [f64; 2], u: [f64; 2], _r: [[f64; 2]; 2]) -> Limits {
    let ([tb, s], [utb, us]) = (x, u);
    let q = |v: f64| (0.567 + v) - v * v;
    let pole = (q(s - 2.0 * us) <= 0.0 || q(s + 2.0 * us) <= 0.0)
        .then_some("sum is within 2 std_dev of a zero of the denominator");
    Limits {
        warning: near(tb, utb, 0.0, f64::INFINITY).then_some("tb"),
        pole,
    }
}

const LYDERSEN_TC_SPEC: Spec<2> = Spec {
    names: ["tb", "sum"],
    noslope: [
        "the slope for input `tb` is not finite here",
        "the slope for input `sum` is not finite here",
    ],
    grad: grad_ly_tc,
    limits: limits_ly_tc,
};

/// Uncertain form of [`lydersen_tc`]: critical temperature, K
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
/// use ricemath_chem_props::lydersen::lydersen_tc_u;
/// // Invented inputs, not property data.
/// let r = lydersen_tc_u(
///     Measured::new(300.0, 2.0).unwrap(),
///     Measured::new(0.25, 0.01).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lydersen_tc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`lydersen_tc_propagate`] for arrays, correlation and the gradient.
pub fn lydersen_tc_u<T: Float>(
    tb: Measured<T>,
    sum: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &LYDERSEN_TC_SPEC,
        lydersen_tc(tb.value(), sum.value()),
        [tb, sum],
    )
}

/// Lower-level form of [`lydersen_tc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::lydersen::lydersen_tc_propagate;
/// // Invented inputs, not property data.
/// let p = lydersen_tc_propagate([300.0, 0.25], [2.0, 0.01], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lydersen_tc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`lydersen_tc_u`] for the form with one measured number per input.
pub fn lydersen_tc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [xv0, xv1] = x;
    run_propagate(&LYDERSEN_TC_SPEC, lydersen_tc(xv0, xv1), x, u, r)
}

fn grad_ly_pc(x: [f64; 2]) -> [f64; 2] {
    let [mw, s] = x;
    let d = 0.34 + s;
    [101_325.0 / (d * d), -2.0 * 101_325.0 * mw / (d * d * d)]
}

/// Pole at `d = 0.34 + sum = 0`.
fn limits_ly_pc(x: [f64; 2], u: [f64; 2], _r: [[f64; 2]; 2]) -> Limits {
    let ([mw, s], [umw, us]) = (x, u);
    Limits {
        warning: near(mw, umw, 0.0, f64::INFINITY).then_some("mw"),
        pole: ((0.34 + s).abs() <= 2.0 * us).then_some("d = 0.34 + sum is within 2 std_dev of 0"),
    }
}

const LYDERSEN_PC_SPEC: Spec<2> = Spec {
    names: ["mw", "sum"],
    noslope: [
        "the slope for input `mw` is not finite here",
        "the slope for input `sum` is not finite here",
    ],
    grad: grad_ly_pc,
    limits: limits_ly_pc,
};

/// Uncertain form of [`lydersen_pc`]: critical pressure, Pa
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
/// use ricemath_chem_props::lydersen::lydersen_pc_u;
/// // Invented inputs, not property data.
/// let r = lydersen_pc_u(
///     Measured::new(100.0, 1.0).unwrap(),
///     Measured::new(0.2, 0.01).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lydersen_pc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`lydersen_pc_propagate`] for arrays, correlation and the gradient.
pub fn lydersen_pc_u<T: Float>(
    mw: Measured<T>,
    sum: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &LYDERSEN_PC_SPEC,
        lydersen_pc(mw.value(), sum.value()),
        [mw, sum],
    )
}

/// Lower-level form of [`lydersen_pc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::lydersen::lydersen_pc_propagate;
/// // Invented inputs, not property data.
/// let p = lydersen_pc_propagate([100.0, 0.2], [1.0, 0.01], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lydersen_pc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`lydersen_pc_u`] for the form with one measured number per input.
pub fn lydersen_pc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [xv0, xv1] = x;
    run_propagate(&LYDERSEN_PC_SPEC, lydersen_pc(xv0, xv1), x, u, r)
}

fn grad_ly_vc(_x: [f64; 1]) -> [f64; 1] {
    [1e-6]
}

fn limits_ly_vc(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, -40.0, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

const LYDERSEN_VC_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_ly_vc,
    limits: limits_ly_vc,
};

/// Uncertain form of [`lydersen_vc`]: critical volume, m^3/mol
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
/// use ricemath_chem_props::lydersen::lydersen_vc_u;
/// // Invented inputs, not property data.
/// let r = lydersen_vc_u(Measured::new(0.2, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lydersen_vc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`lydersen_vc_propagate`] for arrays, correlation and the gradient.
pub fn lydersen_vc_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&LYDERSEN_VC_SPEC, lydersen_vc(sum.value()), [sum])
}

/// Lower-level form of [`lydersen_vc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::lydersen::lydersen_vc_propagate;
/// // Invented inputs, not property data.
/// let p = lydersen_vc_propagate([0.2], [0.01], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lydersen_vc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`lydersen_vc_u`] for the form with one measured number per input.
pub fn lydersen_vc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&LYDERSEN_VC_SPEC, lydersen_vc(xv0), x, u, r)
}

#[rustfmt::skip]
#[path = "generated/lydersen.rs"]
mod forms;
pub use forms::*;
