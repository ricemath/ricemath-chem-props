//! Runs the self-test of `tools/gate_scope.py`, which leaves out the gate steps of the languages
//! that a review change does not touch. The test passes with a message when `python3` or the
//! script is not there, because the crate package has no `tools/` folder.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("SKIP gate_scope: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(output) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("Package-only check omitted: python3");
        return;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{text}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}

fn check_scope(code: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let source = format!(
        "import runpy\ng = runpy.run_path(\"tools/gate_scope.py\")\n{}",
        code
    );
    let output = Command::new("python3")
        .args(["-I", "-c", &source])
        .current_dir(root)
        .output()
        .expect("python3 is required for repository scope checks");
    assert!(
        output.status.success(),
        "scope check failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn language_change_keeps_dependencies_and_repository_checks() {
    // Given one language changes, when review steps are selected, then its dependencies and
    // repository checks stay while unrelated language tests leave.
    check_scope(
        r#"
assert g[kept]([php/src/Functions.php]) == {php}
assert g[kept]([kotlin/src/Main.kt]) == {kotlin, java}
assert g[kept]([vb/Module.vb]) == {vb, csharp}
assert g[kept]([excel-xll/src/main.c]) == {xll, excel, wasm}
short, omitted = g[shorten](g[GATE].read_text(), {php})
assert PHP
