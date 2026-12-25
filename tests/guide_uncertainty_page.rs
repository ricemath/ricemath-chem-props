//! Checks the guide page "numbers with an uncertainty": the plain call comes first, the second
//! section says nothing changes, and each non-Rust code line is a line of the page of its language.

use std::fs;

const PAGE: &str = "docs/guide/numbers-with-an-uncertainty.md";

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// Given the guide, when its headings are read, then the second section is the one that says
/// nothing changes without uncertainty.
#[test]
fn second_section_says_nothing_changes() {
    let page = read(PAGE);
    let heads: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    assert!(page.contains("It takes no new argument."));
}

/// Given the guide, when each example is read, then the plain call comes before the uncertain call.
#[test]
fn plain_call_comes_first() {
    let page = read(PAGE);
    let plain = page
        .find("let plain = antoine_pressure(")
        .unwrap_or(usize::MAX);
    let measured = page.find("antoine_pressure_u(\n").unwrap_or(0);
    assert!(plain < measured);
    let readme = read("README.md");
    let section = readme.find("## Numbers with an uncertainty").unwrap_or(0);
    let quick = readme.find("## Quick start").unwrap_or(usize::MAX);
    assert!(quick < section);
    let functions = readme.find("\n## Functions").unwrap_or(0);
    assert!(quick < functions && !readme[..functions].to_lowercase().contains("uncertain"));
}

/// Given a code block of another language, when its lines are looked up, then each line is in the
/// page of that language, so the page and its own gate show the same call.
#[test]
fn language_blocks_are_lines_of_the_language_pages() {
    let pages = [
        ("go", "go/README.md"),
        ("java", "java/README.md"),
        ("js", "wasm/js/README.md"),
        ("perl", "docs/perl.md"),
        ("matlab", "docs/matlab.md"),
        ("python", "python/README.md"),
        ("r", "r/README.md"),
    ];
    let page = read(PAGE);
    let mut checked = 0;
    for (lang, path) in pages {
        let text = read(path);
        let fence = format!("```{lang}\n");
        let mut rest = page.as_str();
        while let Some((_, after)) = rest.split_once(fence.as_str()) {
            let (block, next) = after.split_once("```").unwrap_or((after, ""));
            for line in block.lines().filter(|l| !l.trim().is_empty()) {
                assert!(text.contains(line.trim()), "{lang}: {line}");
                checked += 1;
            }
            rest = next;
        }
    }
    assert!(checked >= 15);
}
