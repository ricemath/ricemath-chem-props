//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a
//! small PATH of false linters, so that no real tool is needed.
//!
//! The unpacked crate file has no `tools/` folder: then the test prints a message and passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, program: &str, args: &[&str], path: &str) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("program starts")
}

fn git(dir: &Path, args: &[&str]) {
    let out = run(dir, "git", args, "/usr/bin:/bin");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write_tool(bin: &Path, name: &str, body: &str) {
    let file = bin.join(name);
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).expect("write tool");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("mode");
    }
}

/// Builds a shared repository and a clone of it; returns the clone, the origin and the PATH.
fn setup(script: &str) -> (PathBuf, PathBuf, String) {
    let base = std::env::temp_dir().join(format!("lint_script_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let origin = base.join("origin");
    let bin = base.join("bin");
    fs::create_dir_all(origin.join("tools")).expect("dirs");
    fs::create_dir_all(origin.join("go")).expect("dirs");
    fs::create_dir_all(origin.join("perl/lib")).expect("dirs");
    fs::create_dir_all(&bin).expect("dirs");
    fs::write(origin.join("tools/lint.sh"), script).expect("script");
    fs::write(origin.join("go/a.go"), "package a\n").expect("go");
    fs::write(origin.join("perl/lib/A.pm"), "1;\n").expect("perl");
    for ok in ["gofmt", "go", "golangci-lint", "podchecker"] {
        write_tool(&bin, ok, "exit 0");
    }
    write_tool(
        &bin,
        "perlcritic",
        "grep -q BAD perl/lib/A.pm && { echo finding; exit 1; }; exit 0",
    );
    let path = format!("{}:/usr/bin:/bin", bin.display());
    git(&origin, &["init", "-q", "-b", "main"]);
    git(&origin, &["add", "-A"]);
    git(&origin, &["commit", "-q", "-m", "start"]);
    let work = base.join("work");
    git(&base, &["clone", "-q", "origin", "work"]);
    (work, base, path)
}

fn lint(work: &Path, path: &str, args: &[&str]) -> (bool, String) {
    let mut all = vec!["tools/lint.sh"];
    all.extend_from_slice(args);
    let out = run(work, "sh", &all, path);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn script_selects_changed_languages_and_reports_findings() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_path = root.join("tools/lint.sh");
    if !root.join("tools").is_dir() {
        println!("no tools/ folder (unpacked crate file): test skipped");
        return;
    }
    let script = fs::read_to_string(&script_path).expect("tools/lint.sh is present");
    let (work, base, path) = setup(&script);

    // A clean branch: no language.
    let (ok, text) = lint(&work, &path, &[]);
    assert!(ok, "{text}");
    assert!(
        !text.contains("lint: go") && !text.contains("lint: perl"),
        "{text}"
    );

    // A new file that is not in git: only its language.
    fs::write(work.join("go/b.go"), "package a\n").expect("new file");
    let (ok, text) = lint(&work, &path, &[]);
    assert!(ok, "{text}");
    assert!(text.contains("lint: go is done"), "{text}");
    assert!(!text.contains("lint: perl"), "{text}");

    // A finding: exit 1 and the language is named.
    fs::remove_file(work.join("go/b.go")).expect("remove");
    fs::write(work.join("perl/lib/A.pm"), "1; BAD\n").expect("finding");
    let (ok, text) = lint(&work, &path, &[]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
    assert!(!text.contains("lint: go"), "{text}");

    // A named language and --list.
    let (_, text) = lint(&work, &path, &["--list"]);
    assert_eq!(text.lines().collect::<Vec<_>>(), ["go", "perl"], "{text}");

    // A missing tool is an error, not a skip.
    let (ok, text) = lint(&work, "/usr/bin:/bin", &["go"]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");

    let _ = fs::remove_dir_all(&base);
}
