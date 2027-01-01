//! The Joback group-contribution estimates from caller sums of contributions.
//!
//! Status: implemented. Row `JOBACK-ESTIMATION`; tests in `tests/joback.rs`,
//! spec in `spec/joback.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn joback_tb<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_tm<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_tc<T: Float>(tb: T, sum: T) -> Result<T, Error>
//! pub fn joback_pc<T: Float>(atoms: T, sum: T) -> Result<T, Error>
//! pub fn joback_vc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_hf<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_gf<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_hvap<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_hfus<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_cp<T: Float>(sums: &[T; 4], t: T) -> Result<T, Error>
//! pub fn joback_viscosity<T: Float>(mw: T, sums: &[T; 2], t: T) -> Result<T, Error>
//! ```
//!
//! `sum` is `sum_k n_k v_k` of the Joback contributions of one property (`crate::groups::group_sum`);
//! the crate holds no Joback table (scope cut 1 of `PLAN.md`). `tb` in K, `atoms` the number of
//! atoms of the molecule, `mw` in g/mol, `t` in K. Results in SI units: K, Pa, m^3/mol, J/mol,
//! J/(mol K), Pa s.
//!
//! Input rules, in the order of the signature: `sum`, `sums` (`finite`, `finite_array`), `tb`,
//! `atoms`, `mw`, `t` (`positive`).
//!
//! Method:
//!
//! ```text
//! joback_tb   = 198 + sum                       joback_tm   = 122.5 + sum
//! joback_tc   = tb / ((0.584 + 0.965 sum) - sum sum)
//! joback_pc   = 1e5 / (d d),  d = (0.113 + 0.0032 atoms) - sum
//! joback_vc   = (17.5 + sum) * 1e-6             joback_hf   = (68.29 + sum) * 1e3
//! joback_gf   = (53.88 + sum) * 1e3             joback_hvap = (15.30 + sum) * 1e3
//! joback_hfus = (-0.88 + sum) * 1e3
//! joback_cp   = a0 + t (a1 + t (a2 + t a3)),
//!   a0 = s0 - 37.93, a1 = s1 + 0.210, a2 = s2 - 3.91e-4, a3 = s3 + 2.06e-7
//! joback_viscosity = mw * exp(((s0 - 597.82) / t + s1) - 11.202)
//! ```
//!
//! Results: `joback_hf`, `joback_gf`, `joback_hfus`, `joback_cp` through `value`; the others
//! through `value_positive`.
//!
//! Fixture layout: `x = [sum]`, `[tb, sum]` or `[atoms, sum]`; `joback_cp`: case `sums`, column
//! `t`; `joback_viscosity`: case `mw`, `sums`, column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, finite, finite_array, positive, value, value_positive};
use crate::float::Float;
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, lin_sd, near, run_propagate,
    run_u,
};

/// The boiling temperature in K: `198 + sum`, for a finite caller contribution sum.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`; [`Error::NoValue`] for a negative
/// result or a result that overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_tb;
/// let t = joback_tb(12.5_f64).unwrap(); // invented test sum, not property data
/// assert!((t - 210.5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Make `sum` with [`group_sum`](crate::group_sum). The result is the `tb` input of [`joback_tc`], [`riedel_enthalpy`](crate::riedel_enthalpy), [`chen_enthalpy`](crate::chen_enthalpy), [`lee_kesler_acentric`](crate::lee_kesler_acentric) and [`sato_riedel_conductivity`](crate::sato_riedel_conductivity). Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_tm`] for a related calculation.
pub fn joback_tb<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive(198.0 + sum)
}

/// The melting temperature in K: `122.5 + sum`, for a finite caller sum.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`; [`Error::NoValue`] for a negative
/// result or a result that overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_tm;
/// // Invented inputs, not property data.
/// let value = joback_tm(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Make `sum` with [`group_sum`](crate::group_sum). [`cg_tm`](crate::cg_tm) is the Constantinou-Gani estimate of the same property. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_tc`] for a related calculation.
pub fn joback_tm<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive(122.5 + sum)
}

/// The critical temperature in K: `tb / ((0.584 + 0.965 * sum) - sum * sum)`.
/// `tb` is the boiling temperature in K, finite and positive; `sum` must be finite.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `tb`, then `sum`; [`Error::NoValue`] for a
/// negative result or a result that overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_tc;
/// // Invented inputs, not property data.
/// let value = joback_tc(300.0_f64, 0.2).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Call [`joback_tb`] first, then this function. [`joback_pc`] gives the critical pressure, and [`joback_vc`] the critical volume. [`lydersen_tc`](crate::lydersen_tc) and [`cg_tc`](crate::cg_tc) are other estimates. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_pc`] for a related calculation.
pub fn joback_tc<T: Float>(tb: T, sum: T) -> Result<T, Error> {
    let tb = positive("tb", tb)?;
    let sum = finite("sum", sum)?;
    value_positive(tb / ((0.584 + 0.965 * sum) - sum * sum))
}

/// The critical pressure in Pa: `1e5 / (d * d)`, `d = (0.113 + 0.0032 * atoms) - sum`.
/// The atom count must be finite and positive; the caller sum must be finite.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `atoms`, then `sum`; [`Error::NoValue`] for
/// a result that overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_pc;
/// // Invented inputs, not property data.
/// let value = joback_pc(10.0_f64, 0.01).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use it with [`joback_tc`]. The pair `tc` and `pc` is the input of [`lee_kesler_pressure`](crate::lee_kesler_pressure) and many other functions. [`lydersen_pc`](crate::lydersen_pc) and [`cg_pc`](crate::cg_pc) are other estimates. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_vc`] for a related calculation.
pub fn joback_pc<T: Float>(atoms: T, sum: T) -> Result<T, Error> {
    let atoms = positive("atoms", atoms)?;
    let sum = finite("sum", sum)?;
    let d = (0.113 + 0.0032 * atoms) - sum;
    value_positive(1e5 / (d * d))
}

/// The critical molar volume in m³/mol: `(17.5 + sum) * 1e-6`, for finite `sum`.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`; [`Error::NoValue`] for a negative
/// result or a result that overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_vc;
/// // Invented inputs, not property data.
/// let value = joback_vc(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`joback_tc`] and [`joback_pc`]. [`lydersen_vc`](crate::lydersen_vc) and [`cg_vc`](crate::cg_vc) are other estimates. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_hf`] for a related calculation.
pub fn joback_vc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive((17.5 + sum) * 1e-6)
}

/// The formation enthalpy in J/mol: `(68.29 + sum) * 1e3`, for finite `sum`.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`; [`Error::NoValue`] when the result
/// overflows or underflows the type. Negative results are permitted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_hf;
/// // Invented inputs, not property data.
/// let value = joback_hf(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`joback_gf`], which gives the Gibbs energy of formation. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_gf`] for a related calculation.
pub fn joback_hf<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value((68.29 + sum) * 1e3)
}

/// The formation Gibbs energy in J/mol: `(53.88 + sum) * 1e3`, for finite `sum`.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`; [`Error::NoValue`] when the result
/// overflows or underflows the type. Negative results are permitted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_gf;
/// // Invented inputs, not property data.
/// let value = joback_gf(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`joback_hf`]. Both functions give a value for the ideal gas, not for the liquid. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_hvap`] for a related calculation.
pub fn joback_gf<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value((53.88 + sum) * 1e3)
}

/// The vaporization enthalpy in J/mol: `(15.30 + sum) * 1e3`, for finite `sum`.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`; [`Error::NoValue`] for a negative
/// result or a result that overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_hvap;
/// // Invented inputs, not property data.
/// let value = joback_hvap(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// [`riedel_enthalpy`](crate::riedel_enthalpy) and [`chen_enthalpy`](crate::chen_enthalpy) give the same property from the critical point. [`watson_enthalpy`](crate::watson_enthalpy) can move the result to another temperature. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_hfus`] for a related calculation.
pub fn joback_hvap<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive((15.30 + sum) * 1e3)
}

/// The fusion enthalpy in J/mol: `(-0.88 + sum) * 1e3`, for finite `sum`.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`; [`Error::NoValue`] when the result
/// overflows or underflows the type. Negative results are permitted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_hfus;
/// // Invented inputs, not property data.
/// let value = joback_hfus(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`joback_tm`], which gives the melting point. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_cp`] for a related calculation.
pub fn joback_hfus<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value((-0.88 + sum) * 1e3)
}

/// The ideal-gas heat capacity in J/(mol K): `a0 + t * (a1 + t * (a2 + t * a3))`.
/// For finite `sums = [s0, s1, s2, s3]`, the coefficients are `a0 = s0 - 37.93`,
/// `a1 = s1 + 0.210`, `a2 = s2 - 3.91e-4`, `a3 = s3 + 2.06e-7`.
/// The temperature `t` in K must be finite and positive.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sums`, then `t`; [`Error::NoValue`] when
/// the result overflows or underflows the type. Negative results are permitted.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_cp;
/// // Invented inputs, not property data.
/// let value = joback_cp(&[40.0_f64, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Make each of the four sums with [`group_sum`](crate::group_sum). [`nasa7_cp_r`](crate::nasa7_cp_r) and [`shomate_cp`](crate::shomate_cp) give the same property from a fit. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_viscosity`] for a related calculation.
pub fn joback_cp<T: Float>(sums: &[T; 4], t: T) -> Result<T, Error> {
    let [s0, s1, s2, s3] = finite_array("sums", sums)?;
    let t = positive("t", t)?;
    let a0 = s0 - 37.93;
    let a1 = s1 + 0.210;
    let a2 = s2 - 3.91e-4;
    let a3 = s3 + 2.06e-7;
    value(a0 + t * (a1 + t * (a2 + t * a3)))
}

/// The liquid viscosity in Pa s: `mw * exp(((s0 - 597.82) / t + s1) - 11.202)`.
/// `mw` in g/mol and `t` in K must be finite and positive; `sums = [s0, s1]`
/// must contain finite caller contribution sums.
///
/// # Usage
///
/// Supply Joback contribution sums computed from caller-owned parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `mw`, then `sums`, then `t`;
/// [`Error::NoValue`] when the result overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::joback::joback_viscosity;
/// // Invented inputs, not property data.
/// let value = joback_viscosity(44.0_f64, &[500.0, -10.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Make each of the two sums with [`group_sum`](crate::group_sum). [`letsou_stiel_viscosity`](crate::letsou_stiel_viscosity) and [`dippr_101`](crate::dippr_101) are other routes to the viscosity of a liquid. Read about the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
///
/// # See also
///
/// [`joback_tb`] for a related calculation.
pub fn joback_viscosity<T: Float>(mw: T, sums: &[T; 2], t: T) -> Result<T, Error> {
    let mw = positive("mw", mw)?;
    let [s0, s1] = finite_array("sums", sums)?;
    let t = positive("t", t)?;
    value_positive(mw * libm::exp(((s0 - 597.82) / t + s1) - 11.202))
}

// ---- uncertain forms ----

fn grad_one(_x: [f64; 1]) -> [f64; 1] {
    [1.0]
}

fn limits_tb(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, -198.0, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

fn limits_tm(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, -122.5, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

fn grad_tc(x: [f64; 2]) -> [f64; 2] {
    let [tb, s] = x;
    let q = (0.584 + 0.965 * s) - s * s;
    [1.0 / q, -tb * (0.965 - 2.0 * s) / (q * q)]
}

/// Poles at the zeros of `q = 0.584 + 0.965 sum - sum^2`; `q` is concave, so it is positive on
/// the interval when it is positive at both ends.
fn limits_tc(x: [f64; 2], u: [f64; 2], _r: [[f64; 2]; 2]) -> Limits {
    let ([tb, s], [utb, us]) = (x, u);
    let q = |v: f64| (0.584 + 0.965 * v) - v * v;
    let pole = (q(s - 2.0 * us) <= 0.0 || q(s + 2.0 * us) <= 0.0)
        .then_some("sum is within 2 std_dev of a zero of the denominator");
    Limits {
        warning: near(tb, utb, 0.0, f64::INFINITY).then_some("tb"),
        pole,
    }
}

fn grad_pc(x: [f64; 2]) -> [f64; 2] {
    let [atoms, s] = x;
    let d = (0.113 + 0.0032 * atoms) - s;
    let k = -2.0e5 / (d * d * d);
    [k * 0.0032, -k]
}

/// Pole at `d = 0.113 + 0.0032 atoms - sum = 0`; the standard deviation of `d` uses the correlation.
fn limits_pc(x: [f64; 2], u: [f64; 2], r: [[f64; 2]; 2]) -> Limits {
    let ([atoms, s], [uat, _]) = (x, u);
    let d = (0.113 + 0.0032 * atoms) - s;
    let sd = lin_sd(&[0.0032, -1.0], u, r);
    Limits {
        warning: near(atoms, uat, 0.0, f64::INFINITY).then_some("atoms"),
        pole: (d.abs() <= 2.0 * sd)
            .then_some("d = 0.113 + 0.0032 atoms - sum is within 2 std_dev of 0"),
    }
}

const JOBACK_TB_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_one,
    limits: limits_tb,
};

/// Uncertain form of [`joback_tb`]: normal boiling temperature, K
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
/// use ricemath_chem_props::joback::joback_tb_u;
/// // Invented inputs, not property data.
/// let r = joback_tb_u(Measured::new(300.0, 5.0).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_tb_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_tb_propagate`] for arrays, correlation and the gradient.
pub fn joback_tb_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&JOBACK_TB_SPEC, joback_tb(sum.value()), [sum])
}

/// Lower-level form of [`joback_tb_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_tb_propagate;
/// // Invented inputs, not property data.
/// let p = joback_tb_propagate([300.0], [5.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_tb_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_tb_u`] for the form with one measured number per input.
pub fn joback_tb_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&JOBACK_TB_SPEC, joback_tb(xv0), x, u, r)
}

const JOBACK_TM_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_one,
    limits: limits_tm,
};

/// Uncertain form of [`joback_tm`]: melting temperature, K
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
/// use ricemath_chem_props::joback::joback_tm_u;
/// // Invented inputs, not property data.
/// let r = joback_tm_u(Measured::new(100.0, 5.0).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_tm_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_tm_propagate`] for arrays, correlation and the gradient.
pub fn joback_tm_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&JOBACK_TM_SPEC, joback_tm(sum.value()), [sum])
}

/// Lower-level form of [`joback_tm_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_tm_propagate;
/// // Invented inputs, not property data.
/// let p = joback_tm_propagate([100.0], [5.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_tm_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_tm_u`] for the form with one measured number per input.
pub fn joback_tm_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&JOBACK_TM_SPEC, joback_tm(xv0), x, u, r)
}

const JOBACK_TC_SPEC: Spec<2> = Spec {
    names: ["tb", "sum"],
    noslope: [
        "the slope for input `tb` is not finite here",
        "the slope for input `sum` is not finite here",
    ],
    grad: grad_tc,
    limits: limits_tc,
};

/// Uncertain form of [`joback_tc`]: critical temperature, K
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
/// use ricemath_chem_props::joback::joback_tc_u;
/// // Invented inputs, not property data.
/// let r = joback_tc_u(
///     Measured::new(400.0, 2.0).unwrap(),
///     Measured::new(0.3, 0.01).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_tc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_tc_propagate`] for arrays, correlation and the gradient.
pub fn joback_tc_u<T: Float>(
    tb: Measured<T>,
    sum: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &JOBACK_TC_SPEC,
        joback_tc(tb.value(), sum.value()),
        [tb, sum],
    )
}

/// Lower-level form of [`joback_tc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_tc_propagate;
/// // Invented inputs, not property data.
/// let p = joback_tc_propagate([400.0, 0.3], [2.0, 0.01], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_tc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_tc_u`] for the form with one measured number per input.
pub fn joback_tc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [xv0, xv1] = x;
    run_propagate(&JOBACK_TC_SPEC, joback_tc(xv0, xv1), x, u, r)
}

const JOBACK_PC_SPEC: Spec<2> = Spec {
    names: ["atoms", "sum"],
    noslope: [
        "the slope for input `atoms` is not finite here",
        "the slope for input `sum` is not finite here",
    ],
    grad: grad_pc,
    limits: limits_pc,
};

/// Uncertain form of [`joback_pc`]: critical pressure, Pa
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
/// use ricemath_chem_props::joback::joback_pc_u;
/// // Invented inputs, not property data.
/// let r = joback_pc_u(
///     Measured::new(10.0, 0.0).unwrap(),
///     Measured::new(0.1, 0.001).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_pc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_pc_propagate`] for arrays, correlation and the gradient.
pub fn joback_pc_u<T: Float>(
    atoms: Measured<T>,
    sum: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &JOBACK_PC_SPEC,
        joback_pc(atoms.value(), sum.value()),
        [atoms, sum],
    )
}

/// Lower-level form of [`joback_pc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_pc_propagate;
/// // Invented inputs, not property data.
/// let p = joback_pc_propagate([10.0, 0.1], [0.0, 0.001], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_pc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_pc_u`] for the form with one measured number per input.
pub fn joback_pc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [xv0, xv1] = x;
    run_propagate(&JOBACK_PC_SPEC, joback_pc(xv0, xv1), x, u, r)
}

fn grad_vc(_x: [f64; 1]) -> [f64; 1] {
    [1e-6]
}

fn limits_vc(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, -17.5, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

const JOBACK_VC_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_vc,
    limits: limits_vc,
};

/// Uncertain form of [`joback_vc`]: critical volume, m^3/mol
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
/// use ricemath_chem_props::joback::joback_vc_u;
/// // Invented inputs, not property data.
/// let r = joback_vc_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_vc_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_vc_propagate`] for arrays, correlation and the gradient.
pub fn joback_vc_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&JOBACK_VC_SPEC, joback_vc(sum.value()), [sum])
}

/// Lower-level form of [`joback_vc_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_vc_propagate;
/// // Invented inputs, not property data.
/// let p = joback_vc_propagate([3.0], [0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_vc_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_vc_u`] for the form with one measured number per input.
pub fn joback_vc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&JOBACK_VC_SPEC, joback_vc(xv0), x, u, r)
}

fn grad_hf(_x: [f64; 1]) -> [f64; 1] {
    [1e3]
}

fn limits_hf(_x: [f64; 1], _u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    Limits::default()
}

const JOBACK_HF_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_hf,
    limits: limits_hf,
};

/// Uncertain form of [`joback_hf`]: enthalpy of formation, J/mol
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
/// use ricemath_chem_props::joback::joback_hf_u;
/// // Invented inputs, not property data.
/// let r = joback_hf_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_hf_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_hf_propagate`] for arrays, correlation and the gradient.
pub fn joback_hf_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&JOBACK_HF_SPEC, joback_hf(sum.value()), [sum])
}

/// Lower-level form of [`joback_hf_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_hf_propagate;
/// // Invented inputs, not property data.
/// let p = joback_hf_propagate([3.0], [0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_hf_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_hf_u`] for the form with one measured number per input.
pub fn joback_hf_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&JOBACK_HF_SPEC, joback_hf(xv0), x, u, r)
}

fn grad_gf(_x: [f64; 1]) -> [f64; 1] {
    [1e3]
}

fn limits_gf(_x: [f64; 1], _u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    Limits::default()
}

const JOBACK_GF_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_gf,
    limits: limits_gf,
};

/// Uncertain form of [`joback_gf`]: Gibbs energy of formation, J/mol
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
/// use ricemath_chem_props::joback::joback_gf_u;
/// // Invented inputs, not property data.
/// let r = joback_gf_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_gf_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_gf_propagate`] for arrays, correlation and the gradient.
pub fn joback_gf_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&JOBACK_GF_SPEC, joback_gf(sum.value()), [sum])
}

/// Lower-level form of [`joback_gf_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_gf_propagate;
/// // Invented inputs, not property data.
/// let p = joback_gf_propagate([3.0], [0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_gf_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_gf_u`] for the form with one measured number per input.
pub fn joback_gf_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&JOBACK_GF_SPEC, joback_gf(xv0), x, u, r)
}

fn grad_hvap(_x: [f64; 1]) -> [f64; 1] {
    [1e3]
}

fn limits_hvap(x: [f64; 1], u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    let ([s], [us]) = (x, u);
    Limits {
        warning: near(s, us, -15.30, f64::INFINITY).then_some("sum"),
        pole: None,
    }
}

const JOBACK_HVAP_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_hvap,
    limits: limits_hvap,
};

/// Uncertain form of [`joback_hvap`]: enthalpy of vaporization, J/mol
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
/// use ricemath_chem_props::joback::joback_hvap_u;
/// // Invented inputs, not property data.
/// let r = joback_hvap_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_hvap_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_hvap_propagate`] for arrays, correlation and the gradient.
pub fn joback_hvap_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&JOBACK_HVAP_SPEC, joback_hvap(sum.value()), [sum])
}

/// Lower-level form of [`joback_hvap_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_hvap_propagate;
/// // Invented inputs, not property data.
/// let p = joback_hvap_propagate([3.0], [0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_hvap_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_hvap_u`] for the form with one measured number per input.
pub fn joback_hvap_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&JOBACK_HVAP_SPEC, joback_hvap(xv0), x, u, r)
}

fn grad_hfus(_x: [f64; 1]) -> [f64; 1] {
    [1e3]
}

fn limits_hfus(_x: [f64; 1], _u: [f64; 1], _r: [[f64; 1]; 1]) -> Limits {
    Limits::default()
}

const JOBACK_HFUS_SPEC: Spec<1> = Spec {
    names: ["sum"],
    noslope: ["the slope for input `sum` is not finite here"],
    grad: grad_hfus,
    limits: limits_hfus,
};

/// Uncertain form of [`joback_hfus`]: enthalpy of fusion, J/mol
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
/// use ricemath_chem_props::joback::joback_hfus_u;
/// // Invented inputs, not property data.
/// let r = joback_hfus_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_hfus_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`joback_hfus_propagate`] for arrays, correlation and the gradient.
pub fn joback_hfus_u<T: Float>(sum: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(&JOBACK_HFUS_SPEC, joback_hfus(sum.value()), [sum])
}

/// Lower-level form of [`joback_hfus_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::joback::joback_hfus_propagate;
/// // Invented inputs, not property data.
/// let p = joback_hfus_propagate([3.0], [0.5], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`joback_hfus_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`joback_hfus_u`] for the form with one measured number per input.
pub fn joback_hfus_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv0] = x;
    run_propagate(&JOBACK_HFUS_SPEC, joback_hfus(xv0), x, u, r)
}

#[rustfmt::skip]
#[path = "generated/joback.rs"]
mod forms;
pub use forms::*;

/// Independent first-order uncertainty of [`joback_cp`], in the plain result's units.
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
/// use ricemath_chem_props::{joback::joback_cp_u, uncertain::Measured};
/// let r = joback_cp_u(&[40.0_f64, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`joback_cp`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`joback_cp`] for the model, range and units.
pub fn joback_cp_u<T: Float>(sums: &[Measured<T>; 4], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = joback_cp(&sums.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [sums[0], sums[1], sums[2], sums[3], t],
        &["sums.0", "sums.1", "sums.2", "sums.3", "t"],
        |x: &[f64; 5]| joback_cp(&[x[0], x[1], x[2], x[3]], x[4]).ok().map(|v| [v]))
}

/// Independent first-order uncertainty of [`joback_viscosity`], in the plain result's units.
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
/// use ricemath_chem_props::{joback::joback_viscosity_u, uncertain::Measured};
/// let r = joback_viscosity_u(Measured::new(44.0_f64, 0.01).unwrap(), &[500.0, -10.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`joback_viscosity`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`joback_viscosity`] for the model, range and units.
pub fn joback_viscosity_u<T: Float>(mw: Measured<T>, sums: &[Measured<T>; 2], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = joback_viscosity(mw.value(), &sums.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [mw, sums[0], sums[1], t],
        &["mw", "sums.0", "sums.1", "t"],
        |x: &[f64; 4]| joback_viscosity(x[0], &[x[1], x[2]], x[3]).ok().map(|v| [v]))
}
