//! Corresponding-states vapor pressure and acentric factor: Lee-Kesler, Ambrose-Walton.
//!
//! Status: implemented. Spec: `spec/vapor_cs.yaml`; tests: `tests/vapor_cs.rs`.
//!
//! Items (the spec file holds the citations and the routes):
//!
//! ```text
//! pub fn lee_kesler_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error>
//! pub fn ambrose_walton_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error>
//! pub fn acentric_factor<T: Float>(pc: T, psat: T) -> Result<T, Error>
//! pub fn lee_kesler_acentric<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error>
//! ```
//!
//! Units: temperatures in K, pressures in Pa (`lee_kesler_acentric` uses 1 atm = 101325 Pa).
//!
//! Input rules, checked first in the order of the signature: `tc`, `pc`, `t`, `tb`, `psat`:
//! `positive`; `omega`: `finite`; then `t` with `at_most("t", t, tc)` (pressure functions) and,
//! in `lee_kesler_acentric`, `tb` must be less than `tc`, else
//! `invalid("tb", "must be less than tc")`.
//!
//! Method (`tr = t / tc`, `ln_tr = libm::log(tr)`, `tr6 = libm::pow(tr, 6.0)`):
//!
//! ```text
//! f0(tr) = ((5.92714 - 6.09648 / tr) - 1.28862 * ln_tr) + 0.169347 * tr6
//! f1(tr) = ((15.2518 - 15.6875 / tr) - 13.4721 * ln_tr) + 0.43577 * tr6
//! lee_kesler_pressure      = pc * exp(f0(tr) + omega * f1(tr))
//! lee_kesler_acentric      = (ln(101325 / pc) - f0(th)) / f1(th),  th = tb / tc
//! acentric_factor          = -log10(psat / pc) - 1     (psat at t = 0.7 tc)
//! ```
//!
//! Ambrose-Walton, with `tau = (tc - t) / tc`, `p15 = pow(tau, 1.5)`, `p25 = pow(tau, 2.5)`,
//! `p5 = pow(tau, 5.0)` and for each row `(q0, q1, q2, q3)` of the table
//! `g = (((q0 * tau + q1 * p15) + q2 * p25) + q3 * p5) / tr`:
//!
//! ```text
//! g0: -5.97616  1.29874 -0.60394 -1.06841
//! g1: -5.03365  1.11505 -5.41217 -7.46628
//! g2: -0.64771  2.41539 -4.26979  3.25259
//! ambrose_walton_pressure = pc * exp((g0 + omega * g1) + (omega * omega) * g2)
//! ```
//!
//! Results: the two pressures through `value_positive`; the two acentric factors through `value`.
//!
//! Fixture layout: pressures: case fields `tc`, `pc`, `omega`, column `t`; `acentric_factor`:
//! case `pc`, `x = [psat]`; `lee_kesler_acentric`: case `tc`, `pc`, `x = [tb]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, at_most, finite, invalid, positive, value, value_positive};
use crate::float::Float;
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, lin_sd, near, run_propagate,
    run_u,
};

/// 1 atm in Pa.
const ATM: f64 = 101_325.0;

/// The Lee-Kesler functions `(f0, f1)` at the reduced temperature `tr`.
fn lee_kesler_terms(tr: f64) -> (f64, f64) {
    let ln_tr = libm::log(tr);
    let tr6 = libm::pow(tr, 6.0);
    let f0 = ((5.92714 - 6.09648 / tr) - 1.28862 * ln_tr) + 0.169_347 * tr6;
    let f1 = ((15.2518 - 15.6875 / tr) - 13.4721 * ln_tr) + 0.43577 * tr6;
    (f0, f1)
}

/// The checks of the pressure functions, in the order of the signature; returns
/// `(tc, pc, omega, t)`.
fn pressure_args<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<(f64, f64, f64, f64), Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let omega = finite("omega", omega)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    Ok((tc, pc, omega, t))
}

/// The vapor pressure by the Lee-Kesler correlation: `p = pc exp(f0(tr) + omega f1(tr))`, with
/// `tr = t / tc` and `f0`, `f1` as in the module doc.
///
/// `tc` and `t` are in K; `pc` and the result are in Pa (any one pressure unit works). `omega`
/// is the acentric factor.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `tc`, `pc` (not finite or not greater than 0),
/// `omega` (not finite), `t` (not finite or not greater than 0), then `t` when it is greater
/// than `tc`. [`Error::NoValue`] when the result overflows or underflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::lee_kesler_pressure;
/// // invented test numbers, not property data
/// let p = lee_kesler_pressure(560.0_f64, 4.5e6, 0.35, 300.0).unwrap();
/// assert!(p > 1e2 && p < 1e5);
/// ```
///
/// # How it fits
///
/// Use [`ambrose_walton_pressure`] for a second estimate from the same inputs. Get `omega` from [`acentric_factor`] or [`lee_kesler_acentric`], and the critical point from [`joback_tc`](crate::joback_tc) and [`joback_pc`](crate::joback_pc) when you have no data. [`antoine_pressure`](crate::antoine_pressure) is better when you have a fit. Read about the [law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states).
///
/// # See also
///
/// [`ambrose_walton_pressure`] for a related calculation.
pub fn lee_kesler_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error> {
    let (tc, pc, omega, t) = pressure_args(tc, pc, omega, t)?;
    let (f0, f1) = lee_kesler_terms(t / tc);
    value_positive(pc * libm::exp(f0 + omega * f1))
}

/// The vapor pressure by the Ambrose-Walton correlation:
/// `p = pc exp(g0 + omega g1 + omega^2 g2)`, where each `g` is
/// `(q0 tau + q1 tau^1.5 + q2 tau^2.5 + q3 tau^5) / tr` with its row of the module doc,
/// `tau = (tc - t) / tc` and `tr = t / tc`.
///
/// `tc` and `t` are in K; `pc` and the result are in Pa (any one pressure unit works). `omega`
/// is the acentric factor. At `t = tc` the result is `pc`.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// As [`lee_kesler_pressure`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::ambrose_walton_pressure;
/// // invented test numbers, not property data
/// assert_eq!(ambrose_walton_pressure(560.0_f64, 4.5e6, 0.35, 560.0).unwrap(), 4.5e6);
/// ```
///
/// # How it fits
///
/// Use it beside [`lee_kesler_pressure`] to see how far two methods differ for your chemical. Get `omega` from [`acentric_factor`] or [`lee_kesler_acentric`]. Read about the [law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states).
///
/// # See also
///
/// [`acentric_factor`] for a related calculation.
pub fn ambrose_walton_pressure<T: Float>(tc: T, pc: T, omega: T, t: T) -> Result<T, Error> {
    let (tc, pc, omega, t) = pressure_args(tc, pc, omega, t)?;
    let tr = t / tc;
    let tau = (tc - t) / tc;
    let p15 = libm::pow(tau, 1.5);
    let p25 = libm::pow(tau, 2.5);
    let p5 = libm::pow(tau, 5.0);
    let g = |[q0, q1, q2, q3]: [f64; 4]| (((q0 * tau + q1 * p15) + q2 * p25) + q3 * p5) / tr;
    let g0 = g([-5.97616, 1.29874, -0.60394, -1.06841]);
    let g1 = g([-5.03365, 1.11505, -5.41217, -7.46628]);
    let g2 = g([-0.64771, 2.41539, -4.26979, 3.25259]);
    value_positive(pc * libm::exp((g0 + omega * g1) + (omega * omega) * g2))
}

/// The acentric factor by its definition: `omega = -log10(psat / pc) - 1`.
///
/// `psat` is the vapor pressure at `t = 0.7 tc`, in the unit of `pc` (Pa). The result has no
/// unit and can be less than 0.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `pc`, `psat` (not finite or not greater than 0).
/// [`Error::NoValue`] when the result is not a value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::acentric_factor;
/// // Invented inputs, not property data.
/// let value = acentric_factor(3.2e6_f64, 32000.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`lee_kesler_acentric`] when you do not know `psat`. The result is the `omega` input of [`lee_kesler_pressure`], [`ambrose_walton_pressure`], [`pitzer_enthalpy`](crate::pitzer_enthalpy), [`costald_volume`](crate::costald_volume) and [`letsou_stiel_viscosity`](crate::letsou_stiel_viscosity). Read about the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure).
///
/// # See also
///
/// [`lee_kesler_acentric`] for a related calculation.
pub fn acentric_factor<T: Float>(pc: T, psat: T) -> Result<T, Error> {
    let pc = positive("pc", pc)?;
    let psat = positive("psat", psat)?;
    value(-libm::log10(psat / pc) - 1.0)
}

/// The Lee-Kesler estimate of the acentric factor from the normal boiling temperature:
/// `omega = (ln(101325 / pc) - f0(th)) / f1(th)`, with `th = tb / tc`.
///
/// `tc` and `tb` (the boiling temperature at 1 atm = 101325 Pa) are in K; `pc` is in Pa. The
/// result has no unit and can be less than 0.
///
/// # Usage
///
/// Pass critical constants and the required saturation state in K and Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `tc`, `pc`, `tb` (not finite or not greater than 0),
/// then `tb` when it is not less than `tc`. [`Error::NoValue`] when the result is not a value
/// of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::vapor_cs::lee_kesler_acentric;
/// // Invented inputs, not property data.
/// let value = lee_kesler_acentric(640.0_f64, 3.2e6, 400.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It is the choice when you know `tb` but not the pressure at 0.7 `tc`. If you know that pressure, use [`acentric_factor`]. You can get `tb` from [`joback_tb`](crate::joback_tb) or [`cg_tb`](crate::cg_tb). Read about the [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # See also
///
/// [`lee_kesler_pressure`] for a related calculation.
pub fn lee_kesler_acentric<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let tb = positive("tb", tb)?;
    if tb >= tc {
        return Err(invalid("tb", "must be less than tc"));
    }
    let (f0, f1) = lee_kesler_terms(tb / tc);
    value((libm::log(ATM / pc) - f0) / f1)
}

/// `f0`, `f1` and their derivatives with respect to `tr`.
fn lee_kesler_terms_d(tr: f64) -> (f64, f64, f64, f64) {
    let (f0, f1) = lee_kesler_terms(tr);
    let tr5 = libm::pow(tr, 5.0);
    let d0 = ((6.09648 / (tr * tr)) - 1.28862 / tr) + (6.0 * 0.169_347) * tr5;
    let d1 = ((15.6875 / (tr * tr)) - 13.4721 / tr) + (6.0 * 0.43577) * tr5;
    (f0, f1, d0, d1)
}

/// The slopes of `ln p` with respect to `tr`, and the `tr` slopes of the inputs `tc` and `t`.
fn pressure_grad(x: [f64; 4], dlnp_dtr: f64, dlnp_domega: f64, p: f64) -> [f64; 4] {
    let [tc, _pc, _omega, t] = x;
    [
        p * dlnp_dtr * (-t / (tc * tc)),
        p / x[1],
        p * dlnp_domega,
        p * dlnp_dtr / tc,
    ]
}

fn grad_lee_kesler_pressure(x: [f64; 4]) -> [f64; 4] {
    let [tc, pc, omega, t] = x;
    let (f0, f1, d0, d1) = lee_kesler_terms_d(t / tc);
    let p = pc * libm::exp(f0 + omega * f1);
    pressure_grad(x, d0 + omega * d1, f1, p)
}

fn grad_ambrose_walton_pressure(x: [f64; 4]) -> [f64; 4] {
    let [tc, pc, omega, t] = x;
    let tr = t / tc;
    let tau = (tc - t) / tc;
    let p15 = libm::pow(tau, 1.5);
    let p25 = libm::pow(tau, 2.5);
    let p5 = libm::pow(tau, 5.0);
    let rows = [
        [-5.97616, 1.29874, -0.60394, -1.06841],
        [-5.03365, 1.11505, -5.41217, -7.46628],
        [-0.64771, 2.41539, -4.26979, 3.25259],
    ];
    let mut g = [0.0_f64; 3];
    let mut dg = [0.0_f64; 3];
    for ((gi, dgi), [q0, q1, q2, q3]) in g.iter_mut().zip(dg.iter_mut()).zip(rows) {
        let num = ((q0 * tau + q1 * p15) + q2 * p25) + q3 * p5;
        let dnum = ((q0 + 1.5 * q1 * libm::sqrt(tau)) + 2.5 * q2 * p15) + 5.0 * q3 * libm::pow(tau, 4.0);
        *gi = num / tr;
        // d/dtr with tau = 1 - tr
        *dgi = -dnum / tr - num / (tr * tr);
    }
    let [g0, g1, g2] = g;
    let [dg0, dg1, dg2] = dg;
    let p = pc * libm::exp((g0 + omega * g1) + (omega * omega) * g2);
    pressure_grad(
        x,
        (dg0 + omega * dg1) + (omega * omega) * dg2,
        g1 + 2.0 * omega * g2,
        p,
    )
}

fn limits_pressure(x: [f64; 4], u: [f64; 4], r: [[f64; 4]; 4]) -> Limits {
    let ([x0, x1, _, x3], [u0, u1, _, u3]) = (x, u);
    let sd_gap = lin_sd(&[-1.0, 0.0, 0.0, 1.0], u, r);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("tc")
            .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("pc"))
            .or_else(|| {
                (near(x3, u3, 0.0, f64::INFINITY) || near(x3 - x0, sd_gap, f64::NEG_INFINITY, 0.0))
                    .then_some("t")
            }),
        pole: None,
    }
}

const LEE_KESLER_PRESSURE_SPEC: Spec<4> = Spec {
    names: ["tc", "pc", "omega", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `pc` is not finite here",
        "the slope for input `omega` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_lee_kesler_pressure,
    limits: limits_pressure,
};

const AMBROSE_WALTON_PRESSURE_SPEC: Spec<4> = Spec {
    names: ["tc", "pc", "omega", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `pc` is not finite here",
        "the slope for input `omega` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_ambrose_walton_pressure,
    limits: limits_pressure,
};

/// Uncertain form of [`lee_kesler_pressure`]: vapor pressure, Pa
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range (`t <= tc`, all above 0) is within 2 standard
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
/// use ricemath_chem_props::vapor_cs::lee_kesler_pressure_u;
/// // Invented inputs, not property data.
/// let r = lee_kesler_pressure_u(
///     Measured::new(560.0, 2.0).unwrap(),
///     Measured::new(4.5e6, 1.0e4).unwrap(),
///     Measured::new(0.35, 0.01).unwrap(),
///     Measured::new(300.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`lee_kesler_pressure_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`lee_kesler_pressure_propagate`] for arrays, correlation and the gradient.
pub fn lee_kesler_pressure_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &LEE_KESLER_PRESSURE_SPEC,
        lee_kesler_pressure(tc.value(), pc.value(), omega.value(), t.value()),
        [tc, pc, omega, t],
    )
}

/// Lower-level form of [`lee_kesler_pressure_u`]: arrays of values and standard deviations, an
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
/// use ricemath_chem_props::vapor_cs::lee_kesler_pressure_propagate;
/// // Invented inputs, not property data.
/// let p = lee_kesler_pressure_propagate([560.0, 4.5e6, 0.35, 300.0], [2.0, 1.0e4, 0.01, 1.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lee_kesler_pressure_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`lee_kesler_pressure_u`] for the form with one measured number per input.
pub fn lee_kesler_pressure_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &LEE_KESLER_PRESSURE_SPEC,
        lee_kesler_pressure(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

/// Uncertain form of [`ambrose_walton_pressure`]: vapor pressure, Pa
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range (`t <= tc`, all above 0) is within 2 standard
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
/// use ricemath_chem_props::vapor_cs::ambrose_walton_pressure_u;
/// // Invented inputs, not property data.
/// let r = ambrose_walton_pressure_u(
///     Measured::new(560.0, 2.0).unwrap(),
///     Measured::new(4.5e6, 1.0e4).unwrap(),
///     Measured::new(0.35, 0.01).unwrap(),
///     Measured::new(300.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`ambrose_walton_pressure_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`ambrose_walton_pressure_propagate`] for arrays, correlation and the gradient.
pub fn ambrose_walton_pressure_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &AMBROSE_WALTON_PRESSURE_SPEC,
        ambrose_walton_pressure(tc.value(), pc.value(), omega.value(), t.value()),
        [tc, pc, omega, t],
    )
}

/// Lower-level form of [`ambrose_walton_pressure_u`]: arrays of values and standard deviations,
/// an optional correlation matrix, and the full gradient (also of an exact input).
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
/// use ricemath_chem_props::vapor_cs::ambrose_walton_pressure_propagate;
/// // Invented inputs, not property data.
/// let p = ambrose_walton_pressure_propagate([560.0, 4.5e6, 0.35, 300.0], [2.0, 1.0e4, 0.01, 1.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`ambrose_walton_pressure_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`ambrose_walton_pressure_u`] for the form with one measured number per input.
pub fn ambrose_walton_pressure_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &AMBROSE_WALTON_PRESSURE_SPEC,
        ambrose_walton_pressure(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

fn grad_acentric_factor(x: [f64; 2]) -> [f64; 2] {
    let [pc, psat] = x;
    let k = core::f64::consts::LN_10;
    [1.0 / (pc * k), -1.0 / (psat * k)]
}

fn limits_acentric_factor(x: [f64; 2], u: [f64; 2], _r: [[f64; 2]; 2]) -> Limits {
    let ([x0, x1], [u0, u1]) = (x, u);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("pc")
            .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("psat")),
        pole: None,
    }
}

const ACENTRIC_FACTOR_SPEC: Spec<2> = Spec {
    names: ["pc", "psat"],
    noslope: [
        "the slope for input `pc` is not finite here",
        "the slope for input `psat` is not finite here",
    ],
    grad: grad_acentric_factor,
    limits: limits_acentric_factor,
};

/// Uncertain form of [`acentric_factor`]: the acentric factor, dimensionless
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input that is within 2 standard deviations of 0. See
/// `docs/uncertainty-scope.md` for the limits.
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
/// use ricemath_chem_props::vapor_cs::acentric_factor_u;
/// // Invented inputs, not property data.
/// let r = acentric_factor_u(
///     Measured::new(4.5e6, 1.0e4).unwrap(),
///     Measured::new(5.0e5, 1.0e3).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`acentric_factor_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`acentric_factor_propagate`] for arrays, correlation and the gradient.
pub fn acentric_factor_u<T: Float>(
    pc: Measured<T>,
    psat: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &ACENTRIC_FACTOR_SPEC,
        acentric_factor(pc.value(), psat.value()),
        [pc, psat],
    )
}

/// Lower-level form of [`acentric_factor_u`]: arrays of values and standard deviations, an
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
/// use ricemath_chem_props::vapor_cs::acentric_factor_propagate;
/// // Invented inputs, not property data.
/// let p = acentric_factor_propagate([4.5e6, 5.0e5], [1.0e4, 1.0e3], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`acentric_factor_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`acentric_factor_u`] for the form with one measured number per input.
pub fn acentric_factor_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [xv0, xv1] = x;
    run_propagate(
        &ACENTRIC_FACTOR_SPEC,
        acentric_factor(xv0, xv1),
        x,
        u,
        r,
    )
}

fn grad_lee_kesler_acentric(x: [f64; 3]) -> [f64; 3] {
    let [tc, pc, tb] = x;
    let (f0, f1, d0, d1) = lee_kesler_terms_d(tb / tc);
    let omega = (libm::log(ATM / pc) - f0) / f1;
    let dth = -(d0 + omega * d1) / f1;
    [dth * (-tb / (tc * tc)), -1.0 / (pc * f1), dth / tc]
}

fn limits_lee_kesler_acentric(x: [f64; 3], u: [f64; 3], r: [[f64; 3]; 3]) -> Limits {
    let ([x0, x1, x2], [u0, u1, _]) = (x, u);
    let (_, f1, _, d1) = lee_kesler_terms_d(x2 / x0);
    let sd_f1 = lin_sd(&[d1 * (-x2 / (x0 * x0)), 0.0, d1 / x0], u, r);
    let sd_gap = lin_sd(&[-1.0, 0.0, 1.0], u, r);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("tc")
            .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("pc"))
            .or_else(|| {
                (near(x2, u[2], 0.0, f64::INFINITY)
                    || near(x2 - x0, sd_gap, f64::NEG_INFINITY, 0.0))
                .then_some("tb")
            }),
        pole: (f1.abs() <= 2.0 * sd_f1)
            .then_some("f1(tb / tc) is within 2 standard deviations of 0: the slope is not finite"),
    }
}

const LEE_KESLER_ACENTRIC_SPEC: Spec<3> = Spec {
    names: ["tc", "pc", "tb"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `pc` is not finite here",
        "the slope for input `tb` is not finite here",
    ],
    grad: grad_lee_kesler_acentric,
    limits: limits_lee_kesler_acentric,
};

/// Uncertain form of [`lee_kesler_acentric`]: the acentric factor, dimensionless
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
/// `f1(tb / tc)` is within 2 standard deviations of 0 (a pole).
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::vapor_cs::lee_kesler_acentric_u;
/// // Invented inputs, not property data.
/// let r = lee_kesler_acentric_u(
///     Measured::new(640.0, 2.0).unwrap(),
///     Measured::new(3.2e6, 1.0e4).unwrap(),
///     Measured::new(400.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`lee_kesler_acentric_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`lee_kesler_acentric_propagate`] for arrays, correlation and the gradient.
pub fn lee_kesler_acentric_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    tb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &LEE_KESLER_ACENTRIC_SPEC,
        lee_kesler_acentric(tc.value(), pc.value(), tb.value()),
        [tc, pc, tb],
    )
}

/// Lower-level form of [`lee_kesler_acentric_u`]: arrays of values and standard deviations, an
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
/// use ricemath_chem_props::vapor_cs::lee_kesler_acentric_propagate;
/// // Invented inputs, not property data.
/// let p = lee_kesler_acentric_propagate([640.0, 3.2e6, 400.0], [2.0, 1.0e4, 1.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`lee_kesler_acentric_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`lee_kesler_acentric_u`] for the form with one measured number per input.
pub fn lee_kesler_acentric_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [xv0, xv1, xv2] = x;
    run_propagate(
        &LEE_KESLER_ACENTRIC_SPEC,
        lee_kesler_acentric(xv0, xv1, xv2),
        x,
        u,
        r,
    )
}
