//! Tests at the places in `<impl Float for f32>::from_f64` that four mutants touch.
//!
//! The four mutants are equivalent (see `docs/mutants/5-float.md`). These tests compare the
//! result bit for bit with the standard library parse of the exact decimal text of the input, which rounds to nearest
//! with ties to even, for
//! inputs at and around biased binary64 exponent 897 (the binary32 boundary 2^-126).

use ricemath_chem_props::Float;

/// The binary64 value with the sign, biased exponent `exponent` and fraction field `fraction`.
fn wide(negative: bool, exponent: u64, fraction: u64) -> f64 {
    f64::from_bits((u64::from(negative) << 63) | (exponent << 52) | fraction)
}

/// Asserts that `from_f64` gives the same bits as parsing the exact decimal text.
fn assert_same_as_parse(v: f64) {
    // The exact decimal expansion of a binary64 value has at most 767 significant digits, and
    // the standard library parses decimal text to the correctly rounded binary32 value.
    let reference: f32 = format!("{v:.800e}")
        .parse()
        .expect("exact decimal text parses");
    assert_eq!(
        <f32 as Float>::from_f64(v).to_bits(),
        reference.to_bits(),
        "input bits {:#018x}",
        v.to_bits()
    );
}

/// Low fraction parts around the rounding point of a normal binary32 result (29 dropped bits).
const LOW: [u64; 7] = [
    0,
    1,
    (1 << 28) - 1,
    1 << 28,
    (1 << 28) + 1,
    (1 << 29) - 1,
    (1 << 29) | (1 << 28),
];

#[test]
fn exponents_896_to_898_round_as_the_parse() {
    // Given binary64 values with biased exponent 896, 897 or 898, high fraction bits at the edges
    // and low bits around the halfway point, when narrowed, then the bits equal the correctly rounded parse.
    for exponent in [896_u64, 897, 898] {
        for top in [0_u64, 1, 2, 0x0040_0000, 0x007f_fffe, 0x007f_ffff] {
            for low in LOW {
                let fraction = ((top << 29) + low) & 0x000f_ffff_ffff_ffff;
                for negative in [false, true] {
                    assert_same_as_parse(wide(negative, exponent, fraction));
                }
            }
        }
    }
}

#[test]
fn largest_subnormal_rounds_up_to_min_positive() {
    // Given the binary64 value halfway between the largest binary32 subnormal and 2^-126, when
    // narrowed, then the tie goes to the even neighbour 2^-126, with either sign.
    let largest_subnormal = f64::from(f32::from_bits(0x007f_ffff));
    let min_positive = f64::from(f32::MIN_POSITIVE);
    let midpoint = largest_subnormal + (min_positive - largest_subnormal) / 2.0;
    assert_eq!(<f32 as Float>::from_f64(midpoint).to_bits(), 0x0080_0000);
    assert_eq!(<f32 as Float>::from_f64(-midpoint).to_bits(), 0x8080_0000);
    assert_same_as_parse(midpoint);
    assert_same_as_parse(f64::from_bits(midpoint.to_bits() - 1));
}
