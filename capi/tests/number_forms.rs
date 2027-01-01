//! The `_f32`, `_ratio` and `_i64` forms of the C library against the plain functions.
use core::ptr::null_mut;
use ricemath_chem_props_capi::*;

mod calls;

/// Make an exact ratio of a `double` that is a whole number divided by a power of 2.
fn ratio(x: f64) -> RmRatio {
    let mut den = 1_i64;
    let mut num = x;
    while num.fract() != 0.0 {
        num *= 2.0;
        den *= 2;
    }
    RmRatio {
        // The loop above keeps the example in the range of `i64`.
        num: num as i64,
        den,
    }
}

/// Round an example to the whole number that the `_i64` form gets.
fn whole(x: f64) -> i64 {
    x.round() as i64
}

/// One call of each form of a function with a rounded result.
macro_rules! form_test {
    ($plain:ident, $single:ident, $ratio_fn:ident, $whole_fn:ident, [$($x:expr),*]) => {
        #[test]
        fn $plain() {
            let (mut want, mut got, mut small) = (0.0_f64, 0.0_f64, 0.0_f32);
            // SAFETY: each output is a live local; detail is null.
            unsafe {
                let plain = $plain($($x,)* &mut want, null_mut());
                assert_eq!($ratio_fn($(ratio($x),)* &mut got, null_mut()), plain);
                assert_eq!(got.to_bits(), want.to_bits());
                let again = $plain($(whole($x) as f64,)* &mut want, null_mut());
                assert_eq!($whole_fn($(whole($x),)* &mut got, null_mut()), again);
                assert_eq!(got.to_bits(), want.to_bits());
                let single_status = $single($($x as f32,)* &mut small, null_mut());
                assert_eq!(single_status, $plain($($x,)* &mut want, null_mut()));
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
                assert_eq!($plain($($x,)* &mut want, null_mut()), 0);
                assert_eq!($ratio_fn($(ratio($x),)* &mut got, null_mut()), 0);
                assert_eq!(got.num as f64 / got.den as f64, want);
                assert_eq!($plain($(whole($x) as f64,)* &mut want, null_mut()), 0);
                assert_eq!($whole_fn($(whole($x),)* &mut got, null_mut()), 0);
                assert_eq!(got.num as f64 / got.den as f64, want);
                assert_eq!($single($($x as f32,)* &mut small, null_mut()), 0);
            }
        }
    };
}

#[test]
fn an_integer_above_2_pow_53_is_an_error() {
    let big = (1_i64 << 53) + 1;
    let mut out = 0.0_f64;
    // SAFETY: the output is a live local; detail is a live local.
    unsafe {
        let mut detail = RmChempropsErrorDetail::default();
        let code = rm_chemprops_cg_tc_i64(big, &mut out, &mut detail);
        assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
        assert_eq!(code >> 8, 1, "the error is at the first parameter");
        let code = rm_chemprops_cg_tc_ratio(RmRatio { num: big, den: 1 }, &mut out, null_mut());
        assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
        let code = rm_chemprops_cg_tc_i64((1_i64 << 53) - 1, &mut out, null_mut());
        assert_eq!(code, 0);
    }
}

#[test]
fn a_denominator_of_0_is_an_error() {
    let mut out = 0.0_f64;
    let mut exact = RmRatio::default();
    // SAFETY: the outputs are live locals; detail is null.
    unsafe {
        let code = rm_chemprops_cg_tc_ratio(RmRatio { num: 1, den: 0 }, &mut out, null_mut());
        assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
        let zero = RmRatio { num: 1, den: 0 };
        let code = rm_chemprops_lorentz_sigma_ratio(ratio(3.0), zero, &mut exact, null_mut());
        assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
        assert_eq!(code >> 8, 2, "the error is at the second parameter");
    }
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let mut out = 0.0_f32;
    // SAFETY: the output is a live local; detail is null.
    unsafe {
        let code = rm_chemprops_cg_tc_f32(1e300_f64 as f32, &mut out, null_mut());
        assert_ne!(code, 0);
    }
}

#[test]
fn an_exact_result_that_does_not_fit_is_an_error() {
    let mut exact = RmRatio::default();
    let (big, one) = (RmRatio { num: i64::MAX, den: 1 }, RmRatio { num: 1, den: 1 });
    // SAFETY: the output is a live local; detail is null.
    unsafe {
        let code = rm_chemprops_lorentz_sigma_ratio(big, one, &mut exact, null_mut());
        assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_INVALID_INPUT);
        let code = rm_chemprops_lorentz_sigma_ratio(RmRatio { num: 3, den: 1 }, null_ratio(), null_mut(), null_mut());
        assert_eq!(rm_chemprops_error_kind(code), RM_CHEMPROPS_NULL_POINTER);
    }
}

fn null_ratio() -> RmRatio {
    RmRatio { num: 4, den: 1 }
}
