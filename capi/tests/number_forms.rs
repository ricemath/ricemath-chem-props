//! The `_f32`, `_ratio` and `_i64` forms of the C library against the plain functions.
use core::ptr::null_mut;
use ricemath_chem_props_capi::*;

/// Make a ratio of a decimal example: the one rounding of the library gives the example back.
fn ratio(x: f64) -> RmRatio {
    let mut den = 1_i64;
    while den < 1_000_000_000_000_000
        && (value_of(whole(x * value_of(den))) / value_of(den)).to_bits() != x.to_bits()
    {
        den *= 10;
    }
    RmRatio {
        num: whole(x * value_of(den)),
        den,
    }
}

/// The `double` of a whole number of the test.
#[expect(clippy::cast_precision_loss, reason = "the test numbers are small")]
fn value_of(n: i64) -> f64 {
    n as f64
}

/// The `float` of an example.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the test rounds an example to `float`"
)]
fn single(x: f64) -> f32 {
    x as f32
}

/// The `double` of an exact result.
#[expect(
    clippy::cast_precision_loss,
    reason = "the test compares with the plain result"
)]
fn value(r: RmRatio) -> f64 {
    r.num as f64 / r.den as f64
}

/// Round an example to the whole number that the `_i64` form gets.
#[expect(clippy::cast_possible_truncation, reason = "the examples are small")]
fn whole(x: f64) -> i64 {
    x.round() as i64
}

/// The `double` of the whole number of an example.
#[expect(clippy::cast_precision_loss, reason = "the examples are small")]
fn whole_real(x: f64) -> f64 {
    whole(x) as f64
}

/// One call of each form of a function with a rounded result.
macro_rules! form_test {
    ($plain:ident, $single:ident, $ratio_fn:ident, $whole_fn:ident, [$($x:expr),*]) => {
        #[test]
        fn $plain() {
            let (mut want, mut got, mut small) = (0.0_f64, 0.0_f64, 0.0_f32);
            // SAFETY: each output is a live local; detail is null.
            unsafe {
                let plain = ricemath_chem_props_capi::$plain($($x,)* &raw mut want, null_mut());
                assert_eq!(ricemath_chem_props_capi::$ratio_fn($(ratio($x),)* &raw mut got, null_mut()), plain);
                assert_eq!(got.to_bits(), want.to_bits());
                let again = ricemath_chem_props_capi::$plain($(whole_real($x),)* &raw mut want, null_mut());
                assert_eq!(ricemath_chem_props_capi::$whole_fn($(whole($x),)* &raw mut got, null_mut()), again);
                assert_eq!(got.to_bits(), want.to_bits());
                let single_status = ricemath_chem_props_capi::$single($(single($x),)* &raw mut small, null_mut());
                assert_eq!(single_status, ricemath_chem_props_capi::$plain($($x,)* &raw mut want, null_mut()));
                if single_status == 0 {
                    assert!((f64::from(small) - want).abs() <= 1e-3 * want.abs().max(1e-30));
                }
            }
        }
    };
}

/// One call of each form of a function with an exact result.
macro_rules! exact_form_test {
    ($plain:ident, $single:ident, $ratio_fn:ident, $whole_fn:ident, [$($x:expr),*]) => {
        #[test]
        fn $plain() {
            let (mut want, mut got, mut small) = (0.0_f64, RmRatio::default(), 0.0_f32);
            // SAFETY: each output is a live local; detail is null.
            unsafe {
                assert_eq!(ricemath_chem_props_capi::$plain($($x,)* &raw mut want, null_mut()), 0);
                assert_eq!(ricemath_chem_props_capi::$ratio_fn($(ratio($x),)* &raw mut got, null_mut()), 0);
                assert_eq!(value(got), want);
                assert_eq!(ricemath_chem_props_capi::$plain($(whole_real($x),)* &raw mut want, null_mut()), 0);
                assert_eq!(ricemath_chem_props_capi::$whole_fn($(whole($x),)* &raw mut got, null_mut()), 0);
                assert_eq!(value(got), want);
                assert_eq!(ricemath_chem_props_capi::$single($(single($x),)* &raw mut small, null_mut()), 0);
            }
        }
    };
}

#[path = "number_forms/calls.rs"]
mod calls;

#[test]
fn an_integer_above_2_pow_53_is_an_error() {
    let big = (1_i64 << 53) + 1;
    let mut out = 0.0_f64;
    let mut detail = RmChempropsErrorDetail::default();
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_cg_tc_i64(big, &raw mut out, &raw mut detail) };
    assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
    assert_eq!(code >> 8, 1, "the error is at the first parameter");
    // A ratio is rounded one time to `double`, so the same value as a ratio is accepted.
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_cg_tc_ratio(RmRatio { num: big, den: 1 }, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_cg_tc_i64((1_i64 << 53) - 1, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
}

#[test]
fn a_denominator_of_0_is_an_error() {
    let mut out = 0.0_f64;
    let mut exact = RmRatio::default();
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_cg_tc_ratio(RmRatio { num: 1, den: 0 }, &raw mut out, null_mut()) };
    assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
    let zero = RmRatio { num: 1, den: 0 };
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_lorentz_sigma_ratio(ratio(3.0), zero, &raw mut exact, null_mut()) };
    assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
    assert_eq!(code >> 8, 2, "the error is at the second parameter");
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let mut out = 0.0_f32;
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_cg_tc_f32(single(1e300), &raw mut out, null_mut()) };
    assert_ne!(code, 0);
}

#[test]
fn an_exact_result_that_does_not_fit_is_an_error() {
    let mut exact = RmRatio::default();
    let (big, one) = (
        RmRatio {
            num: 1,
            den: i64::MAX,
        },
        RmRatio {
            num: 1,
            den: i64::MAX - 1,
        },
    );
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_lorentz_sigma_ratio(big, one, &raw mut exact, null_mut()) };
    assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_NO_VALUE);
    let code = // SAFETY: the outputs are live locals; detail is null or live.
        unsafe { rm_chemprops_lorentz_sigma_ratio(ratio(3.0), ratio(4.0), null_mut(), null_mut()) };
    assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_NULL_POINTER);
}
