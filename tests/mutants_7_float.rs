//! Boundary tests for the f64 to f32 narrowing in `Float::from_f64`.

use ricemath_chem_props::Float;

fn narrow(v: f64) -> f32 {
    <f32 as Float>::from_f64(v)
}

#[test]
fn exponent_boundary_between_subnormal_and_normal_paths() {
    // 2^-126 is the smallest normal f32 (exponent field 897 in f64).
    let min_normal = f64::from_bits(897_u64 << 52);
    assert_eq!(narrow(min_normal).to_bits(), 0x0080_0000);
    assert_eq!(narrow(-min_normal).to_bits(), 0x8080_0000);
    // Just below: the largest subnormal region rounds to the f32 neighbour.
    let below = f64::from_bits((897_u64 << 52) - 1);
    assert_eq!(narrow(below).to_bits(), 0x0080_0000);
    // 2^-127 is subnormal with a single bit set.
    assert_eq!(narrow(f64::from_bits(896_u64 << 52)).to_bits(), 0x0040_0000);
    // 2^-149 is the smallest subnormal; 2^-150 ties to even (zero).
    assert_eq!(narrow(f64::from_bits(874_u64 << 52)).to_bits(), 1);
    assert_eq!(narrow(f64::from_bits(873_u64 << 52)).to_bits(), 0);
}

#[test]
fn sign_and_overflow_bits() {
    assert_eq!(narrow(1.0).to_bits(), 0x3f80_0000);
    assert_eq!(narrow(-1.0).to_bits(), 0xbf80_0000);
    assert_eq!(narrow(f64::MAX).to_bits(), 0x7f80_0000);
    assert_eq!(narrow(f64::MIN).to_bits(), 0xff80_0000);
}
