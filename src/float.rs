//! The float trait of the crate: the argument and result types `f32` and `f64`.
//!
//! Design point G2 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function converts its arguments to `f64` (exact), computes in `f64` with `libm`,
//! and rounds the result to the type. An `f32` result is then the rounded `f64` result.

use core::fmt::{Debug, Display};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float: Copy + Debug + Display + PartialOrd + private::Sealed {
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;
    /// The smallest positive normal value, as `f64` (exact).
    const MIN_POSITIVE_F64: f64;

    /// The value nearest to `v` (round to nearest, ties to even).
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
}

impl Float for f32 {
    const EPSILON: Self = f32::EPSILON;
    const MANTISSA_DIGITS: u32 = f32::MANTISSA_DIGITS;
    const MIN_POSITIVE_F64: f64 = 1.175_494_350_822_287_5e-38;

    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the narrowing to f32 is the purpose of this function"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl Float for f64 {
    const EPSILON: Self = f64::EPSILON;
    const MANTISSA_DIGITS: u32 = f64::MANTISSA_DIGITS;
    const MIN_POSITIVE_F64: f64 = f64::MIN_POSITIVE;

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn narrowing_has_no_lint_exception() {
        // Given the float module, when inspected, then narrowing needs no lint exception.
        assert!(!include_str!("float.rs").contains(concat!("clippy::cast_", "possible_truncation")));
    }

    #[test]
    fn conversions_and_constants() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(<f64 as Float>::from_f64(0.1).to_bits(), 0.1_f64.to_bits());
        assert_eq!(0.5_f32.to_f64().to_bits(), 0.5_f64.to_bits());
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(<f32 as Float>::EPSILON.to_bits(), f32::EPSILON.to_bits());
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(
            <f32 as Float>::MIN_POSITIVE_F64.to_bits(),
            f64::from(f32::MIN_POSITIVE).to_bits()
        );
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE_F64.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
    }
}
