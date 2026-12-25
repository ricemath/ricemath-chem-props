//! Given/When/Then checks for the Maven Central workflow.
#[cfg(unix)]
mod tool_present;

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn read(path: &str) -> Option<String> {
    // Workflow files are not included in the published crate.
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn maven_workflow_publishes_only_on_version_tags_with_pinned_actions() {
    // Given maven.yml, when read, then only a v* tag publishes, actions are pinned
    // and the matrix is the one of c-release.yml.
    let Some(maven) = read(".github/workflows/maven.yml") else {
        return;
    };
    let release = read(".github/workflows/c-release.yml").unwrap();
    let targets = |text: &str| {
        text.lines()
            .filter_map(|line| line.trim().strip_prefix("- target: ").map(str::to_owned))
            .collect::<Vec<_>>()
    };
    // The C release adds Windows on ARM64 and level builds of the same targets.
    let mut release_targets = targets(&release);
    release_targets.retain(|target| target != "aarch64-pc-windows-msvc");
    release_targets.dedup_by(|b, a| a == b);
    let mut seen = Vec::new();
    release_targets.retain(|target| {
        let new = !seen.contains(target);
        seen.push(target.clone());
        new
    });
    assert_eq!(targets(&maven), release_targets);
    assert!(maven.contains("tags: ['v*']"));
    assert!(maven.contains("workflow_dispatch:"));
    assert!(maven.contains("environment: maven-central"));
    assert!(
        maven.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert_eq!(maven.matches("environment:").count(), 1);
    assert!(maven.contains("is not set in the environment maven-central"));
    assert!(maven.contains("already on Maven Central"));
    for line in maven.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses: ") {
            assert!(!action.starts_with("ricemath/"), "{action}");
            let (_, revision) = action.split_once('@').unwrap();
            let revision = revision.split_whitespace().next().unwrap();
            assert_eq!(revision.len(), 40, "{action}");
            assert!(revision.bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
    }
}

#[cfg(unix)]
#[test]
fn maven_replay_uses_the_uploaded_artifact_layout() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given the uploaded jar and POM, when replay runs, then it reads their common-root layout.
    let Some(maven) = read(".github/workflows/maven.yml") else {
        return;
    };
    let root = std::env::temp_dir().join(format!("chemprops-maven-layout-{}", std::process::id()));
    fs::create_dir_all(root.join("jarfile/target")).unwrap();
    fs::write(root.join("jarfile/pom.xml"), read("java/pom.xml").unwrap()).unwrap();
    let jar = format!(
        "jarfile/target/ricemath-chem-props-{}.jar",
        env!("CARGO_PKG_VERSION")
    );
    fs::write(root.join(jar), []).unwrap();
    let replay = maven
        .split_once("- name: Run the Java replay from the jar")
        .unwrap()
        .1;
    let script = replay
        .lines()
        .skip_while(|line| !line.contains("jar_file=") && !line.contains("version=$("))
        .take_while(|line| !line.contains("javac "))
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    assert_ne!(script, "");
    let result = std::process::Command::new("bash")
        .args(["-e", "-o", "pipefail", "-c", &script])
        .current_dir(&root)
        .output()
        .unwrap();
    fs::remove_dir_all(root).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn maven_jobs_select_a_jdk_that_can_compile_the_binding() {
    // Given Java 22 sources, when jar, replay and publish run, then each selects a suitable JDK.
    let Some(maven) = read(".github/workflows/maven.yml") else {
        return;
    };
    assert_eq!(
        maven
            .matches("name: Select a JDK with Java 22 support")
            .count(),
        3
    );
    let pom = read("java/pom.xml").unwrap();
    assert!(pom.contains("<artifactId>maven-compiler-plugin</artifactId>"));
}

#[cfg(unix)]
#[test]
fn maven_jdk_selection_accepts_supported_and_rejects_old_compilers() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // Given installed JDKs, when selection runs, then Java 21 fails and Java 25 is selected.
    let Some(maven) = read(".github/workflows/maven.yml") else {
        return;
    };
    let step = maven
        .split_once("- name: Select a JDK with Java 22 support")
        .unwrap()
        .1;
    let script = step
        .split_once("        run: |\n")
        .unwrap()
        .1
        .lines()
        .take_while(|line| line.starts_with("          "))
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    let root = std::env::temp_dir().join(format!("chemprops-maven-jdk-{}", std::process::id()));
    for major in [21, 25] {
        let home = root.join(format!("jdk{major}"));
        fs::create_dir_all(home.join("bin")).unwrap();
        let compiler = home.join("bin/javac");
        fs::write(&compiler, format!("#!/bin/sh\necho 'javac {major}.0.1'\n")).unwrap();
        fs::set_permissions(&compiler, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let run = |supported: bool| {
        let mut cmd = std::process::Command::new("bash");
        cmd.args(["-e", "-o", "pipefail", "-c", &script])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("RUNNER_OS", "Linux")
            .env("JAVA_HOME", root.join("jdk21"))
            .env("GITHUB_ENV", root.join("environment"))
            .env("GITHUB_PATH", root.join("path"));
        if supported {
            cmd.env("JAVA_HOME_25_X64", root.join("jdk25"));
        }
        cmd.output().unwrap()
    };
    let old = run(false);
    assert!(!old.status.success());
    assert!(String::from_utf8_lossy(&old.stderr).contains("no JDK 22 or later"));
    let supported = run(true);
    assert!(
        supported.status.success(),
        "{}",
        String::from_utf8_lossy(&supported.stderr)
    );
    assert!(
        fs::read_to_string(root.join("environment"))
            .unwrap()
            .contains("jdk25")
    );
    assert!(
        fs::read_to_string(root.join("path"))
            .unwrap()
            .contains("jdk25/bin")
    );
    fs::remove_dir_all(root).unwrap();
}
