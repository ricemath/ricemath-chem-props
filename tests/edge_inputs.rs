//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_chem_props::inverse::*;
use ricemath_chem_props::mixture::{berthelot_epsilon, kay_omega, kay_pc, kay_tc, lorentz_sigma};
use ricemath_chem_props::*;
use std::panic::catch_unwind;

// not here: batch_kernel: gives a text and has no numbers
// not here: force_scalar_kernel: switch with no numbers; it only picks the kernel
// not here: is_inchikey: takes a text only
// not here: error_kind: C and binding helper that maps an error to a code; it has no numbers
// not here: error_kind_name: C and binding helper that gives a text
// not here: note_text: C and binding helper that gives a text
// not here: version: C and binding helper that gives a text
// not here: new: constructor of Compound; it takes a text, an optional key and a whole number id

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The values of a batch when each lane is a value; the first lane error otherwise.
fn lanes(out: &[Result<f64, Error>]) -> Result<Vec<f64>, String> {
    out.iter()
        .map(|x| x.map_err(|e| format!("{e:?}")))
        .collect()
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn vapor_pressure_and_acentric() {
    sweeps! {
        antoine_pressure(a = 4.5, b = 1500.0, c = -60.0, t = 350.0) => antoine_pressure(a, b, c, t);
        antoine_temperature(a = 4.5, b = 1500.0, c = -60.0, p = 0.2) => antoine_temperature(a, b, c, p);
        wagner_pressure(a = -7.8, b = 1.6, c = -2.1, d = -2.9, tc = 560.0, pc = 4.5e6, t = 350.0)
            => wagner_pressure(&[a, b, c, d], tc, pc, t);
        wagner36_pressure(a = -7.8, b = 1.6, c = -2.1, d = -2.9, tc = 560.0, pc = 4.5e6, t = 350.0)
            => wagner36_pressure(&[a, b, c, d], tc, pc, t);
        lee_kesler_pressure(tc = 560.0, pc = 4.5e6, w = 0.2, t = 350.0) => lee_kesler_pressure(tc, pc, w, t);
        ambrose_walton_pressure(tc = 560.0, pc = 4.5e6, w = 0.2, t = 350.0) => ambrose_walton_pressure(tc, pc, w, t);
        acentric_factor(pc = 4.5e6, p = 3.0e5) => acentric_factor(pc, p);
        lee_kesler_acentric(tc = 560.0, pc = 4.5e6, tb = 350.0) => lee_kesler_acentric(tc, pc, tb);
    }
}

#[test]
fn dippr_forms() {
    sweeps! {
        dippr_100(a = 2.0, b = 0.5, c = 0.001, d = 0.0, e = 0.0, t = 350.0) => dippr_100(&[a, b, c, d, e], t);
        dippr_101(a = 2.0, b = -500.0, c = 0.2, d = 0.0, e = 1.0, t = 350.0) => dippr_101(&[a, b, c, d, e], t);
        dippr_102(a = 1.0, b = 0.5, c = 1.0, d = 1.0, t = 350.0) => dippr_102(&[a, b, c, d], t);
        dippr_104(a = 2.0, b = 100.0, c = 200.0, d = 300.0, e = 400.0, t = 350.0) => dippr_104(&[a, b, c, d, e], t);
        dippr_105(a = 1.0, b = 0.3, c = 600.0, d = 0.3, t = 350.0) => dippr_105(&[a, b, c, d], t);
        dippr_106(a = 100.0, b = 0.4, c = 0.1, d = 0.0, e = 0.0, tc = 560.0, t = 350.0)
            => dippr_106(&[a, b, c, d, e], tc, t);
        dippr_107(a = 2.0, b = 1.0, c = 300.0, d = 2.0, e = 200.0, t = 350.0) => dippr_107(&[a, b, c, d, e], t);
    }
}

#[test]
fn thermal_forms() {
    sweeps! {
        nasa7_cp_r(a = 3.0, b = 0.001, c = 1e-6, d = 0.0, e = 0.0, f = 100.0, g = 2.0, t = 350.0)
            => nasa7_cp_r(&[a, b, c, d, e, f, g], t);
        nasa7_h_rt(a = 3.0, b = 0.001, c = 1e-6, d = 0.0, e = 0.0, f = 100.0, g = 2.0, t = 350.0)
            => nasa7_h_rt(&[a, b, c, d, e, f, g], t);
        nasa7_s_r(a = 3.0, b = 0.001, c = 1e-6, d = 0.0, e = 0.0, f = 100.0, g = 2.0, t = 350.0)
            => nasa7_s_r(&[a, b, c, d, e, f, g], t);
        nasa9_cp_r(a = 100.0, b = 2.0, c = 3.0, d = 0.001, e = 1e-6, f = 0.0, g = 0.0, h = 100.0, i = 2.0, t = 350.0)
            => nasa9_cp_r(&[a, b, c, d, e, f, g, h, i], t);
        nasa9_h_rt(a = 100.0, b = 2.0, c = 3.0, d = 0.001, e = 1e-6, f = 0.0, g = 0.0, h = 100.0, i = 2.0, t = 350.0)
            => nasa9_h_rt(&[a, b, c, d, e, f, g, h, i], t);
        nasa9_s_r(a = 100.0, b = 2.0, c = 3.0, d = 0.001, e = 1e-6, f = 0.0, g = 0.0, h = 100.0, i = 2.0, t = 350.0)
            => nasa9_s_r(&[a, b, c, d, e, f, g, h, i], t);
        shomate_cp(a = 30.0, b = 1.0, c = 2.0, d = 3.0, e = 0.1, f = 4.0, g = 5.0, h = 6.0, t = 350.0)
            => shomate_cp(&[a, b, c, d, e, f, g, h], t);
        shomate_enthalpy(a = 30.0, b = 1.0, c = 2.0, d = 3.0, e = 0.1, f = 4.0, g = 5.0, h = 6.0, t = 350.0)
            => shomate_enthalpy(&[a, b, c, d, e, f, g, h], t);
        shomate_entropy(a = 30.0, b = 1.0, c = 2.0, d = 3.0, e = 0.1, f = 4.0, g = 5.0, h = 6.0, t = 350.0)
            => shomate_entropy(&[a, b, c, d, e, f, g, h], t);
    }
}

#[test]
fn density_transport_vaporization() {
    sweeps! {
        rackett_volume(tc = 560.0, pc = 4.5e6, z = 0.27, t = 350.0) => rackett_volume(tc, pc, z, t);
        rackett_volume_ref(tc = 560.0, z = 0.27, tr = 300.0, vr = 1e-4, t = 350.0) => rackett_volume_ref(tc, z, tr, vr, t);
        costald_volume(tc = 560.0, vs = 2e-4, w = 0.2, t = 350.0) => costald_volume(tc, vs, w, t);
        letsou_stiel_viscosity(tc = 560.0, pc = 4.5e6, w = 0.2, mw = 44.0, t = 350.0)
            => letsou_stiel_viscosity(tc, pc, w, mw, t);
        chapman_enskog_viscosity(mw = 44.0, s = 3.5, e = 200.0, t = 350.0) => chapman_enskog_viscosity(mw, s, e, t);
        sato_riedel_conductivity(tc = 560.0, tb = 300.0, mw = 44.0, t = 350.0) => sato_riedel_conductivity(tc, tb, mw, t);
        eucken_conductivity(mw = 44.0, cv = 350.0, eta = 1e-5) => eucken_conductivity(mw, cv, eta);
        eucken_modified_conductivity(mw = 44.0, cv = 350.0, eta = 1e-5) => eucken_modified_conductivity(mw, cv, eta);
        watson_enthalpy(tc = 560.0, tr = 300.0, hr = 30000.0, n = 0.38, t = 350.0) => watson_enthalpy(tc, tr, hr, n, t);
        pitzer_enthalpy(tc = 560.0, w = 0.2, t = 350.0) => pitzer_enthalpy(tc, w, t);
        riedel_enthalpy(tc = 560.0, pc = 4.5e6, tb = 350.0) => riedel_enthalpy(tc, pc, tb);
        chen_enthalpy(tc = 560.0, pc = 4.5e6, tb = 350.0) => chen_enthalpy(tc, pc, tb);
    }
}

#[test]
fn group_estimates() {
    sweeps! {
        joback_tb(s = 350.0) => joback_tb(s);
        joback_tm(s = 350.0) => joback_tm(s);
        joback_tc(tb = 350.0, s = 0.2) => joback_tc(tb, s);
        joback_pc(n = 17.0, s = 0.01) => joback_pc(n, s);
        joback_vc(s = 350.0) => joback_vc(s);
        joback_hf(s = 350.0) => joback_hf(s);
        joback_gf(s = 350.0) => joback_gf(s);
        joback_hvap(s = 350.0) => joback_hvap(s);
        joback_hfus(s = 350.0) => joback_hfus(s);
        joback_cp(a = 30.0, b = 0.1, c = 0.001, d = 1e-6, t = 350.0) => joback_cp(&[a, b, c, d], t);
        joback_viscosity(mw = 44.0, a = 500.0, b = -10.0, t = 350.0) => joback_viscosity(mw, &[a, b], t);
        lydersen_tc(tb = 350.0, s = 0.2) => lydersen_tc(tb, s);
        lydersen_pc(mw = 350.0, s = 0.2) => lydersen_pc(mw, s);
        lydersen_vc(s = 350.0) => lydersen_vc(s);
        cg_tc(s = 3.5) => cg_tc(s);
        cg_pc(s = 3.5) => cg_pc(s);
        cg_vc(s = 3.5) => cg_vc(s);
        cg_tb(s = 3.5) => cg_tb(s);
        cg_tm(s = 3.5) => cg_tm(s);
        cg_omega(s = 3.5) => cg_omega(s);
        group_sum(n1 = 1.0, n2 = 2.0, v1 = 350.0, v2 = 3.0) => group_sum(&[n1, n2], &[v1, v2]);
    }
}

#[test]
fn mixture_rules() {
    sweeps! {
        lorentz_sigma(a = 3.5, b = 4.0) => lorentz_sigma(a, b);
        berthelot_epsilon(a = 350.0, b = 200.0, k = 0.1) => berthelot_epsilon(a, b, k);
        kay_tc(x1 = 0.25, x2 = 0.75, a = 350.0, b = 600.0) => kay_tc(&[x1, x2], &[a, b]);
        kay_pc(x1 = 0.25, x2 = 0.75, a = 350.0, b = 600.0) => kay_pc(&[x1, x2], &[a, b]);
        kay_omega(x1 = 0.25, x2 = 0.75, a = 0.3, b = 0.2) => kay_omega(&[x1, x2], &[a, b]);
    }
}

#[test]
fn inverse_functions() {
    let w = [-7.8, 1.6, -2.1, -2.9];
    let t = 350.0;
    let pw = wagner_pressure(&w, 560.0, 4.5e6, t).unwrap();
    let pw36 = wagner36_pressure(&w, 560.0, 4.5e6, t).unwrap();
    sweeps! {
        wagner_temperature(a = w[0], b = w[1], c = w[2], d = w[3], tc = 560.0, pc = 4.5e6, p = pw, lo = 250.0, hi = 450.0)
            => wagner_temperature(&[a, b, c, d], tc, pc, p, lo, hi);
        wagner36_temperature(a = w[0], b = w[1], c = w[2], d = w[3], tc = 560.0, pc = 4.5e6, p = pw36, lo = 250.0, hi = 450.0)
            => wagner36_temperature(&[a, b, c, d], tc, pc, p, lo, hi);
    }
    let c100 = [2.0, 0.5, 0.0, 0.0, 0.0];
    let y100 = dippr_100(&c100, t).unwrap();
    let c101 = [2.0, -500.0, 0.2, 0.0, 1.0];
    let y101 = dippr_101(&c101, t).unwrap();
    let c102 = [1.0, 0.5, 1.0, 1.0];
    let y102 = dippr_102(&c102, t).unwrap();
    let c104 = [2.0, 100.0, 200.0, 300.0, 400.0];
    let y104 = dippr_104(&c104, t).unwrap();
    let c105 = [1.0, 0.3, 600.0, 0.3];
    let y105 = dippr_105(&c105, t).unwrap();
    let c106 = [100.0, 0.4, 0.1, 0.0, 0.0];
    let y106 = dippr_106(&c106, 560.0, t).unwrap();
    let c107 = [2.0, 1.0, 300.0, 2.0, 200.0];
    let y107 = dippr_107(&c107, t).unwrap();
    sweeps! {
        dippr_100_temperature(a = c100[0], b = c100[1], c = c100[2], d = c100[3], e = c100[4], y = y100, lo = 250.0, hi = 450.0)
            => dippr_100_temperature(&[a, b, c, d, e], y, lo, hi);
        dippr_101_temperature(a = c101[0], b = c101[1], c = c101[2], d = c101[3], e = c101[4], y = y101, lo = 250.0, hi = 450.0)
            => dippr_101_temperature(&[a, b, c, d, e], y, lo, hi);
        dippr_102_temperature(a = c102[0], b = c102[1], c = c102[2], d = c102[3], y = y102, lo = 250.0, hi = 450.0)
            => dippr_102_temperature(&[a, b, c, d], y, lo, hi);
        dippr_104_temperature(a = c104[0], b = c104[1], c = c104[2], d = c104[3], e = c104[4], y = y104, lo = 250.0, hi = 450.0)
            => dippr_104_temperature(&[a, b, c, d, e], y, lo, hi);
        dippr_105_temperature(a = c105[0], b = c105[1], c = c105[2], d = c105[3], y = y105, lo = 250.0, hi = 450.0)
            => dippr_105_temperature(&[a, b, c, d], y, lo, hi);
        dippr_106_temperature(a = c106[0], b = c106[1], c = c106[2], d = c106[3], e = c106[4], tc = 560.0, y = y106, lo = 250.0, hi = 450.0)
            => dippr_106_temperature(&[a, b, c, d, e], tc, y, lo, hi);
        dippr_107_temperature(a = c107[0], b = c107[1], c = c107[2], d = c107[3], e = c107[4], y = y107, lo = 250.0, hi = 450.0)
            => dippr_107_temperature(&[a, b, c, d, e], y, lo, hi);
    }
}

#[test]
fn record_and_batch_calls() {
    let base = parse_record("invented;;1;cp;dippr100;200;500;2 0.5 0 0 0")
        .unwrap()
        .unwrap();
    sweeps! {
        record_eval(a = 2.0, b = 0.5, c = 0.0, lo = 200.0, hi = 500.0, t = 350.0) => {
            let mut r = base;
            r.coefficients[..3].copy_from_slice(&[a, b, c]);
            r.tmin = lo;
            r.tmax = hi;
            record_eval(&r, t)
        };
        dippr_100_batch(a = 2.0, b = 0.5, c = 0.001, t1 = 300.0, t2 = 400.0) => {
            let mut out = [Ok(0.0); 2];
            dippr_100_batch(&[a, b, c, 0.0, 0.0], &[t1, t2], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| lanes(&out))
        };
        nasa7_cp_r_batch(a = 3.0, b = 0.001, c = 1e-6, t1 = 300.0, t2 = 400.0) => {
            let mut out = [Ok(0.0); 2];
            nasa7_cp_r_batch(&[a, b, c, 0.0, 0.0, 100.0, 2.0], &[t1, t2], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| lanes(&out))
        };
        shomate_cp_batch(a = 30.0, b = 1.0, c = 2.0, t1 = 300.0, t2 = 400.0) => {
            let mut out = [Ok(0.0); 2];
            shomate_cp_batch(&[a, b, c, 3.0, 0.1, 4.0, 5.0, 6.0], &[t1, t2], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| lanes(&out))
        };
    }
}

#[test]
fn parse_record_takes_special_numbers_in_text() {
    for x in [
        "NaN",
        "inf",
        "-inf",
        "1e999",
        "-0",
        "5e-324",
        "1.7976931348623157e308",
    ] {
        for line in [
            format!("invented;;1;cp;dippr100;{x};500;2 0.5 0 0 0"),
            format!("invented;;1;cp;dippr100;200;{x};2 0.5 0 0 0"),
            format!("invented;;1;cp;dippr100;200;500;{x} 0.5 0 0 0"),
            format!("invented;;{x};cp;dippr100;200;500;2 0.5 0 0 0"),
        ] {
            let result =
                catch_unwind(|| parse_record(&line).map(|r| r.map(|r| record_eval(&r, 300.0_f64))));
            let result = result.unwrap_or_else(|_| panic!("panic in parse_record({line})"));
            if let Ok(Some(Ok(value))) = result {
                assert!(!value.is_nan(), "parse_record({line}) gave NaN");
            }
        }
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let none: [f64; 0] = [];
    let name = "lists";
    run(name, &[], || group_sum(&none, &none));
    run(name, &[], || group_sum(&[1.0], &none));
    run(name, &[], || group_sum(&none, &[1.0]));
    run(name, &[], || group_sum(&[1.0, 2.0], &[1.0]));
    for f in [kay_tc::<f64>, kay_pc::<f64>, kay_omega::<f64>] {
        run(name, &[], || f(&none, &none));
        run(name, &[], || f(&[1.0], &none));
        run(name, &[], || f(&none, &[1.0]));
        run(name, &[], || f(&[0.5, 0.5], &[300.0]));
        run(name, &[], || f(&[0.5], &[300.0, 400.0]));
    }
    let c = [2.0, 0.5, 0.001, 0.0, 0.0];
    let a7 = [3.0, 0.001, 1e-6, 0.0, 0.0, 100.0, 2.0];
    let c8 = [30.0, 1.0, 2.0, 3.0, 0.1, 4.0, 5.0, 6.0];
    for (n_in, n_out) in [(0, 0), (0, 1), (1, 0), (3, 2), (2, 3)] {
        let t = vec![300.0; n_in];
        let mut out = vec![Ok(0.0); n_out];
        run(name, &[], || {
            dippr_100_batch(&c, &t, &mut out).map(|()| out.clone())
        });
        run(name, &[], || {
            nasa7_cp_r_batch(&a7, &t, &mut out).map(|()| out.clone())
        });
        run(name, &[], || {
            shomate_cp_batch(&c8, &t, &mut out).map(|()| out.clone())
        });
    }
    for line in [
        "",
        "#",
        ";;;;;;;",
        "a;b;c",
        "invented;;1;cp;dippr100;200;500;",
        "invented;;1;cp;dippr100;200;500;1 2 3 4 5 6 7 8 9 10",
    ] {
        run(name, &[], || parse_record(line));
    }
}
