//! Given/When/Then checks of the gate step that compares the Python and crate versions.
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// Runs the check of `tools/gate.sh` on two small manifests with the given versions.
/// Gives `None` where the gate is absent (a copy of the crates.io package).
fn check(name: &str, crate_version: &str, python_version: &str) -> Option<Output> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = fs::read_to_string(root.join("tools/gate.sh")).ok()?;
    let (_, rest) = gate.split_once("<<'PY_VERSION'\n").unwrap();
    let (script, _) = rest.split_once("\nPY_VERSION\n").unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(dir.join("python")).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nversion = \"{crate_version}\"\n"),
    )
    .unwrap();
    fs::write(
        dir.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .unwrap();
    Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(dir)
        .output()
        .map_err(|error| eprintln!("SKIP: python3 cannot start: {error}"))
        .ok()
}

#[test]
fn different_python_version_fails() {
    // Given a pyproject.toml whose version differs, when the check runs, then it fails.
    for (name, python) in [("older", "0.0.9"), ("newer", "0.1.2")] {
        if let Some(result) = check(name, "0.1.1", python) {
            assert!(!result.status.success(), "{result:?}");
            let message = String::from_utf8_lossy(&result.stderr);
            assert!(message.contains("gate: ERROR: Python version"), "{message}");
        }
    }
}

#[test]
fn equal_python_version_passes() {
    // Given equal versions, when the check runs, then it passes.
    if let Some(result) = check("equal", "0.1.1", "0.1.1") {
        assert!(result.status.success(), "{result:?}");
    }
}

#[test]
fn tree_has_one_version() {
    // Given the head, when the manifests are read, then each states the crate version.
    let version = ricemath_chem_props::VERSION;
    for (file, line) in [
        ("capi/Cargo.toml", format!("version = \"{version}\"")),
        ("wasm/Cargo.toml", format!("version = \"{version}\"")),
        ("python/pyo3/Cargo.toml", format!("version = \"{version}\"")),
        ("python/pyproject.toml", format!("version = \"{version}\"")),
        ("CITATION.cff", format!("version: {version}")),
    ] {
        // These files are not all in the crates.io package.
        if let Ok(text) = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)) {
            assert!(text.lines().any(|found| found == line), "{file}: {line}");
        }
    }
}
