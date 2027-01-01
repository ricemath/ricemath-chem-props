//! Each C example of docs/c-api.md is compiled, run, and compared with the output block after it.
#![cfg(test)]

#[cfg(all(unix, not(target_env = "musl")))]
use core::fmt::Write;
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
use std::fs;
#[cfg(all(unix, not(target_env = "musl")))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

const PAGE: &str = include_str!("../../docs/c-api.md");
const INCLUDES: &str = "#include \"ricemath_chemprops.h\"\n#include <inttypes.h>\n#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n";

/// A code block that follows a marker line, and the text block after it.
fn blocks(marker: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = PAGE;
    while let Some((_, after)) = rest.split_once(&format!("\n{marker}\n")) {
        let code = fence(after, "```c\n");
        let output = fence(after, "```text\n");
        found.push((code, output));
        rest = after;
    }
    found
}

/// The body of the first fenced block that starts with `open`.
fn fence(text: &str, open: &str) -> String {
    let body = text.split_once(open).map_or("", |(_, b)| b);
    body.split_once("\n```\n").map_or("", |(c, _)| c).to_owned()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
/// The static library; the gate builds it first, a plain test run builds it here.
/// The folder is `CARGO_TARGET_DIR` when that is set (the Alpine job sets it), else `target`.
fn library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || root().join("target"),
        |dir| {
            let dir = PathBuf::from(dir);
            if dir.is_absolute() {
                dir
            } else {
                root().join(dir)
            }
        },
    );
    let lib = target.join("release/libricemath_chem_props_capi.a");
    if !lib.exists() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-chem-props-capi",
            ])
            .env("CARGO_TARGET_DIR", &target)
            .current_dir(root())
            .status();
        assert!(status.is_ok_and(|s| s.success()), "cargo build failed");
    }
    lib
}

#[cfg(all(unix, not(target_env = "musl")))]
fn compile_and_run(dir: &Path, name: &str, source: &str) -> String {
    fs::create_dir_all(dir).unwrap_or_default();
    let src = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    fs::write(&src, source).unwrap_or_default();
    let built = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&src)
        .arg(library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output();
    let built = built.map(|o| (o.status.success(), o.stderr));
    assert!(
        built.as_ref().is_ok_and(|b| b.0),
        "{name}: compile failed: {built:?}"
    );
    let run = Command::new(&exe)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    run.unwrap_or_default()
}

/// Given the function sections, when each example runs, then its output is the block after it.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn each_function_example_prints_the_page_output() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let examples = blocks("<!-- example -->");
    assert!(examples.len() >= 74, "found {} examples", examples.len());
    let mut source = INCLUDES.to_owned();
    for (i, (code, _)) in examples.iter().enumerate() {
        let _ = writeln!(source, "static void ex{i}(void)\n{{\n{code}\n}}");
    }
    source += "int main(void)\n{\n";
    for i in 0..examples.len() {
        let _ = write!(source, "    printf(\"=== {i}\\n\");\n    ex{i}();\n");
    }
    source += "    return 0;\n}\n";
    let dir = root().join("target/capi-page-test");
    let out = compile_and_run(&dir, "functions", &source);
    for (i, (_, expected)) in examples.iter().enumerate() {
        let start = format!("=== {i}\n");
        let after = out.split_once(&start).map_or("", |(_, a)| a);
        let got = after.split("=== ").next().unwrap_or_default();
        assert_eq!(got.trim_end(), expected.trim_end(), "example {i}");
    }
}

/// Given the quick start, when each program runs, then its output is the block after it.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn quick_start_programs_print_the_page_output() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let programs = blocks("<!-- program -->");
    assert_eq!(programs.len(), 2);
    let dir = root().join("target/capi-page-test");
    for (i, (code, expected)) in programs.iter().enumerate() {
        let out = compile_and_run(&dir, &format!("quick{i}"), &format!("{code}\n"));
        assert_eq!(out.trim_end(), expected.trim_end(), "program {i}");
    }
}

/// Given the number types section, when its program runs, then its output is the block after it.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn number_types_program_prints_the_page_output() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let programs = blocks("<!-- number types -->");
    assert_eq!(programs.len(), 1);
    let dir = root().join("target/capi-page-test");
    for (code, expected) in &programs {
        let source = format!("{INCLUDES}int main(void)\n{{\n{code}\n    return 0;\n}}\n");
        let out = compile_and_run(&dir, "number_types", &source);
        assert_eq!(out.trim_end(), expected.trim_end());
    }
}

/// Given the page, when each public function is searched, then it has its own section.
#[test]
fn every_function_has_a_section_with_all_parts() {
    let header = include_str!("../include/ricemath_chemprops.h");
    let names: Vec<&str> = header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_chemprops_"))
        .filter_map(|l| l.split('(').next())
        .filter(|n| {
            !["_f32", "_ratio", "_i64"]
                .iter()
                .any(|end| n.ends_with(end))
                && !n.starts_with("error_kind")
        })
        .collect();
    assert_eq!(names.len(), 74);
    for name in names {
        let head = format!("\n### `{name}`\n");
        let section = PAGE.split_once(&head).map_or("", |(_, s)| s);
        let section = section.split("\n### ").next().unwrap_or_default();
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(part), "{name}: no {part}");
        }
        assert!(
            section.contains(&format!("rm_chemprops_{name}_f32")),
            "{name}: no f32 call"
        );
    }
}

/// Given either C page, when number forms are explained, then one section owns the examples.
#[test]
fn number_types_has_one_section_in_each_c_page() {
    for page in [PAGE, include_str!("../README.md")] {
        assert_eq!(
            page.lines()
                .filter(|line| *line == "## Number types")
                .count(),
            1
        );
        for ending in ["_f32", "_ratio", "_i64"] {
            assert!(page.contains(ending), "missing {ending} explanation");
        }
    }
}
