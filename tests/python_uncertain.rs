//! Offline Given/When/Then checks of the measured (uncertain) Python path, with test doubles.
use std::path::Path;
use std::process::Command;

#[test]
fn measured_python_inputs_follow_the_plain_first_rules() {
    // Given the C library and the Python package, when the offline script runs, then it prints OK.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = ["release", "debug"]
        .iter()
        .map(|d| {
            root.join("target")
                .join(d)
                .join("libricemath_chem_props_capi.so")
        })
        .find(|p| p.is_file());
    let Some(lib) = lib else {
        eprintln!("SKIP: C library is not built");
        return;
    };
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tests/python_uncertain/check.script"))
        .arg(root.join("python"))
        .env("RICEMATH_CHEM_PROPS_LIB", lib)
        .output();
    let Ok(output) = output else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("Package-only check omitted: python3");
        return;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success() && text.trim() == "OK", "{output:?}");
}
