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
