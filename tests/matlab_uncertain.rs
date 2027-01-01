//! MATLAB uncertainty support: the page keeps its order and the generated table is current.

use std::process::Command;

const PAGE: &str = include_str!("../docs/matlab.md");
const GATEWAY: &str = include_str!("../matlab/src/mex_core.c");
const TABLE: &str = include_str!("../matlab/generated/ricemath_chemprops_mex_table.h");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");

#[test]
fn given_the_page_when_read_then_plain_first_and_uncertainty_later() {
    // Given docs/matlab.md, when read in order, then the plain call comes first and the section
    // shows both calls, states that plain calls do not change, names independence and the handle.
    let at = PAGE
        .find("\n## Numbers with an uncertainty\n")
        .expect("section");
    assert!(PAGE.find("\n## Quick start\n").unwrap() < at);
    assert!(!PAGE[..at].to_lowercase().contains("std_dev"));
    let end = PAGE[at + 1..]
        .find("\n## ")
        .map_or(PAGE.len(), |n| at + 1 + n);
    let section = &PAGE[at..end];
    for need in [
        "Plain calls do not change",
        "independent",
        "lorentz_sigma(3, 4)",
        "gradient",
        "plain `double`",
        "ricemath:chemprops:near_limit",
    ] {
        assert!(section.contains(need), "{need}");
    }
}

#[test]
fn given_the_scope_when_listed_then_every_scalar_in_scope_name_is_in_the_table() {
    // Given the in-scope functions that the plain table binds, when the uncertain table is
    // read, then each has an uncertain entry.
    let mut checked = 0;
    for line in SCOPE.lines().filter(|l| l.contains("| In scope |")) {
        let name = line
            .split('`')
            .nth(1)
            .and_then(|n| n.split("::").nth(1))
            .unwrap_or("");
        if !TABLE.contains(&format!("{{\"{name}\", ")) {
            continue;
        }
        assert!(
            TABLE.contains(&format!("{{\"{name}\", rm_chemprops_{name}_propagate}}")),
            "{name}"
        );
        checked += 1;
    }
    assert!(checked > 20, "{checked}");
    assert!(GATEWAY.contains("ricemath:chemprops:near_limit"));
}

#[test]
fn given_the_generator_when_checked_then_files_are_current() {
    // Given the header and the generator, when --check runs, then the output matches the disk.
    let Ok(out) = Command::new("python3")
        .args(["-I", "tools/matlab/gen_mex.py", "--check"])
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("Package-only check omitted: python3");
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
