//! The examples of `docs/perl.md` run through the Rust core.
//!
//! The Perl module calls the same core through the C library. Each marked example of the page
//! has a call and a printed result. This test parses the call, runs the same function of the
//! crate and compares the printed result with the page. It also checks the shape of the page.
//! The Perl test `perl/t/20-docs.t` runs the same blocks through the module when
//! FFI::Platypus is installed.

use ricemath_chem_props as rm;

const PAGE: &str = include_str!("../docs/perl.md");
const NAMES: &[&str] = &[//NAMES];

enum Arg {
    S(f64),
    A(Vec<f64>),
}

fn number(text: &str) -> f64 {
    text.trim().parse::<f64>().expect("a number in an example call")
}

fn parse_args(text: &str) -> Vec<Arg> {
    let mut out = Vec::new();
    let mut depth = 0_usize;
    let mut cur = String::new();
    let mut flush = |cur: &mut String, out: &mut Vec<Arg>| {
        let t = cur.trim();
        if !t.is_empty() {
            if let Some(inner) = t.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                out.push(Arg::A(inner.split(',').map(number).collect()));
            } else {
                out.push(Arg::S(number(t)));
            }
        }
        cur.clear();
    };
    for ch in text.chars() {
        match ch {
            '[' => {
                depth += 1;
                cur.push(ch);
            }
            ']' => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => flush(&mut cur, &mut out),
            _ => cur.push(ch),
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn s(a: &[Arg], i: usize) -> Result<f64, rm::Error> {
    match a.get(i) {
        Some(Arg::S(x)) => Ok(*x),
        _ => panic!("argument {i} is not a number"),
    }
}

fn v(a: &[Arg], i: usize) -> Result<Vec<f64>, rm::Error> {
    match a.get(i) {
        Some(Arg::A(x)) => Ok(x.clone()),
        _ => panic!("argument {i} is not an array"),
    }
}

fn arr<const N: usize>(a: &[Arg], i: usize) -> Result<[f64; N], rm::Error> {
    let x = v(a, i)?;
    Ok(x.try_into().expect("array of the length of the signature"))
}

fn call(name: &str, a: &[Arg]) -> Result<f64, rm::Error> {
    match name {
//ARMS
        _ => panic!("no replay for {name}"),
    }
}

/// The text between `open` and `close` in `text`.
fn cut<'a>(text: &'a str, open: &str, close: &str) -> &'a str {
    let i = text.find(open).expect("open marker") + open.len();
    let j = text[i..].find(close).expect("close marker") + i;
    &text[i..j]
}

/// Replays one example and returns the text that it prints.
fn replay(marker: &str, code: &str) -> String {
    match marker {
        "is_inchikey" => {
            let key = cut(code, "is_inchikey(\"", "\")");
            format!("{}", u8::from(rm::is_inchikey(key)))
        }
        "parse_record" | "record_eval" => {
            let line = cut(code, "parse_record(\"", "\")");
            let r = rm::parse_record(line).expect("valid line").expect("a record");
            if marker == "parse_record" {
                format!("1 {} {} {} {}", r.form as u8, r.count, r.tmin, r.tmax)
            } else {
                let t = number(cut(code, "record_eval( $record,", ");"));
                format!("{:.10}", rm::record_eval(&r, t).expect("in range"))
            }
        }
        "quick-error" => {
            let args = parse_args(cut(code, "eval { antoine_pressure(", ") }"));
            match call("antoine_pressure", &args) {
                Err(rm::Error::InvalidInput { name, .. }) => {
                    format!("Caught Math::RiceMath::ChemProps::Error::InvalidInput: invalid_input {name}")
                }
                other => panic!("expected an input error, got {other:?}"),
            }
        }
        _ => {
            let rest = cut(code, "printf \"%.10f\\n\", ", ";");
            let (name, args) = rest.split_once('(').expect("a call");
            let args = parse_args(args.trim_end().trim_end_matches(')'));
            format!("{:.10}", call(name.trim(), &args).expect("the call succeeds"))
        }
    }
}

/// The text without the indent of the list item that holds it.
fn flat(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_start).collect();
    lines.join("\n").trim_end().to_string()
}

/// All examples: (marker, code, printed result as the page shows it).
fn examples() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for chunk in PAGE.split("<!-- example: ").skip(1) {
        let (marker, rest) = chunk.split_once(" -->").expect("marker end");
        let code = flat(cut(rest, "```perl example\n", "```"));
        let printed = flat(cut(rest, "```text\n", "```"));
        out.push((marker.to_string(), code, printed));
    }
    out
}

#[test]
fn every_example_prints_what_the_page_shows() {
    for (marker, code, printed) in examples() {
        assert_eq!(replay(&marker, &code), printed, "example {marker}");
    }
}

/// Prints the replayed results; run it with `--ignored --nocapture` to write the page.
#[test]
#[ignore = "prints the results that the page shows"]
fn print_example_results() {
    for (marker, code, _) in examples() {
        println!("OUT\t{marker}\t{}", replay(&marker, &code));
    }
}

#[test]
fn every_function_has_its_section_and_an_example() {
    let marks: Vec<String> = examples().into_iter().map(|e| e.0).collect();
    for name in NAMES {
        let header = format!("\n### `{name}`\n");
        let at = PAGE.find(&header).unwrap_or_else(|| panic!("no section for {name}"));
        let end = PAGE[at + 1..].find("\n### ").map_or(PAGE.len(), |k| k + at + 1);
        let body = &PAGE[at..end];
        for label in ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"] {
            assert!(body.contains(&format!("- **{label}:**")), "{name}: no {label}");
        }
        assert!(marks.iter().any(|m| m == name), "{name}: no replayed example");
        assert!(body.contains(&format!("`{name}_f32`")), "{name}: no single-precision text");
    }
}

#[test]
fn page_has_its_parts_and_only_absolute_links() {
    for head in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
        "## Technical notes",
    ] {
        assert!(PAGE.contains(&format!("\n{head}\n")), "missing {head}");
    }
    for part in PAGE.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or("");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link: {target}"
        );
    }
    assert!(PAGE.trim_end().ends_with("<!-- user-page -->"));
}
