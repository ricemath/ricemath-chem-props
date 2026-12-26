//! Runs the crate-folder lines of `release-ci.yml` with `sh` in a temporary folder.
//! The native and Alpine jobs must copy `vendor/generated/num-core` into the one unpacked
//! crate folder, and no folder name may hold a star.

#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB_CRATE: &str = "ricemath-chem-props";

fn workflow() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(".github/workflows/release-ci.yml")).unwrap_or_default()
}

/// Returns the script lines from the first `set -- "$pkg_dir"` line up to the `(cd` line,
/// with the given indentation removed.
fn crate_folder_lines(text: &str, indent: usize) -> String {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let body = line.get(indent..).unwrap_or("").trim_end();
        if !inside && body.starts_with("set -- \"$pkg_dir\"/\"$LIB_CRATE\"-*") {
            inside = true;
        }
        if inside {
            if body.starts_with("(cd ") {
                break;
            }
            lines.push(body.to_string());
        }
    }
    lines.join("\n")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crate-folder-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

/// Builds a folder with the repository's `vendor/generated/num-core` and the given unpacked folders.
fn setup(root: &Path, folders: &[&str]) -> PathBuf {
    let num_core = root.join("vendor/generated/num-core");
    fs::create_dir_all(&num_core).expect("num-core folder");
    fs::write(
        num_core.join("Cargo.toml"),
        "[package]\nname = \"ricemath-core\"\n",
    )
    .expect("num-core");
    let unpacked = root.join("unpacked");
    for folder in folders {
        let dir = unpacked.join(folder);
        fs::create_dir_all(&dir).expect("crate folder");
        fs::write(dir.join("Cargo.toml"), "[package]\n").expect("Cargo.toml");
    }
    unpacked
}

/// Runs the script with `sh` in `cwd`, with `pkg_dir` set to `unpacked`.
fn run_sh(script: &str, cwd: &Path, unpacked: &Path) -> std::process::Output {
    let full = format!(
        "pkg_dir='{}'\n{}\n",
        unpacked.display(),
        script.replace("/tmp/unpacked", &unpacked.display().to_string())
    );
    Command::new("sh")
        .arg("-e")
        .arg("-c")
        .arg(full)
        .current_dir(cwd)
        .env("LIB_CRATE", LIB_CRATE)
        .output()
        .expect("sh runs")
}

fn no_star_names(unpacked: &Path) -> bool {
    fs::read_dir(unpacked)
        .map(|entries| {
            entries
                .flatten()
                .all(|entry| !entry.file_name().to_string_lossy().contains('*'))
        })
        .unwrap_or(true)
}

/// Given the native job lines, when run with one unpacked folder, then the num-core copy lands in that folder and no folder holds a star.
#[cfg(unix)]
#[test]
fn native_copies_num_core_into_the_one_crate_folder() {
    let script = crate_folder_lines(&workflow(), 10);
    assert!(script.contains("crate_dir=\"$1\""), "native lines found");
    let cwd = scratch("native");
    let folder = format!("{LIB_CRATE}-0.1.3");
    let unpacked = setup(&cwd, &[&folder]);
    let out = run_sh(&script, &cwd, &unpacked);
    assert!(
        out.status.success(),
        "sh failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        unpacked
            .join(&folder)
            .join("vendor/generated/num-core/Cargo.toml")
            .is_file()
    );
    assert!(no_star_names(&unpacked));
}

/// Given the Alpine job lines, when run with one unpacked folder, then the num-core copy lands in that folder and no folder holds a star.
#[cfg(unix)]
#[test]
fn alpine_copies_num_core_into_the_one_crate_folder() {
    let script = crate_folder_lines(&workflow(), 14);
    assert!(script.contains("crate_dir=\"$1\""), "alpine lines found");
    let cwd = scratch("alpine");
    let folder = format!("{LIB_CRATE}-0.1.3");
    let unpacked = setup(&cwd, &[&folder]);
    let out = run_sh(&script, &cwd, &unpacked);
    assert!(
        out.status.success(),
        "sh failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        unpacked
            .join(&folder)
            .join("vendor/generated/num-core/Cargo.toml")
            .is_file()
    );
    assert!(no_star_names(&unpacked));
}

/// Given two unpacked folders, when the native lines run, then they stop with an error and create no folder with a star.
#[cfg(unix)]
#[test]
fn two_crate_folders_stop_the_job_without_a_star_folder() {
    let script = crate_folder_lines(&workflow(), 10);
    let cwd = scratch("two");
    let first = format!("{LIB_CRATE}-0.1.2");
    let second = format!("{LIB_CRATE}-0.1.3");
    let unpacked = setup(&cwd, &[&first, &second]);
    let out = run_sh(&script, &cwd, &unpacked);
    assert!(!out.status.success(), "two folders must fail");
    assert!(no_star_names(&unpacked));
}
