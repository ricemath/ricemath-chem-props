//! The Constantinou-Gani critical-property estimates from caller sums of contributions.
//!
//! Status: implemented. Row `LYDERSEN-AND-CONSTANTINOU-GANI` writes this module and its test file `tests/constantinou_gani.rs`, and sets
//! `status: implemented` in `spec/constantinou_gani.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn cg_tc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_pc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_vc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_tb<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_tm<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_omega<T: Float>(sum: T) -> Result<T, Error>
//! ```
//!
//! `sum` is the first-order sum plus the weighted second-order sum of the method, made by the
//! caller (`crate::groups::group_sum`). The crate holds no Constantinou-Gani table. Results in K,
//! Pa, m^3/mol; `cg_omega` (Constantinou, Gani and O'Connell) has no unit.
//!
//! Input rules: `cg_tc`, `cg_tb`, `cg_tm`, `cg_omega`: `sum` `positive`; `cg_pc`, `cg_vc`: `sum`
//! `finite`.
//!
//! Method:
//!
//! ```text
//! cg_tc = 181.128 ln(sum)        cg_tb = 204.359 ln(sum)        cg_tm = 102.425 ln(sum)
//! cg_pc = (1 / (d d) + 1.3705) * 1e5,  d = sum + 0.10022
//! cg_vc = (sum - 0.00435) * 1e-3
//! cg_omega = 0.4085 * pow(ln(sum + 1.1507), 1.0 / 0.5050)
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: `x = [sum]`.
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

/// Critical temperature in K: `181.128 * ln(sum)`, for finite, positive `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_tc;
/// // Invented test input, not property data.
/// let tc = cg_tc(2.0_f64).unwrap();
/// assert!(tc > 125.0 && tc < 126.0);
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tc`](crate::joback_tc) and [`lydersen_tc`](crate::lydersen_tc). It does not need the boiling point. Read about the [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`cg_pc`] for a related calculation.
pub fn cg_tc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(181.128 * libm::log(sum))
}

/// Critical pressure in Pa: `(1 / (d * d) + 1.3705) * 1e5`, `d = sum + 0.10022`.
///
/// `sum` must be finite.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_pc;
/// // Invented inputs, not property data.
/// let value = cg_pc(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_pc`](crate::joback_pc) and [`lydersen_pc`](crate::lydersen_pc). It goes with [`cg_tc`].
///
/// # See also
///
/// [`cg_vc`] for a related calculation.
pub fn cg_pc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    let d = sum + 0.10022;
    value_positive((1.0 / (d * d) + 1.3705) * 1e5)
}

/// Critical volume in m^3/mol: `(sum - 0.00435) * 1e-3`, for finite `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_vc;
/// // Invented inputs, not property data.
/// let value = cg_vc(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`cg_tc`] and [`cg_pc`]. [`joback_vc`](crate::joback_vc) and [`lydersen_vc`](crate::lydersen_vc) are other estimates.
///
/// # See also
///
/// [`cg_tb`] for a related calculation.
pub fn cg_vc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive((sum - 0.00435) * 1e-3)
}

/// Boiling temperature in K: `204.359 * ln(sum)`, for finite, positive `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_tb;
/// // Invented inputs, not property data.
/// let value = cg_tb(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tb`](crate::joback_tb). The result is the `tb` input of [`riedel_enthalpy`](crate::riedel_enthalpy) and other functions. Read about the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point).
///
/// # See also
///
/// [`cg_tm`] for a related calculation.
pub fn cg_tb<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(204.359 * libm::log(sum))
}

/// Melting temperature in K: `102.425 * ln(sum)`, for finite, positive `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_tm;
/// // Invented inputs, not property data.
/// let value = cg_tm(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tm`](crate::joback_tm). It goes with [`cg_tb`]. Read about the [melting point](https://en.wikipedia.org/wiki/Melting_point).
///
/// # See also
///
/// [`cg_omega`] for a related calculation.
pub fn cg_tm<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(102.425 * libm::log(sum))
}

/// Dimensionless acentric factor: `0.4085 * pow(ln(sum + 1.1507), 1 / 0.5050)`.
///
/// `sum` must be finite and positive.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_omega;
/// // Invented inputs, not property data.
/// let value = cg_omega(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use the result as `omega` in [`lee_kesler_pressure`](crate::lee_kesler_pressure), [`ambrose_walton_pressure`](crate::ambrose_walton_pressure) and [`pitzer_enthalpy`](crate::pitzer_enthalpy). [`acentric_factor`](crate::acentric_factor) gives it from a measured pressure. Read about the [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # See also
///
/// [`cg_tc`] for a related calculation.
pub fn cg_omega<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(0.4085 * libm::pow(libm::log(sum + 1.1507), 1.0 / 0.5050))
}

// ---- uncertain forms ----

fn grad_log_tc(x: [f64; 1]) -> [f64; 1] {
    let [s] = x;
    [181.128 / s]
}

fn grad_log_tb(x: [f64; 1]) -> [f64; 1] {
    let [s] = x;
    [204.359 / s]
}

fn grad_log_tm(x: [f64; 1]) -> [f64; 1] {
    let [s] = x;
    [102.425 / s]
}

/// The result is 0 at sum = 1 and less than 0 below: that is the limit of the range.
fn limits_log(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, 1.0, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

fn grad_pc(x: [f64; 1]) -> [f64; 1] {
    let [s] = x;
    let d = s + 0.10022;
    [-2.0e5 / (d * d * d)]
}

/// Pole at sum = -0.10022: the output is infinite there.
fn limits_pc(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: None,
        pole: ((s + 0.10022).abs() <= 2.0 * us)
            .then_some("sum is within 2 std_dev of the pole at -0.10022"),
    }
}

fn grad_vc(_x: [f64; 1]) -> [f64; 1] {
    [1e-3]
}

fn limits_vc(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, 0.00435, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

fn grad_omega(x: [f64; 1]) -> [f64; 1] {
    let [s] = x;
    let a = s + 1.1507;
    let p = 1.0 / 0.5050;
    [0.4085 * p * libm::pow(libm::log(a), p - 1.0) / a]
}

fn limits_omega(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, 0.0, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

const CG_TC_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_log_tc,
    limits: limits_log,
};

/// Uncertain form of [`cg_tc`]: critical temperature with the standard deviation of the sum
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
/// use ricemath_chem_props::constantinou_gani::cg_tc_u;
/// // Invented inputs, not property data.
/// let r = cg_tc_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_tc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`cg_tc_propagate`] for arrays, correlation and the gradient.
pub fn cg_tc_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&CG_TC_SPEC, cg_tc(sum.value()), [sum])
}

/// Lower-level form of [`cg_tc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::constantinou_gani::cg_tc_propagate;
/// // Invented inputs, not property data.
/// let p = cg_tc_propagate([2.0], [0.1], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_tc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`cg_tc_u`] for the form with one measured number per input.
pub fn cg_tc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&CG_TC_SPEC, cg_tc(xv0), x, u, r)
}

const CG_PC_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_pc,
    limits: limits_pc,
};

/// Uncertain form of [`cg_pc`]: critical pressure with the standard deviation of the sum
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
/// use ricemath_chem_props::constantinou_gani::cg_pc_u;
/// // Invented inputs, not property data.
/// let r = cg_pc_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_pc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`cg_pc_propagate`] for arrays, correlation and the gradient.
pub fn cg_pc_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&CG_PC_SPEC, cg_pc(sum.value()), [sum])
}

/// Lower-level form of [`cg_pc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::constantinou_gani::cg_pc_propagate;
/// // Invented inputs, not property data.
/// let p = cg_pc_propagate([2.0], [0.1], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_pc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`cg_pc_u`] for the form with one measured number per input.
pub fn cg_pc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&CG_PC_SPEC, cg_pc(xv0), x, u, r)
}

const CG_VC_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_vc,
    limits: limits_vc,
};

/// Uncertain form of [`cg_vc`]: critical volume with the standard deviation of the sum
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
/// use ricemath_chem_props::constantinou_gani::cg_vc_u;
/// // Invented inputs, not property data.
/// let r = cg_vc_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_vc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`cg_vc_propagate`] for arrays, correlation and the gradient.
pub fn cg_vc_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&CG_VC_SPEC, cg_vc(sum.value()), [sum])
}

/// Lower-level form of [`cg_vc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::constantinou_gani::cg_vc_propagate;
/// // Invented inputs, not property data.
/// let p = cg_vc_propagate([2.0], [0.1], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_vc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`cg_vc_u`] for the form with one measured number per input.
pub fn cg_vc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&CG_VC_SPEC, cg_vc(xv0), x, u, r)
}

const CG_TB_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_log_tb,
    limits: limits_log,
};

/// Uncertain form of [`cg_tb`]: normal boiling temperature with the standard deviation of the sum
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
/// use ricemath_chem_props::constantinou_gani::cg_tb_u;
/// // Invented inputs, not property data.
/// let r = cg_tb_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_tb_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`cg_tb_propagate`] for arrays, correlation and the gradient.
pub fn cg_tb_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&CG_TB_SPEC, cg_tb(sum.value()), [sum])
}

/// Lower-level form of [`cg_tb_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::constantinou_gani::cg_tb_propagate;
/// // Invented inputs, not property data.
/// let p = cg_tb_propagate([2.0], [0.1], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_tb_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`cg_tb_u`] for the form with one measured number per input.
pub fn cg_tb_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&CG_TB_SPEC, cg_tb(xv0), x, u, r)
}

const CG_TM_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_log_tm,
    limits: limits_log,
};

/// Uncertain form of [`cg_tm`]: melting temperature with the standard deviation of the sum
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
/// use ricemath_chem_props::constantinou_gani::cg_tm_u;
/// // Invented inputs, not property data.
/// let r = cg_tm_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_tm_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`cg_tm_propagate`] for arrays, correlation and the gradient.
pub fn cg_tm_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&CG_TM_SPEC, cg_tm(sum.value()), [sum])
}

/// Lower-level form of [`cg_tm_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::constantinou_gani::cg_tm_propagate;
/// // Invented inputs, not property data.
/// let p = cg_tm_propagate([2.0], [0.1], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_tm_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`cg_tm_u`] for the form with one measured number per input.
pub fn cg_tm_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&CG_TM_SPEC, cg_tm(xv0), x, u, r)
}

const CG_OMEGA_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_omega,
    limits: limits_omega,
};

/// Uncertain form of [`cg_omega`]: acentric factor with the standard deviation of the sum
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
/// use ricemath_chem_props::constantinou_gani::cg_omega_u;
/// // Invented inputs, not property data.
/// let r = cg_omega_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_omega_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`cg_omega_propagate`] for arrays, correlation and the gradient.
pub fn cg_omega_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&CG_OMEGA_SPEC, cg_omega(sum.value()), [sum])
}

/// Lower-level form of [`cg_omega_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::constantinou_gani::cg_omega_propagate;
/// // Invented inputs, not property data.
/// let p = cg_omega_propagate([2.0], [0.1], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`cg_omega_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`cg_omega_u`] for the form with one measured number per input.
pub fn cg_omega_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&CG_OMEGA_SPEC, cg_omega(xv0), x, u, r)
}

#[rustfmt::skip]
#[path = "generated/constantinou_gani.rs"]
mod forms;
pub use forms::*;
