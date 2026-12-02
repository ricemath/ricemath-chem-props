//! NASA and Shomate fixture replays (routes O and S) and thermodynamic properties (route P).
mod common;
use common::{Case, conv};
use ricemath_chem_props::nasa::{
    nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r, nasa9_h_rt, nasa9_s_r, shomate_cp,
    shomate_enthalpy, shomate_entropy,
};
use ricemath_chem_props::{Error, Float};

fn nasa7_cp_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa7_cp_r(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6]],
        t,
    )?])
}

fn nasa7_h_rt_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa7_h_rt(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6]],
        t,
    )?])
}

fn nasa7_s_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa7_s_r(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6]],
        t,
    )?])
}

fn nasa9_cp_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa9_cp_r(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8]],
        t,
    )?])
}

fn nasa9_h_rt_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa9_h_rt(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8]],
        t,
    )?])
}

fn nasa9_s_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa9_s_r(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8]],
        t,
    )?])
}

fn shomate_cp_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    Ok(vec![shomate_cp(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7]],
        t,
    )?])
}

fn shomate_enthalpy_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    Ok(vec![shomate_enthalpy(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7]],
        t,
    )?])
}

fn shomate_entropy_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    Ok(vec![shomate_entropy(
        &[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7]],
        t,
    )?])
}

macro_rules! replay {
    ($name:ident, $case:ident, $rows:literal) => {
        assert_eq!(
            common::replay::<f64, _>(stringify!($name), $case).counts(),
            ($rows, 6)
        );
        assert_eq!(
            common::replay::<f32, _>(stringify!($name), $case).counts(),
            ($rows, 6)
        );
    };
}

#[test]
fn replay_all_polynomials() {
    replay!(nasa7_cp_r, nasa7_cp_r_case, 18);
    replay!(nasa7_h_rt, nasa7_h_rt_case, 18);
    replay!(nasa7_s_r, nasa7_s_r_case, 18);
    replay!(nasa9_cp_r, nasa9_cp_r_case, 13);
    replay!(nasa9_h_rt, nasa9_h_rt_case, 13);
    replay!(nasa9_s_r, nasa9_s_r_case, 13);
    replay!(shomate_cp, shomate_cp_case, 13);
    replay!(shomate_enthalpy, shomate_enthalpy_case, 13);
    replay!(shomate_entropy, shomate_entropy_case, 13);
}

fn derivative(f: impl Fn(f64) -> f64, t: f64) -> f64 {
    (f(t + 1e-3) - f(t - 1e-3)) / 2e-3
}

/// Given invented coefficients, derivatives of h and s reproduce cp at several temperatures.
#[test]
fn thermodynamic_derivatives() {
    let a7 = [2.5, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0];
    let a9 = [125.0, -0.3, 2.5, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0];
    let c = [21.0, 3.0, -0.5, 0.2, 0.1, -7.0, 4.0, 2.0];
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 1e-7 * b.abs(), "{a} {b}");
    for t in [250.0, 700.0, 1800.0] {
        close(
            derivative(|x| x * nasa7_h_rt(&a7, x).unwrap(), t),
            nasa7_cp_r(&a7, t).unwrap(),
        );
        close(
            derivative(|x| x * nasa9_h_rt(&a9, x).unwrap(), t),
            nasa9_cp_r(&a9, t).unwrap(),
        );
        close(
            derivative(|x| nasa7_s_r(&a7, x).unwrap(), t),
            nasa7_cp_r(&a7, t).unwrap() / t,
        );
        close(
            derivative(|x| nasa9_s_r(&a9, x).unwrap(), t),
            nasa9_cp_r(&a9, t).unwrap() / t,
        );
        close(
            1000.0 * derivative(|x| shomate_enthalpy(&c, x).unwrap(), t),
            shomate_cp(&c, t).unwrap(),
        );
        close(
            derivative(|x| shomate_entropy(&c, x).unwrap(), t),
            shomate_cp(&c, t).unwrap() / t,
        );
    }
}

/// Given constant cp, t h/(R t) equals cp/R times t plus the enthalpy constant.
#[test]
fn constant_heat_capacity() {
    let a = [3.0_f64, 0.0, 0.0, 0.0, 0.0, -12.0, 7.0];
    for t in [1.0, 300.0, 2000.0] {
        assert!((t * nasa7_h_rt(&a, t).unwrap() - (3.0 * t - 12.0)).abs() < 1e-10);
    }
}

/// Given exactly promoted f32 inputs, every f32 result is the rounded f64 result.
#[test]
fn f32_is_the_rounded_f64() {
    let a7 = [2.5_f32, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0];
    let a9 = [
        125.0_f32, -0.3, 2.5, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0,
    ];
    let c = [21.0_f32, 3.0, -0.5, 0.2, 0.1, -7.0, 4.0, 2.0];
    macro_rules! rounded {
        ($f:ident, $a:ident, $t:ident) => {
            assert_eq!(
                $f(&$a, $t).unwrap().to_bits(),
                <f32 as Float>::from_f64($f(&$a.map(f64::from), f64::from($t)).unwrap()).to_bits()
            );
        };
    }
    for t in [250.25_f32, 700.5, 1800.75] {
        rounded!(nasa7_cp_r, a7, t);
        rounded!(nasa7_h_rt, a7, t);
        rounded!(nasa7_s_r, a7, t);
        rounded!(nasa9_cp_r, a9, t);
        rounded!(nasa9_h_rt, a9, t);
        rounded!(nasa9_s_r, a9, t);
        rounded!(shomate_cp, c, t);
        rounded!(shomate_enthalpy, c, t);
        rounded!(shomate_entropy, c, t);
    }
}

fn check_inputs<const N: usize>(f: impl Fn(&[f64; N], f64) -> Result<f64, Error>, field: &str) {
    let mut a = [0.0; N];
    for i in 0..N {
        a[i] = f64::NAN;
        assert!(matches!(f(&a, 0.0), Err(Error::InvalidInput { name, .. }) if name == field));
        a[i] = 0.0;
    }
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            f(&a, t),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
}

/// Given invalid coefficients and temperature, the array error precedes the temperature error.
#[test]
fn input_check_order() {
    check_inputs(nasa7_cp_r, "a");
    check_inputs(nasa7_h_rt, "a");
    check_inputs(nasa7_s_r, "a");
    check_inputs(nasa9_cp_r, "a");
    check_inputs(nasa9_h_rt, "a");
    check_inputs(nasa9_s_r, "a");
    check_inputs(shomate_cp, "c");
    check_inputs(shomate_enthalpy, "c");
    check_inputs(shomate_entropy, "c");
}
