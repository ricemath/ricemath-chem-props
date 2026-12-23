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

/// It estimates the viscosity of a liquid at a high temperature. Use it when you know the critical
/// point and the acentric factor.
///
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
/// Get `omega` from [`acentric_factor`](crate::acentric_factor). Use
/// [`dippr_101`](crate::dippr_101) when you have a fitted equation for the viscosity of the liquid.
/// For gas viscosity use [`chapman_enskog_viscosity`]. Read more about the
/// [viscosity](https://en.wikipedia.org/wiki/Viscosity).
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

/// It estimates the viscosity of a dilute gas at a given temperature. You need the size and the
/// stickiness of the molecule.
///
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
/// Pass the viscosity to [`eucken_conductivity`] or [`eucken_modified_conductivity`] to get the
/// [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of the gas. For a
/// pair of unlike molecules, use [`lorentz_sigma`](crate::mixture::lorentz_sigma) and
/// [`berthelot_epsilon`](crate::mixture::berthelot_epsilon) to get `sigma` and `eps_k`. Read more:
/// [Chapman-Enskog theory](https://en.wikipedia.org/wiki/Chapman%E2%80%93Enskog_theory).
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

/// It estimates how well a liquid carries heat. You need its critical and boiling temperatures.
///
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
/// Get `tb`, `tc` from your own data, or from [`joback_tb`](crate::joback_tb) and
/// [`joback_tc`](crate::joback_tc). For a gas use [`eucken_conductivity`]. Read more about the
/// [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity).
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

/// It estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
///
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
/// Get `eta` from [`chapman_enskog_viscosity`]. [`eucken_modified_conductivity`] is the closer fit
/// for molecules with more than one atom. Read more about the [thermal
/// conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity).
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

/// It estimates how well a dilute gas carries heat. It is a closer fit than [`eucken_conductivity`]
/// for molecules with more than one atom.
///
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
/// Use it in place of [`eucken_conductivity`]. Get `eta` from [`chapman_enskog_viscosity`]. Read
/// more about the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity).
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
