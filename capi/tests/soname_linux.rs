//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name as NEEDED.
#![cfg(all(test, target_os = "linux"))]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_chem_props_capi.so";

type TestResult = Result<(), String>;

/// Finds the shared library in the target folder (debug first, then release), building the
/// cdylib first when `cargo test` has not built it.
fn built_library() -> Result<PathBuf, String> {
    // CARGO_TARGET_TMPDIR is <target>/tmp, so its parent is the target folder.
    let target = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .ok_or("the target folder is missing")?;
    let find = || {
        ["debug", "release"]
            .iter()
            .map(|profile| target.join(profile).join(SHORT))
            .find(|path| path.is_file())
    };
    if let Some(path) = find() {
        return Ok(path);
    }
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-chem-props-capi",
        ])
        .status()
        .map_err(|e| format!("cargo does not run: {e}"))?;
    if !status.success() {
        return Err("the shared library did not build".to_string());
    }
    find().ok_or_else(|| format!("{SHORT} is not in the target folder"))
}

/// Returns the values of the `(NEEDED)` and `(SONAME)` entries of an ELF file, read with readelf.
fn dynamic_entries(file: &Path, key: &str) -> Result<Vec<String>, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .map_err(|e| format!("readelf does not run: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", file.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|line| line.contains(key))
        .filter_map(|line| {
            line.split('[')
                .nth(1)?
                .split(']')
                .next()
                .map(str::to_string)
        })
        .collect())
}

/// Given a Linux build, when the SONAME of the shared library is read, then it is lib<name>.so.
#[test]
fn soname_is_the_short_name() -> TestResult {
    let lib = built_library()?;
    assert_eq!(dynamic_entries(&lib, "(SONAME)")?, vec![SHORT.to_string()]);
    Ok(())
}

/// Given a program linked with the full path of the shared library, when its NEEDED list is read,
/// then it names the library by the short name only, not by the build folder.
#[test]
fn program_needs_the_short_name_only() -> TestResult {
    let lib = built_library()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("soname-linux");
    fs::create_dir_all(&dir).map_err(|e| format!("temporary folder: {e}"))?;
    let exe = dir.join("smoke-full-path");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .map_err(|e| format!("cc does not run: {e}"))?;
    if !status.success() {
        return Err("the program did not link".to_string());
    }
    let needed = dynamic_entries(&exe, "(NEEDED)")?;
    assert!(needed.contains(&SHORT.to_string()), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
    Ok(())
}
