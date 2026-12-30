//! Given/When/Then checks that the Ada package has its final author and maintainer fields.

use std::fs;
use std::path::PathBuf;

/// `None` when the ada/ folder is absent (a packed crate); otherwise the text of ada/alire.toml.
fn alire() -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada").is_dir() {
        println!("ada/ folder absent: ada package fields not checked");
        return None;
    }
    Some(fs::read_to_string(root.join("ada/alire.toml")).expect("ada/alire.toml is missing"))
}

#[test]
fn ada_authors_are_final() {
    // Given the Ada package file, when read, then authors is exactly Kevin J. Rice.
    let Some(text) = alire() else { return };
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("authors")).collect();
    assert_eq!(lines, vec!["authors = [\"Kevin J. Rice\"]"]);
}

#[test]
fn ada_maintainers_are_final() {
    // Given the Ada package file, when read, then maintainers is exactly the final contact.
    let Some(text) = alire() else { return };
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("maintainers"))
        .collect();
    assert_eq!(
        lines,
        vec!["maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]"]
    );
}

#[test]
fn ada_package_name_unchanged() {
    // Given the Ada package file, when read, then the package name is ricemath_chem_props.
    let Some(text) = alire() else { return };
    assert!(text.lines().any(|l| l == "name = \"ricemath_chem_props\""));
}
