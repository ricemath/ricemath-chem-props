//! Checks the C release workflow file and its documentation page.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(rel)).unwrap_or_default()
}

/// Returns the problems found in a workflow text. An empty list means the text is good.
fn problems(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for needle in [
        "'v*'",
        "'c-v*'",
        "workflow_dispatch:",
        "SHA256SUMS.txt",
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(needle) {
            found.push(format!("missing {needle}"));
        }
    }
    let mut uses_count = 0;
    for line in text.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("- uses: ") {
            uses_count += 1;
            let sha = rest.split_once('@').map_or("", |p| p.1);
            let sha = sha.split_whitespace().next().unwrap_or("");
            if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
                found.push(format!("unpinned action: {line}"));
            }
        }
    }
    if uses_count == 0 {
        found.push("no uses lines".to_string());
    }
    let release = text.split("\n  release:\n").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/") {
        found.push("release job is not gated on a tag push".to_string());
    }
    found
}

#[test]
fn workflow_is_good() {
    let text = read(".github/workflows/c-release.yml");
    assert_eq!(problems(&text), Vec::<String>::new());
}

#[test]
fn workflow_check_fails_without_push_gate() {
    let text =
        read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(problems(&text).iter().any(|_| true));
}

#[test]
fn workflow_check_fails_with_unpinned_action() {
    let text = read(".github/workflows/c-release.yml").replace(
        "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2",
        "actions/upload-artifact@v7",
    );
    assert!(problems(&text).iter().any(|_| true));
}

#[test]
fn docs_have_prebuilt_section() {
    let doc = read("docs/c-api.md");
    assert!(doc.contains("## Prebuilt archives"));
    assert!(doc.contains("https://github.com/ricemath/ricemath-chem-props/releases"));
    assert!(doc.contains("ricemath-chem-props-capi-<version>-<target>"));
    assert!(doc.contains("sha256sum -c SHA256SUMS.txt"));
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let text = read(".github/workflows/c-release.yml");
    let build = text.split("\n  release:\n").next().unwrap_or("");
    let entries = build.matches("\n          - target: ").count();
    assert_eq!(entries, 10);
    assert_eq!(build.matches("level: baseline").count(), 6);
    assert_eq!(build.matches("level: x86-64-v3").count(), 2);
    assert_eq!(build.matches("level: x86-64-v4").count(), 2);
    assert!(build.contains("target: aarch64-pc-windows-msvc"));
    assert!(build.contains("os: windows-11-arm"));
}

#[test]
fn level_builds_remove_fma_and_never_use_native() {
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
}

#[test]
fn release_counts_ten_archives() {
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("-eq 10"));
    assert!(!text.contains("-eq 5"));
    assert!(text.contains("archives=(*.tar.gz *.zip)"));
}

#[test]
fn docs_list_archives_normal_first() {
    let doc = read("docs/c-api.md");
    let normal = doc
        .find("| baseline | Normal and recommended |")
        .unwrap_or(usize::MAX);
    let v3 = doc.find("| x86-64-v3 |").unwrap_or(0);
    assert!(normal < v3);
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
