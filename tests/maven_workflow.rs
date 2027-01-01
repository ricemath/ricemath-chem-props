//! Given/When/Then checks for the Maven Central workflow.
#[cfg(unix)]
mod tool_present;

use std::fs;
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
fn maven_jobs_set_up_a_jdk_that_can_compile_the_binding() {
    // Given Java 22 sources, when jar, replay and publish run, then each sets up Java 25.
    let Some(maven) = read(".github/workflows/maven.yml") else {
        return;
    };
    assert_eq!(
        maven
            .matches("uses: actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961 # v5")
            .count(),
        3
    );
    assert_eq!(maven.matches("distribution: temurin").count(), 3);
    assert_eq!(maven.matches("java-version: '25'").count(), 3);
    assert!(!maven.contains("JAVA_HOME_"));
    let pom = read("java/pom.xml").unwrap();
    assert!(pom.contains("<artifactId>maven-compiler-plugin</artifactId>"));
}

fn read_when_folder_present(folder: &str, path: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(folder).is_dir() {
        eprintln!("Skipping {path}: {folder}/ is absent from this package");
        return None;
    }
    Some(fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}")))
}

#[test]
fn loader_error_regressions_run_from_classes_and_jar_on_every_replay_platform() {
    // Given the gate, when Java runs, then ErrorTest runs from both classes and the jar.
    if let Some(gate) = read_when_folder_present("tools", "tools/gate.sh") {
        assert!(gate.contains(
            "for t in ReplayTest CoverageTest ErrorTest ThreadTest ReadmeTest PropagateTest; do"
        ));
        assert!(gate.contains("-cp target/java/classes:target/java/test-classes \"$t\""));
        assert!(gate.contains("for t in ReplayTest CoverageTest ErrorTest; do"));
        assert!(gate.contains(
            "-cp \"target/java-jar/ricemath-chem-props.jar:target/java/test-classes\" \"$t\""
        ));
    }
    // Given the Maven replay, when the jar is tested, then all five platforms run ErrorTest.
    if let Some(maven) = read_when_folder_present(".github", ".github/workflows/maven.yml") {
        let replay = maven
            .split_once("\n  replay:\n")
            .unwrap()
            .1
            .split_once("\n  publish:\n")
            .unwrap()
            .0;
        assert!(replay.contains("for t in ReplayTest CoverageTest ErrorTest; do"));
        for platform in [
            "ubuntu-24.04",
            "ubuntu-24.04-arm",
            "macos-15-intel",
            "macos-15",
            "windows-2025",
        ] {
            assert!(
                replay
                    .lines()
                    .any(|line| line.trim() == format!("- os: {platform}"))
            );
        }
        assert!(replay.contains("-cp \"${jar_file}${separator}target/test-classes\" \"$t\""));
    }
}
