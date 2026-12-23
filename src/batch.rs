//! Batch functions: one call for many temperatures, slices in and slices out.
//!
//! Each `<name>_batch` function gives, for every lane, the same bits or [`Error`] as the
//! scalar function. Chunks of at most 64 lanes run in the scalar kernel. Nothing is allocated.
//!
//! Chosen: `dippr_100`, `nasa7_cp_r` and `shomate_cp` (a fixed polynomial). Left out: the
//! functions whose time is in `exp`, `log` or `pow`, and the group methods.

pub(crate) mod kernel;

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

/// It tells you the name of the batch code.
///
/// The name of the batch kernel in use: `"scalar"`, or `"avx2"` with the feature `simd`
/// on a processor with AVX2, or `"neon"` on ARM64.
///
/// # Usage
/// Log which kernel runs the batch functions.
///
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_chem_props::batch_kernel()));
/// ```
///
/// # How it fits
///
/// Use it to log which kernel runs the batch functions, for example [`dippr_100_batch`]. Read more:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`dippr_100_batch`] for a batch function.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    return crate::simd::kernel_name();
    #[cfg(not(feature = "simd"))]
    "scalar"
}

/// It runs [`dippr_100`] for many temperatures in one call.
///
/// [`dippr_100`] for many temperatures `t` (K); `out[i]` is the result for `t[i]`.
///
/// # Usage
/// One set of coefficients for all temperatures.
///
/// # Errors
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not written.
///
/// # Examples
/// ```
/// use ricemath_chem_props::dippr_100_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// dippr_100_batch(&[2.0, 0.5, 0.0, 0.0, 0.0], &[300.0, -1.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(152.0));
/// assert!(out[1].is_err());
/// ```
///
/// # How it fits
///
/// Use [`dippr_100`] for one temperature. [`batch_kernel`] tells you which kernel runs. Read more:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`dippr_100`] for one temperature.
pub fn dippr_100_batch<T: Float>(
    c: &[T; 5],
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run_poly("c", c, false, t, out, |ti| dippr_100(c, ti))
}

/// It runs [`nasa7_cp_r`] for many temperatures in one call.
///
/// [`nasa7_cp_r`] for many temperatures `t` (K); `out[i]` is the result for `t[i]`.
///
/// # Usage
/// One set of coefficients for all temperatures.
///
/// # Errors
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not written.
///
/// # Examples
/// ```
/// use ricemath_chem_props::nasa7_cp_r_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// nasa7_cp_r_batch(&[3.0, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0], &[500.0], &mut out).unwrap();
/// assert!((out[0].unwrap() - 3.5).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`nasa7_cp_r`] for one temperature. [`batch_kernel`] tells you which kernel runs. Read more:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`nasa7_cp_r`] for one temperature.
pub fn nasa7_cp_r_batch<T: Float>(
    a: &[T; 7],
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run_poly("a", a, false, t, out, |ti| nasa7_cp_r(a, ti))
}

/// It runs [`shomate_cp`] for many temperatures in one call.
///
/// [`shomate_cp`] for many temperatures `t` (K); `out[i]` is the result for `t[i]`.
///
/// # Usage
/// One set of coefficients for all temperatures.
///
/// # Errors
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not written.
///
/// # Examples
/// ```
/// use ricemath_chem_props::shomate_cp_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// shomate_cp_batch(&[3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &[300.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(3.0));
/// ```
///
/// # How it fits
///
/// Use [`shomate_cp`] for one temperature. [`batch_kernel`] tells you which kernel runs. Read more:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`shomate_cp`] for one temperature.
pub fn shomate_cp_batch<T: Float>(
    c: &[T; 8],
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run_poly("c", c, true, t, out, |ti| shomate_cp(c, ti))
}
