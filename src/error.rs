//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.
//! A check works on the `f64` value of the argument (exact for `f32`).

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: a NaN or infinite value, a wrong slice length, or a value
    /// outside the rule of the argument (for example a temperature that is not greater
    /// than 0, or above the critical temperature of the method). The loader also uses it
    /// for a bad field of a record line.
    InvalidInput {
        /// The name of the argument, as in the signature (`"t"`, `"tc"`, `"coef"`), or of the
        /// field of a record line (`"tmin"`, `"coefficients"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but the result is not a value of the type: not finite
    /// (overflow), below the smallest normal magnitude of the type and not 0 (underflow), or
    /// less than 0 for a function whose result must be positive (the arguments are outside the
    /// range of the method).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Returns [`Error::InvalidInput`] with `name` and `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite and returns its `f64` value, else [`Error::InvalidInput`].
pub(crate) fn finite<T: Float>(name: &'static str, v: T) -> Result<f64, Error> {
    let v = v.to_f64();
    if v.is_finite() {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0 and returns its `f64` value.
pub(crate) fn positive<T: Float>(name: &'static str, v: T) -> Result<f64, Error> {
    let v = v.to_f64();
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and at least 0 and returns its `f64` value.
pub(crate) fn non_negative<T: Float>(name: &'static str, v: T) -> Result<f64, Error> {
    let v = v.to_f64();
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks that every entry of the array `a` is finite and returns the `f64` values.
pub(crate) fn finite_array<T: Float, const N: usize>(
    name: &'static str,
    a: &[T; N],
) -> Result<[f64; N], Error> {
    let mut out = [0.0; N];
    for (o, &v) in out.iter_mut().zip(a.iter()) {
        *o = finite(name, v)?;
    }
    Ok(out)
}

/// Checks that `t` (already checked to be finite and greater than 0) is at most `limit`;
/// `name` is the argument of `t`.
pub(crate) fn at_most(name: &'static str, t: f64, limit: f64) -> Result<f64, Error> {
    if t <= limit {
        Ok(t)
    } else {
        Err(invalid(name, "must not exceed the critical temperature"))
    }
}

/// Returns `v` rounded to the type, else [`Error::NoValue`]: when `v` or the rounded value is
/// not finite, or when the rounded value is below the smallest normal magnitude of the type
/// and `v` is not 0. A `v` of 0 is a value, also when the `f64` computation underflowed to 0.
pub(crate) fn value<T: Float>(v: f64) -> Result<T, Error> {
    let r = T::from_f64(v);
    let rf = r.to_f64();
    if !rf.is_finite() {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    } else if v != 0.0 && rf.abs() < T::MIN_POSITIVE_F64 {
        Err(Error::NoValue {
            reason: "the result is below the smallest normal value of the type",
        })
    } else {
        Ok(r)
    }
}

/// As [`value`], for a function whose result must not be less than 0: a result less than 0
/// (or NaN) gives [`Error::NoValue`] (the arguments are outside the range of the method).
pub(crate) fn value_positive<T: Float>(v: f64) -> Result<T, Error> {
    if v >= 0.0 {
        value(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is less than 0: the arguments are outside the range of the method",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, at_most, finite, finite_array, invalid, non_negative, positive, value,
        value_positive,
    };

    #[test]
    fn scalar_checks() {
        assert_eq!(finite("a", -2.5_f64), Ok(-2.5));
        assert!(finite("a", f64::NAN).is_err());
        assert_eq!(positive("t", 300.0_f32), Ok(300.0));
        assert!(matches!(
            positive("t", 0.0_f64),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(positive("t", f64::INFINITY).is_err());
        assert_eq!(non_negative("x", 0.0_f64), Ok(0.0));
        assert!(non_negative("x", -1e-300_f64).is_err());
        assert!(non_negative("x", f64::NAN).is_err());
    }

    #[test]
    fn array_and_range_checks() {
        assert_eq!(finite_array("c", &[1.0_f32, 2.0]), Ok([1.0, 2.0]));
        assert!(matches!(
            finite_array("c", &[1.0_f64, f64::NAN]),
            Err(Error::InvalidInput { name: "c", .. })
        ));
        assert_eq!(at_most("t", 560.0, 560.0), Ok(560.0));
        assert!(at_most("t", 560.5, 560.0).is_err());
        assert_eq!(
            invalid("tb", "r"),
            Error::InvalidInput {
                name: "tb",
                reason: "r"
            }
        );
    }

    #[test]
    fn values() {
        assert_eq!(value::<f64>(0.5), Ok(0.5));
        assert_eq!(value::<f64>(0.0), Ok(0.0));
        assert_eq!(value::<f64>(-2.0), Ok(-2.0));
        assert!(matches!(value::<f32>(1e300), Err(Error::NoValue { .. })));
        assert!(matches!(value::<f32>(1e-40), Err(Error::NoValue { .. })));
        assert!(matches!(value::<f64>(1e-310), Err(Error::NoValue { .. })));
        assert!(value::<f64>(f64::NAN).is_err());
        assert_eq!(value_positive::<f64>(0.0), Ok(0.0));
        assert_eq!(value_positive::<f32>(2.0), Ok(2.0));
        assert!(matches!(
            value_positive::<f64>(-1e-9),
            Err(Error::NoValue { .. })
        ));
        assert!(value_positive::<f64>(f64::NAN).is_err());
    }

    #[test]
    fn value_at_smallest_normal_magnitude_is_a_value() {
        assert_eq!(value::<f64>(f64::MIN_POSITIVE), Ok(f64::MIN_POSITIVE));
        assert_eq!(value::<f64>(-f64::MIN_POSITIVE), Ok(-f64::MIN_POSITIVE));
        assert_eq!(
            value::<f32>(f64::from(f32::MIN_POSITIVE)),
            Ok(f32::MIN_POSITIVE)
        );
        assert_eq!(
            value_positive::<f32>(f64::from(f32::MIN_POSITIVE)),
            Ok(f32::MIN_POSITIVE)
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
