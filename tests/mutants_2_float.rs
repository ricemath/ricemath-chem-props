//! Bit-level regression tests for narrowing NaN payloads through the public trait.

use ricemath_chem_props::Float;

#[test]
fn narrowing_preserves_nan_payload_bits_and_sign() {
    // Given NaNs with one high payload bit, when narrowed, then that bit and
    // the sign survive and the result is quiet, including for signaling inputs.
    for payload_bit in 0..22 {
        let payload = 1_u32 << payload_bit;
        let positive = f32::from_bits(0x7f80_0000 | payload);
        for sign in [0_u64, 0x8000_0000_0000_0000] {
            // Build the widened NaN from bits: a hardware widening or a multiply
            // may return the canonical NaN on some targets and drop the payload.
            // The wide value is quiet, so remove the quiet bit explicitly to
            // exercise both signaling and already quiet inputs.
            let wide = f64::from_bits(
                sign | 0x7ff8_0000_0000_0000 | (u64::from(positive.to_bits() & 0x007f_ffff) << 29),
            );
            for input in [
                wide,
                f64::from_bits(wide.to_bits() & !0x0008_0000_0000_0000),
            ] {
                let result = <f32 as Float>::from_f64(input);
                let expected = positive.to_bits() | 0x0040_0000;
                let expected = if input.is_sign_negative() {
                    expected | 0x8000_0000
                } else {
                    expected
                };
                assert_eq!(result.to_bits(), expected);
            }
        }
    }
}

#[test]
fn narrowing_quiets_nan_with_only_discarded_payload() {
    // Given a signaling NaN with only the lowest payload bit, when narrowed,
    // then a signed quiet NaN remains even though its payload is discarded.
    for (input, expected) in [
        (0x7ff0_0000_0000_0001, 0x7fc0_0000),
        (0xfff0_0000_0000_0001, 0xffc0_0000),
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(input)).to_bits(),
            expected
        );
    }
}
