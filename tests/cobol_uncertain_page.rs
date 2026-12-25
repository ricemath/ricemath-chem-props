//! The COBOL copybooks cover each scalar function, and the page shows plain calls first.

use std::fs;

#[cfg(unix)]
mod tool_present;

/// Given the C header and the COBOL copybook, when each scalar `_propagate` call is listed,
/// then the copybook has a `-U` paragraph that calls it, and the reference table has a row.
#[test]
fn every_scalar_function_has_a_paragraph_and_a_reference_row() {
    let header = fs::read_to_string("capi/include/ricemath_chemprops_uncertain.h").expect("header");
    let copy = fs::read_to_string("cobol/copy/RMCPUNP.cpy").expect("copybook");
    let table = fs::read_to_string("tests/data/uncertain_reference.tsv").expect("table");
    let mut count = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_chemprops_") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once("_propagate(const double *x") else {
            continue;
        };
        assert!(tail.contains("rm_measured_out *out"));
        let para = format!("{}-U.", name.to_uppercase().replace('_', "-"));
        assert!(copy.contains(&para), "missing paragraph {para}");
        assert!(copy.contains(&format!("\"rm_chemprops_{name}_propagate\"")));
        assert!(
            table.contains(&format!("\n{name}_propagate\t")),
            "no reference row for {name}"
        );
        count += 1;
    }
    assert_eq!(count, 38);
}

/// Given the COBOL page, when its sections are read, then the plain calls come before the
/// uncertainty section, which shows both calls, the note and the unchanged plain calls.
#[test]
fn cobol_page_plain_first_then_measured() {
    let page = fs::read_to_string("docs/cobol.md").expect("page");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    let head = &page[..section];
    assert!(!head.contains("std_dev") && !head.contains("measured"));
    let tail = &page[section..];
    for word in [
        "Plain calls do not change",
        "near_limit",
        "NOTE-TEXT-U",
        "std_dev",
        "RMU-R",
    ] {
        assert!(tail.contains(word), "missing {word}");
    }
}

/// Given the generator, when it runs again, then the copybooks do not change.
#[cfg(unix)]
#[test]
fn generated_copybooks_are_current() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let before = fs::read_to_string("cobol/copy/RMCPUNP.cpy").expect("copybook");
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_cobol_uncertain.py"])
        .status()
        .expect("python3");
    assert!(status.success());
    assert_eq!(
        before,
        fs::read_to_string("cobol/copy/RMCPUNP.cpy").expect("copybook")
    );
}
