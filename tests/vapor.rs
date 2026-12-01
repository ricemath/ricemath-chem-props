//! Tests of the seed module `vapor`: the replay of every fixture row with route O, and the
//! route P properties of `spec/vapor.yaml`.

mod common;

use common::{Case, conv};
use ricemath_chem_props::vapor::{
    antoine_pressure, antoine_temperature, wagner_pressure, wagner36_pressure,
};
use ricemath_chem_props::{Error, Float};

/// The scalar case field `name` in the type `T`.
fn one<T: Float>(c: &Case, name: &str) -> T {
    conv::<T>(&c.get(name))[0]
}

fn pressure<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![antoine_pressure(
        one(c, "a"),
        one(c, "b"),
        one(c, "c"),
        t,
    )?])
}

fn temperature<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![antoine_temperature(
        one(c, "a"),
        one(c, "b"),
        one(c, "c"),
        x[0],
    )?])
}

fn wagner<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("coef"));
    let coef = [k[0], k[1], k[2], k[3]];
    Ok(vec![wagner_pressure(&coef, one(c, "tc"), one(c, "pc"), t)?])
}

fn wagner36<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("coef"));
    let coef = [k[0], k[1], k[2], k[3]];
    Ok(vec![wagner36_pressure(
        &coef,
        one(c, "tc"),
        one(c, "pc"),
        t,
    )?])
}

#[test]
fn replay_antoine() {
    let p = (
        common::replay::<f64, _>("antoine_pressure", pressure).counts(),
        common::replay::<f32, _>("antoine_pressure", pressure).counts(),
    );
    assert_eq!(p, ((29, 12), (29, 14)));
    let t = (
        common::replay::<f64, _>("antoine_temperature", temperature).counts(),
        common::replay::<f32, _>("antoine_temperature", temperature).counts(),
    );
    assert_eq!(t, ((28, 14), (28, 14)));
}

#[test]
fn replay_wagner() {
    let w = (
        common::replay::<f64, _>("wagner_pressure", wagner).counts(),
        common::replay::<f32, _>("wagner_pressure", wagner).counts(),
    );
    assert_eq!(w, ((34, 16), (34, 17)));
    let w = (
        common::replay::<f64, _>("wagner36_pressure", wagner36).counts(),
        common::replay::<f32, _>("wagner36_pressure", wagner36).counts(),
    );
    assert_eq!(w, ((34, 16), (34, 17)));
}

/// Route P: the Antoine temperature of the Antoine pressure gives back `t`, and the pressure
/// rises with `t` when `b > 0`.
#[test]
fn antoine_round_trip_and_order() {
    let mut last = 0.0;
    for t in [250.0, 300.0, 350.0, 400.0, 600.0] {
        let p = antoine_pressure(4.5_f64, 1500.0, -60.0, t).unwrap();
        let back = antoine_temperature(4.5_f64, 1500.0, -60.0, p).unwrap();
        assert!((back - t).abs() <= 1e-12 * t, "{t}: {back}");
        assert!(p > last);
        last = p;
    }
}

/// Route P: Wagner gives `pc` at `tc` in both forms, rises with `t`, and the two forms agree
/// to first order near `tc`.
#[test]
fn wagner_critical_point_and_order() {
    let coef = [-7.8_f64, 1.6, -2.1, -2.9];
    assert_eq!(wagner_pressure(&coef, 560.0, 4.5e6, 560.0), Ok(4.5e6));
    assert_eq!(wagner36_pressure(&coef, 560.0, 4.5e6, 560.0), Ok(4.5e6));
    let mut last = 0.0;
    for t in [100.0, 200.0, 300.0, 400.0, 500.0, 559.0] {
        let p = wagner_pressure(&coef, 560.0, 4.5e6, t).unwrap();
        assert!(p > last, "{t}");
        last = p;
    }
    let a = wagner_pressure(&coef, 560.0, 4.5e6, 559.999).unwrap();
    let b = wagner36_pressure(&coef, 560.0, 4.5e6, 559.999).unwrap();
    assert!((a - b).abs() <= 1e-9 * a, "{a} {b}");
}

/// Route P: the f32 result is the f64 result rounded (design point G2).
#[test]
fn f32_is_the_rounded_f64() {
    let coef32 = [-7.8_f32, 1.6, -2.1, -2.9];
    let coef64 = coef32.map(f64::from);
    for t in [150.0_f32, 300.0, 555.5] {
        let a = wagner_pressure(&coef32, 560.0, 4.5e6, t).unwrap();
        let b = wagner_pressure(&coef64, 560.0, 4.5e6, f64::from(t)).unwrap();
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
        let a = antoine_pressure(4.5_f32, 1500.0, -60.0, t).unwrap();
        let b = antoine_pressure(4.5_f64, 1500.0, -60.0, f64::from(t)).unwrap();
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
    }
}

/// The input checks, in the order of the signature.
#[test]
fn input_checks() {
    let name = |r: Result<f64, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "no value",
        _ => "ok",
    };
    assert_eq!(name(antoine_pressure(4.5, 1500.0, -60.0, 300.0)), "ok");
    assert_eq!(name(antoine_pressure(f64::NAN, f64::NAN, 0.0, 0.0)), "a");
    assert_eq!(name(antoine_pressure(4.5, f64::NAN, f64::NAN, 0.0)), "b");
    assert_eq!(
        name(antoine_pressure(4.5, 1.0, f64::INFINITY, f64::NAN)),
        "c"
    );
    assert_eq!(name(antoine_pressure(4.5, 1.0, 0.0, f64::NAN)), "t");
    assert_eq!(name(antoine_pressure(4.5, 1.0, -60.0, 60.0)), "t");
    assert_eq!(name(antoine_temperature(4.5, 1.0, 0.0, -1.0)), "p");
    assert_eq!(name(antoine_temperature(4.5, 1500.0, 0.0, 1e6)), "no value");
    let coef = [-7.8, 1.6, -2.1, -2.9];
    let bad = [f64::NAN, 1.6, -2.1, -2.9];
    assert_eq!(name(wagner_pressure(&bad, 0.0, 0.0, 0.0)), "coef");
    assert_eq!(name(wagner_pressure(&coef, 0.0, 0.0, 0.0)), "tc");
    assert_eq!(name(wagner_pressure(&coef, 560.0, -1.0, 0.0)), "pc");
    assert_eq!(name(wagner_pressure(&coef, 560.0, 4.5e6, 0.0)), "t");
    assert_eq!(name(wagner36_pressure(&coef, 560.0, 4.5e6, 560.5)), "t");
}
