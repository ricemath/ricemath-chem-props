//! Tests of the `_u` and `_propagate` forms of `joback` (part 2), `lydersen`, `mixture` and
//! `transport`. The reference rows of `tests/data/uncertain_reference.tsv` are replayed by
//! `tests/uncertain_chem.rs`.

use ricemath_chem_props::joback::*;
use ricemath_chem_props::lydersen::*;
use ricemath_chem_props::mixture::*;
use ricemath_chem_props::transport::*;
use ricemath_chem_props::uncertain::{Measured, Uncertain, UncertainError};

fn m(v: f64, rel: f64) -> Measured<f64> {
    Measured::new(v, rel * v.abs()).unwrap()
}

fn ms(v: f64, sd: f64) -> Measured<f64> {
    Measured::new(v, sd).unwrap()
}

/// Given test points, when the _u function runs, then the value bits equal the plain bits and
/// all inputs exact give `std_dev` 0.
#[test]
fn value_bits_and_exact_inputs() {
    for rel in [0.0, 0.01] {
        let r = joback_vc_u(m(3.0, rel)).unwrap();
        assert_eq!(r.value.to_bits(), joback_vc(3.0_f64).unwrap().to_bits());
        let r = joback_hfus_u(m(3.0, rel)).unwrap();
        assert_eq!(r.value.to_bits(), joback_hfus(3.0_f64).unwrap().to_bits());
        let r = lydersen_tc_u(m(300.0, rel), m(0.25, rel)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            lydersen_tc(300.0_f64, 0.25).unwrap().to_bits()
        );
        let r = lydersen_pc_u(m(100.0, rel), m(0.2, rel)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            lydersen_pc(100.0_f64, 0.2).unwrap().to_bits()
        );
        let r = lorentz_sigma_u(m(3.0, rel), m(3.5, rel)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            lorentz_sigma(3.0_f64, 3.5).unwrap().to_bits()
        );
        let r = berthelot_epsilon_u(m(100.0, rel), m(120.0, rel), m(0.1, rel)).unwrap();
        let p = berthelot_epsilon(100.0_f64, 120.0, 0.1).unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        let r = letsou_stiel_viscosity_u(
            m(600.0, rel),
            m(3e6, rel),
            m(0.3, rel),
            m(100.0, rel),
            m(350.0, rel),
        )
        .unwrap();
        let p = letsou_stiel_viscosity(600.0_f64, 3e6, 0.3, 100.0, 350.0).unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        let r = chapman_enskog_viscosity_u(m(30.0, rel), m(4.0, rel), m(200.0, rel), m(400.0, rel))
            .unwrap();
        let p = chapman_enskog_viscosity(30.0_f64, 4.0, 200.0, 400.0).unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        let r =
            sato_riedel_conductivity_u(m(600.0, rel), m(400.0, rel), m(100.0, rel), m(300.0, rel))
                .unwrap();
        let p = sato_riedel_conductivity(600.0_f64, 400.0, 100.0, 300.0).unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        if rel == 0.0 {
            assert_eq!(r.std_dev, 0.0);
        } else {
            assert!(r.std_dev > 0.0);
        }
    }
}

/// Given a `std_dev` that is negative or NaN, or a bad matrix, when called, then an error.
#[test]
fn bad_std_dev_and_correlation() {
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let e = lorentz_sigma_propagate([3.0, 3.5], [f64::NAN, 0.1], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "sigma_i" });
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        lorentz_sigma_propagate([3.0, 3.5], [0.1, 0.1], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let diag = [[2.0, 0.0], [0.0, 1.0]];
    assert!(lorentz_sigma_propagate([3.0, 3.5], [0.1, 0.1], Some(&diag)).is_err());
}

fn warned(r: Result<Uncertain<f64>, UncertainError>) -> Option<&'static str> {
    r.unwrap().warning.map(|w| w.input)
}

/// Given a nominal point within 2 `std_dev` of an input limit, when called, then the result has
/// the `near_limit` warning that names the input.
#[test]
fn near_limit_warnings() {
    assert_eq!(warned(joback_vc_u(ms(-17.0, 0.5))), Some("sum"));
    assert_eq!(warned(joback_vc_u(ms(3.0, 0.5))), None);
    assert_eq!(warned(joback_hvap_u(ms(-15.0, 0.5))), Some("sum"));
    assert_eq!(warned(lydersen_vc_u(ms(-39.0, 0.6))), Some("sum"));
    assert_eq!(
        warned(lydersen_tc_u(ms(5.0, 3.0), m(0.25, 0.01))),
        Some("tb")
    );
    assert_eq!(
        warned(lydersen_pc_u(ms(1.0, 0.6), m(0.2, 0.01))),
        Some("mw")
    );
    assert_eq!(
        warned(lorentz_sigma_u(m(3.0, 0.01), ms(0.1, 0.06))),
        Some("sigma_j")
    );
    let r = berthelot_epsilon_u(m(100.0, 0.01), m(120.0, 0.01), ms(0.98, 0.02));
    assert_eq!(warned(r), Some("k_ij"));
    let r = berthelot_epsilon_u(ms(1.0, 0.6), m(120.0, 0.01), m(0.1, 0.01));
    assert_eq!(warned(r), Some("eps_i"));
    let r = chapman_enskog_viscosity_u(m(30.0, 0.01), m(4.0, 0.01), m(200.0, 0.01), ms(1.0, 0.6));
    assert_eq!(warned(r), Some("t"));
    // Sato-Riedel: t is within 2 std_dev of tc; the slope is infinite only at the edge itself.
    let r = sato_riedel_conductivity_u(
        ms(600.0, 0.0),
        m(400.0, 0.01),
        m(100.0, 0.01),
        ms(598.0, 2.0),
    );
    assert_eq!(warned(r), Some("t"));
    let r = letsou_stiel_viscosity_u(
        m(600.0, 0.01),
        m(3e6, 0.01),
        m(0.3, 0.01),
        ms(0.5, 0.4),
        m(350.0, 0.01),
    );
    assert_eq!(warned(r), Some("mw"));
}

/// Given a pole or an infinite slope, when called, then the output is unavailable with a reason.
#[test]
fn poles_and_infinite_slopes_are_unavailable() {
    // Pole of d = 0.34 + sum at sum = -0.34.
    let r = lydersen_pc_u(m(100.0, 0.01), ms(-0.33, 0.01));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = lydersen_pc_u(m(100.0, 0.01), ms(-0.2, 0.01)).unwrap();
    assert!(r.std_dev > 0.0);
    // Zero of 0.567 + s - s^2 near the nominal point.
    let r = lydersen_tc_u(m(300.0, 0.01), ms(1.35, 0.05));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    // Berthelot: eps_i = 0 has an infinite slope; unavailable only with std_dev > 0.
    let r = berthelot_epsilon_u(ms(0.0, 1.0), m(120.0, 0.01), m(0.1, 0.01));
    assert!(matches!(r, Err(UncertainError::Unavailable(u)) if u.reason.contains("eps_i")));
    let r = berthelot_epsilon_u(Measured::exact(0.0), m(120.0, 0.01), m(0.1, 0.01)).unwrap();
    assert_eq!(r.value, 0.0);
    assert!(r.std_dev.is_finite());
    let p = berthelot_epsilon_propagate([0.0, 120.0, 0.1], [0.0, 0.0, 0.0], None);
    assert!(matches!(p, Err(UncertainError::Unavailable(_))));
    // Sato-Riedel at t = tc: infinite slope of t.
    let r = sato_riedel_conductivity_u(m(600.0, 0.0), m(400.0, 0.0), m(100.0, 0.0), ms(600.0, 1.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(u)) if u.reason.contains("`t`")));
}

struct Lcg(u64);

impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let hi = u32::try_from(self.0 >> 43).unwrap();
        let lo = u32::try_from((self.0 >> 22) & 0x1F_FFFF).unwrap();
        (f64::from(hi) * 2_097_152.0 + f64::from(lo) + 0.5) / 4_398_046_511_104.0
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// Standard deviation of a function of normal inputs (fixed seed); inputs 0 and 1 have the
/// correlation `rho01`.
fn mc<const N: usize>(f: impl Fn([f64; N]) -> f64, x: [f64; N], u: [f64; N], rho01: f64) -> f64 {
    let mut g = Lcg(12345);
    let n = 40000_i32;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = (0..N).map(|_| g.normal()).collect();
        let mut p = x;
        for (i, pi) in p.iter_mut().enumerate() {
            *pi = x[i] + u[i] * z[i];
        }
        if N > 1 {
            p[1] = x[1] + u[1] * (rho01 * z[0] + (1.0 - rho01 * rho01).sqrt() * z[1]);
        }
        let v = f(p);
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

/// Given small standard deviations, when compared with a fixed-seed Monte Carlo run, then the
/// `std_dev` agrees within 5 percent (one function has correlated inputs).
#[test]
fn monte_carlo_agreement() {
    let close = |a: f64, b: f64| (a - b).abs() <= 0.05 * b;
    let x = [600.0, 3e6, 0.3, 100.0, 350.0];
    let u = [3.0, 1e4, 0.003, 0.5, 1.0];
    let r = letsou_stiel_viscosity_propagate(x, u, None).unwrap();
    let s = mc(
        |p| letsou_stiel_viscosity(p[0], p[1], p[2], p[3], p[4]).unwrap(),
        x,
        u,
        0.0,
    );
    assert!(close(r.output.std_dev, s), "{} {s}", r.output.std_dev);
    let x = [30.0, 4.0, 200.0, 400.0];
    let u = [0.3, 0.04, 2.0, 4.0];
    let r = chapman_enskog_viscosity_propagate(x, u, None).unwrap();
    let s = mc(
        |p| chapman_enskog_viscosity(p[0], p[1], p[2], p[3]).unwrap(),
        x,
        u,
        0.0,
    );
    assert!(close(r.output.std_dev, s));
    let x = [600.0, 400.0, 100.0, 300.0];
    let u = [3.0, 2.0, 1.0, 3.0];
    let r = sato_riedel_conductivity_propagate(x, u, None).unwrap();
    let s = mc(
        |p| sato_riedel_conductivity(p[0], p[1], p[2], p[3]).unwrap(),
        x,
        u,
        0.0,
    );
    assert!(close(r.output.std_dev, s));
    let x = [100.0, 120.0, 0.1];
    let u = [2.0, 2.0, 0.01];
    let r = berthelot_epsilon_propagate(x, u, None).unwrap();
    let s = mc(|p| berthelot_epsilon(p[0], p[1], p[2]).unwrap(), x, u, 0.0);
    assert!(close(r.output.std_dev, s));
    // Correlated inputs: tb and sum with correlation 0.8.
    let x = [300.0, 0.25];
    let u = [3.0, 0.01];
    let rm = [[1.0, 0.8], [0.8, 1.0]];
    let r = lydersen_tc_propagate(x, u, Some(&rm)).unwrap();
    let s = mc(|p| lydersen_tc(p[0], p[1]).unwrap(), x, u, 0.8);
    assert!(close(r.output.std_dev, s), "{} {s}", r.output.std_dev);
}
