//! Replay routes O and S and route P properties for invented Joback inputs.
mod common;

use common::{Case, conv};
use ricemath_chem_props::groups::group_sum;
use ricemath_chem_props::joback::{
    joback_cp, joback_gf, joback_hf, joback_hfus, joback_hvap, joback_pc, joback_tb, joback_tc,
    joback_tm, joback_vc, joback_viscosity,
};
use ricemath_chem_props::{Error, Float};

fn tb<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_tb(x[0])?])
}
fn tm<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_tm(x[0])?])
}
fn tc<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_tc(x[0], x[1])?])
}
fn pc<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_pc(x[0], x[1])?])
}
fn vc<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_vc(x[0])?])
}
fn hf<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_hf(x[0])?])
}
fn gf<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_gf(x[0])?])
}
fn hvap<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_hvap(x[0])?])
}
fn hfus<T: Float>(_: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![joback_hfus(x[0])?])
}
fn cp<T: Float>(c: &Case, t: T, _: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("sums"));
    Ok(vec![joback_cp(&[k[0], k[1], k[2], k[3]], t)?])
}
fn viscosity<T: Float>(c: &Case, t: T, _: &[T]) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("sums"));
    Ok(vec![joback_viscosity(
        conv::<T>(&c.get("mw"))[0],
        &[k[0], k[1]],
        t,
    )?])
}

macro_rules! replay {
        ($key:literal, $f:ident, $rows:literal, $e64:literal, $e32:literal) => {
            assert_eq!(common::replay::<f64, _>($key, $f).counts(), ($rows, $e64));
            assert_eq!(common::replay::<f32, _>($key, $f).counts(), ($rows, $e32));
        };
    }

#[test]
fn replay_temperatures_pressure_and_volume() {
    replay!("joback_tb", tb, 9, 3, 3);
    replay!("joback_tm", tm, 9, 3, 3);
    replay!("joback_tc", tc, 12, 7, 7);
    replay!("joback_pc", pc, 10, 6, 6);
    replay!("joback_vc", vc, 9, 3, 3);
}

#[test]
fn replay_energies_heat_capacity_and_viscosity() {
    replay!("joback_hf", hf, 8, 2, 2);
    replay!("joback_gf", gf, 8, 2, 2);
    replay!("joback_hvap", hvap, 8, 4, 4);
    replay!("joback_hfus", hfus, 8, 2, 2);
    replay!("joback_cp", cp, 12, 6, 6);
    replay!("joback_viscosity", viscosity, 15, 10, 11);
}

#[test]
fn critical_temperature_second_path() {
    for sum in [-0.1_f64, 0.0, 0.125, 0.5, 1.0] {
        let expected = 345.0 / (0.584 + sum * (0.965 - sum));
        let actual = joback_tc(345.0, sum).unwrap();
        assert!((actual - expected).abs() <= 8.0 * f64::EPSILON * expected.abs());
    }
}

#[test]
fn formation_difference_and_group_sum() {
    for sum in [-100.0_f64, 0.0, 50.0] {
        let difference = joback_hf(sum).unwrap() - joback_gf(sum).unwrap();
        assert!((difference - 14_410.0).abs() <= 1e-9 * 14_410.0);
    }
    let sum = group_sum(&[2.0_f64, 3.0], &[4.0, -0.5]).unwrap();
    assert_eq!(joback_tb(sum), joback_tb(6.5));
}

#[test]
fn cp_changes_linearly_with_sums() {
    let base = [40.0_f64, 0.1, 0.001, 0.000_001];
    let delta = [2.0, 0.02, 0.000_2, 0.000_000_2];
    let shifted = core::array::from_fn(|i| base[i] + delta[i]);
    for t in [1.0, 250.0, 500.0] {
        let expected = delta[0] + delta[1] * t + delta[2] * t * t + delta[3] * t * t * t;
        let change = joback_cp(&shifted, t).unwrap() - joback_cp(&base, t).unwrap();
        assert!((change - expected).abs() <= 32.0 * f64::EPSILON * expected.abs());
    }
}

#[test]
fn f32_is_the_rounded_f64() {
    macro_rules! rounded {
        ($f:ident, $($x:expr),+) => {
            assert_eq!(
                $f($($x),+).unwrap().to_bits(),
                <f32 as Float>::from_f64($f($(f64::from($x)),+).unwrap()).to_bits()
            );
        };
    }
    for sum in [0.125_f32, 0.25, 0.375] {
        rounded!(joback_tb, sum);
        rounded!(joback_tm, sum);
        rounded!(joback_tc, 345.0_f32, sum);
        rounded!(joback_pc, 12.0_f32, sum);
        rounded!(joback_vc, sum);
        rounded!(joback_hf, sum);
        rounded!(joback_gf, sum);
        rounded!(joback_hvap, sum);
        rounded!(joback_hfus, sum);
    }
    let sums = [40.1_f32, 0.125, 0.001, 0.000_001];
    let visc = [650.1_f32, 1.25];
    for t in [100.5_f32, 300.25, 500.0] {
        let a = joback_cp(&sums, t).unwrap();
        let b = joback_cp(&sums.map(f64::from), f64::from(t)).unwrap();
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
        let a = joback_viscosity(80.5_f32, &visc, t).unwrap();
        let b = joback_viscosity(80.5_f64, &visc.map(f64::from), f64::from(t)).unwrap();
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
    }
}

#[test]
fn checks_follow_signature_order() {
    let name = |result| match result {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "other",
    };
    assert_eq!(name(joback_tc(0.0_f64, f64::NAN)), "tb");
    assert_eq!(name(joback_pc(0.0_f64, f64::NAN)), "atoms");
    assert_eq!(name(joback_cp(&[f64::NAN; 4], 0.0)), "sums");
    assert_eq!(name(joback_viscosity(0.0_f64, &[f64::NAN; 2], 0.0)), "mw");
    assert_eq!(
        name(joback_viscosity(80.0_f64, &[f64::NAN; 2], 0.0)),
        "sums"
    );
    assert_eq!(name(joback_viscosity(80.0_f64, &[0.0; 2], 0.0)), "t");
}
