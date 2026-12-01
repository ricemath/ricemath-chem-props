//! Tests of the module `vapor_cs`: the replay of every fixture row with route O, and the route P
//! properties of `spec/vapor_cs.yaml`.

mod common;

use common::{Case, conv};
use ricemath_chem_props::vapor_cs::{
    acentric_factor, ambrose_walton_pressure, lee_kesler_acentric, lee_kesler_pressure,
};
use ricemath_chem_props::{Error, Float};

/// The scalar case field `name` in the type `T`.
fn one<T: Float>(c: &Case, name: &str) -> T {
    conv::<T>(&c.get(name))[0]
}

fn lee_kesler<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![lee_kesler_pressure(
        one(c, "tc"),
        one(c, "pc"),
        one(c, "omega"),
        t,
    )?])
}

fn ambrose_walton<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![ambrose_walton_pressure(
        one(c, "tc"),
        one(c, "pc"),
        one(c, "omega"),
        t,
    )?])
}

fn acentric<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![acentric_factor(one(c, "pc"), x[0])?])
}

fn estimate<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![lee_kesler_acentric(
        one(c, "tc"),
        one(c, "pc"),
        x[0],
    )?])
}

#[test]
fn replay_pressures() {
    let p = (
        common::replay::<f64, _>("lee_kesler_pressure", lee_kesler).counts(),
        common::replay::<f32, _>("lee_kesler_pressure", lee_kesler).counts(),
    );
    assert_eq!(p, ((33, 15), (33, 17)));
    let p = (
        common::replay::<f64, _>("ambrose_walton_pressure", ambrose_walton).counts(),
        common::replay::<f32, _>("ambrose_walton_pressure", ambrose_walton).counts(),
    );
    assert_eq!(p, ((33, 15), (33, 17)));
}

#[test]
fn replay_acentric() {
    let w = (
        common::replay::<f64, _>("acentric_factor", acentric).counts(),
        common::replay::<f32, _>("acentric_factor", acentric).counts(),
    );
    assert_eq!(w, ((14, 8), (14, 8)));
    let w = (
        common::replay::<f64, _>("lee_kesler_acentric", estimate).counts(),
        common::replay::<f32, _>("lee_kesler_acentric", estimate).counts(),
    );
    assert_eq!(w, ((22, 14), (22, 14)));
}

// The values below are invented test inputs, not property data.
const TC: f64 = 560.0;
const PC: f64 = 4.5e6;

/// Route P: Ambrose-Walton gives exactly `pc` at `tc`.
#[test]
fn ambrose_walton_critical_point() {
    for omega in [-0.2, 0.0, 0.35, 1.5] {
        assert_eq!(ambrose_walton_pressure(TC, PC, omega, TC), Ok(PC));
        assert_eq!(
            ambrose_walton_pressure(560.0_f32, 4.5e6, 0.35, 560.0),
            Ok(4.5e6)
        );
    }
}

/// Route P: both pressures rise with `t`.
#[test]
fn pressures_rise_with_t() {
    for omega in [-0.2, 0.0, 0.35, 1.0] {
        let mut last = (0.0, 0.0);
        for t in [200.0, 300.0, 400.0, 500.0, 559.0, 560.0] {
            let lk = lee_kesler_pressure(TC, PC, omega, t).unwrap();
            let aw = ambrose_walton_pressure(TC, PC, omega, t).unwrap();
            assert!(lk > last.0 && aw > last.1, "{omega} {t}: {lk} {aw}");
            last = (lk, aw);
        }
    }
}

/// Route P: the estimated acentric factor gives 1 atm at the boiling temperature.
#[test]
fn estimate_round_trip() {
    for tb in [300.0, 370.0, 450.0] {
        let omega = lee_kesler_acentric(TC, PC, tb).unwrap();
        let p = lee_kesler_pressure(TC, PC, omega, tb).unwrap();
        assert!((p - 101_325.0).abs() <= 1e-12 * 101_325.0, "{tb}: {p}");
    }
}

/// Route P: a reduced pressure of 0.1 at `0.7 tc` is an acentric factor of 0.
#[test]
fn acentric_factor_zero() {
    let w = acentric_factor(PC, PC / 10.0).unwrap();
    assert!(w.abs() <= 4.0 * f64::EPSILON, "{w}");
    let w = acentric_factor(4.5e6_f32, 4.5e6_f32 / 10.0).unwrap();
    assert!(w.abs() <= 4.0 * f32::EPSILON, "{w}");
}

/// Route P: the f32 result is the f64 result rounded (design point G2).
#[test]
fn f32_is_the_rounded_f64() {
    let same = |a: Result<f32, Error>, b: Result<f64, Error>| {
        let b = <f32 as Float>::from_f64(b.unwrap());
        assert_eq!(a.unwrap().to_bits(), b.to_bits());
    };
    let (tc, pc, w) = (560.0_f32, 4.5e6_f32, 0.35_f32);
    let (tc64, pc64, w64) = (f64::from(tc), f64::from(pc), f64::from(w));
    for t in [250.0_f32, 370.25, 555.5] {
        let t64 = f64::from(t);
        same(
            lee_kesler_pressure(tc, pc, w, t),
            lee_kesler_pressure(tc64, pc64, w64, t64),
        );
        same(
            ambrose_walton_pressure(tc, pc, w, t),
            ambrose_walton_pressure(tc64, pc64, w64, t64),
        );
        same(
            lee_kesler_acentric(tc, pc, t),
            lee_kesler_acentric(tc64, pc64, t64),
        );
        // `t` serves as an invented vapor pressure here.
        same(acentric_factor(pc, t), acentric_factor(pc64, t64));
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
    let nan = f64::NAN;
    for f in [
        lee_kesler_pressure::<f64>,
        ambrose_walton_pressure::<f64>,
    ] {
        assert_eq!(name(f(0.0, nan, nan, nan)), "tc");
        assert_eq!(name(f(TC, -1.0, nan, nan)), "pc");
        // `t` is checked for sign before `omega` is not: the order of the signature.
        assert_eq!(name(f(TC, PC, nan, 0.0)), "omega");
        assert_eq!(name(f(TC, PC, 0.3, 0.0)), "t");
        assert_eq!(name(f(TC, PC, 0.3, 560.5)), "t");
    }
    assert_eq!(name(acentric_factor(0.0, nan)), "pc");
    assert_eq!(name(acentric_factor(PC, 0.0)), "psat");
    assert_eq!(name(lee_kesler_acentric(nan, nan, nan)), "tc");
    assert_eq!(name(lee_kesler_acentric(TC, 0.0, nan)), "pc");
    assert_eq!(name(lee_kesler_acentric(TC, PC, -1.0)), "tb");
    assert_eq!(name(lee_kesler_acentric(TC, PC, TC)), "tb");
}
