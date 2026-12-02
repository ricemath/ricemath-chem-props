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
//! The sum starts at 0 and adds `n_k * v_k` in index order, in `f64`.

use crate::error::{Error, finite, invalid, non_negative, value};
use crate::float::Float;

/// The sum `sum_k counts[k] * values[k]`, in index order.
///
/// # Usage
///
/// Use this to prepare a contribution sum for methods such as [`crate::joback_tb`];
/// those methods turn the sum into a property. Counts must be finite and nonnegative;
/// values must be finite and have the same length. Counts are unitless and values
/// and the result use the contribution units required by the chosen method.
/// Do not mix contributions for different properties or methods.
/// Prefer `f64` when the sum may exceed the normal `f32` range.
///
/// `counts` holds the number of each group in the molecule (a count may be a fraction, for
/// example a weight of a second-order group); `values` holds the contribution of each group
/// to one property. Empty slices give 0.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `counts` (an entry not finite or less than 0),
/// `values` (a length other than the length of `counts`, or an entry not finite).
/// [`Error::NoValue`] when the sum is not finite in the result type, or its
/// rounded magnitude is below the type's smallest normal value and the `f64` sum
/// is nonzero. A sum of 0, including `f64` underflow to 0, is accepted.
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
    let mut acc = 0.0;
    for (&n, &v) in counts.iter().zip(values.iter()) {
        acc += n.to_f64() * finite("values", v)?;
    }
    value(acc)
}
