//! Ideal-gas heat capacity, enthalpy and entropy polynomials: NASA 7-term, NASA 9-term, Shomate.
//!
//! Status: implemented. Row `NASA-AND-SHOMATE-POLYNOMIALS` writes this module and its test file `tests/nasa.rs`, and sets
//! `status: implemented` in `spec/nasa.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn nasa7_cp_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>
//! pub fn nasa7_h_rt<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>
//! pub fn nasa7_s_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>
//! pub fn nasa9_cp_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>
//! pub fn nasa9_h_rt<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>
//! pub fn nasa9_s_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>
//! pub fn shomate_cp<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>
//! pub fn shomate_enthalpy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>
//! pub fn shomate_entropy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>
//! ```
//!
//! `a` holds the coefficients of one temperature range (the caller picks the range); NASA 7:
//! `a0..a6` (`a5`, `a6`: the enthalpy and entropy constants); NASA 9: `a0..a6`, then `b1 = a7`,
//! `b2 = a8`. Results without unit: `cp / R`, `h / (R t)`, `s / R`. Shomate: `c` holds
//! `[A, B, C, D, E, F, G, H]`, `s = t / 1000`; results `cp` in J/(mol K), `H - H(298.15 K)` in
//! kJ/mol, `S` in J/(mol K) (the units of the form).
//!
//! Input rules, in this order: the array with `finite_array` (name `"a"` or `"c"`), `t`
//! `positive`. Results through `value`.
//!
//! Method (`ln = libm::log`):
//!
//! ```text
//! nasa7_cp_r = (((a4 t + a3) t + a2) t + a1) t + a0
//! nasa7_h_rt = (((((a4 / 5) t + a3 / 4) t + a2 / 3) t + a1 / 2) t + a0) + a5 / t
//! nasa7_s_r  = (a0 ln t + ((((a4 / 4) t + a3 / 3) t + a2 / 2) t + a1) t) + a6
//! q(d0, d1, d2, d3) = t (a3/d0 + t (a4/d1 + t (a5/d2 + t (a6/d3))))
//! nasa9_cp_r = ((a0 / t + a1) / t + a2) + q(1, 1, 1, 1)
//! nasa9_h_rt = (((-a0 / t + a1 ln t) / t + a2) + q(2, 3, 4, 5)) + a7 / t
//! nasa9_s_r  = (((-a0 / (2 t) - a1) / t + a2 ln t) + q(1, 2, 3, 4)) + a8
//! shomate_cp       = (A + s (B + s (C + s D))) + E / (s s)
//! shomate_enthalpy = ((s (A + s (B/2 + s (C/3 + s (D/4)))) - E / s) + F) - H
//! shomate_entropy  = ((A ln s + s (B + s (C/2 + s (D/3)))) - E / (2 (s s))) + G
//! ```
//!
//! A quotient such as `a4 / 5` is one `f64` division by the literal (`a4 / 5.0`).
//!
//! Fixture layout: case field `a` (NASA) or `c` (Shomate), column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, finite_array, positive, value};
use crate::float::Float;

/// Dimensionless NASA 7 heat capacity: `cp/R = a0 + a1 t + a2 t² + a3 t³ + a4 t⁴`.
///
/// Caller coefficients must be finite; `t` is finite and positive in K.
/// The caller selects the coefficient temperature range.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `a` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::nasa7_cp_r;
/// let a = [3.0_f64, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0]; // invented test coefficients
/// assert!((nasa7_cp_r(&a, 500.0).unwrap() - 3.5).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// The same seven numbers give the enthalpy with [`nasa7_h_rt`] and the entropy with [`nasa7_s_r`]. [`nasa7_cp_r_batch`](crate::nasa7_cp_r_batch) runs it for many temperatures. [`nasa9_cp_r`] is the 9-number form. Read about the [gas constant](https://en.wikipedia.org/wiki/Gas_constant).
///
/// # See also
///
/// [`nasa7_h_rt`] for a related calculation.
pub fn nasa7_cp_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error> {
    let [a0, a1, a2, a3, a4, _, _] = finite_array("a", a)?;
    let t = positive("t", t)?;
    value((((a4 * t + a3) * t + a2) * t + a1) * t + a0)
}

/// Dimensionless NASA 7 enthalpy: `h/(R t) = a0 + a1 t/2 + a2 t²/3 + a3 t³/4 + a4 t⁴/5 + a5/t`.
///
/// All coefficients must be finite; `t` must be finite and positive in K.
/// The caller selects the coefficient temperature range.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `a` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::nasa7_h_rt;
/// // Invented inputs, not property data.
/// let value = nasa7_h_rt(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It uses the same seven numbers as [`nasa7_cp_r`] and [`nasa7_s_r`]. Use [`nasa9_h_rt`] for 9 numbers and [`shomate_enthalpy`] for Shomate numbers. Read about the [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas).
///
/// # See also
///
/// [`nasa7_s_r`] for a related calculation.
pub fn nasa7_h_rt<T: Float>(a: &[T; 7], t: T) -> Result<T, Error> {
    let [a0, a1, a2, a3, a4, a5, _] = finite_array("a", a)?;
    let t = positive("t", t)?;
    value(((((a4 / 5.0) * t + a3 / 4.0) * t + a2 / 3.0) * t + a1 / 2.0) * t + a0 + a5 / t)
}

/// Dimensionless NASA 7 entropy: `s/R = a0 ln(t) + a1 t + a2 t²/2 + a3 t³/3 + a4 t⁴/4 + a6`.
///
/// All coefficients must be finite; `t` must be finite and positive in K.
/// The caller selects the coefficient temperature range.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `a` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::nasa7_s_r;
/// // Invented inputs, not property data.
/// let value = nasa7_s_r(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It uses the same seven numbers as [`nasa7_cp_r`] and [`nasa7_h_rt`]. The 9-number form is [`nasa9_s_r`], and the Shomate form is [`shomate_entropy`]. Read about the [gas constant](https://en.wikipedia.org/wiki/Gas_constant).
///
/// # See also
///
/// [`nasa9_cp_r`] for a related calculation.
pub fn nasa7_s_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error> {
    let [a0, a1, a2, a3, a4, _, a6] = finite_array("a", a)?;
    let t = positive("t", t)?;
    value((a0 * libm::log(t) + ((((a4 / 4.0) * t + a3 / 3.0) * t + a2 / 2.0) * t + a1) * t) + a6)
}

/// Dimensionless NASA 9 heat capacity: `cp/R = a0/t² + a1/t + a2 + a3 t + a4 t² + a5 t³ + a6 t⁴`.
///
/// All coefficients must be finite; `t` must be finite and positive in K.
/// The caller selects the coefficient temperature range.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `a` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::nasa9_cp_r;
/// // Invented inputs, not property data.
/// let value = nasa9_cp_r(&[0.0_f64, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// [`nasa9_h_rt`] and [`nasa9_s_r`] use the same nine numbers. The 7-number form is [`nasa7_cp_r`]. Read about the [gas constant](https://en.wikipedia.org/wiki/Gas_constant).
///
/// # See also
///
/// [`nasa9_h_rt`] for a related calculation.
pub fn nasa9_cp_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error> {
    let [a0, a1, a2, a3, a4, a5, a6, _, _] = finite_array("a", a)?;
    let t = positive("t", t)?;
    value(((a0 / t + a1) / t + a2) + t * (a3 + t * (a4 + t * (a5 + t * a6))))
}

/// Dimensionless NASA 9 enthalpy: `h/(R t) = -a0/t² + a1 ln(t)/t + a2 + a3 t/2 + a4 t²/3 + a5 t³/4 + a6 t⁴/5 + a7/t`.
///
/// All coefficients must be finite; `t` must be finite and positive in K.
/// The caller selects the coefficient temperature range.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `a` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::nasa9_h_rt;
/// // Invented inputs, not property data.
/// let value = nasa9_h_rt(&[0.0_f64, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use it with [`nasa9_cp_r`] and [`nasa9_s_r`], which share the nine numbers. The 7-number form is [`nasa7_h_rt`]. Read about the [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas).
///
/// # See also
///
/// [`nasa9_s_r`] for a related calculation.
pub fn nasa9_h_rt<T: Float>(a: &[T; 9], t: T) -> Result<T, Error> {
    let [a0, a1, a2, a3, a4, a5, a6, a7, _] = finite_array("a", a)?;
    let t = positive("t", t)?;
    value(
        (((-a0 / t + a1 * libm::log(t)) / t + a2)
            + t * (a3 / 2.0 + t * (a4 / 3.0 + t * (a5 / 4.0 + t * (a6 / 5.0)))))
            + a7 / t,
    )
}

/// Dimensionless NASA 9 entropy: `s/R = -a0/(2 t²) - a1/t + a2 ln(t) + a3 t + a4 t²/2 + a5 t³/3 + a6 t⁴/4 + a8`.
///
/// All coefficients must be finite; `t` must be finite and positive in K.
/// The caller selects the coefficient temperature range.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `a` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::nasa9_s_r;
/// // Invented inputs, not property data.
/// let value = nasa9_s_r(&[0.0_f64, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use it with [`nasa9_cp_r`] and [`nasa9_h_rt`]. The 7-number form is [`nasa7_s_r`]. Read about the [gas constant](https://en.wikipedia.org/wiki/Gas_constant).
///
/// # See also
///
/// [`shomate_cp`] for a related calculation.
pub fn nasa9_s_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error> {
    let [a0, a1, a2, a3, a4, a5, a6, _, a8] = finite_array("a", a)?;
    let t = positive("t", t)?;
    value(
        (((-a0 / (2.0 * t) - a1) / t + a2 * libm::log(t))
            + t * (a3 + t * (a4 / 2.0 + t * (a5 / 3.0 + t * (a6 / 4.0)))))
            + a8,
    )
}

/// Shomate heat capacity in J/(mol K): `cp = A + B s + C s² + D s³ + E/s²`, `s = t/1000`.
///
/// `c = [A, B, C, D, E, F, G, H]` must be finite; `t` must be finite and positive in K.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `c` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::shomate_cp;
/// // Invented inputs, not property data.
/// let value = shomate_cp(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// [`shomate_enthalpy`] and [`shomate_entropy`] use the same eight numbers. [`shomate_cp_batch`](crate::shomate_cp_batch) runs this function for many temperatures. [`nasa7_cp_r`] is another source for the same property. Read about the [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas).
///
/// # See also
///
/// [`shomate_enthalpy`] for a related calculation.
pub fn shomate_cp<T: Float>(c: &[T; 8], t: T) -> Result<T, Error> {
    let [a, b, c, d, e, _, _, _] = finite_array("c", c)?;
    let s = positive("t", t)? / 1000.0;
    value((a + s * (b + s * (c + s * d))) + e / (s * s))
}

/// Shomate enthalpy `H - H(298.15 K)` in kJ/mol:
/// `A s + B s²/2 + C s³/3 + D s⁴/4 - E/s + F - H`, `s = t/1000`.
///
/// `c = [A, B, C, D, E, F, G, H]` must be finite; `t` must be finite and positive in K.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `c` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::shomate_enthalpy;
/// // Invented inputs, not property data.
/// let value = shomate_enthalpy(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It uses the same eight numbers as [`shomate_cp`] and [`shomate_entropy`]. [`nasa7_h_rt`] gives the enthalpy from NASA numbers, but as a ratio to `R t`. Read about the [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas).
///
/// # See also
///
/// [`shomate_entropy`] for a related calculation.
pub fn shomate_enthalpy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error> {
    let [a, b, c, d, e, f, _, h] = finite_array("c", c)?;
    let s = positive("t", t)? / 1000.0;
    value(((s * (a + s * (b / 2.0 + s * (c / 3.0 + s * (d / 4.0))))) - e / s + f) - h)
}

/// Shomate entropy in J/(mol K): `A ln(s) + B s + C s²/2 + D s³/3 - E/(2 s²) + G`, `s = t/1000`.
///
/// `c = [A, B, C, D, E, F, G, H]` must be finite; `t` must be finite and positive in K.
///
/// # Usage
///
/// Select caller coefficients for the temperature range, then pass temperature in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `c` entry, then invalid `t`.
/// [`Error::NoValue`] for a result outside the normal range of the output type, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa::shomate_entropy;
/// // Invented inputs, not property data.
/// let value = shomate_entropy(&[3.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It uses the same eight numbers as [`shomate_cp`] and [`shomate_enthalpy`]. [`nasa7_s_r`] is the NASA form, as a ratio to `R`. Read about the [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas).
///
/// # See also
///
/// [`nasa7_cp_r`] for a related calculation.
pub fn shomate_entropy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error> {
    let [a, b, c, d, e, _, g, _] = finite_array("c", c)?;
    let s = positive("t", t)? / 1000.0;
    value((a * libm::log(s) + s * (b + s * (c / 2.0 + s * (d / 3.0)))) - e / (2.0 * (s * s)) + g)
}

#[rustfmt::skip]
#[path = "generated/nasa.rs"]
mod forms;
pub use forms::*;

use crate::uncertain::{Measured, Uncertain, UncertainError};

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
pub fn nasa7_cp_r_u<T: Float>(a: &[Measured<T>; 7], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa7_cp_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [a[0], a[1], a[2], a[3], a[4], a[5], a[6], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "t"],
        |x: &[f64; 8]| nasa7_cp_r(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6]], x[7]).ok().map(|v| [v]))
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
pub fn nasa7_h_rt_u<T: Float>(a: &[Measured<T>; 7], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa7_h_rt(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [a[0], a[1], a[2], a[3], a[4], a[5], a[6], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "t"],
        |x: &[f64; 8]| nasa7_h_rt(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6]], x[7]).ok().map(|v| [v]))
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
pub fn nasa7_s_r_u<T: Float>(a: &[Measured<T>; 7], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa7_s_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [a[0], a[1], a[2], a[3], a[4], a[5], a[6], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "t"],
        |x: &[f64; 8]| nasa7_s_r(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6]], x[7]).ok().map(|v| [v]))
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
pub fn nasa9_cp_r_u<T: Float>(a: &[Measured<T>; 9], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa9_cp_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "a.7", "a.8", "t"],
        |x: &[f64; 10]| nasa9_cp_r(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]], x[9]).ok().map(|v| [v]))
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
pub fn nasa9_h_rt_u<T: Float>(a: &[Measured<T>; 9], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa9_h_rt(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "a.7", "a.8", "t"],
        |x: &[f64; 10]| nasa9_h_rt(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]], x[9]).ok().map(|v| [v]))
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
pub fn nasa9_s_r_u<T: Float>(a: &[Measured<T>; 9], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = nasa9_s_r(&a.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], t],
        &["a.0", "a.1", "a.2", "a.3", "a.4", "a.5", "a.6", "a.7", "a.8", "t"],
        |x: &[f64; 10]| nasa9_s_r(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]], x[9]).ok().map(|v| [v]))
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
pub fn shomate_cp_u<T: Float>(c: &[Measured<T>; 8], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = shomate_cp(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "c.5", "c.6", "c.7", "t"],
        |x: &[f64; 9]| shomate_cp(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]], x[8]).ok().map(|v| [v]))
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
pub fn shomate_enthalpy_u<T: Float>(c: &[Measured<T>; 8], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = shomate_enthalpy(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "c.5", "c.6", "c.7", "t"],
        |x: &[f64; 9]| shomate_enthalpy(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]], x[8]).ok().map(|v| [v]))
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
pub fn shomate_entropy_u<T: Float>(c: &[Measured<T>; 8], t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = shomate_entropy(&c.map(|m| m.value()), t.value())?;
    crate::numeric_slope::propagate(plain, [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], t],
        &["c.0", "c.1", "c.2", "c.3", "c.4", "c.5", "c.6", "c.7", "t"],
        |x: &[f64; 9]| shomate_entropy(&[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]], x[8]).ok().map(|v| [v]))
}
