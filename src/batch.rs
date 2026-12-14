//! Batch functions: one call for many temperatures, slices in and slices out.
//!
//! Each `<name>_batch` function gives, for every lane, the same bits or the same [`Error`] as
//! the scalar function. The coefficients are checked in every lane, so a bad coefficient gives
//! the scalar error in every lane. Chunks of at most 64 lanes run in the scalar kernel. The
//! functions allocate nothing.
//!
//! Chosen: `dippr_100`, `nasa7_cp_r` and `shomate_cp` (a fixed polynomial, no `exp`, `log` or
//! `pow`). Left out: the other DIPPR forms and `antoine_pressure` (the time is in `exp`, `log`
//! or `pow`), the group methods (a sum with early stop on the groups, not on the lanes).

mod kernel;

use core::fmt;

use crate::dippr::dippr_100;
use crate::error::Error;
use crate::float::Float;
use crate::nasa::{nasa7_cp_r, shomate_cp};

/// A batch call with slices of unequal length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The output slice has not the length of the input slice.
    LengthMismatch {
        /// The length of the input slice.
        expected: usize,
        /// The length of the output slice.
        got: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, got } => {
                write!(f, "length mismatch: expected {expected}, got {got}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the batch kernel in use: `"scalar"`.
///
/// # Usage
///
/// Call it to log which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_chem_props::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`dippr_100_batch`] for a batch function.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Checks the lengths and runs the kernel.
fn go<T: Float>(
    t: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    if t.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            expected: t.len(),
            got: out.len(),
        });
    }
    kernel::run(t, out, f);
    Ok(())
}

/// [`dippr_100`] for many temperatures `t` (K); `out[i]` is the result for `t[i]`.
///
/// # Usage
///
/// Use it for many temperatures with one set of coefficients.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not written.
/// Each lane holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::dippr_100_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// dippr_100_batch(&[2.0, 0.5, 0.0, 0.0, 0.0], &[300.0, -1.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(152.0));
/// assert!(out[1].is_err());
/// ```
///
/// # See also
///
/// [`dippr_100`] for one temperature.
pub fn dippr_100_batch<T: Float>(
    c: &[T; 5],
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    go(t, out, |ti| dippr_100(c, ti))
}

/// [`nasa7_cp_r`] for many temperatures `t` (K); `out[i]` is the result for `t[i]`.
///
/// # Usage
///
/// Use it for many temperatures with one set of coefficients.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not written.
/// Each lane holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::nasa7_cp_r_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// nasa7_cp_r_batch(&[3.0, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0], &[500.0], &mut out).unwrap();
/// assert!((out[0].unwrap() - 3.5).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`nasa7_cp_r`] for one temperature.
pub fn nasa7_cp_r_batch<T: Float>(
    a: &[T; 7],
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    go(t, out, |ti| nasa7_cp_r(a, ti))
}

/// [`shomate_cp`] for many temperatures `t` (K); `out[i]` is the result for `t[i]`.
///
/// # Usage
///
/// Use it for many temperatures with one set of coefficients.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not written.
/// Each lane holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::shomate_cp_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// shomate_cp_batch(&[3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &[300.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(3.0));
/// ```
///
/// # See also
///
/// [`shomate_cp`] for one temperature.
pub fn shomate_cp_batch<T: Float>(
    c: &[T; 8],
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    go(t, out, |ti| shomate_cp(c, ti))
}
