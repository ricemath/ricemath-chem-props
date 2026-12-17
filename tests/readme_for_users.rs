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
    assert!(notes.contains("### Rust 0.1.2 (2026-12-14)"));
    assert!(notes.contains("### Rust 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### Rust 0.1.0 (2026-12-07)"));
    assert!(notes.find("0.1.2") < notes.find("0.1.1"));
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

/// Given the README, when its tables are listed, then none has four or more columns.
#[test]
fn no_table_has_four_or_more_columns() {
    for line in README.lines().filter(|line| line.starts_with('|')) {
        assert!(line.matches('|').count() <= 4, "wide table: {line}");
    }
}

/// Given each function section, when its inputs are read, then each item has every field.
#[test]
fn each_input_item_keeps_every_field() {
    let mut items = 0;
    for part in README.split("\n- **Inputs:**\n\n").skip(1) {
        let list = part.split("\n\n").next().unwrap_or_default();
        for item in list.lines() {
            assert!(item.starts_with("  - `"), "not an input item: {item}");
            for field in [": type `", "; unit ", "; meaning: ", "; limits: "] {
                assert!(item.contains(field), "no {field:?} in {item}");
            }
            assert!(!item.ends_with(".."), "doubled full stop: {item}");
            items += 1;
        }
    }
    assert!(items >= 100, "found {items} input items");
}

/// Given the Rust blocks of the README, when measured, then no line is over 72 characters.
#[test]
fn rust_lines_fit_the_narrow_column() {
    for block in README.split("```rust\n").skip(1) {
        let code = block.split("\n```").next().unwrap_or_default();
        for line in code.lines() {
            assert!(line.chars().count() <= 72, "long line: {line}");
        }
    }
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
