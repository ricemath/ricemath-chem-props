//! Fixture routes O and S, and route P properties for `constantinou_gani`.

mod common;

use common::{Case, conv};
use ricemath_chem_props::constantinou_gani::{cg_omega, cg_pc, cg_tb, cg_tc, cg_tm, cg_vc};
use ricemath_chem_props::{Error, Float};
fn cg_tc_case<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    // These methods take sums from x, not a case coefficient field.
    assert_eq!(c.get::<f64>("sum"), Vec::<f64>::new());
    Ok(vec![cg_tc(x[0])?])
}
#[test]
fn replay_cg_tc() {
    assert_eq!(
        common::replay::<f64, _>("cg_tc", cg_tc_case).counts(),
        (9, 5)
    );
    assert_eq!(
        common::replay::<f32, _>("cg_tc", cg_tc_case).counts(),
        (9, 5)
    );
}
fn cg_pc_case<T: Float>(_c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![cg_pc(x[0])?])
}
#[test]
fn replay_cg_pc() {
    assert_eq!(
        common::replay::<f64, _>("cg_pc", cg_pc_case).counts(),
        (6, 2)
    );
    assert_eq!(
        common::replay::<f32, _>("cg_pc", cg_pc_case).counts(),
        (6, 2)
    );
}
fn cg_vc_case<T: Float>(_c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![cg_vc(x[0])?])
}
#[test]
fn replay_cg_vc() {
    assert_eq!(
        common::replay::<f64, _>("cg_vc", cg_vc_case).counts(),
        (5, 3)
    );
    assert_eq!(
        common::replay::<f32, _>("cg_vc", cg_vc_case).counts(),
        (5, 3)
    );
}
fn cg_tb_case<T: Float>(_c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![cg_tb(x[0])?])
}
#[test]
fn replay_cg_tb() {
    assert_eq!(
        common::replay::<f64, _>("cg_tb", cg_tb_case).counts(),
        (8, 5)
    );
    assert_eq!(
        common::replay::<f32, _>("cg_tb", cg_tb_case).counts(),
        (8, 5)
    );
}
fn cg_tm_case<T: Float>(_c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![cg_tm(x[0])?])
}
#[test]
fn replay_cg_tm() {
    assert_eq!(
        common::replay::<f64, _>("cg_tm", cg_tm_case).counts(),
        (8, 5)
    );
    assert_eq!(
        common::replay::<f32, _>("cg_tm", cg_tm_case).counts(),
        (8, 5)
    );
}
fn cg_omega_case<T: Float>(_c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![cg_omega(x[0])?])
}
#[test]
fn replay_cg_omega() {
    assert_eq!(
        common::replay::<f64, _>("cg_omega", cg_omega_case).counts(),
        (9, 4)
    );
    assert_eq!(
        common::replay::<f32, _>("cg_omega", cg_omega_case).counts(),
        (9, 4)
    );
}

/// Given a logarithmic boundary, tc is exactly zero at one and has no value below one.
#[test]
fn logarithmic_boundary_and_proportions() {
    assert_eq!(cg_tc(1.0_f64).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(cg_tc(1.0_f32).unwrap().to_bits(), 0.0_f32.to_bits());
    assert!(matches!(cg_tc(0.5_f64), Err(Error::NoValue { .. })));
    assert!(matches!(cg_tc(0.5_f32), Err(Error::NoValue { .. })));
    for sum in [1.25_f64, 2.0, 10.0, 100.0] {
        let tc = cg_tc(sum).unwrap();
        let tb = cg_tb(sum).unwrap();
        let tm = cg_tm(sum).unwrap();
        let ratio = 181.128 / 204.359;
        assert!((tc / tb - ratio).abs() <= 4.0 * f64::EPSILON * ratio);
        let ratio = 102.425 / 204.359;
        assert!((tm / tb - ratio).abs() <= 4.0 * f64::EPSILON * ratio);
    }
}

/// Given exact f32 inputs, all six estimates round the f64 computation once.
#[test]
fn f32_is_the_rounded_f64() {
    for sum in [1.0_f32, 1.25, 2.1, 10.0, 100.0] {
        let s = f64::from(sum);
        let a = [
            cg_tc(sum).unwrap(),
            cg_pc(sum).unwrap(),
            cg_vc(sum).unwrap(),
            cg_tb(sum).unwrap(),
            cg_tm(sum).unwrap(),
            cg_omega(sum).unwrap(),
        ];
        let b = [
            cg_tc(s).unwrap(),
            cg_pc(s).unwrap(),
            cg_vc(s).unwrap(),
            cg_tb(s).unwrap(),
            cg_tm(s).unwrap(),
            cg_omega(s).unwrap(),
        ];
        for (actual, expected) in a.into_iter().zip(conv::<f32>(&b)) {
            assert_eq!(actual.to_bits(), expected.to_bits());
        }
    }
}
