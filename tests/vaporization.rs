//! Tests of the module `vaporization`: the replay of every fixture row with route O, and the
//! route P properties of `spec/vaporization.yaml`.

mod common;

use common::{Case, conv};
use ricemath_chem_props::vaporization::{
    chen_enthalpy, pitzer_enthalpy, riedel_enthalpy, watson_enthalpy,
};
use ricemath_chem_props::{Error, Float};

/// The scalar case field `name` in the type `T`.
fn one<T: Float>(c: &Case, name: &str) -> T {
    conv::<T>(&c.get(name))[0]
}

fn watson<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![watson_enthalpy(
        one(c, "tc"),
        one(c, "t_ref"),
        one(c, "h_ref"),
        one(c, "n"),
        t,
    )?])
}

fn pitzer<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![pitzer_enthalpy(one(c, "tc"), one(c, "omega"), t)?])
}

fn riedel<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![riedel_enthalpy(one(c, "tc"), one(c, "pc"), x[0])?])
}

fn chen<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![chen_enthalpy(one(c, "tc"), one(c, "pc"), x[0])?])
}

#[test]
fn replay_watson() {
    let w = (
        common::replay::<f64, _>("watson_enthalpy", watson).counts(),
        common::replay::<f32, _>("watson_enthalpy", watson).counts(),
    );
    assert_eq!(w, ((30, 22), (30, 22)));
}

#[test]
fn replay_pitzer() {
    let w = (
        common::replay::<f64, _>("pitzer_enthalpy", pitzer).counts(),
        common::replay::<f32, _>("pitzer_enthalpy", pitzer).counts(),
    );
    assert_eq!(w, ((20, 12), (20, 12)));
}

#[test]
fn replay_riedel() {
    let w = (
        common::replay::<f64, _>("riedel_enthalpy", riedel).counts(),
        common::replay::<f32, _>("riedel_enthalpy", riedel).counts(),
    );
    assert_eq!(w, ((22, 16), (22, 16)));
}

#[test]
fn replay_chen() {
    let w = (
        common::replay::<f64, _>("chen_enthalpy", chen).counts(),
        common::replay::<f32, _>("chen_enthalpy", chen).counts(),
    );
    assert_eq!(w, ((22, 13), (22, 13)));
}

/// Route P: Watson gives `h_ref` at `t_ref` and 0 at `tc`.
#[test]
fn watson_end_points() {
    assert_eq!(
        watson_enthalpy(560.0_f64, 300.0, 3.0e4, 0.38, 300.0).unwrap(),
        3.0e4
    );
    assert_eq!(
        watson_enthalpy(560.0_f64, 300.0, 3.0e4, 0.38, 560.0).unwrap(),
        0.0
    );
}

/// Route P: Pitzer gives 0 at `tc` and falls as `t` rises.
#[test]
fn pitzer_end_point_and_order() {
    assert_eq!(pitzer_enthalpy(560.0_f64, 0.3, 560.0).unwrap(), 0.0);
    let mut last = f64::INFINITY;
    for t in [200.0, 300.0, 400.0, 500.0, 559.0] {
        let h = pitzer_enthalpy(560.0_f64, 0.3, t).unwrap();
        assert!(h < last, "{t}: {h}");
        last = h;
    }
}

/// Route P: Riedel and Chen estimate the same quantity.
#[test]
fn riedel_chen_agree() {
    let (tc, pc) = (500.0_f64, 4.5e6);
    let r = riedel_enthalpy(tc, pc, 0.6 * tc).unwrap();
    let c = chen_enthalpy(tc, pc, 0.6 * tc).unwrap();
    assert!((r - c).abs() <= 0.05 * r.min(c), "{r} {c}");
}

/// Route P: the f32 result is the rounded f64 result.
#[test]
fn f32_is_rounded_f64() {
    let a = pitzer_enthalpy(560.0_f32, 0.3, 300.0).unwrap();
    let b = pitzer_enthalpy(560.0_f64, 0.3, 300.0).unwrap();
    assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
    let a = watson_enthalpy(560.0_f32, 300.0, 3.0e4, 0.38, 400.0).unwrap();
    let b = watson_enthalpy(560.0_f64, 300.0, 3.0e4, 0.38, 400.0).unwrap();
    assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
}
