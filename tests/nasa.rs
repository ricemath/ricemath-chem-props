//! NASA and Shomate fixture replays (routes O and S) and thermodynamic properties (route P).
mod common;
use common::{Case, conv};
use ricemath_chem_props::nasa::{
    nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r, nasa9_h_rt, nasa9_s_r,
    shomate_cp, shomate_enthalpy, shomate_entropy,
};
use ricemath_chem_props::{Error, Float};

fn nasa7_cp_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa7_cp_r(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6]], t)?])
}

fn nasa7_h_rt_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa7_h_rt(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6]], t)?])
}

fn nasa7_s_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa7_s_r(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6]], t)?])
}

fn nasa9_cp_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa9_cp_r(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8]], t)?])
}

fn nasa9_h_rt_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa9_h_rt(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8]], t)?])
}

fn nasa9_s_r_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("a"));
    Ok(vec![nasa9_s_r(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8]], t)?])
}

fn shomate_cp_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    Ok(vec![shomate_cp(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7]], t)?])
}

fn shomate_enthalpy_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    Ok(vec![shomate_enthalpy(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7]], t)?])
}

fn shomate_entropy_case<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    Ok(vec![shomate_entropy(&[k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7]], t)?])
}

#[test]
fn replay_all_polynomials() {
    assert_eq!(common::replay::<f64, _>("nasa7_cp_r", nasa7_cp_r_case).counts(), (18, 6));
    assert_eq!(common::replay::<f32, _>("nasa7_cp_r", nasa7_cp_r_case).counts(), (18, 6));
    assert_eq!(common::replay::<f64, _>("nasa7_h_rt", nasa7_h_rt_case).counts(), (18, 6));
    assert_eq!(common::replay::<f32, _>("nasa7_h_rt", nasa7_h_rt_case).counts(), (18, 6));
    assert_eq!(common::replay::<f64, _>("nasa7_s_r", nasa7_s_r_case).counts(), (18, 6));
    assert_eq!(common::replay::<f32, _>("nasa7_s_r", nasa7_s_r_case).counts(), (18, 6));
    assert_eq!(common::replay::<f64, _>("nasa9_cp_r", nasa9_cp_r_case).counts(), (13, 6));
    assert_eq!(common::replay::<f32, _>("nasa9_cp_r", nasa9_cp_r_case).counts(), (13, 6));
    assert_eq!(common::replay::<f64, _>("nasa9_h_rt", nasa9_h_rt_case).counts(), (13, 6));
    assert_eq!(common::replay::<f32, _>("nasa9_h_rt", nasa9_h_rt_case).counts(), (13, 6));
    assert_eq!(common::replay::<f64, _>("nasa9_s_r", nasa9_s_r_case).counts(), (13, 6));
    assert_eq!(common::replay::<f32, _>("nasa9_s_r", nasa9_s_r_case).counts(), (13, 6));
    assert_eq!(common::replay::<f64, _>("shomate_cp", shomate_cp_case).counts(), (13, 6));
    assert_eq!(common::replay::<f32, _>("shomate_cp", shomate_cp_case).counts(), (13, 6));
    assert_eq!(common::replay::<f64, _>("shomate_enthalpy", shomate_enthalpy_case).counts(), (13, 6));
    assert_eq!(common::replay::<f32, _>("shomate_enthalpy", shomate_enthalpy_case).counts(), (13, 6));
    assert_eq!(common::replay::<f64, _>("shomate_entropy", shomate_entropy_case).counts(), (13, 6));
    assert_eq!(common::replay::<f32, _>("shomate_entropy", shomate_entropy_case).counts(), (13, 6));
}

/// Given invented coefficients, derivatives of h and s reproduce cp at several temperatures.
#[test]
fn thermodynamic_derivatives() {
    let a7 = [2.5, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0];
    let a9 = [125.0, -0.3, 2.5, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0];
    let c = [21.0, 3.0, -0.5, 0.2, 0.1, -7.0, 4.0, 2.0];
    let step = 1e-3;
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 1e-7 * b.abs(), "{a} {b}");
    for t in [250.0, 700.0, 1800.0] {
        let lo = t - step;
        let hi = t + step;
        close((hi * nasa7_h_rt(&a7, hi).unwrap() - lo * nasa7_h_rt(&a7, lo).unwrap()) / (2.0 * step), nasa7_cp_r(&a7, t).unwrap());
        close((hi * nasa9_h_rt(&a9, hi).unwrap() - lo * nasa9_h_rt(&a9, lo).unwrap()) / (2.0 * step), nasa9_cp_r(&a9, t).unwrap());
        close((nasa7_s_r(&a7, hi).unwrap() - nasa7_s_r(&a7, lo).unwrap()) / (2.0 * step), nasa7_cp_r(&a7, t).unwrap() / t);
        close((nasa9_s_r(&a9, hi).unwrap() - nasa9_s_r(&a9, lo).unwrap()) / (2.0 * step), nasa9_cp_r(&a9, t).unwrap() / t);
        close(1000.0 * (shomate_enthalpy(&c, hi).unwrap() - shomate_enthalpy(&c, lo).unwrap()) / (2.0 * step), shomate_cp(&c, t).unwrap());
        close((shomate_entropy(&c, hi).unwrap() - shomate_entropy(&c, lo).unwrap()) / (2.0 * step), shomate_cp(&c, t).unwrap() / t);
    }
}

/// Given constant cp, t h/(R t) equals cp/R times t plus the enthalpy constant.
#[test]
fn constant_heat_capacity() {
    let a = [3.0, 0.0, 0.0, 0.0, 0.0, -12.0, 7.0];
    for t in [1.0, 300.0, 2000.0] {
        assert!((t * nasa7_h_rt(&a, t).unwrap() - (3.0 * t - 12.0)).abs() < 1e-10);
    }
}

/// Given exactly promoted f32 inputs, every f32 result is the rounded f64 result.
#[test]
fn f32_is_the_rounded_f64() {
    let a7 = [2.5_f32, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0];
    let a9 = [125.0_f32, -0.3, 2.5, 0.002, -3e-7, 4e-11, -2e-15, 17.0, -3.0];
    let c = [21.0_f32, 3.0, -0.5, 0.2, 0.1, -7.0, 4.0, 2.0];
    for t in [250.25_f32, 700.5, 1800.75] {
        assert_eq!(nasa7_cp_r(&a7, t).unwrap().to_bits(), <f32 as Float>::from_f64(nasa7_cp_r(&a7.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(nasa7_h_rt(&a7, t).unwrap().to_bits(), <f32 as Float>::from_f64(nasa7_h_rt(&a7.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(nasa7_s_r(&a7, t).unwrap().to_bits(), <f32 as Float>::from_f64(nasa7_s_r(&a7.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(nasa9_cp_r(&a9, t).unwrap().to_bits(), <f32 as Float>::from_f64(nasa9_cp_r(&a9.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(nasa9_h_rt(&a9, t).unwrap().to_bits(), <f32 as Float>::from_f64(nasa9_h_rt(&a9.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(nasa9_s_r(&a9, t).unwrap().to_bits(), <f32 as Float>::from_f64(nasa9_s_r(&a9.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(shomate_cp(&c, t).unwrap().to_bits(), <f32 as Float>::from_f64(shomate_cp(&c.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(shomate_enthalpy(&c, t).unwrap().to_bits(), <f32 as Float>::from_f64(shomate_enthalpy(&c.map(f64::from), f64::from(t)).unwrap()).to_bits());
        assert_eq!(shomate_entropy(&c, t).unwrap().to_bits(), <f32 as Float>::from_f64(shomate_entropy(&c.map(f64::from), f64::from(t)).unwrap()).to_bits());
    }
}
