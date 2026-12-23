//! Tests of the `_u` and `_propagate` forms of `constantinou_gani`, `density` and `joback`.

use ricemath_chem_props::constantinou_gani::*;
use ricemath_chem_props::density::*;
use ricemath_chem_props::joback::*;
use ricemath_chem_props::loader::{
    parse_record, record_eval, record_eval_propagate, record_eval_u,
};
use ricemath_chem_props::lydersen::*;
use ricemath_chem_props::mixture::*;
use ricemath_chem_props::transport::*;
use ricemath_chem_props::uncertain::{Measured, UncertainError};
use ricemath_chem_props::vapor::*;
use ricemath_chem_props::vapor_cs::*;
use ricemath_chem_props::vaporization::*;

/// The invented records of the reference: the form name and the text of its coefficients.
const RECORDS: [(&str, &str); 12] = [
    ("antoine", "250;450;5.0 1200.0 -40.0"),
    ("wagner25", "250;560;-7.5 1.6 -2.5 -3.0 560 4.5e6"),
    ("wagner36", "250;560;-7.5 1.6 -2.5 -3.0 560 4.5e6"),
    ("dippr100", "200;800;2 0.5 1e-3 1e-6 1e-9"),
    ("dippr101", "200;800;20 -2000 -1.5 1e-5 2"),
    ("dippr102", "200;800;1e-6 0.8 100 1000"),
    ("dippr104", "200;800;0.1 -50 1e6 -1e18 1e20"),
    ("dippr105", "200;600;100 0.25 600 0.28"),
    ("dippr106", "200;500;5e4 0.38 0.1 -0.05 0.02 500"),
    ("dippr107", "200;800;29000 90000 2000 60000 900"),
    ("nasa7", "200;1000;3.5 1e-3 -2e-7 1e-10 -1e-14 0 0"),
    ("shomate", "200;1000;25 50 -20 5 0.1 0 0 0"),
];

/// The record of a form; the text is leaked, which a test may do.
fn record(form: &str) -> ricemath_chem_props::loader::Record<'static> {
    let line: &'static str = Box::leak(record_line(form).into_boxed_str());
    parse_record(line).unwrap().unwrap()
}

fn record_line(form: &str) -> String {
    let body = RECORDS
        .iter()
        .find(|r| r.0 == form)
        .map_or("", |r| r.1);
    let mut parts = body.splitn(3, ';');
    let (lo, hi, c) = (
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
    );
    format!("example;;;p;{form};{lo};{hi};{c}")
}

const REFERENCE: &str = include_str!("data/uncertain_reference.tsv");

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300)
}

/// Gradient and value of the `_propagate` form for a function name and its inputs.
#[expect(clippy::cognitive_complexity, reason = "one flat table of function names")]
fn propagate(name: &str, x: &[f64]) -> Option<(f64, Vec<f64>)> {
    macro_rules! one {
        ($f:ident) => {{
            let p = $f([x[0]], [0.0], None).ok()?;
            (p.output.value, p.gradient.to_vec())
        }};
    }
    macro_rules! many {
        ($f:ident, $($i:expr),+) => {{
            let p = $f([$(x[$i]),+], [$(0.0 * x[$i]),+], None).ok()?;
            (p.output.value, p.gradient.to_vec())
        }};
    }
    Some(match name {
        "cg_tc" => one!(cg_tc_propagate),
        "cg_pc" => one!(cg_pc_propagate),
        "cg_vc" => one!(cg_vc_propagate),
        "cg_tb" => one!(cg_tb_propagate),
        "cg_tm" => one!(cg_tm_propagate),
        "cg_omega" => one!(cg_omega_propagate),
        "joback_tb" => one!(joback_tb_propagate),
        "joback_tm" => one!(joback_tm_propagate),
        "joback_tc" => many!(joback_tc_propagate, 0, 1),
        "joback_pc" => many!(joback_pc_propagate, 0, 1),
        "rackett_volume" => many!(rackett_volume_propagate, 0, 1, 2, 3),
        "rackett_volume_ref" => many!(rackett_volume_ref_propagate, 0, 1, 2, 3, 4),
        "costald_volume" => many!(costald_volume_propagate, 0, 1, 2, 3),
        "joback_vc" => one!(joback_vc_propagate),
        "joback_hf" => one!(joback_hf_propagate),
        "joback_gf" => one!(joback_gf_propagate),
        "joback_hvap" => one!(joback_hvap_propagate),
        "joback_hfus" => one!(joback_hfus_propagate),
        "lydersen_tc" => many!(lydersen_tc_propagate, 0, 1),
        "lydersen_pc" => many!(lydersen_pc_propagate, 0, 1),
        "lydersen_vc" => one!(lydersen_vc_propagate),
        "lorentz_sigma" => many!(lorentz_sigma_propagate, 0, 1),
        "berthelot_epsilon" => many!(berthelot_epsilon_propagate, 0, 1, 2),
        "letsou_stiel_viscosity" => many!(letsou_stiel_viscosity_propagate, 0, 1, 2, 3, 4),
        "chapman_enskog_viscosity" => many!(chapman_enskog_viscosity_propagate, 0, 1, 2, 3),
        "sato_riedel_conductivity" => many!(sato_riedel_conductivity_propagate, 0, 1, 2, 3),
        "eucken_conductivity" => many!(eucken_conductivity_propagate, 0, 1, 2),
        "eucken_modified_conductivity" => many!(eucken_modified_conductivity_propagate, 0, 1, 2),
        "antoine_pressure" => many!(antoine_pressure_propagate, 0, 1, 2, 3),
        "antoine_temperature" => many!(antoine_temperature_propagate, 0, 1, 2, 3),
        "lee_kesler_pressure" => many!(lee_kesler_pressure_propagate, 0, 1, 2, 3),
        "ambrose_walton_pressure" => many!(ambrose_walton_pressure_propagate, 0, 1, 2, 3),
        "acentric_factor" => many!(acentric_factor_propagate, 0, 1),
        "lee_kesler_acentric" => many!(lee_kesler_acentric_propagate, 0, 1, 2),
        "watson_enthalpy" => many!(watson_enthalpy_propagate, 0, 1, 2, 3, 4),
        "pitzer_enthalpy" => many!(pitzer_enthalpy_propagate, 0, 1, 2),
        "riedel_enthalpy" => many!(riedel_enthalpy_propagate, 0, 1, 2),
        "chen_enthalpy" => many!(chen_enthalpy_propagate, 0, 1, 2),
        _ => {
            let form = name.strip_prefix("record_eval_")?;
            let line = record_line(form);
            let rec = parse_record(&line).ok()??;
            let p = record_eval_propagate(&rec, [x[0]], [0.0], None).ok()?;
            (p.output.value, p.gradient.to_vec())
        }
    })
}

#[test]
fn reference_tsv_replay() {
    let mut rows = 0;
    for line in REFERENCE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let n: usize = f[1].parse().unwrap();
        let x: Vec<f64> = f[2..2 + n].iter().map(|v| v.parse().unwrap()).collect();
        let value: f64 = f[2 + n].parse().unwrap();
        let base = f[0]
            .strip_suffix("_propagate")
            .or_else(|| f[0].strip_suffix("_u"))
            .unwrap_or(f[0]);
        let (v, g) = propagate(base, &x).unwrap_or_else(|| panic!("{} {:?}", f[0], x));
        assert!(close(v, value, 1e-9), "{} value {v} {value}", f[0]);
        for (k, gk) in g.iter().enumerate() {
            let want: f64 = f[3 + n + k].parse().unwrap();
            assert!(close(*gk, want, 1e-9), "{} grad {k}: {gk} {want}", f[0]);
        }
        rows += 1;
    }
    assert_eq!(rows, 206);
}

#[test]
fn value_bits_and_exact_inputs() {
    for sd in [0.0, 0.01] {
        let m = |v: f64| Measured::new(v, sd * v.abs()).unwrap();
        let r = cg_omega_u(m(2.0)).unwrap();
        assert_eq!(r.value.to_bits(), cg_omega(2.0_f64).unwrap().to_bits());
        let r = joback_pc_u(m(30.0), m(0.1)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            joback_pc(30.0_f64, 0.1).unwrap().to_bits()
        );
        let r = costald_volume_u(m(500.0), m(1e-4), m(0.3), m(300.0)).unwrap();
        let p = costald_volume(500.0_f64, 1e-4, 0.3, 300.0).unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        if sd == 0.0 {
            assert_eq!(r.std_dev, 0.0);
        } else {
            assert!(r.std_dev > 0.0);
        }
        let r32 = cg_tc_u(Measured::new(2.0_f32, 0.0).unwrap()).unwrap();
        assert_eq!(r32.value.to_bits(), cg_tc(2.0_f32).unwrap().to_bits());
    }
}

fn w(
    r: Result<ricemath_chem_props::uncertain::Uncertain<f64>, UncertainError>,
) -> Option<&'static str> {
    r.unwrap().warning.map(|w| w.input)
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn near_limit_group_sums() {
    assert_eq!(w(cg_tc_u(m(1.05, 0.05))), Some("sum"));
    assert_eq!(w(cg_tc_u(m(2.0, 0.05))), None);
    assert_eq!(w(cg_vc_u(m(0.005, 0.001))), Some("sum"));
    assert_eq!(w(cg_omega_u(m(0.05, 0.05))), Some("sum"));
    assert_eq!(w(joback_tb_u(m(-190.0, 5.0))), Some("sum"));
    assert_eq!(w(joback_tm_u(m(-120.0, 5.0))), Some("sum"));
    assert_eq!(w(joback_tc_u(m(10.0, 6.0), m(0.3, 0.0))), Some("tb"));
    assert_eq!(w(joback_pc_u(m(1.0, 0.6), m(0.0, 0.0))), Some("atoms"));
    let r = |a, b, c, d| {
        w(rackett_volume_u(
            m(a, 1.0),
            m(b, 1e4),
            m(c, 0.002),
            m(d, 1.0),
        ))
    };
    assert_eq!(r(500.0, 4e6, 0.27, 499.0), Some("t"));
    assert_eq!(r(500.0, 4e6, 0.27, 300.0), None);
    assert_eq!(r(1.5, 4e6, 0.27, 1.0), Some("tc"));
    assert_eq!(r(500.0, 1e4, 0.27, 300.0), Some("pc"));
    assert_eq!(r(500.0, 4e6, 0.001, 300.0), Some("zra"));
    let c = |a, b, d| {
        w(costald_volume_u(
            m(a, 1.0),
            m(b, 1e-6),
            m(0.3, 0.01),
            m(d, 1.0),
        ))
    };
    assert_eq!(c(500.0, 1e-4, 474.0), Some("t"));
    assert_eq!(c(500.0, 1e-4, 126.0), Some("t"));
    assert_eq!(c(500.0, 1e-4, 300.0), None);
    assert_eq!(c(500.0, 1e-6, 300.0), Some("v_star"));
    assert_eq!(c(1.0, 1e-4, 0.5), Some("tc"));
}

#[test]
fn near_limit_rackett_ref() {
    let f = |tc, zra, tr, vr, t| {
        w(rackett_volume_ref_u(
            m(tc, 1.0),
            m(zra, 0.002),
            m(tr, 0.5),
            m(vr, 1e-6),
            m(t, 1.0),
        ))
    };
    assert_eq!(f(500.0, 0.27, 499.5, 1e-4, 300.0), Some("t_ref"));
    assert_eq!(f(500.0, 0.27, 290.0, 1e-4, 499.5), Some("t"));
    assert_eq!(f(500.0, 0.27, 290.0, 1e-6, 300.0), Some("v_ref"));
    assert_eq!(f(500.0, 0.001, 290.0, 1e-4, 300.0), Some("zra"));
    assert_eq!(f(300.5, 0.27, 290.0, 1e-4, 300.0), Some("t"));
}

#[test]
fn poles_and_infinite_slopes_are_unavailable() {
    let unavailable = |e: UncertainError| matches!(e, UncertainError::Unavailable(_));
    // pole of cg_pc at sum = -0.10022
    assert!(unavailable(cg_pc_u(m(-0.1, 0.01)).unwrap_err()));
    assert_eq!(cg_pc_u(m(-0.1, 0.0)).unwrap().std_dev, 0.0);
    // zero of the denominator of joback_tc, d = 0 of joback_pc
    assert!(unavailable(
        joback_tc_u(m(400.0, 1.0), m(0.0, 0.8)).unwrap_err()
    ));
    let atoms = 10.0;
    let sum = 0.113 + 0.0032 * atoms - 0.01;
    assert!(unavailable(
        joback_pc_u(m(atoms, 0.0), m(sum, 0.01)).unwrap_err()
    ));
    // critical edge: the slope in t is infinite at t = tc
    let e =
        rackett_volume_u(m(500.0, 0.0), m(4e6, 1e4), m(0.27, 0.002), m(500.0, 1.0)).unwrap_err();
    assert!(unavailable(e));
    // exact t and tc: the derivative is not used by `_u`
    let r = rackett_volume_u(m(500.0, 0.0), m(4e6, 1e4), m(0.27, 0.002), m(500.0, 0.0)).unwrap();
    assert!(r.std_dev > 0.0);
    // `_propagate` promises the full gradient
    let e = rackett_volume_propagate([500.0, 4e6, 0.27, 500.0], [0.0; 4], None).unwrap_err();
    assert!(unavailable(e));
    // zra = 1: the output is flat, so the slope is 0
    let p = rackett_volume_propagate::<f64>([500.0, 4e6, 1.0, 500.0], [0.0; 4], None).unwrap();
    assert!(p.gradient.iter().all(|g| g.is_finite()));
}

#[test]
fn bad_std_dev_and_correlation() {
    assert!(Measured::new(1.0, -1.0).is_err());
    let e = cg_tc_propagate([2.0], [-0.1], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "sum" });
    assert!(e.to_string().contains("sum"));
    let u = [0.1, 0.1];
    let e = joback_tc_propagate([400.0, 0.3], u, Some(&[[1.0, 0.5], [0.4, 1.0]])).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    let e = joback_tc_propagate([400.0, 0.3], u, Some(&[[2.0, 0.0], [0.0, 1.0]])).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    let e = joback_tc_propagate([400.0, 0.3], u, Some(&[[1.0, 1.5], [1.5, 1.0]])).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    let plain = cg_tc_u(Measured::new(0.5_f64, 0.0).unwrap()).unwrap_err();
    assert!(matches!(plain, UncertainError::Plain(_)));
}

/// A fixed-seed generator of standard normal numbers.
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn next(&mut self) -> (f64, f64) {
        let (a, b) = (self.uniform(), self.uniform());
        let r = libm::sqrt(-2.0 * libm::log(a));
        (
            r * libm::cos(core::f64::consts::TAU * b),
            r * libm::sin(core::f64::consts::TAU * b),
        )
    }
}

/// Standard deviation of `f` over fixed-seed samples with std devs `u` and correlation `rho`
/// between the first two inputs.
fn monte_carlo(x: &[f64], u: &[f64], rho: f64, f: &dyn Fn(&[f64]) -> f64) -> f64 {
    let mut g = Normal(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut z = Vec::new();
        while z.len() < x.len() {
            let (a, b) = g.next();
            z.push(a);
            z.push(b);
        }
        if rho != 0.0 {
            z[1] = rho * z[0] + libm::sqrt(1.0 - rho * rho) * z[1];
        }
        let xs: Vec<f64> = x
            .iter()
            .zip(&u.iter().zip(&z).map(|(u, z)| u * z).collect::<Vec<_>>())
            .map(|(x, d)| x + d)
            .collect();
        let v = f(&xs);
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    libm::sqrt((s2 / f64::from(n) - mean * mean).max(0.0))
}

fn check(sd: f64, mc: f64, what: &str) {
    assert!(
        (sd - mc).abs() <= 0.03 * mc,
        "{what}: {sd} vs Monte Carlo {mc}"
    );
}

#[test]
fn monte_carlo_agreement() {
    // cg_omega
    let sd = cg_omega_u(m(2.0, 0.02)).unwrap().std_dev;
    check(
        sd,
        monte_carlo(&[2.0], &[0.02], 0.0, &|x| cg_omega(x[0]).unwrap()),
        "cg_omega",
    );
    // joback_tc
    let sd = joback_tc_u(m(400.0, 2.0), m(0.3, 0.01)).unwrap().std_dev;
    let mc = monte_carlo(&[400.0, 0.3], &[2.0, 0.01], 0.0, &|x| {
        joback_tc(x[0], x[1]).unwrap()
    });
    check(sd, mc, "joback_tc");
    // joback_pc with correlated inputs
    let p =
        joback_pc_propagate([10.0, 0.05], [0.5, 0.004], Some(&[[1.0, 0.8], [0.8, 1.0]])).unwrap();
    let mc = monte_carlo(&[10.0, 0.05], &[0.5, 0.004], 0.8, &|x| {
        joback_pc(x[0], x[1]).unwrap()
    });
    check(p.output.std_dev, mc, "joback_pc correlated");
    // rackett_volume
    let sd = rackett_volume_u(m(500.0, 2.0), m(4e6, 4e4), m(0.27, 0.002), m(300.0, 2.0))
        .unwrap()
        .std_dev;
    let mc = monte_carlo(
        &[500.0, 4e6, 0.27, 300.0],
        &[2.0, 4e4, 0.002, 2.0],
        0.0,
        &|x| rackett_volume(x[0], x[1], x[2], x[3]).unwrap(),
    );
    check(sd, mc, "rackett_volume");
    // costald_volume
    let sd = costald_volume_u(m(500.0, 2.0), m(1e-4, 1e-6), m(0.3, 0.02), m(300.0, 2.0))
        .unwrap()
        .std_dev;
    let mc = monte_carlo(
        &[500.0, 1e-4, 0.3, 300.0],
        &[2.0, 1e-6, 0.02, 2.0],
        0.0,
        &|x| costald_volume(x[0], x[1], x[2], x[3]).unwrap(),
    );
    check(sd, mc, "costald_volume");
}

/// Given any test point, when a `_u` function of this part runs, then its value has the bits of
/// the plain result, and all inputs exact give `std_dev` 0.
#[test]
#[expect(clippy::too_many_lines, reason = "one flat table of cases")]
fn part3_value_bits_and_exact_inputs() {
    for sd in [0.0, 0.001] {
        let mm = |v: f64| m(v, sd * v.abs());
        let rec = record("dippr101");
        let cases: Vec<(f64, f64, &str)> = vec![
            (
                eucken_conductivity_u(mm(44.0), mm(30.0), mm(1e-5))
                    .unwrap()
                    .value,
                eucken_conductivity(44.0, 30.0, 1e-5).unwrap(),
                "eucken",
            ),
            (
                eucken_modified_conductivity_u(mm(44.0), mm(30.0), mm(1e-5))
                    .unwrap()
                    .value,
                eucken_modified_conductivity(44.0, 30.0, 1e-5).unwrap(),
                "eucken_modified",
            ),
            (
                antoine_pressure_u(mm(5.0), mm(1200.0), mm(-40.0), mm(350.0))
                    .unwrap()
                    .value,
                antoine_pressure(5.0, 1200.0, -40.0, 350.0).unwrap(),
                "antoine_pressure",
            ),
            (
                antoine_temperature_u(mm(5.0), mm(1200.0), mm(-40.0), mm(1e3))
                    .unwrap()
                    .value,
                antoine_temperature(5.0, 1200.0, -40.0, 1e3).unwrap(),
                "antoine_temperature",
            ),
            (
                lee_kesler_pressure_u(mm(560.0), mm(4.5e6), mm(0.35), mm(300.0))
                    .unwrap()
                    .value,
                lee_kesler_pressure(560.0, 4.5e6, 0.35, 300.0).unwrap(),
                "lee_kesler_pressure",
            ),
            (
                ambrose_walton_pressure_u(mm(560.0), mm(4.5e6), mm(0.35), mm(300.0))
                    .unwrap()
                    .value,
                ambrose_walton_pressure(560.0, 4.5e6, 0.35, 300.0).unwrap(),
                "ambrose_walton_pressure",
            ),
            (
                acentric_factor_u(mm(4.5e6), mm(5e5)).unwrap().value,
                acentric_factor(4.5e6, 5e5).unwrap(),
                "acentric_factor",
            ),
            (
                lee_kesler_acentric_u(mm(640.0), mm(3.2e6), mm(400.0))
                    .unwrap()
                    .value,
                lee_kesler_acentric(640.0, 3.2e6, 400.0).unwrap(),
                "lee_kesler_acentric",
            ),
            (
                watson_enthalpy_u(mm(560.0), mm(350.0), mm(3e4), mm(0.38), mm(300.0))
                    .unwrap()
                    .value,
                watson_enthalpy(560.0, 350.0, 3e4, 0.38, 300.0).unwrap(),
                "watson",
            ),
            (
                pitzer_enthalpy_u(mm(560.0), mm(0.35), mm(300.0))
                    .unwrap()
                    .value,
                pitzer_enthalpy(560.0, 0.35, 300.0).unwrap(),
                "pitzer",
            ),
            (
                riedel_enthalpy_u(mm(560.0), mm(4.5e6), mm(350.0))
                    .unwrap()
                    .value,
                riedel_enthalpy(560.0, 4.5e6, 350.0).unwrap(),
                "riedel",
            ),
            (
                chen_enthalpy_u(mm(560.0), mm(4.5e6), mm(350.0))
                    .unwrap()
                    .value,
                chen_enthalpy(560.0, 4.5e6, 350.0).unwrap(),
                "chen",
            ),
            (
                record_eval_u(&rec, mm(300.0)).unwrap().value,
                record_eval(&rec, 300.0_f64).unwrap(),
                "record_eval",
            ),
        ];
        for (a, b, name) in cases {
            assert_eq!(a.to_bits(), b.to_bits(), "{name}");
        }
        let r = pitzer_enthalpy_u(mm(560.0), mm(0.35), mm(300.0)).unwrap();
        assert_eq!(r.std_dev == 0.0, sd == 0.0);
    }
    let e = Measured::new(44.0_f32, 0.0).unwrap();
    let r32 = eucken_conductivity_u(e, Measured::exact(30.0), Measured::exact(1e-5)).unwrap();
    assert_eq!(
        r32.value.to_bits(),
        eucken_conductivity(44.0_f32, 30.0, 1e-5).unwrap().to_bits()
    );
    assert_eq!(r32.std_dev, 0.0);
}

/// Given a nominal point within 2 standard deviations of an input limit, when the `_u` function
/// runs, then the result has the `near_limit` warning that names the input.
#[test]
#[expect(clippy::too_many_lines, clippy::cognitive_complexity, reason = "one flat list of asserts")]
fn part3_near_limit() {
    assert_eq!(
        w(eucken_conductivity_u(
            m(44.0, 30.0),
            m(30.0, 0.5),
            m(1e-5, 1e-7)
        )),
        Some("mw")
    );
    assert_eq!(
        w(eucken_conductivity_u(
            m(44.0, 0.1),
            m(30.0, 0.5),
            m(1e-5, 1e-7)
        )),
        None
    );
    assert_eq!(
        w(eucken_modified_conductivity_u(
            m(44.0, 0.1),
            m(30.0, 20.0),
            m(1e-5, 1e-7)
        )),
        Some("cv")
    );
    assert_eq!(
        w(antoine_pressure_u(
            m(5.0, 0.0),
            m(1200.0, 0.0),
            m(-40.0, 0.0),
            m(41.0, 0.6)
        )),
        Some("t")
    );
    assert_eq!(
        w(antoine_pressure_u(
            m(5.0, 0.01),
            m(1200.0, 5.0),
            m(-40.0, 0.5),
            m(350.0, 0.5)
        )),
        None
    );
    assert_eq!(
        w(antoine_temperature_u(
            m(5.0, 0.01),
            m(1200.0, 5.0),
            m(-40.0, 0.5),
            m(1e3, 600.0)
        )),
        Some("p")
    );
    assert_eq!(
        w(antoine_temperature_u(
            m(5.0, 0.01),
            m(1200.0, 700.0),
            m(-40.0, 0.5),
            m(1e3, 10.0)
        )),
        Some("b")
    );
    for f in [
        lee_kesler_pressure_u::<f64>,
        ambrose_walton_pressure_u::<f64>,
    ] {
        assert_eq!(
            w(f(
                m(560.0, 1.0),
                m(4.5e6, 1e4),
                m(0.35, 0.01),
                m(559.0, 1.0)
            )),
            Some("t")
        );
        assert_eq!(
            w(f(
                m(560.0, 1.0),
                m(4.5e6, 1e4),
                m(0.35, 0.01),
                m(300.0, 1.0)
            )),
            None
        );
        assert_eq!(
            w(f(
                m(560.0, 1.0),
                m(4.5e6, 3e6),
                m(0.35, 0.01),
                m(300.0, 1.0)
            )),
            Some("pc")
        );
    }
    assert_eq!(
        w(acentric_factor_u(m(4.5e6, 1e4), m(5e5, 3e5))),
        Some("psat")
    );
    assert_eq!(
        w(lee_kesler_acentric_u(
            m(640.0, 1.0),
            m(3.2e6, 3e6),
            m(400.0, 1.0)
        )),
        Some("pc")
    );
    assert_eq!(
        w(lee_kesler_acentric_u(
            m(640.0, 1.0),
            m(3.2e6, 1e4),
            m(400.0, 1.0)
        )),
        None
    );
    assert_eq!(
        w(watson_enthalpy_u(
            m(560.0, 1.0),
            m(350.0, 0.5),
            m(3e4, 100.0),
            m(0.38, 0.01),
            m(559.0, 1.0)
        )),
        Some("t")
    );
    assert_eq!(
        w(watson_enthalpy_u(
            m(560.0, 1.0),
            m(559.5, 0.5),
            m(3e4, 100.0),
            m(0.38, 0.01),
            m(300.0, 1.0)
        )),
        Some("t_ref")
    );
    assert_eq!(
        w(pitzer_enthalpy_u(
            m(560.0, 1.0),
            m(0.35, 0.01),
            m(559.0, 1.0)
        )),
        Some("t")
    );
    assert_eq!(
        w(riedel_enthalpy_u(
            m(560.0, 1.0),
            m(2.0e6, 1.2e6),
            m(350.0, 1.0)
        )),
        Some("pc")
    );
    assert_eq!(
        w(chen_enthalpy_u(m(560.0, 1.0), m(4.5e6, 1e4), m(559.0, 1.0))),
        Some("tb")
    );
    assert_eq!(
        w(chen_enthalpy_u(m(560.0, 1.0), m(4.5e6, 1e4), m(350.0, 1.0))),
        None
    );
    let rec = record("dippr105");
    assert_eq!(
        record_eval_u(&rec, m(599.0, 1.0))
            .unwrap()
            .warning
            .map(|x| x.input),
        Some("t")
    );
    assert_eq!(
        record_eval_u(&rec, m(210.0, 6.0))
            .unwrap()
            .warning
            .map(|x| x.input),
        Some("t")
    );
    assert_eq!(record_eval_u(&rec, m(400.0, 1.0)).unwrap().warning, None);
}

/// Given a pole within 2 standard deviations, or an infinite slope with an uncertain input, when
/// the function runs, then the output is unavailable; an exact input gives `std_dev` 0; the plain
/// error stays an error.
#[test]
fn part3_poles_and_no_slope() {
    let unavailable = |e: UncertainError| matches!(e, UncertainError::Unavailable(_));
    assert!(unavailable(
        antoine_temperature_u(m(3.01, 0.01), m(1200.0, 1.0), m(-40.0, 0.5), m(1e3, 1.0))
            .unwrap_err()
    ));
    assert!(unavailable(
        riedel_enthalpy_u(m(1000.0, 0.0), m(4.5e6, 1e4), m(929.0, 1.0)).unwrap_err()
    ));
    assert!(riedel_enthalpy_u(m(1000.0, 0.0), m(4.5e6, 1e4), m(929.0, 0.0)).is_ok());
    assert!(riedel_enthalpy_propagate([1000.0, 4.5e6, 929.0], [0.0; 3], None).is_ok());
    // dippr105 at t = C: the slope for t is infinite
    let rec = record("dippr105");
    assert!(unavailable(record_eval_u(&rec, m(600.0, 1.0)).unwrap_err()));
    assert_eq!(record_eval_u(&rec, m(600.0, 0.0)).unwrap().std_dev, 0.0);
    assert!(unavailable(
        record_eval_propagate(&rec, [600.0], [0.0], None).unwrap_err()
    ));
    // the plain error stays an error
    // at t = tc the slope of Pitzer is infinite: unavailable with an uncertain input, std_dev 0 with exact inputs
    assert!(unavailable(
        pitzer_enthalpy_u(m(560.0, 1.0), m(0.35, 0.01), m(560.0, 0.1)).unwrap_err()
    ));
    assert_eq!(
        pitzer_enthalpy_u(m(560.0, 0.0), m(0.35, 0.0), m(560.0, 0.0))
            .unwrap()
            .std_dev,
        0.0
    );
    // f1(tb / tc) has its zero at tb = tc: a pole within 2 standard deviations of it
    assert!(unavailable(
        lee_kesler_acentric_u(m(640.0, 1.0), m(3.2e6, 1e4), m(639.0, 1.0)).unwrap_err()
    ));
    assert!(matches!(
        pitzer_enthalpy_u(m(560.0, 1.0), m(0.35, 0.01), m(561.0, 0.1)).unwrap_err(),
        UncertainError::Plain(_)
    ));
    assert!(matches!(
        antoine_pressure_u(m(5.0, 0.0), m(1200.0, 0.0), m(-40.0, 0.0), m(30.0, 1.0)).unwrap_err(),
        UncertainError::Plain(_)
    ));
    assert!(matches!(
        record_eval_u(&rec, m(100.0, 1.0)).unwrap_err(),
        UncertainError::Plain(_)
    ));
}

/// Given a bad `std_dev` or a bad matrix, when a `_propagate` form runs, then an error.
#[test]
fn part3_bad_std_dev_and_correlation() {
    let e = watson_enthalpy_propagate(
        [560.0, 350.0, 3e4, 0.38, 300.0],
        [1.0, 0.5, 100.0, f64::NAN, 0.5],
        None,
    )
    .unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "n" });
    let e = acentric_factor_propagate([4.5e6, 5e5], [-1.0, 0.0], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "pc" });
    assert!(matches!(
        chen_enthalpy_propagate(
            [560.0, 4.5e6, 350.0],
            [1.0, 1e4, 0.5],
            Some(&[[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]])
        )
        .unwrap_err(),
        UncertainError::BadCorrelation { .. }
    ));
    assert!(matches!(
        eucken_conductivity_propagate(
            [44.0, 30.0, 1e-5],
            [0.1, 0.5, 1e-7],
            Some(&[[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
        )
        .unwrap_err(),
        UncertainError::BadCorrelation { .. }
    ));
    let rec = record("dippr100");
    assert_eq!(
        record_eval_propagate(&rec, [300.0], [-1.0], None).unwrap_err(),
        UncertainError::BadStdDev { input: "t" }
    );
    assert!(record_eval_propagate(&rec, [300.0], [1.0], Some(&[[0.5]])).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
}

/// Given 5 functions of this part, when `std_dev` is compared with a fixed-seed Monte Carlo run
/// through the plain function (one with correlated inputs), then they agree.
#[test]
fn part3_monte_carlo() {
    let sd = eucken_conductivity_u(m(44.0, 0.5), m(30.0, 1.0), m(1e-5, 2e-7))
        .unwrap()
        .std_dev;
    let mc = monte_carlo(&[44.0, 30.0, 1e-5], &[0.5, 1.0, 2e-7], 0.0, &|x| {
        eucken_conductivity(x[0], x[1], x[2]).unwrap()
    });
    check(sd, mc, "eucken");
    let sd = antoine_pressure_u(m(5.0, 0.02), m(1200.0, 10.0), m(-40.0, 1.0), m(350.0, 1.0))
        .unwrap()
        .std_dev;
    let mc = monte_carlo(
        &[5.0, 1200.0, -40.0, 350.0],
        &[0.02, 10.0, 1.0, 1.0],
        0.0,
        &|x| antoine_pressure(x[0], x[1], x[2], x[3]).unwrap(),
    );
    check(sd, mc, "antoine_pressure");
    // lee_kesler_pressure with tc and pc correlated
    let mut r = [[0.0; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][1] = 0.7;
    r[1][0] = 0.7;
    let p =
        lee_kesler_pressure_propagate([560.0, 4.5e6, 0.35, 300.0], [3.0, 1e5, 0.01, 2.0], Some(&r))
            .unwrap();
    let mc = monte_carlo(
        &[560.0, 4.5e6, 0.35, 300.0],
        &[3.0, 1e5, 0.01, 2.0],
        0.7,
        &|x| lee_kesler_pressure(x[0], x[1], x[2], x[3]).unwrap(),
    );
    check(p.output.std_dev, mc, "lee_kesler_pressure correlated");
    let sd = riedel_enthalpy_u(m(560.0, 2.0), m(4.5e6, 1e5), m(350.0, 2.0))
        .unwrap()
        .std_dev;
    let mc = monte_carlo(&[560.0, 4.5e6, 350.0], &[2.0, 1e5, 2.0], 0.0, &|x| {
        riedel_enthalpy(x[0], x[1], x[2]).unwrap()
    });
    check(sd, mc, "riedel_enthalpy");
    let rec = record("dippr101");
    let sd = record_eval_u(&rec, m(300.0, 3.0)).unwrap().std_dev;
    let mc = monte_carlo(&[300.0], &[3.0], 0.0, &|x| record_eval(&rec, x[0]).unwrap());
    check(sd, mc, "record_eval");
    let sd = watson_enthalpy_u(
        m(560.0, 2.0),
        m(350.0, 2.0),
        m(3e4, 300.0),
        m(0.38, 0.02),
        m(300.0, 2.0),
    )
    .unwrap()
    .std_dev;
    let mc = monte_carlo(
        &[560.0, 350.0, 3e4, 0.38, 300.0],
        &[2.0, 2.0, 300.0, 0.02, 2.0],
        0.0,
        &|x| watson_enthalpy(x[0], x[1], x[2], x[3], x[4]).unwrap(),
    );
    check(sd, mc, "watson_enthalpy");
}
