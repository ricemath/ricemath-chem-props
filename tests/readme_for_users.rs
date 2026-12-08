//! Checks that the README is a crate page for Rust users.

/// The README text, as crates.io shows it.
const README: &str = include_str!("../README.md");

/// Gives the byte offset of a heading line, or `None` when the heading is absent.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

/// Given the README, when its first line is read, then it is the crate name.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-chem-props"));
}

/// Given the README, when its sections are read, then Install, Example and Citations come in order.
#[test]
fn install_example_citations_in_order() {
    let install = heading("## Install");
    let example = heading("## Example");
    let citations = heading("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
}

/// Given the README, when it is searched, then it shows the cargo add command.
#[test]
fn has_cargo_add_line() {
    assert!(README.contains("cargo add ricemath-chem-props"));
}

/// Given the README, when it is searched, then no repository-work text occurs.
#[test]
fn has_no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

/// Given the README, when Other languages exists, then it comes after Example.
#[test]
fn other_languages_after_example() {
    if let Some(other) = heading("## Other languages") {
        assert!(heading("## Example").is_some_and(|example| example < other));
    }
}

/// Given the README, when Other languages is read, then each language has a header, status and link.
#[test]
fn each_language_has_header_status_and_link() {
    let other = heading("## Other languages").map_or("", |start| &README[start..]);
    let mut rest = other;
    for (name, doc) in [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ] {
        let marker = format!("\n### {name}\n");
        let (_, after) = rest.split_once(&marker).unwrap_or_default();
        assert!(!after.is_empty(), "missing or out-of-order header {name}");
        let section = after.split("\n#").next().unwrap_or_default();
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "no status for {name}"
        );
        assert!(section.contains(&format!("]({doc})")), "no link for {name}");
        rest = after;
    }
}
