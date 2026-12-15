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

/// Given the README, when its start is read, then the Languages line comes before Install.
#[test]
fn languages_line_and_description_come_before_install() {
    let languages = README.find("**Languages:**");
    let description = README.find("This library works out the properties");
    let install = heading("## Install");
    assert!(languages.is_some() && description.is_some() && install.is_some());
    assert!(languages < description && description < install);
}

/// Given the README, when its sections are read, then they come in the page order.
#[test]
fn sections_are_in_page_order() {
    let mut last = 0;
    for name in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(at > last, "{name} is out of order");
        last = at;
    }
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

/// Given the README, when it is searched, then the old Other languages section is gone.
#[test]
fn has_no_other_languages_section_or_progress_status() {
    assert!(heading("## Other languages").is_none());
    assert!(!README.contains("# Other languages"));
    assert!(!README.contains("not yet published"));
}

/// Given the README, when the release notes are read, then they have dates and a link to the log.
#[test]
fn release_notes_have_dates_and_changelog_link() {
    let notes = heading("## Release notes").map_or("", |start| &README[start..]);
    assert!(notes.contains("### Rust 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### Rust 0.1.0 (2026-12-07)"));
    assert!(notes.find("0.1.1") < notes.find("0.1.0"));
    assert!(notes.contains("/blob/main/CHANGELOG.md"));
}

/// Given the README, when it is searched, then the footer holds the home page, copyright and licence.
#[test]
fn footer_has_home_page_copyright_and_licence() {
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

/// Given the README, when each function section is read, then it has all parts of the form.
#[test]
fn each_function_section_has_every_part() {
    let functions = heading("## Functions").map_or("", |start| &README[start..]);
    let sections: Vec<&str> = functions.split("\n### `").skip(1).collect();
    assert!(sections.len() >= 60, "found {} sections", sections.len());
    for section in sections {
        let name = section.split('`').next().unwrap_or_default();
        let section = section.split("\n## ").next().unwrap_or_default();
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(part), "{name} has no {part}");
        }
    }
}

/// Given the benchmark document, when read, then all batch measurements have the table format.
#[test]
fn batch_benchmark_table_and_repeat_command() {
    let document =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
            .unwrap();
    let rows: Vec<Vec<&str>> = document
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| line.split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 18);
    assert!(document.contains(
        "| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |"
    ));
    for function in ["dippr_100_batch", "nasa7_cp_r_batch", "shomate_cp_batch"] {
        for kind in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let matches: Vec<_> = rows
                    .iter()
                    .filter(|row| {
                        row[1] == format!("`{function}`") && row[2] == kind && row[3] == size
                    })
                    .collect();
                assert_eq!(matches.len(), 1, "{function} {kind} {size}");
                let row = matches[0];
                assert_eq!(row.len(), 8);
                for value in &row[4..7] {
                    let ns: f64 = value.parse().unwrap();
                    assert!(ns.is_finite() && ns > 0.0);
                }
            }
        }
    }
    assert!(document.contains("cargo bench --offline --locked -j 2 --features simd --bench batch"));
    assert!(document.contains("--test --ignored --nocapture"));
    assert!(document.contains("Processor family:"));
    assert!(document.contains("Compiler: rustc"));
}

/// Given the README, when read, then SIMD activation and unchanged result bits are explicit.
#[test]
fn simd_feature_instructions_and_result_bits() {
    assert!(README.contains("features = [\"simd\"]"));
    assert!(README.contains("off by default"));
    assert!(README.contains("same bits"));
    assert!(README.contains("AVX2") && README.contains("NEON"));
    assert!(README.contains("docs/benchmarks.md"));
}
