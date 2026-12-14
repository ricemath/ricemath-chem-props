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

#[test]
fn lane_counts_and_special_lanes() {
    let c = [2.0_f64, 0.5, 0.01, 0.0, 0.0];
    for m in [0_u32, 1, 63, 64, 65, 200] {
        let n = usize::try_from(m).map_or(0, |v| v);
        let mut t: Vec<f64> = (0..m).map(|i| 100.0 + 3.7 * f64::from(i)).collect();
        if n > 2 {
            t[0] = f64::NAN;
            t[1] = f64::INFINITY;
            t[2] = -5.0;
        }
        let mut out: Out<f64> = vec![Ok(0.0); n];
        dippr_100_batch(&c, &t, &mut out).unwrap();
        for (ti, o) in t.iter().zip(&out) {
            assert!(same(o, &dippr_100(&c, *ti)));
        }
        if n > 2 {
            assert!(out[0].is_err() && out[1].is_err() && out[2].is_err());
            assert!(out[3..].iter().all(Result::is_ok));
        }
        let mut o32: Out<f32> = vec![Ok(0.0); n];
        let t32: Vec<f32> = t.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
        let c32 = [2.0_f32, 0.5, 0.01, 0.0, 0.0];
        dippr_100_batch(&c32, &t32, &mut o32).unwrap();
        for (ti, o) in t32.iter().zip(&o32) {
            assert!(same(o, &dippr_100(&c32, *ti)));
        }
    }
}

#[test]
fn length_errors_write_nothing() {
    let want = Err(BatchError::LengthMismatch {
        expected: 3,
        got: 2,
    });
    let t = [300.0_f64; 3];
    let mut out: Out<f64> = vec![Ok(-1.0); 2];
    assert_eq!(dippr_100_batch(&[1.0; 5], &t, &mut out), want);
    assert_eq!(nasa7_cp_r_batch(&[1.0; 7], &t, &mut out), want);
    assert_eq!(shomate_cp_batch(&[1.0; 8], &t, &mut out), want);
    assert!(out.iter().all(|o| *o == Ok(-1.0)));
    let mut long: Out<f64> = vec![Ok(-1.0); 4];
    assert_eq!(
        dippr_100_batch(&[1.0; 5], &t, &mut long),
        Err(BatchError::LengthMismatch {
            expected: 3,
            got: 4
        })
    );
    assert!(long.iter().all(|o| *o == Ok(-1.0)));
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
