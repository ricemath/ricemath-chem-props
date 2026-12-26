//! Checks that `release-ci.yml` tests the core crate from the unpacked package in each job.

use std::fs;
use std::path::Path;

fn workflow() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(".github/workflows/release-ci.yml")).unwrap_or_default()
}

/// Returns the text of one job: from its header to the next job header.
fn job(text: &str, name: &str) -> String {
    let header = format!("\n  {name}:\n");
    let start = text.find(&header).map_or(text.len(), |i| i + 1);
    let rest = &text[start..];
    let end = rest
        .match_indices("\n  ")
        .find(|(i, _)| {
            let line = &rest[i + 3..];
            !line.starts_with(' ') && line.split('\n').next().is_some_and(|l| l.ends_with(':'))
        })
        .map_or(rest.len(), |(i, _)| i);
    rest[..end].to_string()
}

/// Given the workflow, when each job is read, then it unpacks the crate package and tests there.
#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "job {name} missing");
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: package"
        );
        assert!(body.contains("tar -xzf"), "{name}: unpack");
        assert!(body.contains("package-test"), "{name}: target dir");
        assert!(
            body.contains("\"$LIB_CRATE\"-*"),
            "{name}: crate name from LIB_CRATE"
        );
    }
    assert!(job(&text, "native").contains("cargo test --release --config 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'"));
    assert!(job(&text, "musl").contains("cargo test --release --config \"patch.crates-io.ricemath-core.path=\\\"vendor/generated/num-core\\\"\""));
    assert!(job(&text, "emulated").contains("cross test --release --config 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"' --target ${{ matrix.target }})"));
}

/// Given the three jobs, when read, then each packages and tests the crate with the local copy of ricemath-core.
#[test]
fn each_job_uses_the_local_number_crate() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked --config"),
            "{name}: package config"
        );
        assert!(
            body.contains("patch.crates-io.ricemath-core.path=")
                && body.contains("vendor/generated/num-core"),
            "{name}: local ricemath-core path"
        );
        assert!(
            body.contains("cp -R vendor/generated/num-core"),
            "{name}: copy of ricemath-core into the unpacked folder"
        );
        assert!(
            body.contains("goes away when ricemath-core 0.1.3 is on crates.io"),
            "{name}: removal comment"
        );
    }
}

/// Given the native and Alpine jobs, when read, then each checks for exactly one crate file.
#[test]
fn native_and_alpine_check_for_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}: one-file check"
        );
    }
}

/// Given the native job, when read, then the Windows path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native");
    assert!(body.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
}
