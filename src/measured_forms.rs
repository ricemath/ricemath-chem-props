//! Measured coefficient forms, re-exported by their model modules.

use crate::Float;
use crate::dippr::{dippr_100, dippr_101, dippr_102, dippr_104, dippr_105, dippr_106, dippr_107};
use crate::inverse::{
    dippr_100_temperature, dippr_101_temperature, dippr_102_temperature, dippr_104_temperature,
    dippr_105_temperature, dippr_106_temperature, dippr_107_temperature, wagner_temperature,
    wagner36_temperature,
};
use crate::joback::{joback_cp, joback_viscosity};
use crate::nasa::{
    nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r, nasa9_h_rt, nasa9_s_r, shomate_cp,
    shomate_enthalpy, shomate_entropy,
};
use crate::uncertain::{Measured, Uncertain, UncertainError};
use crate::vapor::{wagner_pressure, wagner36_pressure};

/// Independent first-order uncertainty of [`dippr_100`], in the plain result's units.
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
/// use ricemath_chem_props::{dippr::dippr_100_u, uncertain::Measured};
/// let r = dippr_100_u(&[2.0_f64, 0.5, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_100`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_100`] for the model, range and units.
pub fn dippr_100_u<T: Float>(
    c: &[Measured<T>; 5],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_100(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| {
            dippr_100(&[x[0], x[1], x[2], x[3], x[4]], x[5])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`dippr_101`], in the plain result's units.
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
/// use ricemath_chem_props::{dippr::dippr_101_u, uncertain::Measured};
/// let r = dippr_101_u(&[1.0_f64, 0.0, 0.0, 0.0, 1.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_101`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_101`] for the model, range and units.
pub fn dippr_101_u<T: Float>(
    c: &[Measured<T>; 5],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_101(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| {
            dippr_101(&[x[0], x[1], x[2], x[3], x[4]], x[5])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`dippr_102`], in the plain result's units.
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
/// use ricemath_chem_props::{dippr::dippr_102_u, uncertain::Measured};
/// let r = dippr_102_u(&[1.0_f64, 0.5, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_102`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_102`] for the model, range and units.
pub fn dippr_102_u<T: Float>(
    c: &[Measured<T>; 4],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_102(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], t],
        &["c.0", "c.1", "c.2", "c.3", "t"],
        |x: &[f64; 5]| dippr_102(&[x[0], x[1], x[2], x[3]], x[4]).ok().map(|v| [v]),
    )
}

/// Independent first-order uncertainty of [`dippr_104`], in the plain result's units.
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
/// use ricemath_chem_props::{dippr::dippr_104_u, uncertain::Measured};
/// let r = dippr_104_u(&[1.0_f64, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_104`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_104`] for the model, range and units.
pub fn dippr_104_u<T: Float>(
    c: &[Measured<T>; 5],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_104(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| {
            dippr_104(&[x[0], x[1], x[2], x[3], x[4]], x[5])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`dippr_105`], in the plain result's units.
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
/// use ricemath_chem_props::{dippr::dippr_105_u, uncertain::Measured};
/// let r = dippr_105_u(&[1.0_f64, 2.0, 600.0, 0.3].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_105`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_105`] for the model, range and units.
pub fn dippr_105_u<T: Float>(
    c: &[Measured<T>; 4],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_105(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], t],
        &["c.0", "c.1", "c.2", "c.3", "t"],
        |x: &[f64; 5]| dippr_105(&[x[0], x[1], x[2], x[3]], x[4]).ok().map(|v| [v]),
    )
}

/// Independent first-order uncertainty of [`dippr_106`], in the plain result's units.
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
/// use ricemath_chem_props::{dippr::dippr_106_u, uncertain::Measured};
/// let r = dippr_106_u(&[2.0_f64, 0.5, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(600.0, 0.01).unwrap(), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_106`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_106`] for the model, range and units.
pub fn dippr_106_u<T: Float>(
    c: &[Measured<T>; 5],
    tc: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_106(&c.map(|m| m.value()), tc.value(), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], tc, t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "tc", "t"],
        |x: &[f64; 7]| {
            dippr_106(&[x[0], x[1], x[2], x[3], x[4]], x[5], x[6])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`dippr_107`], in the plain result's units.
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
/// use ricemath_chem_props::{dippr::dippr_107_u, uncertain::Measured};
/// let r = dippr_107_u(&[1.0_f64, 1.0, 1.0, 1.0, 1.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`dippr_107`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`dippr_107`] for the model, range and units.
pub fn dippr_107_u<T: Float>(
    c: &[Measured<T>; 5],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_107(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "t"],
        |x: &[f64; 6]| {
            dippr_107(&[x[0], x[1], x[2], x[3], x[4]], x[5])
                .ok()
                .map(|v| [v])
        },
    )
}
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
pub fn wagner_temperature_u<T: Float>(
    coef: &[Measured<T>; 4],
    tc: Measured<T>,
    pc: Measured<T>,
    p: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner_temperature(
        &coef.map(|m| m.value()),
        tc.value(),
        pc.value(),
        p.value(),
        t_lo,
        t_hi,
    )?;
    crate::numeric_slope::propagate(
        plain,
        [coef[0], coef[1], coef[2], coef[3], tc, pc, p],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "p"],
        |x: &[f64; 7]| {
            wagner_temperature(
                &[x[0], x[1], x[2], x[3]],
                x[4],
                x[5],
                x[6],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn wagner36_temperature_u<T: Float>(
    coef: &[Measured<T>; 4],
    tc: Measured<T>,
    pc: Measured<T>,
    p: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner36_temperature(
        &coef.map(|m| m.value()),
        tc.value(),
        pc.value(),
        p.value(),
        t_lo,
        t_hi,
    )?;
    crate::numeric_slope::propagate(
        plain,
        [coef[0], coef[1], coef[2], coef[3], tc, pc, p],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "p"],
        |x: &[f64; 7]| {
            wagner36_temperature(
                &[x[0], x[1], x[2], x[3]],
                x[4],
                x[5],
                x[6],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn dippr_100_temperature_u<T: Float>(
    c: &[Measured<T>; 5],
    y: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_100_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| {
            dippr_100_temperature(
                &[x[0], x[1], x[2], x[3], x[4]],
                x[5],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn dippr_101_temperature_u<T: Float>(
    c: &[Measured<T>; 5],
    y: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_101_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| {
            dippr_101_temperature(
                &[x[0], x[1], x[2], x[3], x[4]],
                x[5],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn dippr_102_temperature_u<T: Float>(
    c: &[Measured<T>; 4],
    y: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_102_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], y],
        &["c.0", "c.1", "c.2", "c.3", "y"],
        |x: &[f64; 5]| {
            dippr_102_temperature(
                &[x[0], x[1], x[2], x[3]],
                x[4],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn dippr_104_temperature_u<T: Float>(
    c: &[Measured<T>; 5],
    y: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_104_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| {
            dippr_104_temperature(
                &[x[0], x[1], x[2], x[3], x[4]],
                x[5],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn dippr_105_temperature_u<T: Float>(
    c: &[Measured<T>; 4],
    y: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_105_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], y],
        &["c.0", "c.1", "c.2", "c.3", "y"],
        |x: &[f64; 5]| {
            dippr_105_temperature(
                &[x[0], x[1], x[2], x[3]],
                x[4],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn dippr_107_temperature_u<T: Float>(
    c: &[Measured<T>; 5],
    y: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_107_temperature(&c.map(|m| m.value()), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "y"],
        |x: &[f64; 6]| {
            dippr_107_temperature(
                &[x[0], x[1], x[2], x[3], x[4]],
                x[5],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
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
pub fn dippr_106_temperature_u<T: Float>(
    c: &[Measured<T>; 5],
    tc: Measured<T>,
    y: Measured<T>,
    t_lo: T,
    t_hi: T,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dippr_106_temperature(&c.map(|m| m.value()), tc.value(), y.value(), t_lo, t_hi)?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], tc, y],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "tc", "y"],
        |x: &[f64; 7]| {
            dippr_106_temperature(
                &[x[0], x[1], x[2], x[3], x[4]],
                x[5],
                x[6],
                t_lo.to_f64(),
                t_hi.to_f64(),
            )
            .ok()
            .map(|v| [v])
        },
    )
}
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
pub fn joback_cp_u<T: Float>(
    sums: &[Measured<T>; 4],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = joback_cp(&sums.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [sums[0], sums[1], sums[2], sums[3], t],
        &["sums.0", "sums.1", "sums.2", "sums.3", "t"],
        |x: &[f64; 5]| joback_cp(&[x[0], x[1], x[2], x[3]], x[4]).ok().map(|v| [v]),
    )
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
pub fn joback_viscosity_u<T: Float>(
    mw: Measured<T>,
    sums: &[Measured<T>; 2],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = joback_viscosity(mw.value(), &sums.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [mw, sums[0], sums[1], t],
        &["mw", "sums.0", "sums.1", "t"],
        |x: &[f64; 4]| {
            joback_viscosity(x[0], &[x[1], x[2]], x[3])
                .ok()
                .map(|v| [v])
        },
    )
}
/// Independent first-order uncertainty of [`nasa7_cp_r`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::nasa7_cp_r_u, uncertain::Measured};
/// let r = nasa7_cp_r_u(&[3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`nasa7_cp_r`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`nasa7_cp_r`] for the model, range and units.
pub fn nasa7_cp_r_u<T: Float>(
    a: &[Measured<T>; 7],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa7_cp_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [a[0], a[1], a[2], a[3], a[4], a[5], a[6], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "t"],
        |x: &[f64; 8]| {
            nasa7_cp_r(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6]], x[7])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`nasa7_h_rt`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::nasa7_h_rt_u, uncertain::Measured};
/// let r = nasa7_h_rt_u(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`nasa7_h_rt`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`nasa7_h_rt`] for the model, range and units.
pub fn nasa7_h_rt_u<T: Float>(
    a: &[Measured<T>; 7],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa7_h_rt(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [a[0], a[1], a[2], a[3], a[4], a[5], a[6], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "t"],
        |x: &[f64; 8]| {
            nasa7_h_rt(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6]], x[7])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`nasa7_s_r`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::nasa7_s_r_u, uncertain::Measured};
/// let r = nasa7_s_r_u(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`nasa7_s_r`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`nasa7_s_r`] for the model, range and units.
pub fn nasa7_s_r_u<T: Float>(
    a: &[Measured<T>; 7],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa7_s_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [a[0], a[1], a[2], a[3], a[4], a[5], a[6], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "t"],
        |x: &[f64; 8]| {
            nasa7_s_r(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6]], x[7])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`nasa9_cp_r`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::nasa9_cp_r_u, uncertain::Measured};
/// let r = nasa9_cp_r_u(&[0.0_f64, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`nasa9_cp_r`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`nasa9_cp_r`] for the model, range and units.
pub fn nasa9_cp_r_u<T: Float>(
    a: &[Measured<T>; 9],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa9_cp_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], t],
        &[
            "a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "a.7", "a.8", "t",
        ],
        |x: &[f64; 10]| {
            nasa9_cp_r(
                &[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]],
                x[9],
            )
            .ok()
            .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`nasa9_h_rt`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::nasa9_h_rt_u, uncertain::Measured};
/// let r = nasa9_h_rt_u(&[0.0_f64, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`nasa9_h_rt`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`nasa9_h_rt`] for the model, range and units.
pub fn nasa9_h_rt_u<T: Float>(
    a: &[Measured<T>; 9],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa9_h_rt(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], t],
        &[
            "a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "a.7", "a.8", "t",
        ],
        |x: &[f64; 10]| {
            nasa9_h_rt(
                &[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]],
                x[9],
            )
            .ok()
            .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`nasa9_s_r`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::nasa9_s_r_u, uncertain::Measured};
/// let r = nasa9_s_r_u(&[0.0_f64, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`nasa9_s_r`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`nasa9_s_r`] for the model, range and units.
pub fn nasa9_s_r_u<T: Float>(
    a: &[Measured<T>; 9],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa9_s_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], t],
        &[
            "a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "a.7", "a.8", "t",
        ],
        |x: &[f64; 10]| {
            nasa9_s_r(
                &[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]],
                x[9],
            )
            .ok()
            .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`shomate_cp`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::shomate_cp_u, uncertain::Measured};
/// let r = shomate_cp_u(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`shomate_cp`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`shomate_cp`] for the model, range and units.
pub fn shomate_cp_u<T: Float>(
    c: &[Measured<T>; 8],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = shomate_cp(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "c.5", "c.6", "c.7", "t"],
        |x: &[f64; 9]| {
            shomate_cp(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]], x[8])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`shomate_enthalpy`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::shomate_enthalpy_u, uncertain::Measured};
/// let r = shomate_enthalpy_u(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`shomate_enthalpy`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`shomate_enthalpy`] for the model, range and units.
pub fn shomate_enthalpy_u<T: Float>(
    c: &[Measured<T>; 8],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = shomate_enthalpy(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "c.5", "c.6", "c.7", "t"],
        |x: &[f64; 9]| {
            shomate_enthalpy(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]], x[8])
                .ok()
                .map(|v| [v])
        },
    )
}

/// Independent first-order uncertainty of [`shomate_entropy`], in the plain result's units.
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
/// use ricemath_chem_props::{nasa::shomate_entropy_u, uncertain::Measured};
/// let r = shomate_entropy_u(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact), Measured::new(300.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
/// Use [`shomate_entropy`] for exact inputs without propagation. Coefficients are caller inputs.
///
/// # See also
/// [`shomate_entropy`] for the model, range and units.
pub fn shomate_entropy_u<T: Float>(
    c: &[Measured<T>; 8],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = shomate_entropy(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "c.5", "c.6", "c.7", "t"],
        |x: &[f64; 9]| {
            shomate_entropy(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]], x[8])
                .ok()
                .map(|v| [v])
        },
    )
}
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
pub fn wagner_pressure_u<T: Float>(
    coef: &[Measured<T>; 4],
    tc: Measured<T>,
    pc: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner_pressure(&coef.map(|m| m.value()), tc.value(), pc.value(), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [coef[0], coef[1], coef[2], coef[3], tc, pc, t],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "t"],
        |x: &[f64; 7]| {
            wagner_pressure(&[x[0], x[1], x[2], x[3]], x[4], x[5], x[6])
                .ok()
                .map(|v| [v])
        },
    )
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
pub fn wagner36_pressure_u<T: Float>(
    coef: &[Measured<T>; 4],
    tc: Measured<T>,
    pc: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = wagner36_pressure(&coef.map(|m| m.value()), tc.value(), pc.value(), t.value())?;
    crate::numeric_slope::propagate(
        plain,
        [coef[0], coef[1], coef[2], coef[3], tc, pc, t],
        &["coef.0", "coef.1", "coef.2", "coef.3", "tc", "pc", "t"],
        |x: &[f64; 7]| {
            wagner36_pressure(&[x[0], x[1], x[2], x[3]], x[4], x[5], x[6])
                .ok()
                .map(|v| [v])
        },
    )
}
