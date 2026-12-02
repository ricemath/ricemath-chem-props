//! Fixture routes O and S, and route P properties for `lydersen`.

mod common;

use common::{Case, conv};
use ricemath_chem_props::lydersen::{lydersen_pc, lydersen_tc, lydersen_vc};
use ricemath_chem_props::{Error, Float};
fn lydersen_tc_case<T: Float>(c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    // These methods take sums from x, not a case coefficient field.
    assert_eq!(c.get::<f64>("sum"), Vec::<f64>::new());
    Ok(vec![lydersen_tc(x[0], x[1])?])
}
#[test]
fn replay_lydersen_tc() {
    assert_eq!(
        common::replay::<f64, _>("lydersen_tc", lydersen_tc_case).counts(),
        (11, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("lydersen_tc", lydersen_tc_case).counts(),
        (11, 6)
    );
}
fn lydersen_pc_case<T: Float>(_c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![lydersen_pc(x[0], x[1])?])
}
#[test]
fn replay_lydersen_pc() {
    assert_eq!(
        common::replay::<f64, _>("lydersen_pc", lydersen_pc_case).counts(),
        (10, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("lydersen_pc", lydersen_pc_case).counts(),
        (10, 6)
    );
}
fn lydersen_vc_case<T: Float>(_c: &Case, _t: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![lydersen_vc(x[0])?])
}
#[test]
fn replay_lydersen_vc() {
    assert_eq!(
        common::replay::<f64, _>("lydersen_vc", lydersen_vc_case).counts(),
        (7, 3)
    );
    assert_eq!(
        common::replay::<f32, _>("lydersen_vc", lydersen_vc_case).counts(),
        (7, 3)
    );
}

/// Given invented inputs, doubling tb or mw doubles the corresponding estimate exactly.
#[test]
fn linear_scaling() {
    for sum in [-0.1, 0.0, 0.25, 0.75] {
        let tc = lydersen_tc(300.0_f64, sum).unwrap();
        assert_eq!(
            lydersen_tc(600.0, sum).unwrap().to_bits(),
            (2.0 * tc).to_bits()
        );
        let pc = lydersen_pc(50.0_f64, sum).unwrap();
        assert_eq!(
            lydersen_pc(100.0, sum).unwrap().to_bits(),
            (2.0 * pc).to_bits()
        );
    }
}

/// Given several invalid arguments, the first argument in signature order is reported.
#[test]
fn input_order() {
    assert!(matches!(
        lydersen_tc(0.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "tb", .. })
    ));
    assert!(matches!(
        lydersen_pc(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "mw", .. })
    ));
}

/// Given exact f32 inputs, all estimates round the f64 computation once at the end.
#[test]
fn f32_is_the_rounded_f64() {
    for sum in [-0.1_f32, 0.0, 0.2, 0.75] {
        let s = f64::from(sum);
        let a = [
            lydersen_tc(301.25_f32, sum).unwrap(),
            lydersen_pc(50.5_f32, sum).unwrap(),
            lydersen_vc(sum).unwrap(),
        ];
        let b = [
            lydersen_tc(301.25_f64, s).unwrap(),
            lydersen_pc(50.5_f64, s).unwrap(),
            lydersen_vc(s).unwrap(),
        ];
        for (actual, expected) in a.into_iter().zip(conv::<f32>(&b)) {
            assert_eq!(actual.to_bits(), expected.to_bits());
        }
    }
}
