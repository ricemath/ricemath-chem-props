//! Checks of the plain-first language pages (feature file tests/features/chemprops_examples.feature).
use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

#[test]
fn plain_calls_come_first_then_measured_section() {
    // Given the Python and R pages, when read, then the plain example precedes the measured section.
    for (rel, plain) in [
        ("python/README.md", "## Quick start"),
        ("r/README.md", "## Quick start"),
    ] {
        let text = read(rel);
        let q = text.find(plain).expect("quick start");
        let m = text.find("## Measured inputs").expect("measured section");
        assert!(q < m, "{rel}");
        assert!(!text[..m].to_lowercase().contains("uncertain"), "{rel}");
        assert!(
            text[m..].contains("plain calls do not change")
                || text[m..].contains("Plain calls do not change"),
            "{rel}"
        );
    }
    assert!(read("docs/python.md").contains("plain calls do not change"));
}

#[test]
fn every_in_scope_function_has_a_python_section() {
    // Given the scope page, when in-scope names are listed, then the Python page has each name.
    let page = read("python/README.md");
    let mut count = 0;
    for line in read("docs/uncertainty-scope.md").lines() {
        if !line.contains("| In scope |") {
            continue;
        }
        let name = line.split('`').nth(1).unwrap().rsplit("::").next().unwrap();
        if name.ends_with("_u") || name.ends_with("_propagate") {
            continue;
        }
        count += 1;
        assert!(page.contains(&format!("### `{name}`")), "{name}");
    }
    assert!(count > 0);
}
