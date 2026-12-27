//! C99 end to end test of both uncertainty calling forms, and the page that documents them.
#![cfg(test)]
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
use core::time::Duration;
#[cfg(all(unix, not(target_env = "musl")))]
use std::fs;
#[cfg(all(unix, not(target_env = "musl")))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;
#[cfg(all(unix, not(target_env = "musl")))]
use std::time::Instant;

const PAGE: &str = include_str!("../../docs/c-api.md");
const HEADER: &str = include_str!("../include/ricemath_chemprops_uncertain.h");
const SECTION: &str = "\n## Numbers with an uncertainty\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
/// The static library; the gate builds it first, a plain test run builds it here.
/// The folder is `CARGO_TARGET_DIR` when that is set (the Alpine job sets it), else `target`.
fn library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || root().join("target"),
        |dir| {
            let dir = PathBuf::from(dir);
            if dir.is_absolute() {
                dir
            } else {
                root().join(dir)
            }
        },
    );
    let lib = target.join("release/libricemath_chem_props_capi.a");
    if !lib.exists() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-chem-props-capi",
            ])
            .env("CARGO_TARGET_DIR", &target)
            .current_dir(root())
            .status();
        assert!(status.is_ok_and(|s| s.success()), "cargo build failed");
    }
    lib
}

#[cfg(all(unix, not(target_env = "musl")))]
fn build(source: &Path, exe: &Path) {
    fs::create_dir_all(exe.parent().expect("folder")).expect("folder");
    let out = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(source)
        .arg(library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(exe)
        .output()
        .expect("cc runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Given the C99 test program and the reference table, when it runs against the built library,
/// then it exits 0 within one minute (replay, error preservation, warnings, four threads).
/// Feature scenarios: C99 reference replay, C99 error preservation, C99 warnings and jumps,
/// Four concurrent callers.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_program_passes_against_the_library() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let dir = root().join("target/capi-c99-uncertain");
    let exe = dir.join("c99_uncertain");
    build(&root().join("capi/tests/c99_uncertain.c"), &exe);
    let start = Instant::now();
    let out = Command::new(&exe)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .expect("program runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("38 functions"), "{stdout}");
    assert!(start.elapsed() < Duration::from_secs(60));
}

/// Given the revised page, when it is read, then the plain portion is first and the new section
/// follows it, shows both calls side by side, explains units and note, and ends with the
/// lower-level form. Scenario: Optional uncertainty documentation.
#[test]
fn page_has_the_uncertainty_section_after_the_plain_portion() {
    let at = PAGE.find(SECTION).expect("section");
    let quick = PAGE.find("\n## Quick start").expect("quick start");
    let functions = PAGE.find("\n## Functions").expect("functions");
    let help = PAGE.find("\n## Help").expect("help");
    assert!(quick < functions && functions < help && help < at);
    assert_eq!(PAGE.matches(SECTION).count(), 1);
    let section = &PAGE[at..];
    let section = section.split("\n## Technical notes").next().expect("part");
    let section = section
        .split("\nNot in this language:")
        .next()
        .expect("part");
    for need in [
        "rm_chemprops_cg_tc(sum, &out, &detail)",
        "rm_chemprops_cg_tc_u(sum, &out, &detail)",
        "same unit as the plain input",
        "even on success",
        "rm_chemprops_note_text(out.note)",
    ] {
        assert!(section.contains(need), "{need}");
    }
    let example = section.find("<!-- uncertain-program -->").expect("example");
    let low = section.find("The lower-level form").expect("lower-level");
    assert!(example < low);
    assert!(
        !section[low..].contains("\n**"),
        "the lower-level form is last"
    );
    assert!(section.trim_end().ends_with("```"));
}

/// Given the documented example and the optional header, when the example compiles and runs,
/// then it prints the page output with the note of a successful warning, and the header says to
/// inspect note. Scenario: Documented C example.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn documented_example_runs_and_header_says_inspect_note() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let after = PAGE
        .split_once("\n<!-- uncertain-program -->\n")
        .expect("marker")
        .1;
    let body = |open: &str| {
        let text = after.split_once(open).expect("block").1;
        text.split_once("\n```\n").expect("end").0.to_owned()
    };
    let (code, expected) = (body("```c\n"), body("```text\n"));
    let dir = root().join("target/capi-c99-uncertain");
    fs::create_dir_all(&dir).expect("folder");
    let source = dir.join("documented.c");
    fs::write(&source, format!("{code}\n")).expect("write");
    let exe = dir.join("documented");
    build(&source, &exe);
    let out = Command::new(&exe).output().expect("runs");
    assert!(out.status.success());
    let got = String::from_utf8_lossy(&out.stdout);
    assert_eq!(got.trim_end(), expected.trim_end());
    assert!(got.contains("near_limit"));
    assert!(HEADER.contains("Inspect note after every call"));
}
