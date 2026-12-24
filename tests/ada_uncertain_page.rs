//! The Ada page shows the plain call first and the measured call later.

use std::fs;

/// Given the Ada page, when its sections are read, then the plain example comes before the
/// uncertainty section, which shows both calls, the notes and the unchanged plain calls.
#[test]
fn ada_page_plain_first_then_measured() {
    let page = fs::read_to_string("docs/ada.md").expect("page");
    let example = page.find("## Example").expect("example section");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    assert!(example < section);
    let head = &page[..section];
    assert!(!head.contains("Std_Dev"));
    let tail = &page[section..];
    for word in [
        "Plain calls do not change",
        "near_limit",
        "Unavailable_Value",
        "Uncertain_Error",
        "std_dev",
    ] {
        assert!(tail.contains(word), "missing {word}");
    }
}

/// Given the Ada sources, when the measured overloads are read, then the Antoine pair and the
/// Image function exist and the plain signatures are still there.
#[test]
fn ada_sources_have_both_forms() {
    let spec = fs::read_to_string("ada/src/ricemath_chem_props-vapor.ads").expect("spec");
    assert!(spec.contains("function Antoine_Pressure (A, B, C, T : Real) return Result;"));
    assert!(spec.contains("(A, B, C, T : U.Measured; R : U.Matrix_Access := null)"));
    let unit = fs::read_to_string("ada/src/ricemath_chem_props-uncertain.ads").expect("unit");
    assert!(unit.contains("function Image (N : Note) return String;"));
}
