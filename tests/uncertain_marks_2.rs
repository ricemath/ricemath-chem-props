//! The four functions of CHEMPROPS-UNCERTAIN-REST-2 have no `to do` mark, and their `_u` forms are right.
#![cfg(test)]

use ricemath_chem_props::groups::{group_sum, group_sum_u};
use ricemath_chem_props::mixture::{kay_omega_u, kay_pc_u, kay_tc, kay_tc_u};
use ricemath_chem_props::uncertain::Measured;

#[test]
fn no_line_has_to_do() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("docs/number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms absent: skipped");
        return;
    }
    for (module, name) in [
        ("groups", "group_sum"),
        ("mixture", "kay_tc"),
        ("mixture", "kay_pc"),
        ("mixture", "kay_omega"),
    ] {
        let text = std::fs::read_to_string(dir.join(format!("{module}.tsv"))).unwrap();
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line absent"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        assert!(!reason.contains("to do"), "{module}::{name}: to do");
    }
}

#[test]
fn kay_tc_u_value_and_analytic_sd() {
    let x = [
        Measured::new(0.25_f64, 0.01).unwrap(),
        Measured::new(0.75, 0.02).unwrap(),
    ];
    let t = [
        Measured::new(400.0_f64, 3.0).unwrap(),
        Measured::new(600.0, 4.0).unwrap(),
    ];
    let r = kay_tc_u(&x, &t).unwrap();
    assert_eq!(
        r.value.to_bits(),
        kay_tc(&[0.25_f64, 0.75], &[400.0, 600.0])
            .unwrap()
            .to_bits()
    );
    let var: f64 = (400.0_f64 * 0.01).powi(2)
        + (600.0_f64 * 0.02).powi(2)
        + (0.25_f64 * 3.0).powi(2)
        + (0.75_f64 * 4.0).powi(2);
    assert!((r.std_dev - var.sqrt()).abs() <= 1e-6 * var.sqrt());
}

#[test]
fn group_sum_u_matches_analytic() {
    let n = [Measured::exact(2.0_f64), Measured::exact(1.0)];
    let v = [
        Measured::new(0.25_f64, 0.1).unwrap(),
        Measured::new(-0.125, 0.2).unwrap(),
    ];
    let r = group_sum_u(&n, &v).unwrap();
    assert_eq!(
        r.value.to_bits(),
        group_sum(&[2.0_f64, 1.0], &[0.25, -0.125])
            .unwrap()
            .to_bits()
    );
    let sd = ((2.0_f64 * 0.1).powi(2) + 0.2_f64.powi(2)).sqrt();
    assert!((r.std_dev - sd).abs() <= 1e-6 * sd);
}

#[test]
fn kay_pc_omega_u_exact_inputs_give_zero_and_errors_survive() {
    let x = [Measured::exact(0.5_f64), Measured::exact(0.5)];
    let p = [Measured::exact(4.0e6_f64), Measured::exact(6.0e6)];
    assert_eq!(kay_pc_u(&x, &p).unwrap().std_dev, 0.0);
    let w = [Measured::new(0.1_f64, 0.01).unwrap(), Measured::exact(0.3)];
    assert!(kay_omega_u(&x, &w).unwrap().std_dev > 0.0);
    let bad = [Measured::exact(0.4_f64), Measured::exact(0.4)];
    assert!(kay_omega_u(&bad, &w).is_err());
}
