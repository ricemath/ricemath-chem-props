//! Given/When/Then checks for the `NuGet` workflow and package metadata.
use std::fs;
use std::path::Path;

fn read(path: &str) -> Option<String> {
    // Workflow files are not included in the published crate.
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn nuget_workflow_uploads_the_artifact_and_has_no_publish_step_and_no_key() {
    // Given nuget.yml, when read, then it uploads nuget-package, has no publish step or key, and each
    // action has a full commit id.
    let Some(nuget) = read(".github/workflows/nuget.yml") else {
        return;
    };
    assert!(nuget.contains("name: nuget-package"));
    assert!(nuget.contains("bash csharp/pack.sh target/csharp/native"));
    for word in [
        "nuget push",
        "secrets.",
        "environment:",
        "NUGET_API_KEY",
        "api-key",
    ] {
        assert!(!nuget.contains(word), "{word}");
    }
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
fn gate_runs_the_pack_script_and_the_script_replays_from_the_package() {
    // Given tools/gate.sh and csharp/pack.sh, when read, then the gate runs the script and the
    // script makes the package and replays the fixtures from it.
    let Some(gate) = read("tools/gate.sh") else {
        return;
    };
    assert!(gate.contains("\nbash csharp/pack.sh\n"));
    let pack = read("csharp/pack.sh").unwrap();
    assert!(pack.contains("dotnet pack csharp/src"));
    assert!(pack.contains("dotnet restore \"$out/pkgtest\" --source \"$out/pkg\""));
    assert!(pack.contains("PackageReplay.dll"));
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
