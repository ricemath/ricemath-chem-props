//! The Lydersen critical-property estimates from caller sums of contributions.
//!
//! Status: implemented. Row `LYDERSEN-AND-CONSTANTINOU-GANI` writes this module and its test file `tests/lydersen.rs`, and sets
//! `status: implemented` in `spec/lydersen.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn lydersen_tc<T: Float>(tb: T, sum: T) -> Result<T, Error>
//! pub fn lydersen_pc<T: Float>(mw: T, sum: T) -> Result<T, Error>
//! pub fn lydersen_vc<T: Float>(sum: T) -> Result<T, Error>
//! ```
//!
//! `sum` as in `crate::joback` (the Lydersen contributions of one property); `tb` in K, `mw` in
//! g/mol; results in K, Pa, m^3/mol. The crate holds no Lydersen table.
//!
//! Input rules, in the order of the signature: `tb`, `mw` `positive`; `sum` `finite`.
//!
//! Method:
//!
//! ```text
//! lydersen_tc = tb / ((0.567 + sum) - sum sum)
//! lydersen_pc = (101325 mw) / (d d),  d = 0.34 + sum
//! lydersen_vc = (40 + sum) * 1e-6
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: `x = [tb, sum]`, `[mw, sum]`, `[sum]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, finite, positive, value_positive};
use crate::float::Float;

/// It estimates the critical temperature of a chemical. You need its boiling point and its Lydersen
/// group sum.
///
/// Critical temperature in K: `tb / ((0.567 + sum) - sum * sum)`.
///
/// `tb` is the boiling temperature in K, finite and positive; `sum` is finite.
///
/// # Usage
///
/// Pass the caller-computed Lydersen sum and any required boiling point or molar mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `tb`, then `sum`. [`Error::NoValue`]
/// for a negative, nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::lydersen::lydersen_tc;
/// // Invented test inputs, not property data.
/// let tc = lydersen_tc(300.0_f64, 0.25).unwrap();
/// assert!(tc > 390.0 && tc < 400.0);
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tc`](crate::joback_tc) and [`cg_tc`](crate::cg_tc). Get `tb` from
/// [`joback_tb`](crate::joback_tb) or from your own data. Read more about the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`lydersen_pc`] for a related calculation.
pub fn lydersen_tc<T: Float>(tb: T, sum: T) -> Result<T, Error> {
    let tb = positive("tb", tb)?;
    let sum = finite("sum", sum)?;
    value_positive(tb / ((0.567 + sum) - sum * sum))
}

/// It estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group
/// sum.
///
/// Critical pressure in Pa: `(101325 * mw) / (d * d)`, with `d = 0.34 + sum`.
///
/// `mw` is the molar mass in g/mol, finite and positive; `sum` is finite.
///
/// # Usage
///
/// Pass the caller-computed Lydersen sum and any required boiling point or molar mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `mw`, then `sum`. [`Error::NoValue`]
/// for a negative, nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::lydersen::lydersen_pc;
/// // Invented inputs, not property data.
/// let value = lydersen_pc(44.0_f64, 0.2).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_pc`](crate::joback_pc) and [`cg_pc`](crate::cg_pc). It goes with
/// [`lydersen_tc`]. Read more about the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`lydersen_vc`] for a related calculation.
pub fn lydersen_pc<T: Float>(mw: T, sum: T) -> Result<T, Error> {
    let mw = positive("mw", mw)?;
    let sum = finite("sum", sum)?;
    let d = 0.34 + sum;
    value_positive((101_325.0 * mw) / (d * d))
}

/// It estimates the volume of one mole of a chemical at its critical point.
///
/// Critical volume in m^3/mol: `(40 + sum) * 1e-6`, for finite `sum`.
///
/// # Usage
///
/// Pass the caller-computed Lydersen sum and any required boiling point or molar mass.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::lydersen::lydersen_vc;
/// // Invented inputs, not property data.
/// let value = lydersen_vc(20.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`lydersen_tc`] and [`lydersen_pc`]. [`joback_vc`](crate::joback_vc) and
/// [`cg_vc`](crate::cg_vc) are other estimates. Read more about the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`lydersen_tc`] for a related calculation.
pub fn lydersen_vc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive((40.0 + sum) * 1e-6)
}
