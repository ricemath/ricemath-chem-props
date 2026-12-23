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

/// It tells you the heat that turns one mole of liquid into gas at a new temperature. You know this
/// heat at one other temperature.
///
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
/// Get `h_ref` from [`riedel_enthalpy`] or [`chen_enthalpy`]: they give the value at the normal
/// boiling point, so pass `tb` as `t_ref`. Use [`pitzer_enthalpy`] when you have no known value.
/// Read more about the [enthalpy of
/// vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization).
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

/// It tells you the heat that turns one mole of liquid into gas at a given temperature. You need
/// only the critical temperature and the acentric factor.
///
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
/// Use [`watson_enthalpy`] when you know the value at one temperature. [`riedel_enthalpy`] and
/// [`chen_enthalpy`] give the value at the normal boiling point only. Read more about the [law of
/// corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states).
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

/// It tells you the heat that turns one mole of liquid into gas at the normal boiling point. You
/// need the critical point and the boiling point.
///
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
/// [`chen_enthalpy`] does the same job with another equation, so you can compare the two. Pass the
/// result to [`watson_enthalpy`] to move it to other temperatures. Read more about the [enthalpy of
/// vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization).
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

/// It tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is
/// another way to do what [`riedel_enthalpy`] does.
///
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
/// Compare it with [`riedel_enthalpy`]. To get the value at another temperature, pass the result to
/// [`watson_enthalpy`]. You can get `tb` from [`joback_tb`](crate::joback_tb). Read more about the
/// [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization).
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
