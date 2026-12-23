//! Viscosity and thermal conductivity estimates: Letsou-Stiel, Chapman-Enskog (Neufeld), Sato-Riedel, Eucken.
//!
//! Status: implemented. Row `TRANSPORT-ESTIMATES` writes this module and its test file `tests/transport.rs`, and sets
//! `status: implemented` in `spec/transport.yaml`. Spec: `spec/transport.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn letsou_stiel_viscosity<T: Float>(tc: T, pc: T, omega: T, mw: T, t: T) -> Result<T, Error>
//! pub fn chapman_enskog_viscosity<T: Float>(mw: T, sigma: T, eps_k: T, t: T) -> Result<T, Error>
//! pub fn sato_riedel_conductivity<T: Float>(tc: T, tb: T, mw: T, t: T) -> Result<T, Error>
//! pub fn eucken_conductivity<T: Float>(mw: T, cv: T, eta: T) -> Result<T, Error>
//! pub fn eucken_modified_conductivity<T: Float>(mw: T, cv: T, eta: T) -> Result<T, Error>
//! ```
//!
//! Units: K, Pa, molar mass `mw` in g/mol, `sigma` in angstrom, `eps_k` (epsilon / k) in K, `cv`
//! in J/(mol K), viscosity in Pa s, conductivity in W/(m K).
//!
//! Input rules, in the order of the signature: every argument `positive`, except `omega`
//! `finite`; `sato_riedel_conductivity`: `tb` must be less than `tc` (`invalid("tb", ..)`, right
//! after the check of `tb`) and `at_most("t", t, tc)`.
//!
//! Method (`R = crate::GAS_CONSTANT`):
//!
//! ```text
//! letsou_stiel: tr = t / tc, tr2 = tr tr
//!   e0 = ((1.5174 - 2.135 tr) + 0.75 tr2) * 1e-5;  e1 = ((4.2552 - 7.674 tr) + 3.4 tr2) * 1e-5
//!   xi = ((2173.424 * pow(tc, 1.0 / 6.0)) / sqrt(mw)) / pow(pc, 2.0 / 3.0)
//!   eta = (e0 + omega e1) / xi
//! chapman_enskog: ts = t / eps_k
//!   om = (1.16145 pow(ts, -0.14874) + 0.52487 exp(-0.77320 ts)) + 2.16178 exp(-2.43787 ts)
//!   eta = (2.669e-6 * sqrt(mw t)) / ((sigma sigma) om)
//! sato_riedel: e = 2.0 / 3.0, w = (tc - t) / tc, wb = (tc - tb) / tc
//!   k = ((1.11 / sqrt(mw)) (3 + 20 pow(w, e))) / (3 + 20 pow(wb, e))
//! eucken:          k = (eta (cv + 2.25 R)) / (mw * 1e-3)
//! eucken_modified: k = (eta (1.32 cv + 1.77 R)) / (mw * 1e-3)
//! ```
//!
//! Results through `value_positive` (Letsou-Stiel gives `NoValue` above its range, where
//! `e0 + omega e1 < 0`).
//!
//! Fixture layout: case fields named as the arguments, column `t`; Eucken: case `mw`,
//! `x = [cv, eta]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, at_most, finite, invalid, positive, value_positive};
use crate::float::Float;
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, lin_sd, near, run_propagate,
    run_u,
};

/// Letsou-Stiel liquid viscosity: `eta = (e0 + omega e1) / xi`, with `e0`, `e1` and
/// `xi` defined in the module formula. The result is in Pa s.
///
/// `tc` and `t` are in K, `pc` in Pa, `mw` in g/mol and `omega` is dimensionless.
/// All inputs must be finite; all except `omega` must be greater than zero.
///
/// # Usage
///
/// Pass caller parameters in the module units to estimate the transport property.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order.
/// [`Error::NoValue`] for a negative result (outside the method range), overflow or
/// a nonzero result below the smallest normal value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::transport::letsou_stiel_viscosity;
/// // Invented inputs, not property data.
/// let value = letsou_stiel_viscosity(640.0_f64, 3.2e6, 0.2, 44.0, 400.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Get `omega` from [`acentric_factor`](crate::acentric_factor). Use [`dippr_101`](crate::dippr_101) when you have a fitted equation for the viscosity of the liquid. For gas viscosity use [`chapman_enskog_viscosity`]. Read about the [viscosity](https://en.wikipedia.org/wiki/Viscosity).
///
/// # See also
///
/// [`chapman_enskog_viscosity`] for a related calculation.
pub fn letsou_stiel_viscosity<T: Float>(tc: T, pc: T, omega: T, mw: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let omega = finite("omega", omega)?;
    let mw = positive("mw", mw)?;
    let t = positive("t", t)?;
    let tr = t / tc;
    let tr2 = tr * tr;
    let e0 = ((1.5174 - 2.135 * tr) + 0.75 * tr2) * 1e-5;
    let e1 = ((4.2552 - 7.674 * tr) + 3.4 * tr2) * 1e-5;
    let xi = ((2173.424 * libm::pow(tc, 1.0 / 6.0)) / libm::sqrt(mw)) / libm::pow(pc, 2.0 / 3.0);
    value_positive((e0 + omega * e1) / xi)
}

/// Chapman-Enskog gas viscosity: `eta = 2.669e-6 sqrt(mw t) / (sigma^2 om)` in Pa s.
/// The Neufeld collision integral `om` is defined in the module formula.
///
/// `mw` is in g/mol, `sigma` in angstrom, and `eps_k` and `t` in K.
/// Each argument must be finite and greater than zero.
///
/// # Usage
///
/// Pass caller parameters in the module units to estimate the transport property.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order.
/// [`Error::NoValue`] when the result is not finite, negative, or nonzero and below
/// the smallest normal value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::transport::chapman_enskog_viscosity;
/// // Invented inputs, not property data.
/// let value = chapman_enskog_viscosity(44.0_f64, 3.5, 200.0, 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Pass the viscosity to [`eucken_conductivity`] or [`eucken_modified_conductivity`] to get the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of the gas. For a pair of unlike molecules, use [`lorentz_sigma`](crate::mixture::lorentz_sigma) and [`berthelot_epsilon`](crate::mixture::berthelot_epsilon) to get `sigma` and `eps_k`.
///
/// # See also
///
/// [`sato_riedel_conductivity`] for a related calculation.
pub fn chapman_enskog_viscosity<T: Float>(mw: T, sigma: T, eps_k: T, t: T) -> Result<T, Error> {
    let mw = positive("mw", mw)?;
    let sigma = positive("sigma", sigma)?;
    let eps_k = positive("eps_k", eps_k)?;
    let t = positive("t", t)?;
    let ts = t / eps_k;
    let om = (1.16145 * libm::pow(ts, -0.14874) + 0.52487 * libm::exp(-0.77320 * ts))
        + 2.16178 * libm::exp(-2.43787 * ts);
    value_positive((2.669e-6 * libm::sqrt(mw * t)) / ((sigma * sigma) * om))
}

/// Sato-Riedel liquid conductivity in W/(m K):
/// `k = ((1.11 / sqrt(mw)) (3 + 20 w^(2/3))) / (3 + 20 wb^(2/3))`,
/// where `w = (tc - t) / tc` and `wb = (tc - tb) / tc`.
///
/// `tc`, `tb` and `t` are in K; `mw` is in g/mol. All must be finite and greater
/// than zero, with `tb < tc` and `t <= tc`.
///
/// # Usage
///
/// Pass caller parameters in the module units to estimate the transport property.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order;
/// the bound on `tb` is checked before `mw`. [`Error::NoValue`] when the result is
/// not finite, negative, or nonzero and below the smallest normal value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::transport::sato_riedel_conductivity;
/// // Invented test inputs, not property data. At t = tb, k = 1.11 / sqrt(mw).
/// let k = sato_riedel_conductivity(600.0_f64, 390.0, 81.0, 390.0).unwrap();
/// assert!((k - 1.11 / 9.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Get `tb`, `tc` from your own data, or from [`joback_tb`](crate::joback_tb) and [`joback_tc`](crate::joback_tc). For a gas use [`eucken_conductivity`]. Read about the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity).
///
/// # See also
///
/// [`eucken_conductivity`] for a related calculation.
pub fn sato_riedel_conductivity<T: Float>(tc: T, tb: T, mw: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let tb = positive("tb", tb)?;
    if tb >= tc {
        return Err(invalid("tb", "must be less than the critical temperature"));
    }
    let mw = positive("mw", mw)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let e = 2.0 / 3.0;
    let w = (tc - t) / tc;
    let wb = (tc - tb) / tc;
    value_positive(
        ((1.11 / libm::sqrt(mw)) * (3.0 + 20.0 * libm::pow(w, e)))
            / (3.0 + 20.0 * libm::pow(wb, e)),
    )
}

/// Eucken gas conductivity: `k = eta (cv + 2.25 R) / (mw * 1e-3)` in W/(m K).
///
/// `mw` is in g/mol, `cv` in J/(mol K) and `eta` in Pa s.
/// Each argument must be finite and greater than zero.
///
/// # Usage
///
/// Pass caller parameters in the module units to estimate the transport property.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order.
/// [`Error::NoValue`] when the result is not finite, negative, or nonzero and below
/// the smallest normal value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::transport::eucken_conductivity;
/// // Invented inputs, not property data.
/// let value = eucken_conductivity(44.0_f64, 30.0, 0.00001).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Get `eta` from [`chapman_enskog_viscosity`]. [`eucken_modified_conductivity`] is the closer fit for molecules with more than one atom. Read about the [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas).
///
/// # See also
///
/// [`eucken_modified_conductivity`] for a related calculation.
pub fn eucken_conductivity<T: Float>(mw: T, cv: T, eta: T) -> Result<T, Error> {
    let mw = positive("mw", mw)?;
    let cv = positive("cv", cv)?;
    let eta = positive("eta", eta)?;
    value_positive((eta * (cv + 2.25 * crate::GAS_CONSTANT)) / (mw * 1e-3))
}

/// Modified Eucken gas conductivity:
/// `k = eta (1.32 cv + 1.77 R) / (mw * 1e-3)` in W/(m K).
///
/// `mw` is in g/mol, `cv` in J/(mol K) and `eta` in Pa s.
/// Each argument must be finite and greater than zero.
///
/// # Usage
///
/// Pass caller parameters in the module units to estimate the transport property.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order.
/// [`Error::NoValue`] when the result is not finite, negative, or nonzero and below
/// the smallest normal value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::transport::eucken_modified_conductivity;
/// // Invented inputs, not property data.
/// let value = eucken_modified_conductivity(44.0_f64, 30.0, 0.00001).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use it in place of [`eucken_conductivity`]. Get `eta` from [`chapman_enskog_viscosity`]. Read about the [gas constant](https://en.wikipedia.org/wiki/Gas_constant).
///
/// # See also
///
/// [`letsou_stiel_viscosity`] for a related calculation.
pub fn eucken_modified_conductivity<T: Float>(mw: T, cv: T, eta: T) -> Result<T, Error> {
    let mw = positive("mw", mw)?;
    let cv = positive("cv", cv)?;
    let eta = positive("eta", eta)?;
    value_positive((eta * (1.32 * cv + 1.77 * crate::GAS_CONSTANT)) / (mw * 1e-3))
}

fn grad_letsou(x: [f64; 5]) -> [f64; 5] {
    let [tc, pc, omega, mw, t] = x;
    let tr = t / tc;
    let tr2 = tr * tr;
    let e0 = ((1.5174 - 2.135 * tr) + 0.75 * tr2) * 1e-5;
    let e1 = ((4.2552 - 7.674 * tr) + 3.4 * tr2) * 1e-5;
    let d0 = (-2.135 + 1.5 * tr) * 1e-5;
    let d1 = (-7.674 + 6.8 * tr) * 1e-5;
    let xi = ((2173.424 * libm::pow(tc, 1.0 / 6.0)) / libm::sqrt(mw)) / libm::pow(pc, 2.0 / 3.0);
    let eta = (e0 + omega * e1) / xi;
    let dn = (d0 + omega * d1) / xi;
    [
        dn * (-t / (tc * tc)) - eta / (6.0 * tc),
        eta * (2.0 / 3.0) / pc,
        e1 / xi,
        eta / (2.0 * mw),
        dn / tc,
    ]
}

fn limits_letsou(x: [f64; 5], u: [f64; 5], _r: [[f64; 5]; 5]) -> Limits {
    let ([x0, x1, _, x3, x4], [u0, u1, _, u3, u4]) = (x, u);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("tc")
            .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("pc"))
            .or_else(|| near(x3, u3, 0.0, f64::INFINITY).then_some("mw"))
            .or_else(|| near(x4, u4, 0.0, f64::INFINITY).then_some("t")),
        pole: None,
    }
}

const LETSOU_STIEL_VISCOSITY_SPEC: Spec<5> = Spec {
    names: ["tc", "pc", "omega", "mw", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `pc` is not finite here",
        "the slope for input `omega` is not finite here",
        "the slope for input `mw` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_letsou,
    limits: limits_letsou,
};

/// Uncertain form of [`letsou_stiel_viscosity`]: liquid viscosity, Pa s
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
/// use ricemath_chem_props::transport::letsou_stiel_viscosity_u;
/// // Invented inputs, not property data.
/// let r = letsou_stiel_viscosity_u(
///     Measured::new(600.0, 5.0).unwrap(),
///     Measured::new(3.0e6, 1.0e4).unwrap(),
///     Measured::new(0.3, 0.01).unwrap(),
///     Measured::new(100.0, 1.0).unwrap(),
///     Measured::new(350.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`letsou_stiel_viscosity_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`letsou_stiel_viscosity_propagate`] for arrays, correlation and the gradient.
pub fn letsou_stiel_viscosity_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    mw: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &LETSOU_STIEL_VISCOSITY_SPEC,
        letsou_stiel_viscosity(tc.value(), pc.value(), omega.value(), mw.value(), t.value()),
        [tc, pc, omega, mw, t],
    )
}

/// Lower-level form of [`letsou_stiel_viscosity_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::transport::letsou_stiel_viscosity_propagate;
/// // Invented inputs, not property data.
/// let p = letsou_stiel_viscosity_propagate([600.0, 3.0e6, 0.3, 100.0, 350.0], [5.0, 1.0e4, 0.01, 1.0, 1.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`letsou_stiel_viscosity_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`letsou_stiel_viscosity_u`] for the form with one measured number per input.
pub fn letsou_stiel_viscosity_propagate<T: Float>(
    x: [T; 5],
    u: [T; 5],
    r: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [xv0, xv1, xv2, xv3, xv4] = x;
    run_propagate(
        &LETSOU_STIEL_VISCOSITY_SPEC,
        letsou_stiel_viscosity(xv0, xv1, xv2, xv3, xv4),
        x,
        u,
        r,
    )
}

fn grad_chapman(x: [f64; 4]) -> [f64; 4] {
    let [mw, sigma, eps_k, t] = x;
    let ts = t / eps_k;
    let om = (1.16145 * libm::pow(ts, -0.14874) + 0.52487 * libm::exp(-0.77320 * ts))
        + 2.16178 * libm::exp(-2.43787 * ts);
    let dom = ((-0.14874 * 1.16145) * libm::pow(ts, -1.14874)
        + (-0.77320 * 0.52487) * libm::exp(-0.77320 * ts))
        + (-2.43787 * 2.16178) * libm::exp(-2.43787 * ts);
    let eta = (2.669e-6 * libm::sqrt(mw * t)) / ((sigma * sigma) * om);
    let r = dom / om;
    [
        eta / (2.0 * mw),
        -2.0 * eta / sigma,
        eta * r * t / (eps_k * eps_k),
        eta * (1.0 / (2.0 * t) - r / eps_k),
    ]
}

fn limits_chapman(x: [f64; 4], u: [f64; 4], _r: [[f64; 4]; 4]) -> Limits {
    let ([x0, x1, x2, x3], [u0, u1, u2, u3]) = (x, u);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("mw")
            .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("sigma"))
            .or_else(|| near(x2, u2, 0.0, f64::INFINITY).then_some("eps_k"))
            .or_else(|| near(x3, u3, 0.0, f64::INFINITY).then_some("t")),
        pole: None,
    }
}

const CHAPMAN_ENSKOG_VISCOSITY_SPEC: Spec<4> = Spec {
    names: ["mw", "sigma", "eps_k", "t"],
    noslope: [
        "the slope for input `mw` is not finite here",
        "the slope for input `sigma` is not finite here",
        "the slope for input `eps_k` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_chapman,
    limits: limits_chapman,
};

/// Uncertain form of [`chapman_enskog_viscosity`]: dilute-gas viscosity, Pa s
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
/// use ricemath_chem_props::transport::chapman_enskog_viscosity_u;
/// // Invented inputs, not property data.
/// let r = chapman_enskog_viscosity_u(
///     Measured::new(30.0, 0.5).unwrap(),
///     Measured::new(4.0, 0.05).unwrap(),
///     Measured::new(200.0, 5.0).unwrap(),
///     Measured::new(400.0, 2.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`chapman_enskog_viscosity_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`chapman_enskog_viscosity_propagate`] for arrays, correlation and the gradient.
pub fn chapman_enskog_viscosity_u<T: Float>(
    mw: Measured<T>,
    sigma: Measured<T>,
    eps_k: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &CHAPMAN_ENSKOG_VISCOSITY_SPEC,
        chapman_enskog_viscosity(mw.value(), sigma.value(), eps_k.value(), t.value()),
        [mw, sigma, eps_k, t],
    )
}

/// Lower-level form of [`chapman_enskog_viscosity_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::transport::chapman_enskog_viscosity_propagate;
/// // Invented inputs, not property data.
/// let p = chapman_enskog_viscosity_propagate([30.0, 4.0, 200.0, 400.0], [0.5, 0.05, 5.0, 2.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`chapman_enskog_viscosity_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`chapman_enskog_viscosity_u`] for the form with one measured number per input.
pub fn chapman_enskog_viscosity_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &CHAPMAN_ENSKOG_VISCOSITY_SPEC,
        chapman_enskog_viscosity(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

fn grad_sato(x: [f64; 4]) -> [f64; 4] {
    let [tc, tb, mw, t] = x;
    let e = 2.0 / 3.0;
    let w = (tc - t) / tc;
    let wb = (tc - tb) / tc;
    let a = 3.0 + 20.0 * libm::pow(w, e);
    let b = 3.0 + 20.0 * libm::pow(wb, e);
    let k = ((1.11 / libm::sqrt(mw)) * a) / b;
    let da = 20.0 * e * libm::pow(w, e - 1.0);
    let db = 20.0 * e * libm::pow(wb, e - 1.0);
    let ka = k / a * da;
    let kb = k / b * db;
    [
        (ka * t - kb * tb) / (tc * tc),
        kb / tc,
        -k / (2.0 * mw),
        -ka / tc,
    ]
}

/// `t = tc` is the edge of the range (the slope is infinite there): a nominal point inside the
/// range near it gives the normal result with the warning.
fn limits_sato(x: [f64; 4], u: [f64; 4], r: [[f64; 4]; 4]) -> Limits {
    let ([tc, tb, mw, t], [utc, utb, umw, ut]) = (x, u);
    let warning = near(tc, utc, 0.0, f64::INFINITY)
        .then_some("tc")
        .or_else(|| near(tb, utb, 0.0, f64::INFINITY).then_some("tb"))
        .or_else(|| near(mw, umw, 0.0, f64::INFINITY).then_some("mw"))
        .or_else(|| near(t, ut, 0.0, f64::INFINITY).then_some("t"))
        .or_else(|| (tc - t <= 2.0 * lin_sd(&[1.0, 0.0, 0.0, -1.0], u, r)).then_some("t"))
        .or_else(|| (tc - tb <= 2.0 * lin_sd(&[1.0, -1.0, 0.0, 0.0], u, r)).then_some("tb"));
    Limits {
        warning,
        pole: None,
    }
}

const SATO_RIEDEL_CONDUCTIVITY_SPEC: Spec<4> = Spec {
    names: ["tc", "tb", "mw", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `tb` is not finite here",
        "the slope for input `mw` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_sato,
    limits: limits_sato,
};

/// Uncertain form of [`sato_riedel_conductivity`]: liquid thermal conductivity, W/(m K)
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
/// use ricemath_chem_props::transport::sato_riedel_conductivity_u;
/// // Invented inputs, not property data.
/// let r = sato_riedel_conductivity_u(
///     Measured::new(600.0, 5.0).unwrap(),
///     Measured::new(400.0, 2.0).unwrap(),
///     Measured::new(100.0, 1.0).unwrap(),
///     Measured::new(300.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`sato_riedel_conductivity_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`sato_riedel_conductivity_propagate`] for arrays, correlation and the gradient.
pub fn sato_riedel_conductivity_u<T: Float>(
    tc: Measured<T>,
    tb: Measured<T>,
    mw: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &SATO_RIEDEL_CONDUCTIVITY_SPEC,
        sato_riedel_conductivity(tc.value(), tb.value(), mw.value(), t.value()),
        [tc, tb, mw, t],
    )
}

/// Lower-level form of [`sato_riedel_conductivity_u`]: arrays of values and standard deviations, an optional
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
/// use ricemath_chem_props::transport::sato_riedel_conductivity_propagate;
/// // Invented inputs, not property data.
/// let p = sato_riedel_conductivity_propagate([600.0, 400.0, 100.0, 300.0], [5.0, 2.0, 1.0, 1.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`sato_riedel_conductivity_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`sato_riedel_conductivity_u`] for the form with one measured number per input.
pub fn sato_riedel_conductivity_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &SATO_RIEDEL_CONDUCTIVITY_SPEC,
        sato_riedel_conductivity(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

fn limits_eucken(x: [f64; 3], u: [f64; 3], _r: [[f64; 3]; 3]) -> Limits {
    let ([x0, x1, x2], [u0, u1, u2]) = (x, u);
    Limits {
        warning: near(x0, u0, 0.0, f64::INFINITY)
            .then_some("mw")
            .or_else(|| near(x1, u1, 0.0, f64::INFINITY).then_some("cv"))
            .or_else(|| near(x2, u2, 0.0, f64::INFINITY).then_some("eta")),
        pole: None,
    }
}

fn grad_eucken(x: [f64; 3]) -> [f64; 3] {
    let [mw, cv, eta] = x;
    let k = (eta * (cv + 2.25 * crate::GAS_CONSTANT)) / (mw * 1e-3);
    [-k / mw, eta / (mw * 1e-3), k / eta]
}

fn grad_eucken_modified(x: [f64; 3]) -> [f64; 3] {
    let [mw, cv, eta] = x;
    let k = (eta * (1.32 * cv + 1.77 * crate::GAS_CONSTANT)) / (mw * 1e-3);
    [-k / mw, (eta * 1.32) / (mw * 1e-3), k / eta]
}

const EUCKEN_CONDUCTIVITY_SPEC: Spec<3> = Spec {
    names: ["mw", "cv", "eta"],
    noslope: [
        "the slope for input `mw` is not finite here",
        "the slope for input `cv` is not finite here",
        "the slope for input `eta` is not finite here",
    ],
    grad: grad_eucken,
    limits: limits_eucken,
};

const EUCKEN_MODIFIED_CONDUCTIVITY_SPEC: Spec<3> = Spec {
    names: ["mw", "cv", "eta"],
    noslope: [
        "the slope for input `mw` is not finite here",
        "the slope for input `cv` is not finite here",
        "the slope for input `eta` is not finite here",
    ],
    grad: grad_eucken_modified,
    limits: limits_eucken,
};

/// Uncertain form of [`eucken_conductivity`]: gas conductivity, W/(m K)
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
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::BadStdDev`] for a bad
/// standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::transport::eucken_conductivity_u;
/// // Invented inputs, not property data.
/// let r = eucken_conductivity_u(
///     Measured::new(44.0, 0.1).unwrap(),
///     Measured::new(30.0, 0.5).unwrap(),
///     Measured::new(1.0e-5, 1.0e-7).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`eucken_conductivity_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`eucken_conductivity_propagate`] for arrays, correlation and the gradient.
pub fn eucken_conductivity_u<T: Float>(
    mw: Measured<T>,
    cv: Measured<T>,
    eta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &EUCKEN_CONDUCTIVITY_SPEC,
        eucken_conductivity(mw.value(), cv.value(), eta.value()),
        [mw, cv, eta],
    )
}

/// Lower-level form of [`eucken_conductivity_u`]: arrays of values and standard deviations, an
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
/// use ricemath_chem_props::transport::eucken_conductivity_propagate;
/// // Invented inputs, not property data.
/// let p = eucken_conductivity_propagate([44.0, 30.0, 1.0e-5], [0.1, 0.5, 1.0e-7], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`eucken_conductivity_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`eucken_conductivity_u`] for the form with one measured number per input.
pub fn eucken_conductivity_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [xv0, xv1, xv2] = x;
    run_propagate(
        &EUCKEN_CONDUCTIVITY_SPEC,
        eucken_conductivity(xv0, xv1, xv2),
        x,
        u,
        r,
    )
}

/// Uncertain form of [`eucken_modified_conductivity`]: gas conductivity, W/(m K)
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
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::BadStdDev`] for a bad
/// standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::transport::eucken_modified_conductivity_u;
/// // Invented inputs, not property data.
/// let r = eucken_modified_conductivity_u(
///     Measured::new(44.0, 0.1).unwrap(),
///     Measured::new(30.0, 0.5).unwrap(),
///     Measured::new(1.0e-5, 1.0e-7).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// [`eucken_modified_conductivity_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`eucken_modified_conductivity_propagate`] for arrays, correlation and the gradient.
pub fn eucken_modified_conductivity_u<T: Float>(
    mw: Measured<T>,
    cv: Measured<T>,
    eta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &EUCKEN_MODIFIED_CONDUCTIVITY_SPEC,
        eucken_modified_conductivity(mw.value(), cv.value(), eta.value()),
        [mw, cv, eta],
    )
}

/// Lower-level form of [`eucken_modified_conductivity_u`]: arrays of values and standard
/// deviations, an optional correlation matrix, and the full gradient (also of an exact input).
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
/// use ricemath_chem_props::transport::eucken_modified_conductivity_propagate;
/// // Invented inputs, not property data.
/// let p = eucken_modified_conductivity_propagate([44.0, 30.0, 1.0e-5], [0.1, 0.5, 1.0e-7], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`eucken_modified_conductivity_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`eucken_modified_conductivity_u`] for the form with one measured number per input.
pub fn eucken_modified_conductivity_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [xv0, xv1, xv2] = x;
    run_propagate(
        &EUCKEN_MODIFIED_CONDUCTIVITY_SPEC,
        eucken_modified_conductivity(xv0, xv1, xv2),
        x,
        u,
        r,
    )
}
