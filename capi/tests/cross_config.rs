//! Checks that `.github/cross.toml` keeps the native runner for s390x and powerpc64le,
//! that every target of the job `emulated` has a table, and that the job sets `CROSS_CONFIG`.

use std::fs;
use std::path::Path;

fn read_root(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(rel)).unwrap_or_default()
}

/// Returns the lines of the table `[target.<name>]`, up to the next table header.
fn table(cfg: &str, name: &str) -> Option<Vec<String>> {
    let header = format!("[target.{name}]");
    let mut lines = cfg.lines();
    lines.find(|l| l.trim() == header)?;
    let mut body = Vec::new();
    for l in lines {
        if l.trim_start().starts_with('[') {
            break;
        }
        body.push(l.trim().to_string());
    }
    Some(body)
}

/// Returns the text of the job `emulated` from its header to the next job header.
fn emulated_job(text: &str) -> String {
    let start = text.find("\n  emulated:\n").map_or(text.len(), |i| i + 1);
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

/// The targets of the matrix of the job `emulated`.
fn matrix_targets(job: &str) -> Vec<String> {
    job.lines()
        .filter_map(|l| l.trim().strip_prefix("- "))
        .filter(|t| t.ends_with("-linux-gnu") || t.ends_with("-linux-gnueabihf"))
        .map(str::to_string)
        .collect()
}

#[test]
fn s390x_and_powerpc64le_keep_the_native_runner() {
    let cfg = read_root(".github/cross.toml");
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let body = table(&cfg, target).unwrap_or_else(|| panic!("no table for {target}"));
        assert!(
            body.iter().any(|l| l == "runner = \"native\""),
            "{target} lost runner = \"native\""
        );
    }
}

#[test]
fn every_target_of_the_emulated_job_has_a_table() {
    let cfg = read_root(".github/cross.toml");
    let job = emulated_job(&read_root(".github/workflows/release-ci.yml"));
    let targets = matrix_targets(&job);
    assert_eq!(
        targets.len(),
        5,
        "expected five emulated targets, got {targets:?}"
    );
    for target in &targets {
        assert!(table(&cfg, target).is_some(), "no [target.{target}] table");
    }
}

#[test]
fn emulated_job_sets_cross_config_and_installs_handlers_first() {
    let job = emulated_job(&read_root(".github/workflows/release-ci.yml"));
    assert!(job.contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
    let handlers = job
        .find("Install QEMU handlers and cross")
        .expect("no QEMU step");
    let cross_test = job.find("cross test").expect("no cross test step");
    assert!(
        handlers < cross_test,
        "QEMU handlers must be installed before cross test"
    );
}
