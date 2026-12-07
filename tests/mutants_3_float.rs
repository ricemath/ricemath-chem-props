//! Boundary tests for narrowing to `f32` at the edge between subnormal and normal results.
//!
//! The four mutants of `<impl Float for f32>::from_f64` that the earlier tests did not catch are
//! equivalent (see `docs/mutants/3-float.md`). These tests pin the observable behaviour at the
//! boundary that those mutants touch: a binary64 input with biased exponent 896, 897 or 898.

use ricemath_chem_props::Float;

/// The binary64 value with biased exponent `exponent`, fraction field `fraction` and the sign.
fn wide(negative: bool, exponent: u64, fraction: u64) -> f64 {
    f64::from_bits((u64::from(negative) << 63) | (exponent << 52) | fraction)
}

#[test]
fn smallest_normal_binary32_narrows_exactly() {
    // Given 2^-126 (biased binary64 exponent 897), when narrowed, then the result is the
    // smallest normal f32, with the sign kept.
    for negative in [false, true] {
        let expected = (u32::from(negative) << 31) | 0x0080_0000;
        let result = <f32 as Float>::from_f64(wide(negative, 897, 0));
        assert_eq!(result.to_bits(), expected);
    }
}

#[test]
fn exponent_897_inputs_round_to_nearest_even() {
    // Given inputs in [2^-126, 2^-125), when narrowed, then 23 fraction bits are kept and the
    // 29 discarded bits round to nearest, ties to even, with a carry into exponent 2.
    let half = 1_u64 << 28;
    for negative in [false, true] {
        let sign = u32::from(negative) << 31;
        for (fraction, magnitude) in [
            (1_u64 << 29, 0x0080_0001_u32),
            (half - 1, 0x0080_0000),
            (half, 0x0080_0000),
            (half + 1, 0x0080_0001),
            ((1_u64 << 29) | half, 0x0080_0002),
            (0x000f_ffff_ffff_ffff, 0x0100_0000),
            (0x000f_ffff_e000_0000, 0x00ff_ffff),
        ] {
            let result = <f32 as Float>::from_f64(wide(negative, 897, fraction));
            assert_eq!(result.to_bits(), sign | magnitude, "fraction {fraction:#x}");
        }
    }
}

#[test]
fn exponent_896_inputs_round_into_the_normal_range() {
    // Given inputs just below 2^-126 (biased exponent 896), when narrowed, then they round to
    // subnormal f32 values, and the largest of them carries up to the smallest normal f32.
    for negative in [false, true] {
        let sign = u32::from(negative) << 31;
        for (fraction, magnitude) in [
            (0, 0x0040_0000_u32),
            (0x000f_ffff_ffff_ffff, 0x0080_0000),
            (0x000f_ffff_c000_0000, 0x007f_ffff),
            (0x000f_ffff_e000_0000, 0x0080_0000),
            (0x000f_ffff_a000_0000, 0x007f_fffe),
        ] {
            let result = <f32 as Float>::from_f64(wide(negative, 896, fraction));
            assert_eq!(result.to_bits(), sign | magnitude, "fraction {fraction:#x}");
        }
    }
}

#[test]
fn exponent_898_inputs_keep_the_exponent_field() {
    // Given 2^-125 and the next binary32 value above it, when narrowed, then the exponent field
    // of the result is 2.
    for negative in [false, true] {
        let sign = u32::from(negative) << 31;
        assert_eq!(
            <f32 as Float>::from_f64(wide(negative, 898, 0)).to_bits(),
            sign | 0x0100_0000
        );
        assert_eq!(
            <f32 as Float>::from_f64(wide(negative, 898, 1 << 29)).to_bits(),
            sign | 0x0100_0001
        );
    }
}
