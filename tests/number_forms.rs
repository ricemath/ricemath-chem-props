//! Given/When/Then checks of the number-form lists and exact public forms.

use std::fs;
use std::path::Path;

use ricemath_chem_props::{ExactNumber, Fraction, lorentz_sigma_ratio};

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

/// Given exact integer inputs, when converted, then values beyond f64 precision are refused.
#[test]
fn exact_number_refuses_integers_that_f64_cannot_hold() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

/// Given the generator and a module, when a function or an open cell is added, then check reports it.
#[test]
fn generator_check_finds_new_functions_and_open_cells() {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if Command::new("python3").arg("--version").output().is_err() || !here.join("tools").is_dir() {
        eprintln!("SKIP: tools/ or python3 is absent from the package");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        Command::new("python3")
            .arg("-I")
            .arg(root.join(script))
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["--write", "a"]).status.success());
    let checked = run(&["--check"]);
    assert!(checked.status.success());

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let stale = run(&["--check"]);
    let stale_text = String::from_utf8([stale.stdout, stale.stderr].concat()).unwrap();
    assert!(
        !stale.status.success() && stale_text.contains("a.tsv: is old"),
        "{stale_text}"
    );
    assert!(run(&["--write", "a"]).status.success());
    let incomplete = run(&["--check"]);
    let incomplete_text =
        String::from_utf8([incomplete.stdout, incomplete.stderr].concat()).unwrap();
    assert!(
        !incomplete.status.success() && incomplete_text.contains("twice: replace the `?`"),
        "{incomplete_text}"
    );
    fs::remove_dir_all(root).unwrap();
}
