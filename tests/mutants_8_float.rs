//! Boundary tests for `f32::from_f64` in `src/float.rs`.
use ricemath_chem_props::Float;

fn conv(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn smallest_exponent_that_rounds_up_to_min_subnormal() {
    // 1.5 * 2^-150 lies above half of the smallest f32 subnormal: rounds to 1.
    let exp = 873_u64 << 52;
    assert_eq!(conv(exp | (1 << 51)), 1);
    // Exactly 2^-150 is a tie and rounds to even (zero).
    assert_eq!(conv(exp), 0);
    // Below 2^-150 is zero.
    assert_eq!(conv(872_u64 << 52 | 0xf_ffff_ffff_ffff), 0);
    // The sign bit is kept.
    assert_eq!(conv(1 << 63 | exp | (1 << 51)), 0x8000_0001);
}

#[test]
fn nan_payload_bits_are_kept() {
    let inf = 0x7ff_u64 << 52;
    // Fraction bit 51 set (quiet) plus a payload bit: all kept.
    assert_eq!(conv(inf | (1 << 51) | (1 << 29)), 0x7fc0_0001);
    assert_eq!(conv(inf | (1 << 51)), 0x7fc0_0000);
    // Signaling NaN is quieted.
    assert_eq!(conv(inf | (1 << 29)), 0x7fc0_0001);
    assert_eq!(conv(1 << 63 | inf | (1 << 51)), 0xffc0_0000);
}
