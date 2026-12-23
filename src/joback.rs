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
/// # See also
///
/// [`joback_tb`] for a related calculation.
pub fn joback_viscosity<T: Float>(mw: T, sums: &[T; 2], t: T) -> Result<T, Error> {
    let mw = positive("mw", mw)?;
    let [s0, s1] = finite_array("sums", sums)?;
    let t = positive("t", t)?;
    value_positive(mw * libm::exp(((s0 - 597.82) / t + s1) - 11.202))
}
