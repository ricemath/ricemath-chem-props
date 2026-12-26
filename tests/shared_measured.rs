//! The measured-value types are the shared ones of `ricemath-core`.

use ricemath_chem_props::uncertain::{Fraction, Measured as LocalPath, UncertainError};
use std::process::Command;

fn first_u_call(m: num_core::measured::Measured<f64>) -> Result<f64, UncertainError> {
    Ok(ricemath_chem_props::constantinou_gani::cg_tc_u(m)?.value)
}

#[test]
fn shared_value_has_the_same_type_at_the_local_path() {
    let m: LocalPath<f64> =
        num_core::measured::Measured::new(1.0, 0.5).unwrap_or_else(|_| LocalPath::exact(0.0));
    assert_eq!(m.std_dev(), 0.5);
}

#[test]
fn from_fraction_gives_no_uncertainty() {
    let m = num_core::measured::Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap());
    let m = m.unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn bad_std_dev_text_is_unchanged() {
    fn make() -> Result<(), UncertainError> {
        num_core::measured::Measured::new(1.0_f64, -1.0)?;
        Ok(())
    }
    let e = make().unwrap_err();
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    assert!(first_u_call(num_core::measured::Measured::exact(2.0)).is_ok());
}

#[test]
fn changed_byte_in_a_copy_fails_and_names_the_file() {
    // The package holds no tools folder: this check is for the repository only.
    if !std::path::Path::new("tools/check_core_snapshot.py").is_file() {
        return;
    }
    let dst = "target/shared_measured_copy";
    let _ = std::fs::remove_dir_all(dst);
    let copy = Command::new("cp")
        .args(["-r", "vendor/generated/num-core", dst])
        .status()
        .unwrap();
    assert!(copy.success());
    let mut b = std::fs::read(format!("{dst}/src/lib.rs")).unwrap();
    b.push(b' ');
    std::fs::write(format!("{dst}/src/lib.rs"), b).unwrap();
    let out = Command::new("python3")
        .args(["-I", "tools/check_core_snapshot.py", dst])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("src/lib.rs"));
    let _ = std::fs::remove_dir_all(dst);
}
