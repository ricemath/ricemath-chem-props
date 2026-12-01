//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, every row names a case, and the hard
//! cases of `PLAN.md` have rows.

mod common;

use common::{Case, Row, cases, conv, rows};
use ricemath_chem_props::vapor::antoine_pressure;
use ricemath_chem_props::{Error, Float};

const PLAN: [&str; 59] = [
    "acentric_factor",
    "ambrose_walton_pressure",
    "antoine_pressure",
    "antoine_temperature",
    "cg_omega",
    "cg_pc",
    "cg_tb",
    "cg_tc",
    "cg_tm",
    "cg_vc",
    "chapman_enskog_viscosity",
    "chen_enthalpy",
    "costald_volume",
    "dippr_100",
    "dippr_101",
    "dippr_102",
    "dippr_104",
    "dippr_105",
    "dippr_106",
    "dippr_107",
    "eucken_conductivity",
    "eucken_modified_conductivity",
    "group_sum",
    "joback_cp",
    "joback_gf",
    "joback_hf",
    "joback_hfus",
    "joback_hvap",
    "joback_pc",
    "joback_tb",
    "joback_tc",
    "joback_tm",
    "joback_vc",
    "joback_viscosity",
    "lee_kesler_acentric",
    "lee_kesler_pressure",
    "letsou_stiel_viscosity",
    "lydersen_pc",
    "lydersen_tc",
    "lydersen_vc",
    "nasa7_cp_r",
    "nasa7_h_rt",
    "nasa7_s_r",
    "nasa9_cp_r",
    "nasa9_h_rt",
    "nasa9_s_r",
    "parse_record",
    "pitzer_enthalpy",
    "rackett_volume",
    "rackett_volume_ref",
    "record_eval",
    "riedel_enthalpy",
    "sato_riedel_conductivity",
    "shomate_cp",
    "shomate_enthalpy",
    "shomate_entropy",
    "wagner36_pressure",
    "wagner_pressure",
    "watson_enthalpy",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>().into_iter().map(|r| r.key).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    let known = cases();
    for r in all {
        assert!(known.contains_key(&r.case), "{r:?}");
        if r.error.is_none() {
            assert!(r.k >= 16.0 && r.i.is_some(), "{r:?}");
            assert!(r.scale >= r.o.abs() || r.scale >= 1.0, "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.i.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(e == "NoValue" || e.starts_with("InvalidInput:"), "{r:?}");
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(&rows::<f64>());
    check_bounds(&rows::<f32>());
}

fn has(all: &[Row], key: &str, test: impl Fn(&Row) -> bool) -> bool {
    all.iter().any(|r| r.key == key && test(r))
}

/// The hard cases of `PLAN.md` have rows: the critical point (`t = tc`, an exact result) of
/// the methods with `tc - t`, an underflow and an overflow of the type (`NoValue`), the error
/// rows of the range rules, and a record of every loader form.
#[test]
fn the_hard_cases_have_rows() {
    for all in [&rows::<f64>(), &rows::<f32>()] {
        for key in [
            "wagner_pressure",
            "wagner36_pressure",
            "dippr_106",
            "rackett_volume",
            "watson_enthalpy",
            "pitzer_enthalpy",
        ] {
            assert!(
                has(all, key, |r| r.error.is_none()
                    && r.t.to_bits() == 560.0_f64.to_bits()),
                "{key}"
            );
            assert!(
                has(all, key, |r| r.error.as_deref() == Some("InvalidInput:t")),
                "{key}"
            );
        }
        assert!(has(all, "pitzer_enthalpy", |r| r.error.is_none()
            && r.o.to_bits() == 0.0_f64.to_bits()));
        assert!(has(all, "antoine_pressure", |r| r.error.as_deref()
            == Some("NoValue")));
        assert!(has(all, "letsou_stiel_viscosity", |r| r.error.is_none()));
        for name in [
            "fields",
            "name",
            "inchikey",
            "cid",
            "form",
            "tmin",
            "tmax",
            "coefficients",
        ] {
            let want = format!("InvalidInput:{name}");
            assert!(
                has(all, "parse_record", |r| r.error.as_deref() == Some(&want)),
                "{name}"
            );
        }
        let records = all
            .iter()
            .filter(|r| r.key == "parse_record" && r.i == Some(0));
        assert_eq!(records.count(), 12);
    }
    let f32_rows = rows::<f32>();
    assert!(has(&f32_rows, "antoine_pressure", |r| r.error.as_deref()
        == Some("NoValue")
        && r.t.to_bits() == 300.0_f64.to_bits()));
    assert!(has(&f32_rows, "wagner_pressure", |r| r.error.as_deref()
        == Some("NoValue")
        && r.t.to_bits() == 40.0_f64.to_bits()));
}

/// The rows of the seed function `antoine_pressure` replay (this also keeps every helper of
/// `tests/common/` in use in this test file).
#[test]
fn the_seed_rows_replay() {
    let f = |c: &Case, t: f64, _x: &[f64]| -> Result<Vec<f64>, Error> {
        let [a, b, cc] = ["a", "b", "c"].map(|n| conv::<f64>(&c.get(n))[0]);
        Ok(vec![antoine_pressure(a, b, cc, t)?])
    };
    assert_eq!(
        common::replay::<f64, _>("antoine_pressure", f).counts().0,
        29
    );
}
