//! Given/When/Then checks for the `NuGet` workflow and package metadata.
use std::fs;
use std::path::Path;

fn read(path: &str) -> Option<String> {
    // Workflow files are not included in the published crate.
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn nuget_workflow_publishes_only_on_version_tags_with_pinned_actions() {
    // Given nuget.yml, when read, then only a v* tag publishes, each action has a full commit id
    // and no uses line names a workflow of another repository.
    let Some(nuget) = read(".github/workflows/nuget.yml") else {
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
    assert_eq!(targets(&nuget), release_targets);
    assert!(nuget.contains("tags: ['v*']"));
    assert!(nuget.contains("workflow_dispatch:"));
    assert!(nuget.contains("environment: nuget"));
    assert_eq!(nuget.matches("environment:").count(), 1);
    assert!(
        nuget.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(nuget.contains("is not set in the environment nuget"));
    assert!(nuget.contains("already on NuGet"));
    for line in nuget.lines() {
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
fn nuget_package_metadata_has_licence_readme_repository_and_cargo_version() {
    // Given the project file, when read, then it has the metadata and the Cargo.toml version.
    let Some(project) = read("csharp/src/RiceMath.ChemProps.csproj") else {
        return;
    };
    assert!(project.contains("<PackageId>RiceMath.ChemProps</PackageId>"));
    assert!(project.contains("<PackageLicenseExpression>MIT OR Apache-2.0<"));
    assert!(project.contains("<PackageReadmeFile>README.md<"));
    assert!(project.contains("<RepositoryUrl>https://github.com/ricemath/ricemath-chem-props<"));
    assert!(project.contains("<PackageProjectUrl>https://ricemath.com<"));
    assert!(project.contains(&format!("<Version>{}</Version>", env!("CARGO_PKG_VERSION"))));
    assert!(!project.contains("<PackageReference"));
}
