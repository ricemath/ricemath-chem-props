//! Given/When/Then checks for the Maven Central workflow.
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
    assert_eq!(targets(&maven), targets(&release));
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

#[test]
fn maven_replay_uses_the_uploaded_artifact_layout() {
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
    assert!(!script.is_empty());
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
