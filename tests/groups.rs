//! Tests of the seed module `groups`: the replay of every fixture row with route O, and the
//! route P properties of `spec/groups.yaml`.

mod common;

use common::{Case, conv};
use ricemath_chem_props::groups::group_sum;
use ricemath_chem_props::{Error, Float};

fn sum<T: Float>(c: &Case, _t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let counts = conv::<T>(&c.get("counts"));
    let values = conv::<T>(&c.get("values"));
    Ok(vec![group_sum(&counts, &values)?])
}

#[test]
fn replay_group_sum() {
    let counts = (
        common::replay::<f64, _>("group_sum", sum).counts(),
        common::replay::<f32, _>("group_sum", sum).counts(),
    );
    assert_eq!(counts, ((15, 7), (15, 8)));
}

/// Route P: a permutation of the groups gives the same sum (exact values), doubling the
/// counts doubles the sum (exact), and empty slices give 0.
#[test]
fn permutation_scale_and_empty() {
    let n = [2.0_f64, 1.0, 3.0];
    let v = [0.25, -0.125, 0.5];
    let s = group_sum(&n, &v).unwrap();
    assert_eq!(s, 1.875);
    assert_eq!(group_sum(&[3.0, 2.0, 1.0], &[0.5, 0.25, -0.125]), Ok(s));
    assert_eq!(group_sum(&n.map(|k| 2.0 * k), &v), Ok(2.0 * s));
    assert_eq!(group_sum::<f32>(&[], &[]), Ok(0.0));
}

/// The input checks, in the order of the signature.
#[test]
fn input_checks() {
    let name = |r: Result<f64, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "ok",
    };
    assert_eq!(name(group_sum(&[1.0, -1.0], &[1.0])), "counts");
    assert_eq!(name(group_sum(&[1.0, 1.0], &[1.0])), "values");
    assert_eq!(name(group_sum(&[1.0], &[f64::NAN])), "values");
    assert!(matches!(
        group_sum(&[1.0_f32, 1.0], &[3e38, 3e38]),
        Err(Error::NoValue { .. })
    ));
}
