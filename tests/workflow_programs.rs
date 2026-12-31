//! Given/When/Then checks of the release workflows: each program is installed, each `LIB_` name is
//! defined, and the CPAN version step compares the tag with the tarball.
use std::fs;
use std::path::Path;

/// The workflow files, or `None` when the folder is absent (unpacked crate file).
fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let Ok(entries) = fs::read_dir(&dir) else {
        println!("no .github/workflows folder here; check skipped");
        return None;
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            files.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    Some(files)
}

/// Split a workflow into jobs: the text between two two-space-indented keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
        } else if in_jobs && !line.starts_with(' ') && !line.is_empty() {
            in_jobs = false;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':')
        {
            out.push((line.trim().trim_end_matches(':').to_owned(), String::new()));
        } else if let (true, Some(last)) = (in_jobs, out.last_mut()) {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn names_after<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(prefix) {
        let tail = &rest[i..];
        let len = tail
            .bytes()
            .take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
            .count();
        found.push(&tail[..len]);
        rest = &tail[len.max(1)..];
    }
    found
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for name in names_after(text, "LIB_") {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{name}:")));
        if !defined && !missing.contains(&name.to_owned()) {
            missing.push(name.to_owned());
        }
    }
    missing
}

#[test]
fn every_lib_name_used_is_defined() {
    // Given each workflow, when read, then each `$LIB_` name that is used is defined.
    let Some(files) = workflows() else { return };
    for (name, text) in files {
        assert_eq!(undefined_lib_names(&text), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn an_undefined_lib_name_is_reported() {
    // Given a workflow with an undefined `$LIB_` name, when checked, then it is named.
    let text =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_MISSING".to_owned()]);
}

#[test]
fn programs_are_installed_in_the_job_that_calls_them() {
    // Given each job, when read, then cpanm, pytest and the Java tools are set up before use.
    let Some(files) = workflows() else { return };
    for (file, text) in files {
        for (job, body) in jobs(&text) {
            let at = format!("{file} job {job}");
            if let Some(first) = body.find("cpanm --") {
                let before = &body[..first];
                assert!(
                    before.contains("install -y cpanminus"),
                    "{at}: cpanm not installed"
                );
                assert!(
                    before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{at}"
                );
                assert!(
                    before.contains("$HOME/perl5/bin\" >> \"$GITHUB_PATH\""),
                    "{at}"
                );
            }
            if let Some(first) = body.find("-m pytest") {
                assert!(
                    body[..first].contains("pip install") && body[..first].contains("pytest"),
                    "{at}"
                );
            }
            let uses_java = body.lines().any(|l| {
                let l = l.trim();
                l.starts_with("javac ")
                    || l.starts_with("java ")
                    || l.starts_with("mvn ")
                    || l.contains("run: mvn ")
            });
            if uses_java {
                assert!(body.contains("actions/setup-java@"), "{at}: no setup-java");
                assert!(body.contains("distribution: temurin"), "{at}");
            }
        }
    }
}

/// True when bash starts; the gate treats a missing bash as an error.
#[cfg(unix)]
fn bash_present() -> bool {
    let starts = std::process::Command::new("bash")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs bash"
    );
    starts
}

#[cfg(unix)]
#[test]
fn cpan_version_step_matches_tag_and_tarball() {
    // Given an empty tarball 0.2.0, when the step runs, then v0.2.0 and perl-v0.2.0 pass, v0.2.1 fails.
    if !bash_present() {
        return;
    }
    if workflows().is_none() {
        return;
    }
    assert!(run_version_step_with("v0.2.0", "0.2.0"));
    assert!(run_version_step_with("perl-v0.2.0", "0.2.0"));
    assert!(run_version_step_with("v0.2.0", "v0.2.0"));
    assert!(!run_version_step_with("v0.2.1", "0.2.0"));
}

#[cfg(unix)]
fn run_version_step_with(tag: &str, tar_version: &str) -> bool {
    let cpan = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/cpan.yml"),
    )
    .unwrap();
    let step = cpan
        .split_once("- name: Check version and duplicate release")
        .unwrap()
        .1;
    let script = step
        .split_once("        run: |\n")
        .unwrap()
        .1
        .lines()
        .take_while(|l| l.starts_with("          "))
        .map(str::trim)
        .take_while(|l| !l.starts_with("status="))
        .collect::<Vec<_>>()
        .join("\n");
    let root = std::env::temp_dir().join(format!(
        "chemprops-cpan-{}-{}-{}",
        std::process::id(),
        tag,
        tar_version
    ));
    fs::create_dir_all(root.join("dist")).unwrap();
    fs::write(
        root.join(format!("dist/Math-RiceMath-ChemProps-{tar_version}.tar.gz")),
        [],
    )
    .unwrap();
    let ok = std::process::Command::new("bash")
        .args(["-e", "-o", "pipefail", "-c", &script])
        .current_dir(&root)
        .env("GITHUB_REF_NAME", tag)
        .output()
        .unwrap()
        .status
        .success();
    fs::remove_dir_all(root).unwrap();
    ok
}
