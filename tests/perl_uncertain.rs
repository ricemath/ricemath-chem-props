//! Perl uncertainty support: the stubbed Perl test runs, and the page keeps its order.

use std::process::Command;

const PAGE: &str = include_str!("../docs/perl.md");
const MODULE: &str = include_str!("../perl/lib/Math/RiceMath/ChemProps.pm");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");

#[test]
fn given_stubbed_ffi_when_perl_test_runs_then_it_passes() {
    // Given perl/t/12-uncertain.t with stubbed FFI calls, when it runs, then every check passes.
    let Ok(out) = Command::new("perl")
        .args(["-Iperl/lib", "perl/t/12-uncertain.t"])
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: perl"
        );
        eprintln!("Package-only check omitted: perl");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Test2/V0") {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: Perl module Test2::V0"
        );
        eprintln!("Package-only check omitted: Perl module Test2::V0");
        return;
    }
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("not ok"), "{text}");
}

#[test]
fn given_the_page_when_read_then_plain_first_and_uncertainty_later() {
    // Given docs/perl.md, when read in order, then the plain call comes first and the section
    // shows both calls, states that plain calls do not change and names independence.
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
        "lorentz_sigma( 3, 4 )",
        "gradient",
    ] {
        assert!(section.contains(need), "{need}");
    }
}

#[test]
fn given_the_scope_when_listed_then_every_scalar_in_scope_name_is_wired() {
    // Given the scalar in-scope functions of the scope page that the Perl table names, when the
    // module list is read, then each name appears in the uncertain list.
    let list = &MODULE[MODULE.find("my %UNCERTAIN").unwrap()..];
    let list = &list[..list.find(");").unwrap()];
    let mut checked = 0;
    for line in SCOPE.lines().filter(|l| l.contains("In scope")) {
        let name = line
            .split('`')
            .nth(1)
            .and_then(|n| n.split("::").nth(1))
            .unwrap_or("");
        let in_table =
            MODULE.contains(&format!("'{name}'")) || MODULE.contains(&format!(" {name} "));
        if name.starts_with("joback_cp") || name.starts_with("joback_visc") || !in_table {
            continue;
        }
        if ["kay_", "group_sum", "dippr_", "nasa", "shomate", "wagner"]
            .iter()
            .any(|p| name.starts_with(p))
        {
            continue;
        }
        assert!(list.contains(name), "{name}");
        checked += 1;
    }
    assert!(checked > 20, "{checked}");
}
