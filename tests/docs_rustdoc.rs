//! Each public function has a `# How it fits` paragraph with an intra-doc link.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("read src dir")
        .map(|e| e.expect("dir entry").path())
        .collect();
    entries.sort();
    for p in entries {
        // Generated forms inherit the documentation of their plain functions.
        if p.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The doc block (`///` lines) above the item at `lines[k]`, skipping attributes.
fn doc_block(lines: &[&str], k: usize) -> Vec<String> {
    let mut j = k;
    while j > 0 && lines[j - 1].trim_start().starts_with("#[") {
        j -= 1;
    }
    let mut block = Vec::new();
    while j > 0 && lines[j - 1].trim_start().starts_with("///") {
        j -= 1;
        block.push(lines[j].trim_start().to_string());
    }
    block.reverse();
    block
}

/// The text of the `# How it fits` paragraph: the lines up to the next heading.
fn how_it_fits(block: &[String]) -> Option<String> {
    let start = block.iter().position(|l| l.trim() == "/// # How it fits")?;
    let mut text = String::new();
    for l in &block[start + 1..] {
        if l.trim_start_matches('/').trim_start().starts_with('#') {
            break;
        }
        text.push_str(l);
        text.push(' ');
    }
    Some(text)
}

/// An intra-doc link is a code span in brackets: ``[`name`]`` or ``[`name`](path)``.
fn has_intra_doc_link(text: &str) -> bool {
    text.contains("[`") && text.contains("`]")
}

#[test]
fn each_public_function_has_how_it_fits_with_a_link() {
    let mut files = Vec::new();
    rust_files(Path::new("src"), &mut files);
    let mut checked = 0_usize;
    let mut bad = Vec::new();
    for f in &files {
        let src = fs::read_to_string(f).expect("read source");
        let lines: Vec<&str> = src.lines().collect();
        for (k, l) in lines.iter().enumerate() {
            let t = l.trim_start();
            if !t.starts_with("pub fn ") {
                continue;
            }
            checked += 1;
            let name = t["pub fn ".len()..]
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or("");
            let block = doc_block(&lines, k);
            match how_it_fits(&block) {
                Some(text) if has_intra_doc_link(&text) => {}
                _ => bad.push(format!("{}: {name}", f.display())),
            }
        }
    }
    assert!(checked >= 75, "found only {checked} public functions");
    assert!(bad.is_empty(), "no How it fits link: {bad:?}");
}
