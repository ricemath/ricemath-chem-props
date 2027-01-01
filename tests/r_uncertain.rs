//! Offline Given/When/Then checks of the S3 uncertain path of the R package, with a test double.
use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn uncertain_r_inputs_follow_the_plain_first_rules() {
    // Given the C library and R, when the package is installed and the script runs, then it prints OK.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let libdir = ["release", "debug"]
        .iter()
        .map(|d| root.join("target").join(d))
        .find(|p| p.join("libricemath_chem_props_capi.so").is_file());
    let Some(libdir) = libdir else {
        eprintln!("SKIP: C library is not built");
        return;
    };
    let work = root.join("target/r_uncertain");
    let pkg = work.join("pkg");
    let lib = work.join("lib");
    fs::create_dir_all(pkg.join("src")).unwrap();
    fs::create_dir_all(pkg.join("R")).unwrap();
    fs::create_dir_all(&lib).unwrap();
    let copy = |rel: &str| {
        fs::copy(root.join("r").join(rel), pkg.join(rel)).unwrap();
    };
    for rel in ["LICENSE", "NAMESPACE", "src/Makevars", "src/chemprops_r.c"] {
        copy(rel);
    }
    for entry in fs::read_dir(root.join("r/R")).unwrap() {
        let name = entry.unwrap().file_name();
        fs::copy(root.join("r/R").join(&name), pkg.join("R").join(&name)).unwrap();
    }
    // R 4.5 wants a maintainer address in DESCRIPTION; the copy gets a placeholder one.
    let desc = fs::read_to_string(root.join("r/DESCRIPTION")).unwrap();
    let desc: String = desc
        .lines()
        .map(|l| {
            if l.starts_with("Authors@R:") {
                "Authors@R: person(\"A\", \"B\", email = \"a@example.org\", role = c(\"aut\", \"cre\"))".to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(pkg.join("DESCRIPTION"), desc + "\n").unwrap();
    let install = Command::new("R")
        .args(["CMD", "INSTALL", "--no-docs", "-l"])
        .arg(&lib)
        .arg(&pkg)
        .env("RICEMATH_CHEM_PROPS_LIBDIR", &libdir)
        .env("RICEMATH_CHEM_PROPS_INCLUDE", root.join("capi/include"))
        .output();
    let Ok(install) = install else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: R"
        );
        eprintln!("Package-only check omitted: R");
        return;
    };
    assert!(install.status.success(), "{install:?}");
    let output = Command::new("Rscript")
        .arg(root.join("tests/r_uncertain/check.R"))
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .env("R_LIBS", &lib)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && text.trim().ends_with("OK") && !text.contains("FAIL"),
        "{text}\n{output:?}"
    );
}
