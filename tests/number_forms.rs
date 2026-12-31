//! Given/When/Then checks of the number-form lists and exact public forms.

use std::fs;
use std::path::Path;

use ricemath_chem_props::{Fraction, lorentz_sigma_ratio};

#[test]
fn each_list_has_complete_examples_and_reasons() {
    // Given the lists, when their rows are read, then every missing form has a reason.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("SKIP: docs/number-forms/ is absent from the package");
        return;
    }
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "tsv") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{}: {line}", path.display());
            assert!(!cells.contains(&"?"), "{}: {line}", path.display());
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "missing reason: {line}");
            }
            if cells[4] != "-" {
                assert!(!cells[7].is_empty(), "missing example: {line}");
            }
        }
    }
}

#[test]
fn exact_mean_accepts_both_integer_widths_and_rejects_invalid_ratios() {
    // Given integer and ratio inputs, when averaged, then the public form stays exact.
    assert_eq!(
        lorentz_sigma_ratio(3_i32, 4_i64).unwrap(),
        Fraction::new(7, 2).unwrap()
    );
    assert_eq!(
        lorentz_sigma_ratio((1_i64, 3_i64), (2_i64, 3_i64)).unwrap(),
        Fraction::new(1, 2).unwrap()
    );
    assert!(lorentz_sigma_ratio((1_i64, 0_i64), 1_i32).is_err());
    assert!(lorentz_sigma_ratio(-1_i32, 4_i64).is_err());
}
