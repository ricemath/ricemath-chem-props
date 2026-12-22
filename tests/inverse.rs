//! Replays the reference rows of `tests/data/inverse.tsv` (generator `tools/oracle/gen_inverse.py`,
//! mpmath) through the inverse functions, and checks the round trip through the forward
//! functions and the error rows.
use ricemath_chem_props::inverse::{
    dippr_100_temperature, dippr_101_temperature, dippr_102_temperature, dippr_104_temperature,
    dippr_105_temperature, dippr_106_temperature, dippr_107_temperature, wagner_temperature,
    wagner36_temperature,
};
use ricemath_chem_props::{Error, dippr, wagner_pressure};

const DATA: &str = include_str!("data/inverse.tsv");

fn nums(s: &str) -> Vec<f64> {
    s.split(' ').map(|v| v.parse().unwrap()).collect()
}

fn solve(name: &str, p: &[f64], y: f64, lo: f64, hi: f64) -> Result<f64, Error> {
    match name {
        "wagner_temperature" => {
            wagner_temperature(&[p[0], p[1], p[2], p[3]], p[4], p[5], y, lo, hi)
        }
        "wagner36_temperature" => {
            wagner36_temperature(&[p[0], p[1], p[2], p[3]], p[4], p[5], y, lo, hi)
        }
        "dippr_100_temperature" => {
            dippr_100_temperature(&[p[0], p[1], p[2], p[3], p[4]], y, lo, hi)
        }
        "dippr_101_temperature" => {
            dippr_101_temperature(&[p[0], p[1], p[2], p[3], p[4]], y, lo, hi)
        }
        "dippr_102_temperature" => dippr_102_temperature(&[p[0], p[1], p[2], p[3]], y, lo, hi),
        "dippr_104_temperature" => {
            dippr_104_temperature(&[p[0], p[1], p[2], p[3], p[4]], y, lo, hi)
        }
        "dippr_105_temperature" => dippr_105_temperature(&[p[0], p[1], p[2], p[3]], y, lo, hi),
        "dippr_106_temperature" => {
            dippr_106_temperature(&[p[0], p[1], p[2], p[3], p[4]], p[5], y, lo, hi)
        }
        "dippr_107_temperature" => {
            dippr_107_temperature(&[p[0], p[1], p[2], p[3], p[4]], y, lo, hi)
        }
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn reference_rows_agree_with_the_generator() {
    // Given the mpmath rows, when each inverse runs on the value, then it returns the temperature.
    let mut rows = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let (p, t) = (nums(f[1]), f[2].parse::<f64>().unwrap());
        let (y, lo, hi) = (
            f[3].parse().unwrap(),
            f[4].parse().unwrap(),
            f[5].parse().unwrap(),
        );
        let got = solve(f[0], &p, y, lo, hi).unwrap_or_else(|e| panic!("{line}: {e}"));
        assert!((got - t).abs() <= 1e-8 * t, "{line}: got {got}");
        rows += 1;
    }
    assert_eq!(rows, 48);
}

#[test]
fn round_trip_through_the_forward_function_f32() {
    // Given an f32 Wagner pressure, when inverted, then the f32 temperature is near the input.
    let coef = [-7.8_f32, 1.6, -2.1, -2.9];
    let p = wagner_pressure(&coef, 560.0_f32, 4.5e6, 400.0).unwrap();
    let t = wagner_temperature(&coef, 560.0_f32, 4.5e6, p, 300.0, 500.0).unwrap();
    assert!((t - 400.0).abs() < 0.5);
}

#[test]
fn round_trip_dippr_100() {
    let c = [2.0_f64, 0.5, 0.0, 0.0, 0.0];
    let y = dippr::dippr_100(&c, 321.5).unwrap();
    assert!((dippr_100_temperature(&c, y, 200.0, 400.0).unwrap() - 321.5).abs() < 1e-9);
}

fn invalid(r: Result<f64, Error>, arg: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if name == arg),
        "{arg}: {r:?}"
    );
}

#[test]
fn invalid_inputs_name_the_argument() {
    // Given one bad argument at a time, when called, then InvalidInput names that argument.
    let w = [-7.8_f64, 1.6, -2.1, -2.9];
    invalid(
        wagner_temperature(&[f64::NAN, 1.0, 1.0, 1.0], 560.0, 4.5e6, 1e4, 300.0, 500.0),
        "coef",
    );
    invalid(wagner_temperature(&w, 0.0, 4.5e6, 1e4, 300.0, 500.0), "tc");
    invalid(wagner_temperature(&w, 560.0, -1.0, 1e4, 300.0, 500.0), "pc");
    invalid(wagner_temperature(&w, 560.0, 4.5e6, 0.0, 300.0, 500.0), "p");
    invalid(
        wagner_temperature(&w, 560.0, 4.5e6, 1e4, 0.0, 500.0),
        "t_lo",
    );
    invalid(
        wagner_temperature(&w, 560.0, 4.5e6, 1e4, 300.0, f64::INFINITY),
        "t_hi",
    );
    invalid(
        wagner_temperature(&w, 560.0, 4.5e6, 1e4, 500.0, 300.0),
        "t_hi",
    );
    invalid(
        wagner_temperature(&w, 560.0, 4.5e6, 1e4, 300.0, 600.0),
        "t_hi",
    );
    let c = [2.0_f64, 0.5, 0.0, 0.0, 0.0];
    invalid(
        dippr_100_temperature(&[f64::NAN, 0.0, 0.0, 0.0, 0.0], 1.0, 200.0, 400.0),
        "c",
    );
    invalid(dippr_100_temperature(&c, f64::NAN, 200.0, 400.0), "y");
    invalid(dippr_100_temperature(&c, 100.0, -1.0, 400.0), "t_lo");
    invalid(dippr_100_temperature(&c, 100.0, 200.0, 200.0), "t_hi");
    invalid(dippr_106_temperature(&c, 0.0, 1.0, 200.0, 400.0), "tc");
    invalid(dippr_106_temperature(&c, 300.0, 1.0, 200.0, 400.0), "t_hi");
}

#[test]
fn no_root_and_not_monotone_are_no_value() {
    // Given a value outside the range, or a form with a turning point, then NoValue.
    let c = [2.0_f64, 0.5, 0.0, 0.0, 0.0];
    assert!(matches!(
        dippr_100_temperature(&c, 1e6, 200.0, 400.0),
        Err(Error::NoValue { .. })
    ));
    let parabola = [0.0_f64, -600.0, 1.0, 0.0, 0.0]; // minimum at t = 300
    assert!(matches!(
        dippr_100_temperature(&parabola, -89_000.0, 200.0, 400.0),
        Err(Error::NoValue { .. })
    ));
}
