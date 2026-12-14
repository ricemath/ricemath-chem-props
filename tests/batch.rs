//! Batch functions: each lane has the bits or the error of the scalar function.
mod common;

use common::{Case, conv};
use ricemath_chem_props::{
    BatchError, Error, Float, batch_kernel, dippr_100, dippr_100_batch, nasa7_cp_r,
    nasa7_cp_r_batch, shomate_cp, shomate_cp_batch,
};

type Out<T> = Vec<Result<T, Error>>;

fn same<T: Float>(a: &Result<T, Error>, b: &Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

/// Runs `batch` on 65 copies of `t` and checks each lane against `scalar`.
fn lanes<T: Float>(
    t: T,
    scalar: Result<T, Error>,
    batch: impl Fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>,
) -> Result<Vec<T>, Error> {
    let ts = vec![t; 65];
    let mut out: Out<T> = vec![Err(Error::NoValue { reason: "unset" }); 65];
    batch(&ts, &mut out).unwrap();
    assert!(out.iter().all(|o| same(o, &scalar)));
    scalar.map(|v| vec![v])
}

fn arr<T: Float, const N: usize>(c: &Case, n: &str) -> [T; N] {
    let k = conv::<T>(&c.get(n));
    core::array::from_fn(|i| k[i])
}

fn f100<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k: [T; 5] = arr(c, "c");
    lanes(t, dippr_100(&k, t), |ts, o| dippr_100_batch(&k, ts, o))
}

#[test]
fn replay_dippr_100() {
    assert_eq!(
        common::replay::<f64, _>("dippr_100", f100).counts(),
        (16, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_100", f100).counts(),
        (16, 6)
    );
}

fn fn7<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let a: [T; 7] = arr(c, "a");
    lanes(t, nasa7_cp_r(&a, t), |ts, o| nasa7_cp_r_batch(&a, ts, o))
}

#[test]
fn replay_nasa7() {
    let (ok64, _) = common::replay::<f64, _>("nasa7_cp_r", fn7).counts();
    let (ok32, _) = common::replay::<f32, _>("nasa7_cp_r", fn7).counts();
    assert!(ok64 > 0 && ok32 > 0);
}

fn fsh<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let a: [T; 8] = arr(c, "c");
    lanes(t, shomate_cp(&a, t), |ts, o| shomate_cp_batch(&a, ts, o))
}

#[test]
fn replay_shomate() {
    let (ok64, _) = common::replay::<f64, _>("shomate_cp", fsh).counts();
    let (ok32, _) = common::replay::<f32, _>("shomate_cp", fsh).counts();
    assert!(ok64 > 0 && ok32 > 0);
}

fn check_lanes<T: Float>(
    scalar: impl Fn(T) -> Result<T, Error>,
    batch: impl Fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>,
) {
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
            for (ti, o) in t.iter().zip(&out) {
                assert!(same(o, &scalar(*ti)));
            }
            if bad.is_some() && n > 0 {
                assert!(out.last().unwrap().is_err());
                assert!(out.iter().take(n - 1).all(Result::is_ok));
            }
        }
        for len in [n.saturating_sub(1), n + 1] {
            if len == n {
                continue;
            }
            let sentinel = Err(Error::NoValue { reason: "unset" });
            let mut out: Out<T> = vec![sentinel; len];
            assert_eq!(
                batch(&valid, &mut out),
                Err(BatchError::LengthMismatch {
                    expected: n,
                    got: len,
                })
            );
            assert!(out.iter().all(|o| *o == sentinel));
        }
    }
}

fn check_functions<T: Float>() {
    let c = [2.0, 0.5, 0.01, 0.0, 0.0].map(T::from_f64);
    check_lanes(|t| dippr_100(&c, t), |t, out| dippr_100_batch(&c, t, out));
    let a = [3.0, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0].map(T::from_f64);
    check_lanes(|t| nasa7_cp_r(&a, t), |t, out| nasa7_cp_r_batch(&a, t, out));
    let s = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(T::from_f64);
    check_lanes(|t| shomate_cp(&s, t), |t, out| shomate_cp_batch(&s, t, out));
}

/// Given all batch functions, when chunk boundaries or one bad lane occur, then scalar bits and errors match.
#[test]
fn lane_counts_and_special_lanes_and_length_errors_write_nothing() {
    check_functions::<f64>();
    check_functions::<f32>();
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
