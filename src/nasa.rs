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
/// # See also
///
/// [`nasa7_cp_r`] for a related calculation.
pub fn shomate_entropy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error> {
    let [a, b, c, d, e, _, g, _] = finite_array("c", c)?;
    let s = positive("t", t)? / 1000.0;
    value((a * libm::log(s) + s * (b + s * (c / 2.0 + s * (d / 3.0)))) - e / (2.0 * (s * s)) + g)
}
