//! Tests for the places in `<impl Float for f32>::from_f64` that four mutants touch.
//!
//! The four mutants are equivalent (see `docs/mutants/4-float.md`). These tests pin the
//! observable result at those places: exact round trips at biased binary64 exponent 897 and the
//! sign bit for each magnitude branch (zero, subnormal, normal, carry to infinity, infinity, NaN).

use ricemath_chem_props::Float;

/// The binary64 value with the sign, biased exponent `exponent` and fraction field `fraction`.
fn wide(negative: bool, exponent: u64, fraction: u64) -> f64 {
    f64::from_bits((u64::from(negative) << 63) | (exponent << 52) | fraction)
}

#[test]
fn exponent_897_values_that_fit_binary32_round_trip() {
    // Given binary64 values in [2^-126, 2^-125) whose low 29 fraction bits are zero, when narrowed
    // and widened again, then the value is unchanged and the f32 exponent field is 1.
    for top in [0_u64, 1, 2, 0x0040_0000, 0x007f_fffe, 0x007f_ffff] {
        for negative in [false, true] {
            let v = wide(negative, 897, top << 29);
            let narrow = <f32 as Float>::from_f64(v);
            assert_eq!(narrow.to_f64().to_bits(), v.to_bits());
            assert_eq!((narrow.to_bits() >> 23) & 0xff, 1);
        }
    }
}

#[test]
fn sign_bit_is_kept_for_every_magnitude_branch() {
    // Given inputs that reach each magnitude branch, when narrowed with either sign, then the f32
    // sign bit equals the input sign and the two results differ only in that bit.
    let inputs = [
        wide(false, 0, 0),                         // zero
        wide(false, 872, 1),                       // below the subnormal range: rounds to zero
        wide(false, 880, 0),                       // subnormal
        wide(false, 897, 0),                       // smallest normal
        wide(false, 1150, 0x000f_ffff_ffff_ffff),  // carry to infinity
        wide(false, 1151, 0),                      // overflow to infinity
        wide(false, 0x7ff, 0),                     // infinity
        wide(false, 0x7ff, 0x0008_0000_0000_0001), // NaN
    ];
    for v in inputs {
        let plus = <f32 as Float>::from_f64(v).to_bits();
        let minus = <f32 as Float>::from_f64(-v).to_bits();
        assert_eq!(plus >> 31, 0);
        assert_eq!(minus >> 31, 1);
        assert_eq!(plus | (1_u32 << 31), minus);
    }
}

#[test]
fn carry_at_largest_exponent_gives_infinity() {
    // Given the binary64 value just below 2^128 that rounds up, when narrowed, then the result
    // is exactly positive infinity.
    let v = wide(false, 1150, 0x000f_ffff_ffff_ffff);
    assert_eq!(
        <f32 as Float>::from_f64(v).to_bits(),
        f32::INFINITY.to_bits()
    );
}
