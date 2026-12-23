//! The Constantinou-Gani critical-property estimates from caller sums of contributions.
//!
//! Status: implemented. Row `LYDERSEN-AND-CONSTANTINOU-GANI` writes this module and its test file `tests/constantinou_gani.rs`, and sets
//! `status: implemented` in `spec/constantinou_gani.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn cg_tc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_pc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_vc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_tb<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_tm<T: Float>(sum: T) -> Result<T, Error>
//! pub fn cg_omega<T: Float>(sum: T) -> Result<T, Error>
//! ```
//!
//! `sum` is the first-order sum plus the weighted second-order sum of the method, made by the
//! caller (`crate::groups::group_sum`). The crate holds no Constantinou-Gani table. Results in K,
//! Pa, m^3/mol; `cg_omega` (Constantinou, Gani and O'Connell) has no unit.
//!
//! Input rules: `cg_tc`, `cg_tb`, `cg_tm`, `cg_omega`: `sum` `positive`; `cg_pc`, `cg_vc`: `sum`
//! `finite`.
//!
//! Method:
//!
//! ```text
//! cg_tc = 181.128 ln(sum)        cg_tb = 204.359 ln(sum)        cg_tm = 102.425 ln(sum)
//! cg_pc = (1 / (d d) + 1.3705) * 1e5,  d = sum + 0.10022
//! cg_vc = (sum - 0.00435) * 1e-3
//! cg_omega = 0.4085 * pow(ln(sum + 1.1507), 1.0 / 0.5050)
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: `x = [sum]`.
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

/// It estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani
/// method.
///
/// Critical temperature in K: `181.128 * ln(sum)`, for finite, positive `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_tc;
/// // Invented test input, not property data.
/// let tc = cg_tc(2.0_f64).unwrap();
/// assert!(tc > 125.0 && tc < 126.0);
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tc`](crate::joback_tc) and [`lydersen_tc`](crate::lydersen_tc). It does
/// not need the boiling point. Read more about the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`cg_pc`] for a related calculation.
pub fn cg_tc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(181.128 * libm::log(sum))
}

/// It estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani
/// method.
///
/// Critical pressure in Pa: `(1 / (d * d) + 1.3705) * 1e5`, `d = sum + 0.10022`.
///
/// `sum` must be finite.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_pc;
/// // Invented inputs, not property data.
/// let value = cg_pc(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_pc`](crate::joback_pc) and [`lydersen_pc`](crate::lydersen_pc). It goes
/// with [`cg_tc`]. Read more about the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`cg_vc`] for a related calculation.
pub fn cg_pc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    let d = sum + 0.10022;
    value_positive((1.0 / (d * d) + 1.3705) * 1e5)
}

/// It estimates the volume of one mole of a chemical at its critical point, by the
/// Constantinou-Gani method.
///
/// Critical volume in m^3/mol: `(sum - 0.00435) * 1e-3`, for finite `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_vc;
/// // Invented inputs, not property data.
/// let value = cg_vc(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It goes with [`cg_tc`] and [`cg_pc`]. [`joback_vc`](crate::joback_vc) and
/// [`lydersen_vc`](crate::lydersen_vc) are other estimates. Read more about the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`cg_tb`] for a related calculation.
pub fn cg_vc<T: Float>(sum: T) -> Result<T, Error> {
    let sum = finite("sum", sum)?;
    value_positive((sum - 0.00435) * 1e-3)
}

/// It estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani
/// method.
///
/// Boiling temperature in K: `204.359 * ln(sum)`, for finite, positive `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_tb;
/// // Invented inputs, not property data.
/// let value = cg_tb(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tb`](crate::joback_tb). The result is the `tb` input of
/// [`riedel_enthalpy`](crate::riedel_enthalpy) and other functions. Read more about the
/// [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`cg_tm`] for a related calculation.
pub fn cg_tb<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(204.359 * libm::log(sum))
}

/// It estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
///
/// Melting temperature in K: `102.425 * ln(sum)`, for finite, positive `sum`.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_tm;
/// // Invented inputs, not property data.
/// let value = cg_tm(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Compare it with [`joback_tm`](crate::joback_tm). It goes with [`cg_tb`]. Read more about the
/// [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`cg_omega`] for a related calculation.
pub fn cg_tm<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(102.425 * libm::log(sum))
}

/// It estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
///
/// Dimensionless acentric factor: `0.4085 * pow(ln(sum + 1.1507), 1 / 0.5050)`.
///
/// `sum` must be finite and positive.
///
/// # Usage
///
/// Pass the caller-computed contribution sum; no group table is embedded.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sum`. [`Error::NoValue`] for a negative,
/// nonfinite or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::constantinou_gani::cg_omega;
/// // Invented inputs, not property data.
/// let value = cg_omega(2.0_f64).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use the result as `omega` in [`lee_kesler_pressure`](crate::lee_kesler_pressure),
/// [`ambrose_walton_pressure`](crate::ambrose_walton_pressure) and
/// [`pitzer_enthalpy`](crate::pitzer_enthalpy). [`acentric_factor`](crate::acentric_factor) gives
/// it from a measured pressure. Read more about the [group-contribution
/// method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// [`cg_tc`] for a related calculation.
pub fn cg_omega<T: Float>(sum: T) -> Result<T, Error> {
    let sum = positive("sum", sum)?;
    value_positive(0.4085 * libm::pow(libm::log(sum + 1.1507), 1.0 / 0.5050))
}
