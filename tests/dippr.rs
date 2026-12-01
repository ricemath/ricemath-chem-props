//! Replay routes O and S and route P properties for the DIPPR forms.
mod common;

use common::{Case, conv};
use ricemath_chem_props::dippr::{
    dippr_100, dippr_101, dippr_102, dippr_104, dippr_105, dippr_106, dippr_107,
};
use ricemath_chem_props::{Error, Float};

fn form_100<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    let coef = [k[0], k[1], k[2], k[3], k[4]];
    Ok(vec![dippr_100(&coef, t)?])
}

#[test]
fn replay_100() {
    assert_eq!(
        common::replay::<f64, _>("dippr_100", form_100).counts(),
        (16, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_100", form_100).counts(),
        (16, 6)
    );
}

fn form_101<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    let coef = [k[0], k[1], k[2], k[3], k[4]];
    Ok(vec![dippr_101(&coef, t)?])
}

#[test]
fn replay_101() {
    assert_eq!(
        common::replay::<f64, _>("dippr_101", form_101).counts(),
        (16, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_101", form_101).counts(),
        (16, 6)
    );
}

fn form_102<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    let coef = [k[0], k[1], k[2], k[3]];
    Ok(vec![dippr_102(&coef, t)?])
}

#[test]
fn replay_102() {
    assert_eq!(
        common::replay::<f64, _>("dippr_102", form_102).counts(),
        (15, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_102", form_102).counts(),
        (15, 6)
    );
}

fn form_104<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    let coef = [k[0], k[1], k[2], k[3], k[4]];
    Ok(vec![dippr_104(&coef, t)?])
}

#[test]
fn replay_104() {
    assert_eq!(
        common::replay::<f64, _>("dippr_104", form_104).counts(),
        (11, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_104", form_104).counts(),
        (11, 6)
    );
}

fn form_105<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    let coef = [k[0], k[1], k[2], k[3]];
    Ok(vec![dippr_105(&coef, t)?])
}

#[test]
fn replay_105() {
    assert_eq!(
        common::replay::<f64, _>("dippr_105", form_105).counts(),
        (18, 10)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_105", form_105).counts(),
        (18, 10)
    );
}

fn form_106<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    let coef = [k[0], k[1], k[2], k[3], k[4]];
    Ok(vec![dippr_106(&coef, conv::<T>(&c.get("tc"))[0], t)?])
}

#[test]
fn replay_106() {
    assert_eq!(
        common::replay::<f64, _>("dippr_106", form_106).counts(),
        (19, 11)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_106", form_106).counts(),
        (19, 11)
    );
}

fn form_107<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("c"));
    let coef = [k[0], k[1], k[2], k[3], k[4]];
    Ok(vec![dippr_107(&coef, t)?])
}

#[test]
fn replay_107() {
    assert_eq!(
        common::replay::<f64, _>("dippr_107", form_107).counts(),
        (17, 8)
    );
    assert_eq!(
        common::replay::<f32, _>("dippr_107", form_107).counts(),
        (17, 8)
    );
}

/// Invented coefficients test constant forms and both temperature endpoints.
fn properties<T: Float>() {
    let f = T::from_f64;
    for t in [1.0, 300.0, 640.0] {
        assert_eq!(
            dippr_100(&[f(-3.0), f(0.0), f(0.0), f(0.0), f(0.0)], f(t)),
            Ok(f(-3.0))
        );
        assert_eq!(
            dippr_107(&[f(7.0), f(0.0), f(20.0), f(0.0), f(40.0)], f(t)),
            Ok(f(7.0))
        );
    }
    assert_eq!(
        dippr_106(
            &[f(12.0), f(0.5), f(0.2), f(0.1), f(0.3)],
            f(640.0),
            f(640.0)
        ),
        Ok(f(0.0))
    );
    let expected = 9.0 / 1.5;
    let y = dippr_105(&[f(9.0), f(1.5), f(640.0), f(0.4)], f(640.0))
        .unwrap()
        .to_f64();
    assert!((y - expected).abs() <= 2.0 * T::EPSILON.to_f64() * expected);
}

#[test]
fn route_p_properties() {
    properties::<f64>();
    properties::<f32>();
}

/// Every form computes from exact f32 inputs in f64, then rounds once.
#[test]
fn f32_is_the_rounded_f64() {
    let c = [1.2_f32, 0.4, 0.8, 0.2, 0.3];
    let d = c.map(f64::from);
    let c4 = [1.2_f32, 0.4, 640.0, 0.2];
    let d4 = c4.map(f64::from);
    for t in [10.5_f32, 300.25, 639.5] {
        let td = f64::from(t);
        let pairs = [
            (dippr_100(&c, t), dippr_100(&d, td)),
            (dippr_101(&c, t), dippr_101(&d, td)),
            (dippr_102(&c4, t), dippr_102(&d4, td)),
            (dippr_104(&c, t), dippr_104(&d, td)),
            (dippr_105(&c4, t), dippr_105(&d4, td)),
            (dippr_106(&c, 640.0, t), dippr_106(&d, 640.0, td)),
            (dippr_107(&c, t), dippr_107(&d, td)),
        ];
        for (a, b) in pairs {
            assert_eq!(
                a.unwrap().to_bits(),
                <f32 as Float>::from_f64(b.unwrap()).to_bits()
            );
        }
    }
}
