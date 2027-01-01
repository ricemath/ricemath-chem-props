//! The sum of group contributions: `sum_k n_k v_k` over the groups of a molecule.
//!
//! Status: implemented (seed). Spec: `spec/groups.yaml`. Design point G7 of `PLAN.md`.
//!
//! Every group-contribution method of the crate (`crate::joback`, `crate::lydersen`,
//! `crate::constantinou_gani`) takes the sums of the contributions, not a table: the crate
//! holds no group table (scope cut 1 of `PLAN.md`). The caller makes each sum with
//! [`group_sum`] from the group counts of the molecule and the contributions of the method,
//! typed from the original paper.
//!
//! The sum starts at 0 and adds `n_k * v_k` in index order, in the caller
//! number type `T` (design point D45): each product and each addition rounds to `T`.

use crate::error::{Error, finite, invalid, non_negative, value};
use crate::float::Float;

/// The sum `sum_k counts[k] * values[k]`, in index order.
///
/// # Usage
///
/// Use this to prepare sums for methods such as [`crate::joback_tb`], which
/// convert sums to properties. Counts are unitless, finite and nonnegative;
/// fractional counts are allowed. Values must be finite and have the same length.
/// Values and the result use the chosen method's contribution units.
/// Empty slices give 0. Do not mix contributions for different properties or methods.
/// Arithmetic is in the caller type `T`. Prefer `f64` when the sum may exceed the normal `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `counts` (an entry not finite or less than 0),
/// `values` (a length other than the length of `counts`, or an entry not finite).
/// [`Error::NoValue`] when the sum is not finite in the result type, or its
/// magnitude is nonzero and below the type's smallest normal value. A sum of 0 is accepted.
/// Each step rounds in `T`, so `f32` cancellation can give 0.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::group_sum;
/// // two groups of one kind and one of another (test contributions, not data)
/// let s = group_sum(&[2.0_f64, 1.0], &[0.25, -0.125]).unwrap();
/// assert_eq!(s, 0.375);
/// ```
///
/// # How it fits
///
/// Call it once for each property. Pass the sum to [`joback_tb`](crate::joback_tb) and the other `joback_` functions, to the `lydersen_` functions or to the `cg_` functions. Read about the [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method).
///
/// # See also
///
/// - [`crate::joback_tb`]: estimate boiling temperature from a contribution sum.
/// - [`crate::lydersen_tc`]: estimate critical temperature using a method-specific sum.
/// - [`crate::cg_tc`]: estimate critical temperature from Constantinou-Gani sums.
pub fn group_sum<T: Float>(counts: &[T], values: &[T]) -> Result<T, Error> {
    for &n in counts {
        non_negative("counts", n)?;
    }
    if values.len() != counts.len() {
        return Err(invalid("values", "must have the length of counts"));
    }
    let mut acc = T::from_f64(0.0);
    for (&n, &v) in counts.iter().zip(values.iter()) {
        finite("values", v)?;
        acc = acc + n * v;
    }
    value(acc.to_f64())
}

#[rustfmt::skip]
#[path = "generated/groups.rs"]
mod forms;
pub use crate::measured_forms::group_sum_u;
pub use forms::*;

#[rustfmt::skip]
#[path = "generated/groups.rs"]
mod forms;
pub use forms::*;
