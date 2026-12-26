//! The Fortran page shows the plain call first and the measured call later.

use std::fs;

#[cfg(unix)]
mod tool_present;
use std::sync::Mutex;

/// The generator test rewrites the Fortran files; the tests that read them wait for it.
static FORTRAN_FILES: Mutex<()> = Mutex::new(());

/// Given the Fortran page, when its sections are read, then the plain example comes before the
/// uncertainty section, which shows both calls, the notes and the unchanged plain calls.
#[test]
fn fortran_page_plain_first_then_measured() {
    let page = fs::read_to_string("docs/fortran.md").expect("page");
    let example = page.find("## Example").expect("example section");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    assert!(example < section);
    let head = &page[example..section];
    assert!(!head.contains("std_dev") && !head.contains("measured"));
    let tail = &page[section..];
    for word in [
        "Plain calls do not change",
        "near_limit",
        "note_text",
        "std_dev",
        "exact(",
        "corr",
    ] {
        assert!(tail.contains(word), "missing {word}");
    }
}

/// Given the Fortran sources, when the module is read, then the generic keeps the plain
/// specific procedure and the plain module is not changed to know about measured numbers.
#[test]
fn fortran_sources_keep_plain_specifics() {
    let _guard = FORTRAN_FILES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let unit = fs::read_to_string("fortran/src/ricemath_chemprops_uncertain.f90").expect("unit");
    assert!(unit.contains("interface antoine_pressure"));
    assert!(unit.contains("procedure :: plain_antoine_pressure"));
    assert!(unit.contains("module procedure antoine_pressure_m"));
    let plain = fs::read_to_string("fortran/src/ricemath_chemprops.f90").expect("plain");
    assert!(!plain.contains("measured"));
}

/// Given the generator, when it runs again, then the committed module is the same text.
#[cfg(unix)]
#[test]
fn fortran_module_matches_generator() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    if !tool_present::tool_present("git", "--version") {
        return;
    }
    let _guard = FORTRAN_FILES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/gen_fortran_uncertain.py"])
        .output()
        .expect("python3");
    assert!(out.status.success());
    let status = std::process::Command::new("git")
        .args([
            "diff",
            "--quiet",
            "--",
            "fortran/src/ricemath_chemprops_uncertain.f90",
        ])
        .status()
        .expect("git");
    assert!(status.success());
}
