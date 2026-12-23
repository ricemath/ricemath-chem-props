//! Checks that every function section of docs/pages/functions.md has the plain-words, More detail
//! and How it fits paragraphs in order, with short bodies and a link to another function anchor.

use std::collections::HashSet;
use std::fs;

fn sections() -> Vec<(String, Vec<String>)> {
    let text = fs::read_to_string("docs/pages/functions.md").expect("read page");
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for block in text.split("\n### ").skip(1) {
        let mut parts = block.split("\n\n");
        let name = parts.next().unwrap_or("").trim().to_string();
        let paras: Vec<String> = parts.map(|p| p.to_string()).collect();
        if !paras
            .first()
            .is_some_and(|p| p.starts_with("**In plain words:**"))
        {
            continue;
        }
        out.push((name, paras));
    }
    out
}

fn anchor(h: &str) -> String {
    h.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

fn sentences(p: &str) -> usize {
    let mut plain = String::new();
    let mut depth = 0;
    for c in p.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    plain.matches(". ").count() + usize::from(plain.trim_end().ends_with('.'))
}

#[test]
fn each_function_has_ordered_detail_paragraphs() {
    let secs = sections();
    assert!(secs.len() >= 70);
    for (name, paras) in &secs {
        assert!(paras[0].starts_with("**In plain words:**"), "{name}");
        assert!(paras[1].starts_with("**More detail:**"), "{name} detail");
        assert!(paras[2].starts_with("**How it fits:**"), "{name} fits");
        for key in [
            "**Inputs:**",
            "**Result:**",
            "**It fails when:**",
            "**Method:**",
        ] {
            assert!(paras.iter().any(|p| p.starts_with(key)), "{name} {key}");
        }
    }
}

#[test]
fn how_it_fits_links_a_real_anchor() {
    let secs = sections();
    let names: HashSet<String> = secs.iter().map(|s| anchor(&s.0)).collect();
    for (name, paras) in &secs {
        let fits = &paras[2];
        let ok = fits.split("](#").skip(1).any(|r| {
            let a = r.split(')').next().unwrap_or("");
            a != anchor(name) && names.contains(a)
        });
        assert!(ok, "{name} links no other function");
        let n = sentences(fits);
        assert!((1..=3).contains(&n), "{name} fits has {n} sentences");
    }
}

#[test]
fn wikipedia_links_are_english_articles() {
    let text = fs::read_to_string("docs/pages/functions.md").expect("read page");
    for part in text.split("](https://").skip(1) {
        let url = part.split(')').next().unwrap_or("");
        if url.contains("wikipedia.org") {
            assert!(url.starts_with("en.wikipedia.org/wiki/"), "{url}");
        }
    }
}
