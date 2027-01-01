//! Given measured coefficients and inputs, when evaluated, then the nominal bits and analytic uncertainty agree.

use ricemath_chem_props::{dippr, inverse, joback, nasa, vapor};

use ricemath_chem_props::uncertain::{Measured, UncertainError};

fn m(x: f64, u: f64) -> Measured<f64> {
    Measured::new(x, u).unwrap()
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_100_analytic_and_bits() {
    let c: [f64; 5] = [2.0, 0.5, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = dippr::dippr_100(&c, t).unwrap();
    let r = dippr::dippr_100_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_100: {r:?} expected {expected}"
    );
    let exact = dippr::dippr_100_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_101_analytic_and_bits() {
    let c: [f64; 5] = [1.0, 0.0, 0.0, 0.0, 1.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = dippr::dippr_101(&c, t).unwrap();
    let r = dippr::dippr_101_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = plain;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_101: {r:?} expected {expected}"
    );
    let exact = dippr::dippr_101_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_102_analytic_and_bits() {
    let c: [f64; 4] = [1.0, 0.5, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = dippr::dippr_102(&c, t).unwrap();
    let r = dippr::dippr_102_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = plain / c[0];
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_102: {r:?} expected {expected}"
    );
    let exact = dippr::dippr_102_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_104_analytic_and_bits() {
    let c: [f64; 5] = [1.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = dippr::dippr_104(&c, t).unwrap();
    let r = dippr::dippr_104_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_104: {r:?} expected {expected}"
    );
    let exact = dippr::dippr_104_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_105_analytic_and_bits() {
    let c: [f64; 4] = [1.0, 2.0, 600.0, 0.3];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = dippr::dippr_105(&c, t).unwrap();
    let r = dippr::dippr_105_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = plain / c[0];
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_105: {r:?} expected {expected}"
    );
    let exact = dippr::dippr_105_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_106_analytic_and_bits() {
    let c: [f64; 5] = [2.0, 0.5, 0.0, 0.0, 0.0];
    let tc: f64 = 600.0;
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = dippr::dippr_106(&c, tc, t).unwrap();
    let r = dippr::dippr_106_u(&measured, m(tc, 0.0), m(t, 0.0)).unwrap();
    let derivative: f64 = plain / c[0];
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_106: {r:?} expected {expected}"
    );
    let exact = dippr::dippr_106_u(&c.map(|v| m(v, 0.0)), m(tc, 0.0), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_107_analytic_and_bits() {
    let c: [f64; 5] = [1.0, 1.0, 1.0, 1.0, 1.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = dippr::dippr_107(&c, t).unwrap();
    let r = dippr::dippr_107_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_107: {r:?} expected {expected}"
    );
    let exact = dippr::dippr_107_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn wagner_temperature_analytic_and_bits() {
    let coef: [f64; 4] = [-1.0, 0.0, 0.0, 0.0];
    let tc: f64 = 600.0;
    let pc: f64 = 1.0;
    let p: f64 = libm::exp(-0.5);
    let t_lo: f64 = 300.0;
    let t_hi: f64 = 600.0;
    let plain = inverse::wagner_temperature(&coef, tc, pc, p, t_lo, t_hi).unwrap();
    let r = inverse::wagner_temperature_u(
        &coef.map(|v| m(v, 0.0)),
        m(tc, 0.0),
        m(pc, 0.0),
        m(p, 0.01),
        t_lo,
        t_hi,
    )
    .unwrap();
    let derivative: f64 = r.value * r.value / (p * tc);
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "wagner_temperature: {r:?} expected {expected}"
    );
    let exact = inverse::wagner_temperature_u(
        &coef.map(|v| m(v, 0.0)),
        m(tc, 0.0),
        m(pc, 0.0),
        m(p, 0.0),
        t_lo,
        t_hi,
    )
    .unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn wagner36_temperature_analytic_and_bits() {
    let coef: [f64; 4] = [-1.0, 0.0, 0.0, 0.0];
    let tc: f64 = 600.0;
    let pc: f64 = 1.0;
    let p: f64 = libm::exp(-0.5);
    let t_lo: f64 = 300.0;
    let t_hi: f64 = 600.0;
    let plain = inverse::wagner36_temperature(&coef, tc, pc, p, t_lo, t_hi).unwrap();
    let r = inverse::wagner36_temperature_u(
        &coef.map(|v| m(v, 0.0)),
        m(tc, 0.0),
        m(pc, 0.0),
        m(p, 0.01),
        t_lo,
        t_hi,
    )
    .unwrap();
    let derivative: f64 = r.value * r.value / (p * tc);
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "wagner36_temperature: {r:?} expected {expected}"
    );
    let exact = inverse::wagner36_temperature_u(
        &coef.map(|v| m(v, 0.0)),
        m(tc, 0.0),
        m(pc, 0.0),
        m(p, 0.0),
        t_lo,
        t_hi,
    )
    .unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_100_temperature_analytic_and_bits() {
    let c: [f64; 5] = [0.0, 1.0, 0.0, 0.0, 0.0];
    let y: f64 = 400.0;
    let t_lo: f64 = 300.0;
    let t_hi: f64 = 500.0;
    let plain = inverse::dippr_100_temperature(&c, y, t_lo, t_hi).unwrap();
    let r =
        inverse::dippr_100_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.01), t_lo, t_hi).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_100_temperature: {r:?} expected {expected}"
    );
    let exact =
        inverse::dippr_100_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.0), t_lo, t_hi).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_101_temperature_analytic_and_bits() {
    let c: [f64; 5] = [0.0, 0.0, 1.0, 0.0, 1.0];
    let y: f64 = 400.0;
    let t_lo: f64 = 300.0;
    let t_hi: f64 = 500.0;
    let plain = inverse::dippr_101_temperature(&c, y, t_lo, t_hi).unwrap();
    let r =
        inverse::dippr_101_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.01), t_lo, t_hi).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_101_temperature: {r:?} expected {expected}"
    );
    let exact =
        inverse::dippr_101_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.0), t_lo, t_hi).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_102_temperature_analytic_and_bits() {
    let c: [f64; 4] = [1.0, 1.0, 0.0, 0.0];
    let y: f64 = 400.0;
    let t_lo: f64 = 300.0;
    let t_hi: f64 = 500.0;
    let plain = inverse::dippr_102_temperature(&c, y, t_lo, t_hi).unwrap();
    let r =
        inverse::dippr_102_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.01), t_lo, t_hi).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_102_temperature: {r:?} expected {expected}"
    );
    let exact =
        inverse::dippr_102_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.0), t_lo, t_hi).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_104_temperature_analytic_and_bits() {
    let c: [f64; 5] = [0.0, 300.0, 0.0, 0.0, 0.0];
    let y: f64 = 0.75;
    let t_lo: f64 = 300.0;
    let t_hi: f64 = 600.0;
    let plain = inverse::dippr_104_temperature(&c, y, t_lo, t_hi).unwrap();
    let r =
        inverse::dippr_104_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.01), t_lo, t_hi).unwrap();
    let derivative: f64 = -r.value * r.value / c[1];
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_104_temperature: {r:?} expected {expected}"
    );
    let exact =
        inverse::dippr_104_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.0), t_lo, t_hi).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_105_temperature_analytic_and_bits() {
    let c: [f64; 4] = [4.0, 2.0, 600.0, 1.0];
    let y: f64 = 1.5;
    let t_lo: f64 = 100.0;
    let t_hi: f64 = 500.0;
    let plain = inverse::dippr_105_temperature(&c, y, t_lo, t_hi).unwrap();
    let r =
        inverse::dippr_105_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.01), t_lo, t_hi).unwrap();
    let derivative: f64 = c[2] / (y * libm::log(c[1]));
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_105_temperature: {r:?} expected {expected}"
    );
    let exact =
        inverse::dippr_105_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.0), t_lo, t_hi).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_107_temperature_analytic_and_bits() {
    let c: [f64; 5] = [0.0, 1.0, 1.0, 0.0, 1.0];
    let y: f64 = 0.9;
    let t_lo: f64 = 1.0;
    let t_hi: f64 = 10.0;
    let plain = inverse::dippr_107_temperature(&c, y, t_lo, t_hi).unwrap();
    let r =
        inverse::dippr_107_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.01), t_lo, t_hi).unwrap();
    let derivative: f64 = {
        let z = c[2] / r.value;
        let q = z / libm::sinh(z);
        r.value / (2.0 * c[1] * q * q * (z / libm::tanh(z) - 1.0))
    };
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_107_temperature: {r:?} expected {expected}"
    );
    let exact =
        inverse::dippr_107_temperature_u(&c.map(|v| m(v, 0.0)), m(y, 0.0), t_lo, t_hi).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn dippr_106_temperature_analytic_and_bits() {
    let c: [f64; 5] = [2.0, 1.0, 0.0, 0.0, 0.0];
    let tc: f64 = 600.0;
    let y: f64 = 1.0;
    let t_lo: f64 = 200.0;
    let t_hi: f64 = 400.0;
    let plain = inverse::dippr_106_temperature(&c, tc, y, t_lo, t_hi).unwrap();
    let r =
        inverse::dippr_106_temperature_u(&c.map(|v| m(v, 0.0)), m(tc, 0.0), m(y, 0.01), t_lo, t_hi)
            .unwrap();
    let derivative: f64 = -tc / c[0];
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "dippr_106_temperature: {r:?} expected {expected}"
    );
    let exact =
        inverse::dippr_106_temperature_u(&c.map(|v| m(v, 0.0)), m(tc, 0.0), m(y, 0.0), t_lo, t_hi)
            .unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn joback_cp_analytic_and_bits() {
    let sums: [f64; 4] = [40.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = sums.map(Measured::exact);
    measured[0] = m(sums[0], 0.01);
    let plain = joback::joback_cp(&sums, t).unwrap();
    let r = joback::joback_cp_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "joback_cp: {r:?} expected {expected}"
    );
    let exact = joback::joback_cp_u(&sums.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn joback_viscosity_analytic_and_bits() {
    let mw: f64 = 44.0;
    let sums: [f64; 2] = [500.0, -10.0];
    let t: f64 = 300.0;
    let plain = joback::joback_viscosity(mw, &sums, t).unwrap();
    let r = joback::joback_viscosity_u(m(mw, 0.01), &sums.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    let derivative: f64 = plain / mw;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "joback_viscosity: {r:?} expected {expected}"
    );
    let exact =
        joback::joback_viscosity_u(m(mw, 0.0), &sums.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn nasa7_cp_r_analytic_and_bits() {
    let a: [f64; 7] = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = a.map(Measured::exact);
    measured[0] = m(a[0], 0.01);
    let plain = nasa::nasa7_cp_r(&a, t).unwrap();
    let r = nasa::nasa7_cp_r_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "nasa7_cp_r: {r:?} expected {expected}"
    );
    let exact = nasa::nasa7_cp_r_u(&a.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn nasa7_h_rt_analytic_and_bits() {
    let a: [f64; 7] = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = a.map(Measured::exact);
    measured[0] = m(a[0], 0.01);
    let plain = nasa::nasa7_h_rt(&a, t).unwrap();
    let r = nasa::nasa7_h_rt_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "nasa7_h_rt: {r:?} expected {expected}"
    );
    let exact = nasa::nasa7_h_rt_u(&a.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn nasa7_s_r_analytic_and_bits() {
    let a: [f64; 7] = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = a.map(Measured::exact);
    measured[0] = m(a[0], 0.01);
    let plain = nasa::nasa7_s_r(&a, t).unwrap();
    let r = nasa::nasa7_s_r_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = libm::log(t);
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "nasa7_s_r: {r:?} expected {expected}"
    );
    let exact = nasa::nasa7_s_r_u(&a.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn nasa9_cp_r_analytic_and_bits() {
    let a: [f64; 9] = [90000.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = a.map(Measured::exact);
    measured[0] = m(a[0], 0.01);
    let plain = nasa::nasa9_cp_r(&a, t).unwrap();
    let r = nasa::nasa9_cp_r_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0 / (t * t);
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "nasa9_cp_r: {r:?} expected {expected}"
    );
    let exact = nasa::nasa9_cp_r_u(&a.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn nasa9_h_rt_analytic_and_bits() {
    let a: [f64; 9] = [90000.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = a.map(Measured::exact);
    measured[0] = m(a[0], 0.01);
    let plain = nasa::nasa9_h_rt(&a, t).unwrap();
    let r = nasa::nasa9_h_rt_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = -1.0 / (t * t);
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "nasa9_h_rt: {r:?} expected {expected}"
    );
    let exact = nasa::nasa9_h_rt_u(&a.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn nasa9_s_r_analytic_and_bits() {
    let a: [f64; 9] = [90000.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = a.map(Measured::exact);
    measured[0] = m(a[0], 0.01);
    let plain = nasa::nasa9_s_r(&a, t).unwrap();
    let r = nasa::nasa9_s_r_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = -0.5 / (t * t);
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "nasa9_s_r: {r:?} expected {expected}"
    );
    let exact = nasa::nasa9_s_r_u(&a.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn shomate_cp_analytic_and_bits() {
    let c: [f64; 8] = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = nasa::shomate_cp(&c, t).unwrap();
    let r = nasa::shomate_cp_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = 1.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "shomate_cp: {r:?} expected {expected}"
    );
    let exact = nasa::shomate_cp_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn shomate_enthalpy_analytic_and_bits() {
    let c: [f64; 8] = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = nasa::shomate_enthalpy(&c, t).unwrap();
    let r = nasa::shomate_enthalpy_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = t / 1000.0;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "shomate_enthalpy: {r:?} expected {expected}"
    );
    let exact = nasa::shomate_enthalpy_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn shomate_entropy_analytic_and_bits() {
    let c: [f64; 8] = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let t: f64 = 300.0;
    let mut measured = c.map(Measured::exact);
    measured[0] = m(c[0], 0.01);
    let plain = nasa::shomate_entropy(&c, t).unwrap();
    let r = nasa::shomate_entropy_u(&measured, m(t, 0.0)).unwrap();
    let derivative: f64 = libm::log(t / 1000.0);
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "shomate_entropy: {r:?} expected {expected}"
    );
    let exact = nasa::shomate_entropy_u(&c.map(|v| m(v, 0.0)), m(t, 0.0)).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn wagner_pressure_analytic_and_bits() {
    let coef: [f64; 4] = [-1.0, 0.0, 0.0, 0.0];
    let tc: f64 = 600.0;
    let pc: f64 = 100000.0;
    let t: f64 = 300.0;
    let mut measured = coef.map(Measured::exact);
    measured[0] = m(coef[0], 0.01);
    let plain = vapor::wagner_pressure(&coef, tc, pc, t).unwrap();
    let r = vapor::wagner_pressure_u(&measured, m(tc, 0.0), m(pc, 0.0), m(t, 0.0)).unwrap();
    let derivative: f64 = plain * (tc - t) / t;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "wagner_pressure: {r:?} expected {expected}"
    );
    let exact =
        vapor::wagner_pressure_u(&coef.map(|v| m(v, 0.0)), m(tc, 0.0), m(pc, 0.0), m(t, 0.0))
            .unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}

/// Given one uncertain input, when propagated, then its analytic derivative and nominal bits agree.
#[test]
fn wagner36_pressure_analytic_and_bits() {
    let coef: [f64; 4] = [-1.0, 0.0, 0.0, 0.0];
    let tc: f64 = 600.0;
    let pc: f64 = 100000.0;
    let t: f64 = 300.0;
    let mut measured = coef.map(Measured::exact);
    measured[0] = m(coef[0], 0.01);
    let plain = vapor::wagner36_pressure(&coef, tc, pc, t).unwrap();
    let r = vapor::wagner36_pressure_u(&measured, m(tc, 0.0), m(pc, 0.0), m(t, 0.0)).unwrap();
    let derivative: f64 = plain * (tc - t) / t;
    let expected = derivative.abs() * 0.01;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(
        (r.std_dev - expected).abs() <= 1e-6 * expected,
        "wagner36_pressure: {r:?} expected {expected}"
    );
    let exact =
        vapor::wagner36_pressure_u(&coef.map(|v| m(v, 0.0)), m(tc, 0.0), m(pc, 0.0), m(t, 0.0))
            .unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev, 0.0);
}
