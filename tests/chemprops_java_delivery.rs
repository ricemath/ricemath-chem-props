//! Given/When/Then checks for the Java delivery
//! (feature file `tests/features/chemprops_java_delivery.feature`).
use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn plain_example_comes_before_uncertainty_section() {
    // Given java/README.md, when the order is checked, then the plain example is first.
    let readme = fs::read_to_string(root().join("java/README.md")).unwrap();
    let example = readme.find("\n## Example\n").unwrap();
    let uncertainty = readme.find("\n## Uncertainty\n").unwrap();
    assert!(example < uncertainty);
    assert!(
        !readme[example..uncertainty]
            .to_lowercase()
            .contains("measured")
    );
    assert!(readme.contains("plain call above does not change"));
    assert!(readme[uncertainty..].contains("Side by side"));
}

#[test]
fn documented_uncertain_example_is_in_the_readme() {
    // Given the example source, when the README is read, then it holds the source and output.
    let readme = fs::read_to_string(root().join("java/README.md")).unwrap();
    let src = fs::read_to_string(root().join("java/src/test/java/UncertainExample.java")).unwrap();
    assert!(readme.contains(src.trim()));
    assert!(readme.contains("same nominal bits: true"));
}

#[test]
fn every_propagate_method_has_measured_overload() {
    // Given the Java source, when methods are counted, then no Propagate lacks an overload.
    let java =
        fs::read_to_string(root().join("java/src/main/java/com/ricemath/chemprops/ChemProps.java"))
            .unwrap();
    let mut n = 0;
    for line in java.lines() {
        if let Some(rest) = line.trim().strip_prefix("public static Propagated ") {
            if let Some((name, _)) = rest.split_once("Propagate(") {
                n += 1;
                assert!(
                    java.contains(&format!("public static Propagated {name}(")),
                    "{name}"
                );
            }
        }
    }
    assert!(n >= 39, "found {n}");
}
