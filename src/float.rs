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
/// The trait is sealed: other crates cannot implement it. It has `+` and `*` in the type, so
/// a function can compute in the caller type (design point D45).
///
/// Units: none (dimensionless type parameter). Source-read status: no external source; the
/// trait is the crate's own design (G2). Rule: an `f32` result is the `f64` result rounded to
/// `f32`, so predictive accuracy is limited to about 1.2e-7 relative for `f32` and about
/// 2.2e-16 for `f64`; the model error of each method is far larger. Group sums instead round
/// each product and addition in the caller type (D45).
///
/// ```
/// use ricemath_chem_props::Float;
/// assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
/// assert_eq!(<f64 as Float>::from_f64(1.5).to_f64(), 1.5);
/// ```
pub trait Float:
    num_core::measured::MeasuredFloat
    + Copy
    + Debug
    + Display
    + PartialOrd
    + core::ops::Add<Output = Self>
    + core::ops::Mul<Output = Self>
    + private::Sealed
{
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
    fn from_f64(v: f64) -> Self {
        let bits = v.to_bits();
        let exponent = (bits >> 52) & 0x7ff;
        let fraction = bits & 0x000f_ffff_ffff_ffff;
        let sign = (bits >> 32) & 0x8000_0000;
        let magnitude = if exponent == 0x7ff {
            if fraction == 0 {
                0x7f80_0000
            } else {
                // Preserve the high payload bits and quiet a signaling NaN.
                0x7fc0_0000 | (fraction >> 29)
            }
        } else if exponent > 1150 {
            0x7f80_0000
        } else if exponent < 873 {
            0
        } else {
            // Normal results discard 29 bits. Subnormals discard additional bits
            // so that their integer significand is measured in units of 2^-149.
            let shift = if exponent < 897 { 926 - exponent } else { 29 };
            let significand = fraction | (1_u64 << 52);
            let retained = significand >> shift;
            let remainder = significand & ((1_u64 << shift) - 1);
            let halfway = 1_u64 << (shift - 1);
            let round_up = remainder > halfway || (remainder == halfway && retained & 1 != 0);
            let rounded = retained + u64::from(round_up);
            if exponent < 897 {
                rounded
            } else {
                // The implicit leading bit supplies one exponent unit; a carry
                // from rounding also handles overflow to infinity.
                ((exponent - 897) << 23) + rounded
            }
        };
        let [a, b, c, d, ..] = (sign | magnitude).to_le_bytes();
        Self::from_bits(u32::from_le_bytes([a, b, c, d]))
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
        assert!(
            !include_str!("float.rs").contains(concat!("clippy::cast_", "possible_truncation"))
        );
    }

    #[test]
    fn narrowing_rounds_at_binary32_boundaries() {
        // Given adjacent finite f32 values, when narrowing around their midpoint,
        // then rounding chooses the nearest value and breaks ties toward even.
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 0x003f_ffff, 0x0040_0000, 0x007f_fffe, 0x007f_ffff] {
                let lower_bits = (exponent << 23) | fraction;
                let lower = f64::from(f32::from_bits(lower_bits));
                for sign in [0, 1_u32 << 31] {
                    let signed = f64::from(f32::from_bits(lower_bits | sign));
                    assert_eq!(
                        <f32 as Float>::from_f64(signed).to_bits(),
                        lower_bits | sign
                    );
                }
                if lower_bits == f32::MAX.to_bits() {
                    continue;
                }
                let upper = f64::from(f32::from_bits(lower_bits + 1));
                let midpoint = lower + (upper - lower) * 0.5;
                for (input, expected) in [
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (midpoint, lower_bits + (lower_bits & 1)),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
                    assert_eq!(
                        <f32 as Float>::from_f64(-input).to_bits(),
                        expected | (1 << 31)
                    );
                }
            }
        }
    }

    #[test]
    fn narrowing_handles_extremes_and_special_values() {
        // Given extreme and nonfinite inputs, when narrowed, then signs, overflow,
        // underflow, infinity and NaN classification are preserved.
        let overflow = f64::from(f32::MAX) + libm::scalbn(1.0, 103);
        for (input, expected) in [
            (0.0, 0),
            (f64::MIN_POSITIVE, 0),
            (f64::from_bits(1), 0),
            (libm::scalbn(1.0, -150), 0),
            (f64::from_bits(overflow.to_bits() - 1), f32::MAX.to_bits()),
            (overflow, f32::INFINITY.to_bits()),
            (f64::MAX, f32::INFINITY.to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
        ] {
            assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
            assert_eq!(
                <f32 as Float>::from_f64(-input).to_bits(),
                expected | (1 << 31)
            );
        }
        for bits in [
            0x7ff0_0000_0000_0001,
            0x7ff8_0000_0000_0000,
            0x7fff_ffff_ffff_ffff,
        ] {
            for sign in [0, 1_u64 << 63] {
                assert!(<f32 as Float>::from_f64(f64::from_bits(bits | sign)).is_nan());
            }
        }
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
