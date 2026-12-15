//! Batch functions: each lane has the bits or the error of the scalar function.
mod common;

use common::{Case, conv};
use ricemath_chem_props::{
    BatchError, Error, Float, batch_kernel, dippr_100, dippr_100_batch, nasa7_cp_r,
    nasa7_cp_r_batch, shomate_cp, shomate_cp_batch,
};

type Out<T> = Vec<Result<T, Error>>;
type Batch<'a, T> = &'a dyn Fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn same<T: Float>(a: &Result<T, Error>, b: &Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

/// Runs `batch` on 65 copies of `t` and checks each lane against `scalar`.
fn lanes<T: Float>(t: T, scalar: Result<T, Error>, batch: Batch<'_, T>) -> Result<Vec<T>, Error> {
    let mut out: Out<T> = vec![Err(Error::NoValue { reason: "unset" }); 65];
    batch(&[t; 65], &mut out).unwrap();
    assert!(out.iter().all(|o| same(o, &scalar)));
    scalar.map(|v| vec![v])
}

fn arr<T: Float, const N: usize>(c: &Case, n: &str) -> [T; N] {
    let k = conv::<T>(&c.get(n));
    core::array::from_fn(|i| k[i])
}

fn f100<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k: [T; 5] = arr(c, "c");
    lanes(t, dippr_100(&k, t), &|ts, o| dippr_100_batch(&k, ts, o))
}

fn fn7<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let a: [T; 7] = arr(c, "a");
    lanes(t, nasa7_cp_r(&a, t), &|ts, o| nasa7_cp_r_batch(&a, ts, o))
}

fn fsh<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let a: [T; 8] = arr(c, "c");
    lanes(t, shomate_cp(&a, t), &|ts, o| shomate_cp_batch(&a, ts, o))
}

#[test]
fn replay_fixture_rows() {
    assert_eq!(
        common::replay::<f64, _>("dippr_100", f100).counts(),
        (16, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_100", f100).counts(),
        (16, 6)
    );
    assert!(common::replay::<f64, _>("nasa7_cp_r", fn7).counts().0 > 0);
    assert!(common::replay::<f32, _>("nasa7_cp_r", fn7).counts().0 > 0);
    assert!(common::replay::<f64, _>("shomate_cp", fsh).counts().0 > 0);
    assert!(common::replay::<f32, _>("shomate_cp", fsh).counts().0 > 0);
}

fn check_lanes<T: Float>(scalar: impl Fn(T) -> Result<T, Error>, batch: Batch<'_, T>) {
    for m in [0_u32, 1, 63, 64, 65, 200] {
        let n = usize::try_from(m).unwrap();
        let valid: Vec<T> = (0..m)
            .map(|i| T::from_f64(100.0 + 3.7 * f64::from(i)))
            .collect();
        for bad in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-5.0)] {
            let mut t = valid.clone();
            if let (Some(value), Some(lane)) = (bad, t.last_mut()) {
                *lane = T::from_f64(value);
            }
            let mut out: Out<T> = vec![Ok(T::from_f64(0.0)); n];
            batch(&t, &mut out).unwrap();
            assert!(t.iter().zip(&out).all(|(ti, o)| same(o, &scalar(*ti))));
            if bad.is_some() && n > 0 {
                assert!(out.last().unwrap().is_err());
                assert!(out.iter().take(n - 1).all(Result::is_ok));
            }
        }
        for len in [n + 1, n + 7] {
            let sentinel = Err(Error::NoValue { reason: "unset" });
            let mut out: Out<T> = vec![sentinel; len];
            let e = BatchError::LengthMismatch {
                expected: n,
                got: len,
            };
            assert_eq!(batch(&valid, &mut out), Err(e));
            assert!(out.iter().all(|o| *o == sentinel));
        }
    }
}

fn check_functions<T: Float>() {
    let c = [2.0, 0.5, 0.01, 0.0, 0.0].map(T::from_f64);
    check_lanes(|t| dippr_100(&c, t), &|t, o| dippr_100_batch(&c, t, o));
    let a = [3.0, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0].map(T::from_f64);
    check_lanes(|t| nasa7_cp_r(&a, t), &|t, o| nasa7_cp_r_batch(&a, t, o));
    let s = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(T::from_f64);
    check_lanes(|t| shomate_cp(&s, t), &|t, o| shomate_cp_batch(&s, t, o));
}

// Given mixed lane values, when each polynomial runs, then bits and errors match scalar code.
fn check_polynomials<T: Float>() {
    let mut seed = 17_u32;
    let mut t: Vec<T> = (0..201)
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            T::from_f64(0.01 + f64::from(seed) / 2_000_000.0)
        })
        .collect();
    for (lane, value) in t.iter_mut().zip([
        0.0,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::from(f32::MIN_POSITIVE),
    ]) {
        *lane = T::from_f64(value);
    }
    for c in [
        [2.3, -0.125, 0.0007, -0.000_003, 0.000_000_002],
        [0.0, -0.0, 0.0, -0.0, 0.0],
        [1.0, 1.0, 1.0, 1.0, f64::MAX],
        [f64::MIN_POSITIVE, 0.0, 0.0, 0.0, 0.0],
        [1.0, f64::NAN, 0.0, 0.0, 0.0],
    ] {
        let c = c.map(T::from_f64);
        let a = [
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            T::from_f64(0.0),
            T::from_f64(0.0),
        ];
        let s = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], T::from_f64(0.0)];
        let mut out = vec![Ok(T::from_f64(0.0)); t.len()];
        dippr_100_batch(&c, &t, &mut out).unwrap();
        assert!(
            t.iter()
                .zip(&out)
                .all(|(&ti, o)| same(o, &dippr_100(&c, ti)))
        );
        nasa7_cp_r_batch(&a, &t, &mut out).unwrap();
        assert!(
            t.iter()
                .zip(&out)
                .all(|(&ti, o)| same(o, &nasa7_cp_r(&a, ti)))
        );
        shomate_cp_batch(&s, &t, &mut out).unwrap();
        assert!(
            t.iter()
                .zip(&out)
                .all(|(&ti, o)| same(o, &shomate_cp(&s, ti)))
        );
    }
}

/// Given all batch functions, when chunk boundaries or one bad lane occur, then scalar bits and errors match.
#[test]
fn lane_counts_and_special_lanes_and_length_errors_write_nothing() {
    check_functions::<f64>();
    check_functions::<f32>();
    check_polynomials::<f64>();
    check_polynomials::<f32>();
    #[cfg(not(feature = "simd"))]
    assert_eq!(batch_kernel(), "scalar");
    #[cfg(feature = "simd")]
    {
        // Given the feature, when the kernel is forced to scalar, then the tests pass.
        ricemath_chem_props::simd_hook::force_scalar_kernel(true);
        assert_eq!(batch_kernel(), "scalar");
        check_functions::<f64>();
        check_functions::<f32>();
        check_polynomials::<f64>();
        check_polynomials::<f32>();
        ricemath_chem_props::simd_hook::force_scalar_kernel(false);
        check_polynomials::<f64>();
        check_polynomials::<f32>();
        #[cfg(all(target_arch = "x86_64", feature = "std"))]
        if std::is_x86_feature_detected!("avx2") {
            assert_eq!(batch_kernel(), "avx2");
        }
        #[cfg(target_arch = "aarch64")]
        assert_eq!(batch_kernel(), "neon");
    }
}
