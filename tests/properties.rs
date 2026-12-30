//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_chem_props::inverse::*;
use ricemath_chem_props::mixture::{berthelot_epsilon, kay_tc, lorentz_sigma};
use ricemath_chem_props::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A calculation with one number.
type Calculation = fn(f64) -> Result<f64, Error>;

/// The two numbers agree to `tolerance` of the scale `scale`.
fn near(what: &str, got: f64, want: f64, scale: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * scale,
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn antoine_pressure_and_temperature_are_inverse_functions() {
    law(
        13,
        [(3.0, 6.0), (800.0, 2500.0), (-80.0, -20.0), (300.0, 450.0)],
        |[a, b, c, t]| {
            let p = antoine_pressure(a, b, c, t).unwrap();
            let back = antoine_temperature(a, b, c, p).unwrap();
            close("antoine temperature", back, t, 1e-11);
        },
    );
}

#[test]
fn wagner_pressure_rises_with_temperature_and_inverts() {
    let w = [-7.8, 1.6, -2.1, -2.9];
    law(17, [(250.0, 400.0), (1.0, 20.0)], |[t, dt]| {
        let (tc, pc) = (560.0, 4.5e6);
        let p1 = wagner_pressure(&w, tc, pc, t).unwrap();
        let p2 = wagner_pressure(&w, tc, pc, t + dt).unwrap();
        assert!(p2 > p1, "pressure does not rise at {t}");
        let back = wagner_temperature(&w, tc, pc, p1, 200.0, 500.0).unwrap();
        close("wagner temperature", back, t, 1e-8);
        let p36 = wagner36_pressure(&w, tc, pc, t).unwrap();
        let back36 = wagner36_temperature(&w, tc, pc, p36, 200.0, 500.0).unwrap();
        close("wagner36 temperature", back36, t, 1e-8);
    });
}

#[test]
fn critical_pressure_scales_the_corresponding_states_pressures() {
    law(
        19,
        [
            (400.0, 700.0),
            (1.0e6, 8.0e6),
            (0.0, 0.6),
            (0.4, 0.95),
            (1.5, 4.0),
        ],
        |[tc, pc, w, tr, k]| {
            let t = tr * tc;
            let lk = lee_kesler_pressure(tc, pc, w, t).unwrap();
            let lk2 = lee_kesler_pressure(tc, k * pc, w, t).unwrap();
            close("lee kesler scale", lk2, k * lk, 1e-12);
            let aw = ambrose_walton_pressure(tc, pc, w, t).unwrap();
            let aw2 = ambrose_walton_pressure(tc, k * pc, w, t).unwrap();
            close("ambrose walton scale", aw2, k * aw, 1e-12);
            assert!(lk < pc && aw < pc, "pressure above critical at {tr}");
        },
    );
}

#[test]
fn dippr_forms_are_linear_in_the_scale_coefficient_and_the_batch_is_the_scalar() {
    law(
        23,
        [
            (0.5, 5.0),
            (0.01, 2.0),
            (0.0, 0.01),
            (250.0, 450.0),
            (0.5, 4.0),
        ],
        |[a, b, c, t, k]| {
            let y = dippr_100(&[a, b, c, 0.0, 0.0], t).unwrap();
            let y2 = dippr_100(&[k * a, k * b, k * c, 0.0, 0.0], t).unwrap();
            close("dippr 100 scale", y2, k * y, 1e-12);
            let mut out = [Ok(0.0); 1];
            dippr_100_batch(&[a, b, c, 0.0, 0.0], &[t], &mut out).unwrap();
            assert_eq!(out[0].unwrap().to_bits(), y.to_bits(), "batch differs");
            let back = dippr_100_temperature(&[a, b, c, 0.0, 0.0], y, 200.0, 500.0).unwrap();
            close("dippr 100 temperature", back, t, 1e-8);
        },
    );
}

#[test]
fn nasa_and_shomate_heat_capacities_are_linear_and_the_batch_is_the_scalar() {
    law(
        29,
        [
            (2.0, 5.0),
            (0.0, 0.01),
            (0.0, 1e-5),
            (300.0, 1000.0),
            (0.5, 3.0),
        ],
        |[a, b, c, t, k]| {
            let n7 = [a, b, c, 0.0, 0.0, 100.0, 2.0];
            let n7k = [k * a, k * b, k * c, 0.0, 0.0, 100.0, 2.0];
            let y = nasa7_cp_r(&n7, t).unwrap();
            close("nasa7 scale", nasa7_cp_r(&n7k, t).unwrap(), k * y, 1e-12);
            let mut out = [Ok(0.0); 1];
            nasa7_cp_r_batch(&n7, &[t], &mut out).unwrap();
            assert_eq!(out[0].unwrap().to_bits(), y.to_bits(), "batch differs");
            let sh = [20.0 * a, b * 100.0, c * 1e5, 1.0, 0.1, 4.0, 5.0, 6.0];
            let shk = [
                sh[0] * k,
                sh[1] * k,
                sh[2] * k,
                sh[3] * k,
                sh[4] * k,
                4.0,
                5.0,
                6.0,
            ];
            let s = shomate_cp(&sh, t).unwrap();
            close("shomate scale", shomate_cp(&shk, t).unwrap(), k * s, 1e-11);
        },
    );
}

#[test]
fn rackett_and_costald_volumes_scale_and_return_the_reference() {
    law(
        31,
        [
            (400.0, 700.0),
            (1.0e6, 8.0e6),
            (0.2, 0.3),
            (0.5, 0.9),
            (1.5, 4.0),
        ],
        |[tc, pc, z, tr, k]| {
            let t = tr * tc;
            let v = rackett_volume(tc, pc, z, t).unwrap();
            close(
                "rackett scale",
                rackett_volume(tc, k * pc, z, t).unwrap(),
                v / k,
                1e-12,
            );
            let vref = rackett_volume_ref(tc, z, t, 1.0e-4 * k, t).unwrap();
            close("rackett reference", vref, 1.0e-4 * k, 1e-11);
            let c = costald_volume(tc, 2.0e-4, 0.2, t).unwrap();
            close(
                "costald scale",
                costald_volume(tc, 2.0e-4 * k, 0.2, t).unwrap(),
                k * c,
                1e-12,
            );
        },
    );
}

#[test]
fn transport_properties_scale_with_their_documented_factors() {
    law(
        37,
        [
            (10.0, 100.0),
            (3.0, 5.0),
            (100.0, 400.0),
            (250.0, 500.0),
            (0.5, 4.0),
        ],
        |[mw, sigma, eps, t, k]| {
            let eta = chapman_enskog_viscosity(mw, sigma, eps, t).unwrap();
            let eta4 = chapman_enskog_viscosity(4.0 * mw, sigma, eps, t).unwrap();
            close("chapman enskog sqrt law", eta4, 2.0 * eta, 1e-12);
            let l = eucken_conductivity(mw, 40.0, 1.0e-5).unwrap();
            let lk = eucken_conductivity(mw, 40.0, 1.0e-5 * k).unwrap();
            close("eucken scale", lk, k * l, 1e-12);
            let m = eucken_modified_conductivity(mw, 40.0, 1.0e-5).unwrap();
            let mk = eucken_modified_conductivity(mw, 40.0, 1.0e-5 * k).unwrap();
            close("modified eucken scale", mk, k * m, 1e-12);
        },
    );
}

#[test]
fn enthalpy_of_vaporization_returns_the_reference_and_falls_with_temperature() {
    law(
        41,
        [
            (500.0, 700.0),
            (0.4, 0.8),
            (1.0e4, 5.0e4),
            (0.3, 0.4),
            (0.01, 0.1),
        ],
        |[tc, tr, h, n, dt]| {
            let t = tr * tc;
            let back = watson_enthalpy(tc, t, h, n, t).unwrap();
            close("watson reference", back, h, 1e-12);
            let hot = watson_enthalpy(tc, t, h, n, t + dt * tc).unwrap();
            assert!(hot < h, "enthalpy does not fall at {t}");
        },
    );
}

#[test]
fn group_sums_are_linear_symmetric_and_the_estimates_are_additive() {
    law(
        43,
        [
            (1.0, 5.0),
            (1.0, 5.0),
            (1.0, 100.0),
            (1.0, 100.0),
            (0.5, 3.0),
            (1.0, 50.0),
        ],
        |[n1, n2, v1, v2, k, d]| {
            let s = group_sum(&[n1, n2], &[v1, v2]).unwrap();
            close(
                "group sum order",
                group_sum(&[n2, n1], &[v2, v1]).unwrap(),
                s,
                1e-12,
            );
            close(
                "group sum scale",
                group_sum(&[k * n1, k * n2], &[v1, v2]).unwrap(),
                k * s,
                1e-12,
            );
            let scale = joback_tb(s + d).unwrap().abs() + 1.0;
            near(
                "joback tb additive",
                joback_tb(s + d).unwrap() - joback_tb(s).unwrap(),
                d,
                scale,
                1e-12,
            );
            let forms: [(&str, Calculation); 2] = [
                ("joback vc", joback_vc::<f64>),
                ("lydersen vc", lydersen_vc::<f64>),
            ];
            for (name, f) in forms {
                let step = f(s + d).unwrap() - f(s).unwrap();
                let twice = f(s + 2.0 * d).unwrap() - f(s).unwrap();
                near(
                    name,
                    twice,
                    2.0 * step,
                    f(s + 2.0 * d).unwrap().abs(),
                    1e-11,
                );
            }
        },
    );
}

#[test]
fn constantinou_gani_logarithm_laws_hold() {
    law(47, [(2.0, 30.0), (2.0, 30.0)], |[a, b]| {
        let forms: [(&str, Calculation); 3] = [
            ("cg_tb", cg_tb::<f64>),
            ("cg_tc", cg_tc::<f64>),
            ("cg_tm", cg_tm::<f64>),
        ];
        for (name, f) in forms {
            let both = f(a * b).unwrap();
            let apart = f(a).unwrap() + f(b).unwrap();
            near(name, both, apart, both.abs() + apart.abs(), 1e-11);
        }
    });
}

#[test]
fn mixture_rules_are_symmetric_scaled_and_bounded() {
    law(
        53,
        [
            (0.0, 1.0),
            (300.0, 700.0),
            (300.0, 700.0),
            (0.5, 3.0),
            (0.0, 0.2),
            (3.0, 5.0),
        ],
        |[x, ta, tb, k, kij, sigma]| {
            let tc = kay_tc(&[x, 1.0 - x], &[ta, tb]).unwrap();
            assert!(tc >= ta.min(tb) * (1.0 - 1e-12) && tc <= ta.max(tb) * (1.0 + 1e-12));
            let tck = kay_tc(&[x, 1.0 - x], &[k * ta, k * tb]).unwrap();
            close("kay scale", tck, k * tc, 1e-12);
            let swapped = kay_tc(&[1.0 - x, x], &[tb, ta]).unwrap();
            close("kay order", swapped, tc, 1e-12);
            let l1 = lorentz_sigma(sigma, k + 3.0).unwrap();
            close(
                "lorentz symmetry",
                lorentz_sigma(k + 3.0, sigma).unwrap(),
                l1,
                1e-14,
            );
            let b1 = berthelot_epsilon(ta, tb, kij).unwrap();
            close(
                "berthelot symmetry",
                berthelot_epsilon(tb, ta, kij).unwrap(),
                b1,
                1e-14,
            );
        },
    );
}

#[test]
fn a_record_gives_the_value_of_its_form() {
    law(
        59,
        [(0.5, 5.0), (0.01, 2.0), (250.0, 450.0)],
        |[a, b, t]| {
            let line = format!("invented;;1;cp;dippr100;200;500;{a:?} {b:?} 0 0 0");
            let record = parse_record(&line).unwrap().unwrap();
            let direct = dippr_100(&[a, b, 0.0, 0.0, 0.0], t).unwrap();
            assert_eq!(record_eval(&record, t).unwrap().to_bits(), direct.to_bits());
        },
    );
}
