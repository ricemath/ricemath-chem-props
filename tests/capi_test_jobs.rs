//! Checks that every test file of `capi/tests/` runs in a platform job of `release-ci.yml`, or is
//! in the exceptions list of that workflow with a reason.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const PACKAGE_RUN: &str = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"";
const JOBS: [&str; 3] = ["native", "musl", "emulated"];

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn workflow() -> String {
    fs::read_to_string(root().join(".github/workflows/release-ci.yml")).unwrap_or_default()
}

/// Returns the text of one job: from its header to the next job header.
fn job(text: &str, name: &str) -> String {
    let header = format!("\n  {name}:\n");
    let Some(found) = text.find(&header) else {
        return String::new();
    };
    let rest = &text[found + 1..];
    let end = rest
        .match_indices("\n  ")
        .find(|(i, _)| {
            let line = &rest[i + 3..];
            !line.starts_with(' ') && line.split('\n').next().is_some_and(|l| l.ends_with(':'))
        })
        .map_or(rest.len(), |(i, _)| i);
    rest[..end].to_string()
}

/// The stems of the test files of the C package, for example `replay` for `replay.rs`.
fn test_files() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(root().join("capi/tests")).expect("capi/tests") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "rs") {
            names.insert(
                path.file_stem()
                    .expect("stem")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    names
}

/// The file names left out of a job, from the exceptions list at the top of the workflow.
fn exceptions(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("#   "))
        .filter_map(|entry| entry.split_once(" | "))
        .map(|(file, _)| file.trim_end_matches(".rs").to_string())
        .collect()
}

/// The tests that a job names one by one after `--test`.
fn named_tests(body: &str) -> BTreeSet<String> {
    let words: Vec<&str> = body.split_whitespace().collect();
    words
        .windows(2)
        .filter(|w| w[0] == "--test")
        .map(|w| w[1].to_string())
        .collect()
}

/// Given the workflow and the test files of capi/tests, when each file is compared, then each file
/// is run by a job (the whole package, or named with `--test`) or is in the exceptions list.
#[test]
fn each_capi_test_file_runs_in_a_job_or_is_excepted() {
    let text = workflow();
    let excepted = exceptions(&text);
    let mut missing = Vec::new();
    for file in test_files() {
        let whole = JOBS.iter().any(|j| job(&text, j).contains(PACKAGE_RUN));
        let named = JOBS
            .iter()
            .any(|j| named_tests(&job(&text, j)).contains(&file));
        if !(whole || named || excepted.contains(&file)) {
            missing.push(file);
        }
    }
    assert!(
        missing.is_empty(),
        "capi test files in no job and no exception: {missing:?}"
    );
}

/// Given the exceptions list, when each entry is read, then it names an existing test file and
/// gives a reason after the job name.
#[test]
fn each_exception_names_a_file_and_a_reason() {
    let text = workflow();
    let files = test_files();
    for line in text.lines().filter_map(|l| l.strip_prefix("#   ")) {
        let Some((file, rest)) = line.split_once(" | ") else {
            continue;
        };
        let stem = file.trim_end_matches(".rs");
        assert!(files.contains(stem), "exception names no test file: {file}");
        let parts: Vec<&str> = rest.splitn(2, " | ").collect();
        assert_eq!(parts.len(), 2, "exception needs a job and a reason: {line}");
        assert!(JOBS.contains(&parts[0]), "unknown job in exception: {line}");
        assert!(
            !parts[1].trim().is_empty(),
            "exception has no reason: {line}"
        );
    }
}

/// Given the native and musl jobs, when read, then each runs the whole C package test.
#[test]
fn native_and_musl_run_the_whole_c_package() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains(PACKAGE_RUN),
            "{name}: whole package run"
        );
    }
}
