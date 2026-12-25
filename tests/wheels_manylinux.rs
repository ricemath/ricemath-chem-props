//! Given/When/Then checks for the local platform workflows.
use std::fs;
use std::path::Path;

fn read(path: &str) -> Option<String> {
    // Workflow files are not included in the published crate.
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn platform_template_document_has_library_values() {
    // Given a checkout, when the template guide is read, then it lists this library's values.
    if read(".github/workflows/release-ci.yml").is_none() {
        return;
    }
    let guide = read("docs/ci-template.md").expect("template guide must exist in the checkout");
    for value in [
        "15fc77b485c44db343662499f8178473234f911f",
        "ricemath-chem-props",
        "ricemath-chem-props-capi",
        "ricemath_chem_props_capi",
        "ricemath_chemprops.h",
        "ricemath-chem-props-wasm",
        "pyrmathchemprops",
    ] {
        assert!(guide.contains(value), "missing {value}");
    }
}

#[test]
fn workflows_use_local_jobs_and_portable_runners() {
    // Given all workflows, when inspected, then actions are pinned and runners are supported.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        let workflow = fs::read_to_string(&path).unwrap();
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(
                !workflow.contains(forbidden),
                "{}: {forbidden}",
                path.display()
            );
        }
        for line in workflow.lines() {
            let line = line.trim().trim_start_matches("- ");
            if let Some(action) = line.strip_prefix("uses: ") {
                assert!(!action.contains("/.github/workflows/"));
                let (_, revision) = action.split_once('@').unwrap();
                let revision = revision.split_whitespace().next().unwrap();
                assert_eq!(revision.len(), 40);
                assert!(revision.bytes().all(|byte| byte.is_ascii_hexdigit()));
            }
        }
    }
}

#[test]
fn wheels_replay_uses_library_tests_on_every_platform() {
    // Given built wheels, when each platform tests them, then this library's replay is used.
    let Some(workflow) = read(".github/workflows/wheels.yml") else {
        return;
    };
    for text in [
        "quay.io/pypa/manylinux2014_x86_64",
        "quay.io/pypa/manylinux2014_aarch64",
        "quay.io/pypa/manylinux2014_i686",
        "quay.io/pypa/musllinux_1_2_x86_64",
        "quay.io/pypa/musllinux_1_2_aarch64",
        "windows-11-arm",
        "RUSTUP_TOOLCHAIN=stable",
        "RUSTUP_TOOLCHAIN: stable",
        "LIB_REPLAY_EXAMPLE: fixture_results",
        "LIB_PYTHON_PACKAGE: pyrmathchemprops",
    ] {
        assert!(workflow.contains(text), "missing {text}");
    }
    // Two wheel builds and the free-threaded job.
    assert_eq!(workflow.matches("python/tests/test_replay.py").count(), 3);
    assert_eq!(
        workflow
            .matches("RICEMATH_CHEM_PROPS_EXPECT_PYO3=1")
            .count(),
        2
    );
    assert!(!workflow.contains("catalog"));
    assert!(!workflow.contains("wheel_replay.py"));
    assert!(!workflow.contains("ricemath-roots"));
}

#[test]
fn wheels_workflow_has_extra_sdist_and_freethreaded_jobs() {
    // Given wheels.yml, when read, then the sdist and freethreaded jobs exist, their artifacts
    // start with extra-, and publish still takes only wheels-*.
    let Some(workflow) = read(".github/workflows/wheels.yml") else {
        return;
    };
    for job in ["  sdist:\n", "  freethreaded:\n", "  publish:\n"] {
        assert!(workflow.contains(job), "missing job {job}");
    }
    let (_, rest) = workflow.split_once("  sdist:\n").unwrap_or_default();
    let (extra, publish) = rest.split_once("  publish:\n").unwrap_or_default();
    assert!(extra.contains("name: extra-sdist"));
    assert!(extra.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}"));
    assert!(extra.contains("tools/python/sdist_install_check.sh"));
    assert!(extra.contains("--no-default-features --features free-threaded"));
    assert!(extra.contains("python/tests/test_threads_four.py"));
    assert!(extra.contains("assert not sys._is_gil_enabled()"));
    assert!(
        !extra.contains("_lib"),
        "the sdist job must not copy a C library"
    );
    assert!(publish.contains("pattern: wheels-*"));
    assert!(publish.contains("needs: wheels\n"));
    assert!(!publish.contains("extra-"));
}

#[test]
fn platform_workflows_keep_template_jobs_and_values() {
    // Given the local template copies, when adapted, then matrices and local names remain.
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let Some(workflow) = read(&format!(".github/workflows/{name}")) else {
            return;
        };
        let source = read(&format!("docs/sources/ci-template/{name}")).unwrap();
        let matrix = |text: &str| {
            text.lines()
                .skip_while(|line| line.trim() != "matrix:")
                .take_while(|line| line.trim() != "steps:" && !line.starts_with("    runs-on:"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        // c-release.yml adds Windows on ARM64 and level builds to the template matrix.
        if name != "c-release.yml" {
            assert_eq!(matrix(&workflow), matrix(&source), "{name}");
        }
        assert!(workflow.contains("LIB_CAPI_PACKAGE: ricemath-chem-props-capi"));
        assert!(!workflow.contains("ricemath-roots"));
        assert!(workflow.contains("GIT_CONFIG_VALUE_1: "));
        if name == "release-ci.yml" {
            for job in ["native", "musl", "emulated"] {
                assert!(workflow.contains(&format!("\n  {job}:\n")));
            }
            assert!(workflow.contains("tags: ['v*']"));
            assert!(workflow.contains("workflow_dispatch:"));
        }
    }
}
