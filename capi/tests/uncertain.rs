//! The C calling forms of the uncertainty propagation: `_u` and `_propagate`, both precisions.
#![cfg(test)]
use c::{RmChempropsErrorDetail as Detail, RmChempropsRecord as CRecord};
use c::{RmMeasured as M, RmMeasuredOut as Out};
use core::mem::{offset_of, size_of};
use ricemath_chem_props::Float;
use ricemath_chem_props_capi as c;

type Prop = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut Out<f64>,
    *mut f64,
    *mut Detail,
) -> i32;
type Prop32 = unsafe extern "C" fn(
    *const f32,
    *const f32,
    *const f32,
    *mut Out<f32>,
    *mut f32,
    *mut Detail,
) -> i32;
type U1 = unsafe extern "C" fn(M<f64>, *mut Out<f64>, *mut Detail) -> i32;
type U2 = unsafe extern "C" fn(M<f64>, M<f64>, *mut Out<f64>, *mut Detail) -> i32;
type U3 = unsafe extern "C" fn(M<f64>, M<f64>, M<f64>, *mut Out<f64>, *mut Detail) -> i32;
type U4 = unsafe extern "C" fn(M<f64>, M<f64>, M<f64>, M<f64>, *mut Out<f64>, *mut Detail) -> i32;
type U5 =
    unsafe extern "C" fn(M<f64>, M<f64>, M<f64>, M<f64>, M<f64>, *mut Out<f64>, *mut Detail) -> i32;

#[derive(Clone, Copy)]
enum Ucall {
    A1(U1),
    A2(U2),
    A3(U3),
    A4(U4),
    A5(U5),
}

struct Entry {
    name: &'static str,
    prop: Prop,
    prop32: Prop32,
    u: Ucall,
}

macro_rules! entry {
    ($name:literal, $p:ident, $p32:ident, $arity:ident, $u:ident) => {
        Entry {
            name: $name,
            prop: c::$p,
            prop32: c::$p32,
            u: Ucall::$arity(c::$u),
        }
    };
}

static TABLE: [Entry; 38] = [
    entry!(
        "cg_tc",
        rm_chemprops_cg_tc_propagate,
        rm_chemprops_cg_tc_propagate_f32,
        A1,
        rm_chemprops_cg_tc_u
    ),
    entry!(
        "cg_pc",
        rm_chemprops_cg_pc_propagate,
        rm_chemprops_cg_pc_propagate_f32,
        A1,
        rm_chemprops_cg_pc_u
    ),
    entry!(
        "cg_vc",
        rm_chemprops_cg_vc_propagate,
        rm_chemprops_cg_vc_propagate_f32,
        A1,
        rm_chemprops_cg_vc_u
    ),
    entry!(
        "cg_tb",
        rm_chemprops_cg_tb_propagate,
        rm_chemprops_cg_tb_propagate_f32,
        A1,
        rm_chemprops_cg_tb_u
    ),
    entry!(
        "cg_tm",
        rm_chemprops_cg_tm_propagate,
        rm_chemprops_cg_tm_propagate_f32,
        A1,
        rm_chemprops_cg_tm_u
    ),
    entry!(
        "cg_omega",
        rm_chemprops_cg_omega_propagate,
        rm_chemprops_cg_omega_propagate_f32,
        A1,
        rm_chemprops_cg_omega_u
    ),
    entry!(
        "rackett_volume",
        rm_chemprops_rackett_volume_propagate,
        rm_chemprops_rackett_volume_propagate_f32,
        A4,
        rm_chemprops_rackett_volume_u
    ),
    entry!(
        "rackett_volume_ref",
        rm_chemprops_rackett_volume_ref_propagate,
        rm_chemprops_rackett_volume_ref_propagate_f32,
        A5,
        rm_chemprops_rackett_volume_ref_u
    ),
    entry!(
        "costald_volume",
        rm_chemprops_costald_volume_propagate,
        rm_chemprops_costald_volume_propagate_f32,
        A4,
        rm_chemprops_costald_volume_u
    ),
    entry!(
        "joback_tb",
        rm_chemprops_joback_tb_propagate,
        rm_chemprops_joback_tb_propagate_f32,
        A1,
        rm_chemprops_joback_tb_u
    ),
    entry!(
        "joback_tm",
        rm_chemprops_joback_tm_propagate,
        rm_chemprops_joback_tm_propagate_f32,
        A1,
        rm_chemprops_joback_tm_u
    ),
    entry!(
        "joback_tc",
        rm_chemprops_joback_tc_propagate,
        rm_chemprops_joback_tc_propagate_f32,
        A2,
        rm_chemprops_joback_tc_u
    ),
    entry!(
        "joback_pc",
        rm_chemprops_joback_pc_propagate,
        rm_chemprops_joback_pc_propagate_f32,
        A2,
        rm_chemprops_joback_pc_u
    ),
    entry!(
        "joback_vc",
        rm_chemprops_joback_vc_propagate,
        rm_chemprops_joback_vc_propagate_f32,
        A1,
        rm_chemprops_joback_vc_u
    ),
    entry!(
        "joback_hf",
        rm_chemprops_joback_hf_propagate,
        rm_chemprops_joback_hf_propagate_f32,
        A1,
        rm_chemprops_joback_hf_u
    ),
    entry!(
        "joback_gf",
        rm_chemprops_joback_gf_propagate,
        rm_chemprops_joback_gf_propagate_f32,
        A1,
        rm_chemprops_joback_gf_u
    ),
    entry!(
        "joback_hvap",
        rm_chemprops_joback_hvap_propagate,
        rm_chemprops_joback_hvap_propagate_f32,
        A1,
        rm_chemprops_joback_hvap_u
    ),
    entry!(
        "joback_hfus",
        rm_chemprops_joback_hfus_propagate,
        rm_chemprops_joback_hfus_propagate_f32,
        A1,
        rm_chemprops_joback_hfus_u
    ),
    entry!(
        "lydersen_tc",
        rm_chemprops_lydersen_tc_propagate,
        rm_chemprops_lydersen_tc_propagate_f32,
        A2,
        rm_chemprops_lydersen_tc_u
    ),
    entry!(
        "lydersen_pc",
        rm_chemprops_lydersen_pc_propagate,
        rm_chemprops_lydersen_pc_propagate_f32,
        A2,
        rm_chemprops_lydersen_pc_u
    ),
    entry!(
        "lydersen_vc",
        rm_chemprops_lydersen_vc_propagate,
        rm_chemprops_lydersen_vc_propagate_f32,
        A1,
        rm_chemprops_lydersen_vc_u
    ),
    entry!(
        "letsou_stiel_viscosity",
        rm_chemprops_letsou_stiel_viscosity_propagate,
        rm_chemprops_letsou_stiel_viscosity_propagate_f32,
        A5,
        rm_chemprops_letsou_stiel_viscosity_u
    ),
    entry!(
        "chapman_enskog_viscosity",
        rm_chemprops_chapman_enskog_viscosity_propagate,
        rm_chemprops_chapman_enskog_viscosity_propagate_f32,
        A4,
        rm_chemprops_chapman_enskog_viscosity_u
    ),
    entry!(
        "sato_riedel_conductivity",
        rm_chemprops_sato_riedel_conductivity_propagate,
        rm_chemprops_sato_riedel_conductivity_propagate_f32,
        A4,
        rm_chemprops_sato_riedel_conductivity_u
    ),
    entry!(
        "eucken_conductivity",
        rm_chemprops_eucken_conductivity_propagate,
        rm_chemprops_eucken_conductivity_propagate_f32,
        A3,
        rm_chemprops_eucken_conductivity_u
    ),
    entry!(
        "eucken_modified_conductivity",
        rm_chemprops_eucken_modified_conductivity_propagate,
        rm_chemprops_eucken_modified_conductivity_propagate_f32,
        A3,
        rm_chemprops_eucken_modified_conductivity_u
    ),
    entry!(
        "antoine_pressure",
        rm_chemprops_antoine_pressure_propagate,
        rm_chemprops_antoine_pressure_propagate_f32,
        A4,
        rm_chemprops_antoine_pressure_u
    ),
    entry!(
        "antoine_temperature",
        rm_chemprops_antoine_temperature_propagate,
        rm_chemprops_antoine_temperature_propagate_f32,
        A4,
        rm_chemprops_antoine_temperature_u
    ),
    entry!(
        "lee_kesler_pressure",
        rm_chemprops_lee_kesler_pressure_propagate,
        rm_chemprops_lee_kesler_pressure_propagate_f32,
        A4,
        rm_chemprops_lee_kesler_pressure_u
    ),
    entry!(
        "ambrose_walton_pressure",
        rm_chemprops_ambrose_walton_pressure_propagate,
        rm_chemprops_ambrose_walton_pressure_propagate_f32,
        A4,
        rm_chemprops_ambrose_walton_pressure_u
    ),
    entry!(
        "acentric_factor",
        rm_chemprops_acentric_factor_propagate,
        rm_chemprops_acentric_factor_propagate_f32,
        A2,
        rm_chemprops_acentric_factor_u
    ),
    entry!(
        "lee_kesler_acentric",
        rm_chemprops_lee_kesler_acentric_propagate,
        rm_chemprops_lee_kesler_acentric_propagate_f32,
        A3,
        rm_chemprops_lee_kesler_acentric_u
    ),
    entry!(
        "watson_enthalpy",
        rm_chemprops_watson_enthalpy_propagate,
        rm_chemprops_watson_enthalpy_propagate_f32,
        A5,
        rm_chemprops_watson_enthalpy_u
    ),
    entry!(
        "pitzer_enthalpy",
        rm_chemprops_pitzer_enthalpy_propagate,
        rm_chemprops_pitzer_enthalpy_propagate_f32,
        A3,
        rm_chemprops_pitzer_enthalpy_u
    ),
    entry!(
        "riedel_enthalpy",
        rm_chemprops_riedel_enthalpy_propagate,
        rm_chemprops_riedel_enthalpy_propagate_f32,
        A3,
        rm_chemprops_riedel_enthalpy_u
    ),
    entry!(
        "chen_enthalpy",
        rm_chemprops_chen_enthalpy_propagate,
        rm_chemprops_chen_enthalpy_propagate_f32,
        A3,
        rm_chemprops_chen_enthalpy_u
    ),
    entry!(
        "lorentz_sigma",
        rm_chemprops_lorentz_sigma_propagate,
        rm_chemprops_lorentz_sigma_propagate_f32,
        A2,
        rm_chemprops_lorentz_sigma_u
    ),
    entry!(
        "berthelot_epsilon",
        rm_chemprops_berthelot_epsilon_propagate,
        rm_chemprops_berthelot_epsilon_propagate_f32,
        A3,
        rm_chemprops_berthelot_epsilon_u
    ),
];

fn table() -> &'static [Entry] {
    &TABLE
}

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

fn record_c(form: &str) -> CRecord {
    let body = RECORDS.iter().find(|r| r.0 == form).map_or("", |r| r.1);
    let mut parts = body.splitn(3, ';');
    let (lo, hi, k) = (
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
    );
    let line = format!("example;;;p;{form};{lo};{hi};{k}");
    let mut out = CRecord::default();
    // SAFETY: the line bytes and the output are valid for this call.
    let code = unsafe {
        c::rm_chemprops_parse_record(
            line.as_ptr().cast(),
            line.len(),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    out
}

const NOTHING: Out<f64> = Out {
    value: -7.0,
    std_dev: -7.0,
    note: -7,
};

fn call(e: &Entry, x: &[f64], u: &[f64], r: Option<&[f64]>) -> (i32, Out<f64>, Vec<f64>, Detail) {
    let mut out = NOTHING;
    let mut g = vec![-7.0; x.len()];
    let mut d = Detail::default();
    let rp = r.map_or(core::ptr::null(), <[f64]>::as_ptr);
    // SAFETY: arrays have one element for each input; outputs are writable.
    let code = unsafe {
        (e.prop)(
            x.as_ptr(),
            u.as_ptr(),
            rp,
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    (code, out, g, d)
}

fn call_u(e: &Entry, x: &[f64], u: &[f64]) -> (i32, Out<f64>, Detail) {
    let m = |i: usize| M {
        value: x[i],
        std_dev: u[i],
    };
    let mut out = NOTHING;
    let mut d = Detail::default();
    let (o, p) = (&raw mut out, &raw mut d);
    let code = match e.u {
        // SAFETY: the outputs are writable.
        Ucall::A1(f) => unsafe { f(m(0), o, p) },
        // SAFETY: the outputs are writable.
        Ucall::A2(f) => unsafe { f(m(0), m(1), o, p) },
        // SAFETY: the outputs are writable.
        Ucall::A3(f) => unsafe { f(m(0), m(1), m(2), o, p) },
        // SAFETY: the outputs are writable.
        Ucall::A4(f) => unsafe { f(m(0), m(1), m(2), m(3), o, p) },
        // SAFETY: the outputs are writable.
        Ucall::A5(f) => unsafe { f(m(0), m(1), m(2), m(3), m(4), o, p) },
    };
    (code, out, d)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300)
}

fn text(d: &Detail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .map(|b| b.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8(bytes).unwrap()
}

const REFERENCE: &str = include_str!("../../tests/data/uncertain_reference.tsv");

fn rows() -> Vec<(String, Vec<f64>, f64, Vec<f64>)> {
    REFERENCE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let n: usize = f[1].parse().unwrap();
            let num = |s: &str| s.parse::<f64>().unwrap();
            (
                f[0].to_string(),
                f[2..2 + n].iter().map(|v| num(v)).collect(),
                num(f[2 + n]),
                f[3 + n..].iter().map(|v| num(v)).collect(),
            )
        })
        .collect()
}

type RecordRows = ((i32, Out<f64>, f64), (i32, Out<f64>));

/// Calls a record form through the C `_propagate` and `_u` entries.
fn record_rows(form: &str, x: f64) -> RecordRows {
    let rec = record_c(form);
    let mut out = NOTHING;
    let mut g = [-7.0];
    // SAFETY: the record, the arrays and the outputs are valid for this call.
    let a = unsafe {
        c::rm_chemprops_record_eval_propagate(
            &raw const rec,
            [x].as_ptr(),
            [0.0].as_ptr(),
            core::ptr::null(),
            &raw mut out,
            g.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    let first = (a, out, g[0]);
    let mut out2 = NOTHING;
    // SAFETY: the record and the output are valid for this call.
    let b = unsafe {
        c::rm_chemprops_record_eval_u(
            &raw const rec,
            M {
                value: x,
                std_dev: 0.0,
            },
            &raw mut out2,
            core::ptr::null_mut(),
        )
    };
    (first, (b, out2))
}

#[test]
fn reference_propagation_both_forms() {
    let t = table();
    let mut seen = 0;
    for (name, x, value, grad) in rows() {
        let zero = vec![0.0; x.len()];
        let base = name
            .strip_suffix("_propagate")
            .or_else(|| name.strip_suffix("_u"))
            .unwrap_or(&name);
        if let Some(form) = base.strip_prefix("record_eval_") {
            let ((a, o, g), (b, o2)) = record_rows(form, x[0]);
            assert_eq!((a, b), (0, 0), "{name}");
            assert!(
                close(o.value, value, 1e-9) && close(g, grad[0], 1e-9),
                "{name}"
            );
            assert_eq!(o.value.to_bits(), o2.value.to_bits(), "{name}");
            assert_eq!((o.std_dev, o.note, o2.std_dev, o2.note), (0.0, 0, 0.0, 0));
            seen += 1;
            continue;
        }
        let e = t
            .iter()
            .find(|e| e.name == base)
            .unwrap_or_else(|| panic!("{name}"));
        let (code, out, g, _) = call(e, &x, &zero, None);
        assert_eq!(code, 0, "{name}");
        assert!(close(out.value, value, 1e-9), "{name} value");
        for (gk, want) in g.iter().zip(&grad) {
            assert!(close(*gk, *want, 1e-9), "{name} gradient {gk} {want}");
        }
        assert_eq!((out.std_dev, out.note), (0.0, 0), "{name}");
        let (code_u, out_u, _) = call_u(e, &x, &zero);
        assert_eq!(code_u, 0, "{name}");
        assert_eq!(out_u.value.to_bits(), out.value.to_bits(), "{name}");
        seen += 1;
    }
    assert_eq!(seen, 206);
}

#[test]
fn single_precision_rounds_once() {
    let t = table();
    for (name, x, _, _) in rows() {
        let Some(base) = name.strip_suffix("_propagate") else {
            continue;
        };
        let Some(e) = t.iter().find(|e| e.name == base) else {
            continue;
        };
        let x32: Vec<f32> = x.iter().map(|v| f32::from_f64(*v)).collect();
        let x64: Vec<f64> = x32.iter().map(|v| f64::from(*v)).collect();
        let zero32 = vec![0.0_f32; x.len()];
        let zero = vec![0.0; x.len()];
        let mut out = Out::<f32>::default();
        let mut g = vec![0.0_f32; x.len()];
        // SAFETY: arrays have one element for each input; outputs are writable.
        let code = unsafe {
            (e.prop32)(
                x32.as_ptr(),
                zero32.as_ptr(),
                core::ptr::null(),
                &raw mut out,
                g.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        let (code64, out64, g64, _) = call(e, &x64, &zero, None);
        assert_eq!((code, code64), (0, 0), "{name}");
        assert_eq!(
            out.value.to_bits(),
            f32::from_f64(out64.value).to_bits(),
            "{name}"
        );
        for (a, b) in g.iter().zip(&g64) {
            assert_eq!(a.to_bits(), f32::from_f64(*b).to_bits(), "{name}");
        }
    }
}

fn entry_named<'a>(t: &'a [Entry], name: &str) -> &'a Entry {
    t.iter().find(|e| e.name == name).unwrap()
}

#[test]
fn correlated_variance_matches_the_pair_sum() {
    let t = table();
    let e = entry_named(t, "joback_pc");
    let x = [30.0, 0.1];
    let u = [0.4, 0.002];
    let (_, _, g, _) = call(e, &x, &[0.0, 0.0], None);
    for rho in [-0.8, 0.0, 0.5, 1.0] {
        let r = [1.0, rho, rho, 1.0];
        let (code, out, g2, _) = call(e, &x, &u, Some(&r));
        assert_eq!(code, 0);
        assert_eq!(g, g2);
        let mut var = 0.0;
        for i in 0..2 {
            for j in 0..2 {
                var += g[i] * g[j] * u[i] * u[j] * r[2 * i + j];
            }
        }
        assert!(close(out.std_dev, var.sqrt(), 1e-9), "rho {rho}");
    }
    let (_, none, _, _) = call(e, &x, &u, None);
    let (_, ident, _, _) = call(e, &x, &u, Some(&[1.0, 0.0, 0.0, 1.0]));
    assert_eq!(none.std_dev.to_bits(), ident.std_dev.to_bits());
    let (c_u, via_u, _) = call_u(e, &x, &u);
    assert_eq!((c_u, via_u.std_dev.to_bits()), (0, none.std_dev.to_bits()));
}

#[test]
fn exact_inputs_keep_their_derivatives() {
    let t = table();
    let e = entry_named(t, "joback_pc");
    let x = [30.0, 0.1];
    let (_, all_exact, g, _) = call(e, &x, &[0.0, 0.0], None);
    assert_eq!(all_exact.std_dev, 0.0);
    assert!(g.iter().all(|v| *v != 0.0));
    let (_, one, g1, _) = call(e, &x, &[0.0, 0.002], None);
    assert_eq!(g, g1);
    assert!(close(one.std_dev, (g[1] * 0.002).abs(), 1e-9));
}

#[test]
fn near_limit_note_names_the_input() {
    let t = table();
    let (code, out, _) = call_u(entry_named(t, "cg_tc"), &[1.05], &[0.05]);
    assert_eq!((code, out.note), (0, 1 + 256));
    let (code, out, _) = call_u(entry_named(t, "joback_tc"), &[10.0, 0.3], &[6.0, 0.0]);
    assert_eq!((code, out.note), (0, 1 + 256));
    let (_, calm, _) = call_u(entry_named(t, "cg_tc"), &[2.0], &[0.05]);
    assert_eq!(calm.note, 0);
    let kind = c::rm_chemprops_note_text(out.note);
    // SAFETY: the text is static and zero-terminated.
    let kind = unsafe { core::ffi::CStr::from_ptr(kind) };
    assert_eq!(kind.to_str().unwrap(), "near_limit");
}

#[test]
fn unavailable_single_output_fails_and_commits_nothing() {
    let t = table();
    let e = entry_named(t, "cg_pc");
    let (code, out, g, d) = call(e, &[-0.1], &[0.01], None);
    assert_eq!(code & 255, c::RM_CHEMPROPS_NO_VALUE);
    assert_eq!((out, g[0]), (NOTHING, -7.0));
    assert!(d.reason[0] != 0 || d.code != 0);
}

#[test]
fn invalid_inputs_are_named_and_commit_nothing() {
    let t = table();
    let e = entry_named(t, "joback_pc");
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let (code, out, g, d) = call(e, &[30.0, 0.1], &[0.1, bad], None);
        assert_eq!(code, 1 + 256 * 2);
        assert_eq!(text(&d), "std_dev");
        assert_eq!((out, g[0]), (NOTHING, -7.0));
        let (code_u, out_u, d_u) = call_u(e, &[30.0, 0.1], &[bad, 0.1]);
        assert_eq!((code_u, text(&d_u)), (1 + 256, "std_dev".to_string()));
        assert_eq!(out_u, NOTHING);
    }
    let cg = entry_named(t, "cg_tc");
    let (code, out, _, d) = call(cg, &[0.5], &[0.0], None);
    let mut plain = 0.0;
    let mut pd = Detail::default();
    // SAFETY: the output and detail are writable.
    let pc = unsafe { c::rm_chemprops_cg_tc(0.5, &raw mut plain, &raw mut pd) };
    assert_eq!((code, out), (pc, NOTHING));
    assert_eq!(d.reason, pd.reason);
    let (bad_r, nothing, _, d) = call(e, &[30.0, 0.1], &[0.1, 0.1], Some(&[1.0, 0.5, 0.2, 1.0]));
    assert_eq!(bad_r & 255, c::RM_CHEMPROPS_INVALID_INPUT);
    assert_eq!((nothing, text(&d)), (NOTHING, "r".to_string()));
}

#[test]
fn null_required_pointers_are_refused() {
    let mut out = NOTHING;
    let mut g = [0.0];
    // SAFETY: a null required pointer is reported before any access.
    let code = unsafe {
        c::rm_chemprops_cg_tc_propagate(
            core::ptr::null(),
            [0.0].as_ptr(),
            core::ptr::null(),
            &raw mut out,
            g.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, c::RM_CHEMPROPS_NULL_POINTER);
}

#[test]
fn layout_sizes_and_offsets() {
    assert_eq!((size_of::<M<f64>>(), offset_of!(M<f64>, std_dev)), (16, 8));
    assert_eq!((size_of::<M<f32>>(), offset_of!(M<f32>, std_dev)), (8, 4));
    assert_eq!(size_of::<Out<f64>>(), 24);
    assert_eq!(
        (offset_of!(Out<f64>, std_dev), offset_of!(Out<f64>, note)),
        (8, 16)
    );
    assert_eq!(size_of::<Out<f32>>(), 12);
    assert_eq!(
        (offset_of!(Out<f32>, std_dev), offset_of!(Out<f32>, note)),
        (4, 8)
    );
}

/// The corner of `docs/uncertainty-scope.md` (inherited clamp of the Dippr107 record where sinh or
/// cosh overflows): both C forms equal the Rust forms bit for bit below, at and above the edge.
/// The other inputs of a record are exact (coefficients are not inputs), so the temperature is the
/// only input and there are no linked inputs at this corner.
#[test]
fn dippr107_overflow_corner_matches_rust() {
    let cases = [
        ("2 1 300 0 200", 300.0 / 710.475_860_073_944),
        ("2 0 300 1 200", 200.0 / 710.475_860_073_944),
    ];
    // The note of the Rust form: near_limit names the input t (position 0).
    let note = |w: Option<ricemath_chem_props::uncertain::Warning>| i32::from(w.is_some()) * 257;
    for (coefficients, edge) in cases {
        let line = format!("corner;;;p;dippr107;0.2;0.6;{coefficients}");
        let mut rec = CRecord::default();
        // SAFETY: the line bytes and the output are valid for this call.
        let code = unsafe {
            c::rm_chemprops_parse_record(
                line.as_ptr().cast(),
                line.len(),
                &raw mut rec,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        let parsed = ricemath_chem_props::loader::parse_record(&line)
            .unwrap()
            .unwrap();
        let next = |x: f64, k: i64| f64::from_bits(x.to_bits().wrapping_add_signed(k));
        let points = [
            edge - 0.01,
            next(edge, -3),
            edge,
            next(edge, 3),
            edge + 0.01,
        ];
        for t in points {
            for s in [0.0, 0.01, 0.1] {
                let want =
                    ricemath_chem_props::loader::record_eval_propagate(&parsed, [t], [s], None);
                let tm = ricemath_chem_props::uncertain::Measured::new(t, s).unwrap();
                let want_u = ricemath_chem_props::loader::record_eval_u(&parsed, tm);
                let mut out = NOTHING;
                let mut g = [-7.0];
                // SAFETY: the record, the arrays and the outputs are valid for this call.
                let a = unsafe {
                    c::rm_chemprops_record_eval_propagate(
                        &raw const rec,
                        [t].as_ptr(),
                        [s].as_ptr(),
                        core::ptr::null(),
                        &raw mut out,
                        g.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                };
                match &want {
                    Ok(w) => {
                        assert_eq!(a, 0, "{coefficients} t={t} s={s}");
                        assert_eq!(out.value.to_bits(), w.output.value.to_bits());
                        assert_eq!(out.std_dev.to_bits(), w.output.std_dev.to_bits());
                        assert_eq!(g[0].to_bits(), w.gradient[0].to_bits());
                        assert_eq!(out.note, note(w.output.warning));
                    }
                    Err(e) => {
                        // Rust refuses here: C refuses too and commits nothing.
                        assert_ne!(a, 0, "{coefficients} t={t} s={s}: {e:?}");
                        assert_eq!(out.note, NOTHING.note);
                        assert_eq!(g[0].to_bits(), (-7.0_f64).to_bits());
                    }
                }
                let mut out2 = NOTHING;
                // SAFETY: the record and the output are valid for this call.
                let b = unsafe {
                    c::rm_chemprops_record_eval_u(
                        &raw const rec,
                        M {
                            value: t,
                            std_dev: s,
                        },
                        &raw mut out2,
                        core::ptr::null_mut(),
                    )
                };
                match &want_u {
                    Ok(w) => {
                        assert_eq!(b, 0);
                        assert_eq!(out2.value.to_bits(), w.value.to_bits());
                        assert_eq!(out2.std_dev.to_bits(), w.std_dev.to_bits());
                        assert_eq!(out2.note, note(w.warning));
                    }
                    Err(_) => {
                        assert_ne!(b, 0);
                        assert_eq!(out2.note, NOTHING.note);
                    }
                }
            }
        }
    }
}
