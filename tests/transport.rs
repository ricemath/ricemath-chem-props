//! Transport estimates: fixture replay (routes O and S) and route P properties.

mod common;

use common::{Case, conv};
use ricemath_chem_props::transport::{
    chapman_enskog_viscosity, eucken_conductivity, eucken_modified_conductivity,
    letsou_stiel_viscosity, sato_riedel_conductivity,
};
use ricemath_chem_props::{Error, Float};

fn one<T: Float>(c: &Case, name: &str) -> T {
    conv::<T>(&c.get(name))[0]
}

fn letsou<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![letsou_stiel_viscosity(
        one(c, "tc"),
        one(c, "pc"),
        one(c, "omega"),
        one(c, "mw"),
        t,
    )?])
}

fn chapman<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![chapman_enskog_viscosity(
        one(c, "mw"),
        one(c, "sigma"),
        one(c, "eps_k"),
        t,
    )?])
}

fn sato<T: Float>(c: &Case, t: T, _x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![sato_riedel_conductivity(
        one(c, "tc"),
        one(c, "tb"),
        one(c, "mw"),
        t,
    )?])
}

fn eucken<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![eucken_conductivity(one(c, "mw"), x[0], x[1])?])
}

fn modified<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![eucken_modified_conductivity(
        one(c, "mw"),
        x[0],
        x[1],
    )?])
}

#[test]
fn replay_letsou_stiel() {
    assert_eq!(
        common::replay::<f64, _>("letsou_stiel_viscosity", letsou).counts(),
        (27, 18)
    );
    assert_eq!(
        common::replay::<f32, _>("letsou_stiel_viscosity", letsou).counts(),
        (27, 18)
    );
}

#[test]
fn replay_chapman_enskog() {
    assert_eq!(
        common::replay::<f64, _>("chapman_enskog_viscosity", chapman).counts(),
        (25, 16)
    );
    assert_eq!(
        common::replay::<f32, _>("chapman_enskog_viscosity", chapman).counts(),
        (25, 16)
    );
}

#[test]
fn replay_sato_riedel() {
    assert_eq!(
        common::replay::<f64, _>("sato_riedel_conductivity", sato).counts(),
        (23, 18)
    );
    assert_eq!(
        common::replay::<f32, _>("sato_riedel_conductivity", sato).counts(),
        (23, 18)
    );
}

#[test]
fn replay_eucken() {
    assert_eq!(
        common::replay::<f64, _>("eucken_conductivity", eucken).counts(),
        (17, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("eucken_conductivity", eucken).counts(),
        (17, 12)
    );
    assert_eq!(
        common::replay::<f64, _>("eucken_modified_conductivity", modified).counts(),
        (17, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("eucken_modified_conductivity", modified).counts(),
        (17, 12)
    );
}

/// Given invented inputs, quadrupling molar mass doubles Chapman-Enskog viscosity.
#[test]
fn chapman_mass_scaling() {
    for t in [20.0_f32, 310.0, 9000.0] {
        let a = chapman_enskog_viscosity(31.0_f64, 4.2, 83.0, f64::from(t)).unwrap();
        let b = chapman_enskog_viscosity(124.0_f64, 4.2, 83.0, f64::from(t)).unwrap();
        assert!((b - 2.0 * a).abs() <= 2.0 * f64::EPSILON * b);
        let a = chapman_enskog_viscosity(31.0_f32, 4.2, 83.0, t).unwrap();
        let b = chapman_enskog_viscosity(124.0_f32, 4.2, 83.0, t).unwrap();
        assert!((b - 2.0 * a).abs() <= 2.0 * f32::EPSILON * b);
    }
}

/// Given invented inputs, doubling viscosity doubles either Eucken result exactly.
#[test]
fn eucken_viscosity_scaling() {
    for eta in [1e-6_f32, 3e-5, 2e-4] {
        for f in [eucken_conductivity::<f64>, eucken_modified_conductivity] {
            let a = f(31.0, 24.0, f64::from(eta)).unwrap();
            let b = f(31.0, 24.0, 2.0 * f64::from(eta)).unwrap();
            assert_eq!(b.to_bits(), (2.0 * a).to_bits());
        }
        for f in [eucken_conductivity::<f32>, eucken_modified_conductivity] {
            let a = f(31.0, 24.0, eta).unwrap();
            let b = f(31.0, 24.0, 2.0 * eta).unwrap();
            assert_eq!(b.to_bits(), (2.0 * a).to_bits());
        }
    }
}

/// At the boiling point, Sato-Riedel reduces to 1.11 / sqrt(mw).
#[test]
fn sato_boiling_point() {
    for tb in [1.0_f32, 390.0, 599.999] {
        let a = sato_riedel_conductivity(600.0_f64, f64::from(tb), 81.0, f64::from(tb)).unwrap();
        let expected = 1.11 / libm::sqrt(81.0);
        assert!((a - expected).abs() <= 4.0 * f64::EPSILON * expected);
        let a = sato_riedel_conductivity(600.0_f32, tb, 81.0, tb).unwrap();
        assert!((f64::from(a) - expected).abs() <= 4.0 * f64::from(f32::EPSILON) * expected);
    }
}

/// Given identical representable inputs, each f32 result is the rounded f64 result.
#[test]
fn f32_is_the_rounded_f64() {
    let [tc, pc, omega, mw, sigma, eps_k, tb, cv, eta] =
        [600.0_f32, 4.3e6, 0.31, 81.0, 4.2, 83.0, 390.0, 24.0, 3e-5];
    let [
        critical_temperature,
        pc64,
        omega64,
        mw64,
        sigma64,
        eps_k64,
        boiling_temperature,
        cv64,
        eta64,
    ] = [tc, pc, omega, mw, sigma, eps_k, tb, cv, eta].map(f64::from);
    for t in [450.0_f32, 510.5, 599.99] {
        let temperature = f64::from(t);
        let pairs = [
            (
                letsou_stiel_viscosity(tc, pc, omega, mw, t),
                letsou_stiel_viscosity(critical_temperature, pc64, omega64, mw64, temperature),
            ),
            (
                chapman_enskog_viscosity(mw, sigma, eps_k, t),
                chapman_enskog_viscosity(mw64, sigma64, eps_k64, temperature),
            ),
            (
                sato_riedel_conductivity(tc, tb, mw, t),
                sato_riedel_conductivity(
                    critical_temperature,
                    boiling_temperature,
                    mw64,
                    temperature,
                ),
            ),
            (
                eucken_conductivity(mw, cv, eta),
                eucken_conductivity(mw64, cv64, eta64),
            ),
            (
                eucken_modified_conductivity(mw, cv, eta),
                eucken_modified_conductivity(mw64, cv64, eta64),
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

/// With several invalid inputs, the first argument in signature order wins.
#[test]
fn input_check_order() {
    let cases = [
        (letsou_stiel_viscosity(0.0, 0.0, f64::NAN, 0.0, 0.0), "tc"),
        (letsou_stiel_viscosity(600.0, 0.0, f64::NAN, 0.0, 0.0), "pc"),
        (
            letsou_stiel_viscosity(600.0, 4e6, f64::NAN, 0.0, 0.0),
            "omega",
        ),
        (chapman_enskog_viscosity(0.0, 0.0, 0.0, 0.0), "mw"),
        (chapman_enskog_viscosity(31.0, 0.0, 0.0, 0.0), "sigma"),
        (chapman_enskog_viscosity(31.0, 4.2, 0.0, 0.0), "eps_k"),
        (sato_riedel_conductivity(600.0, 600.0, 0.0, 0.0), "tb"),
        (sato_riedel_conductivity(600.0, 390.0, 0.0, 601.0), "mw"),
        (sato_riedel_conductivity(600.0, 390.0, 81.0, 601.0), "t"),
        (eucken_conductivity(0.0, 0.0, 0.0), "mw"),
        (eucken_conductivity(31.0, 0.0, 0.0), "cv"),
        (eucken_modified_conductivity(0.0, 0.0, 0.0), "mw"),
        (eucken_modified_conductivity(31.0, 0.0, 0.0), "cv"),
    ];
    for (result, expected) in cases {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    }
}
