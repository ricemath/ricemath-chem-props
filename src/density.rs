//! Saturated liquid molar volume: Rackett (Spencer-Danner), Rackett with a reference point, COSTALD.
//!
//! Status: implemented. Row `RACKETT-AND-COSTALD` writes this module and its test file `tests/density.rs`, and sets
//! `status: implemented` in `spec/density.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn rackett_volume<T: Float>(tc: T, pc: T, zra: T, t: T) -> Result<T, Error>
//! pub fn rackett_volume_ref<T: Float>(tc: T, zra: T, t_ref: T, v_ref: T, t: T) -> Result<T, Error>
//! pub fn costald_volume<T: Float>(tc: T, v_star: T, omega: T, t: T) -> Result<T, Error>
//! ```
//!
//! Units: K, Pa, m^3/mol. `zra` is the Rackett compressibility factor; `v_star` the COSTALD
//! characteristic volume; `omega` the (SRK) acentric factor.
//!
//! Input rules, in the order of the signature: every argument `positive`, except `omega`
//! `finite`; then `t_ref` with `at_most("t_ref", t_ref, tc)` right after its own check, and `t`
//! with `at_most("t", t, tc)`; `costald_volume`: `t / tc` must be in `[0.25, 0.95]`, else
//! `invalid("t", ..)`.
//!
//! Method (`R = crate::GAS_CONSTANT`, `e = 2.0 / 7.0`):
//!
//! ```text
//! rackett_volume     = ((R tc) / pc) * pow(zra, 1 + pow(w, e)),   w = (tc - t) / tc
//! rackett_volume_ref = v_ref * pow(zra, pow(w, e) - pow(wr, e)),  wr = (tc - t_ref) / tc
//! costald_volume     = (v_star * v0) * (1 - omega * vd)
//!   tr = t / tc, w = (tc - t) / tc, w13 = libm::cbrt(w), tr2 = tr tr
//!   v0 = (((1 + a w13) + b (w13 w13)) + c w) + d (w13 w)
//!        a = -1.52816, b = 1.43907, c = -0.81446, d = 0.190454
//!   vd = (((e0 + e1 tr) + e2 tr2) + e3 (tr2 tr)) / (tr - 1.00001)
//!        e0 = -0.296123, e1 = 0.386914, e2 = -0.0427258, e3 = -0.0480645
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: case fields named as the arguments, column `t`.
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

/// It tells you the volume of one mole of a liquid at a given temperature. You need the critical
/// point and the Rackett factor of the liquid.
///
/// Saturated liquid molar volume by Rackett (Spencer-Danner).
///
/// `v = (R tc / pc) zra^(1 + w^(2/7))`, where `w = (tc - t) / tc`.
/// Temperatures `tc` and `t` are in K, critical pressure `pc` in Pa, and the result
/// in m^3/mol. The Rackett factor `zra` is dimensionless. All inputs must be finite
/// and positive, with `t <= tc`.
///
/// # Usage
///
/// Use temperatures in K and caller parameters to obtain volume in m^3/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order.
/// [`Error::NoValue`] for a negative, nonfinite, or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::rackett_volume;
/// // Invented test inputs, not property data.
/// let v = rackett_volume(640.0_f64, 3.2e6, 0.27, 320.0).unwrap();
/// assert!(v > 0.00001 && v < 0.001);
/// ```
///
/// # How it fits
///
/// Use [`rackett_volume_ref`] when you know the volume at one temperature, and [`costald_volume`]
/// when you have a characteristic volume. [`dippr_105`](crate::dippr_105) gives a liquid density
/// from a fitted equation. Read more about the [molar
/// volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # See also
///
/// [`rackett_volume_ref`] for a related calculation.
pub fn rackett_volume<T: Float>(tc: T, pc: T, zra: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let zra = positive("zra", zra)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let w = (tc - t) / tc;
    value_positive(
        ((crate::GAS_CONSTANT * tc) / pc) * libm::pow(zra, 1.0 + libm::pow(w, 2.0 / 7.0)),
    )
}

/// It tells you the volume of one mole of a liquid at a new temperature. You know its volume at one
/// other temperature.
///
/// Saturated liquid molar volume from a Rackett reference point.
///
/// `v = v_ref zra^(w^(2/7) - wr^(2/7))`, with `w = (tc - t) / tc` and
/// `wr = (tc - t_ref) / tc`. Temperatures are in K; `v_ref` and the result are
/// in m^3/mol; `zra` is dimensionless. All inputs must be finite and positive.
/// Both `t_ref` and `t` must be at most `tc`.
///
/// # Usage
///
/// Use temperatures in K and caller parameters to obtain volume in m^3/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order, checking
/// `t_ref <= tc` before `v_ref`. [`Error::NoValue`] for a negative, nonfinite,
/// or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::rackett_volume_ref;
/// // Invented inputs, not property data.
/// let value = rackett_volume_ref(640.0_f64, 0.27, 320.0, 0.0001, 400.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`rackett_volume`] when you have no measured volume. [`costald_volume`] is another way to
/// get a liquid volume. Read more about the [molar
/// volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # See also
///
/// [`costald_volume`] for a related calculation.
pub fn rackett_volume_ref<T: Float>(tc: T, zra: T, t_ref: T, v_ref: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let zra = positive("zra", zra)?;
    let t_ref = at_most("t_ref", positive("t_ref", t_ref)?, tc)?;
    let v_ref = positive("v_ref", v_ref)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let w = (tc - t) / tc;
    let wr = (tc - t_ref) / tc;
    value_positive(v_ref * libm::pow(zra, libm::pow(w, 2.0 / 7.0) - libm::pow(wr, 2.0 / 7.0)))
}

/// It tells you the volume of one mole of a liquid at a given temperature. Use it when you have the
/// COSTALD characteristic volume and the acentric factor.
///
/// Saturated liquid molar volume by COSTALD: `v = (v_star v0) (1 - omega vd)`.
///
/// `v0` and `vd` are the reduced-volume functions defined in the module method.
/// Critical temperature `tc` and temperature `t` are in K; characteristic volume
/// `v_star` and the result are in m^3/mol. The acentric factor `omega` is dimensionless.
/// All inputs must be finite; all except `omega` must be positive.
/// The reduced temperature must satisfy `0.25 <= t / tc <= 0.95`.
///
/// # Usage
///
/// Use temperatures in K and caller parameters to obtain volume in m^3/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order, including
/// `t` outside the reduced-temperature range. [`Error::NoValue`] for a negative,
/// nonfinite, or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::costald_volume;
/// // Invented inputs, not property data.
/// let value = costald_volume(640.0_f64, 0.0002, 0.2, 320.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It is an alternative to [`rackett_volume`] and [`rackett_volume_ref`]. Read more about the
/// [molar volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # See also
///
/// [`rackett_volume`] for a related calculation.
pub fn costald_volume<T: Float>(tc: T, v_star: T, omega: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let v_star = positive("v_star", v_star)?;
    let omega = finite("omega", omega)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let tr = t / tc;
    if !(0.25..=0.95).contains(&tr) {
        return Err(invalid("t", "t / tc must be in [0.25, 0.95]"));
    }
    let w = (tc - t) / tc;
    let w13 = libm::cbrt(w);
    let tr2 = tr * tr;
    let v0 =
        (((1.0 + -1.52816 * w13) + 1.43907 * (w13 * w13)) + -0.81446 * w) + 0.190_454 * (w13 * w);
    let vd = (((-0.296_123 + 0.386_914 * tr) + -0.042_725_8 * tr2) + -0.048_064_5 * (tr2 * tr))
        / (tr - 1.00001);
    value_positive((v_star * v0) * (1.0 - omega * vd))
}
