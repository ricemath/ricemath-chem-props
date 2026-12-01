//! Density replay tests (routes O and S) and route P properties with invented inputs.

mod common;

use common::{Case, conv};
use ricemath_chem_props::density::{costald_volume, rackett_volume, rackett_volume_ref};
use ricemath_chem_props::{Error, Float};

fn one<T: Float>(c: &Case, name: &str) -> T {
    conv::<T>(&c.get(name))[0]
}

fn rackett<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![rackett_volume(
        one(c, "tc"),
        one(c, "pc"),
        one(c, "zra"),
        t,
    )?])
}

fn reference<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![rackett_volume_ref(
        one(c, "tc"),
        one(c, "zra"),
        one(c, "t_ref"),
        one(c, "v_ref"),
        t,
    )?])
}

fn costald<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![costald_volume(
        one(c, "tc"),
        one(c, "v_star"),
        one(c, "omega"),
        t,
    )?])
}

#[test]
fn replay_rackett() {
    assert_eq!(
        common::replay::<f64, _>("rackett_volume", rackett).counts(),
        (25, 17)
    );
    assert_eq!(
        common::replay::<f32, _>("rackett_volume", rackett).counts(),
        (25, 17)
    );
}

#[test]
fn replay_rackett_ref() {
    assert_eq!(
        common::replay::<f64, _>("rackett_volume_ref", reference).counts(),
        (29, 22)
    );
    assert_eq!(
        common::replay::<f32, _>("rackett_volume_ref", reference).counts(),
        (29, 22)
    );
}

#[test]
fn replay_costald() {
    assert_eq!(
        common::replay::<f64, _>("costald_volume", costald).counts(),
        (26, 17)
    );
    assert_eq!(
        common::replay::<f32, _>("costald_volume", costald).counts(),
        (26, 17)
    );
}

/// Given a Rackett reference volume, both forms agree and rise with temperature for zra < 1.
fn reference_and_order<T: Float>() {
    let [tc, pc, zra, t_ref] = [640.0, 3.2e6, 0.27, 320.0].map(T::from_f64);
    let v_ref = rackett_volume(tc, pc, zra, t_ref).unwrap();
    let mut last = (0.0, 0.0);
    for t in [80.0, 160.0, 320.0, 480.0, 639.0, 640.0].map(T::from_f64) {
        let direct = rackett_volume(tc, pc, zra, t).unwrap().to_f64();
        let referenced = rackett_volume_ref(tc, zra, t_ref, v_ref, t)
            .unwrap()
            .to_f64();
        assert!((direct - referenced).abs() <= 16.0 * T::EPSILON.to_f64() * direct);
        assert!(direct > last.0 && referenced > last.1);
        last = (direct, referenced);
    }
    assert_eq!(rackett_volume_ref(tc, zra, t_ref, v_ref, t_ref), Ok(v_ref));
}

#[test]
fn rackett_reference_agrees_and_volumes_rise() {
    reference_and_order::<f64>();
    reference_and_order::<f32>();
}

/// Given reduced temperatures on either side of the documented range, only its endpoints pass.
fn costald_range<T: Float>() {
    let tc = T::from_f64(640.0);
    let v_star = T::from_f64(0.00021);
    let omega = T::from_f64(0.18);
    for tr in [0.25, 0.95] {
        assert!(costald_volume(tc, v_star, omega, T::from_f64(640.0 * tr)).is_ok());
    }
    for tr in [0.2, 0.97] {
        assert!(matches!(
            costald_volume(tc, v_star, omega, T::from_f64(640.0 * tr)),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
}

#[test]
fn costald_range_endpoints() {
    costald_range::<f64>();
    costald_range::<f32>();
}

/// Given exactly widened f32 inputs, every f32 output is the rounded f64 output.
#[test]
fn f32_is_the_rounded_f64() {
    let [tc, pc, zra, t_ref, v_ref, v_star, omega] =
        [640.0_f32, 3.2e6, 0.27, 320.0, 0.00008, 0.00021, 0.18];
    let [
        critical,
        pressure,
        factor,
        reference_temperature,
        reference_volume,
        characteristic,
        acentric,
    ] = [tc, pc, zra, t_ref, v_ref, v_star, omega].map(f64::from);
    for t in [160.0_f32, 320.0, 608.0] {
        let temperature = f64::from(t);
        let pairs = [
            (
                rackett_volume(tc, pc, zra, t),
                rackett_volume(critical, pressure, factor, temperature),
            ),
            (
                rackett_volume_ref(tc, zra, t_ref, v_ref, t),
                rackett_volume_ref(
                    critical,
                    factor,
                    reference_temperature,
                    reference_volume,
                    temperature,
                ),
            ),
            (
                costald_volume(tc, v_star, omega, t),
                costald_volume(critical, characteristic, acentric, temperature),
            ),
        ];
        for (a, b) in pairs {
            assert_eq!(
                a.unwrap().to_bits(),
                <f32 as Float>::from_f64(b.unwrap()).to_bits()
            );
        }
    }
}

/// Given several invalid arguments, the first argument in signature order is reported.
#[test]
fn input_check_order_and_reference_endpoint() {
    let name = |r: Result<f64, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "unexpected result",
    };
    assert_eq!(name(rackett_volume(0.0, 0.0, 0.0, 0.0)), "tc");
    assert_eq!(name(rackett_volume(640.0, 0.0, 0.0, 0.0)), "pc");
    assert_eq!(name(rackett_volume(640.0, 3.2e6, 0.0, 0.0)), "zra");
    assert_eq!(name(rackett_volume(640.0, 3.2e6, 0.27, 641.0)), "t");
    assert_eq!(name(rackett_volume_ref(0.0, 0.0, 0.0, 0.0, 0.0)), "tc");
    assert_eq!(name(rackett_volume_ref(640.0, 0.0, 0.0, 0.0, 0.0)), "zra");
    assert_eq!(
        name(rackett_volume_ref(640.0, 0.27, 641.0, 0.0, 0.0)),
        "t_ref"
    );
    assert_eq!(
        name(rackett_volume_ref(640.0, 0.27, 320.0, 0.0, 0.0)),
        "v_ref"
    );
    assert_eq!(
        name(rackett_volume_ref(640.0, 0.27, 320.0, 0.00008, 641.0)),
        "t"
    );
    assert!(rackett_volume_ref(640.0, 0.27, 640.0, 0.00008, 640.0).is_ok());
    assert_eq!(name(costald_volume(0.0, 0.0, f64::NAN, 0.0)), "tc");
    assert_eq!(name(costald_volume(640.0, 0.0, f64::NAN, 0.0)), "v_star");
    assert_eq!(name(costald_volume(640.0, 0.00021, f64::NAN, 0.0)), "omega");
    assert_eq!(name(costald_volume(640.0, 0.00021, 0.18, 0.0)), "t");
}
