//! Coverage test: each function of the C header that has an uncertainty form (_u or _propagate,
//! the _f32 form counted with its f64 form) has a measured-number form in ada/src, or is in the
//! reasoned list below.

use std::collections::BTreeSet;

#[cfg(unix)]
mod tool_present;
use std::fs;

/// Functions that cannot have an Ada measured form, each with a true reason.
/// The list is empty: every function of the header has its Ada form.
const NO_ADA_FORM: &[(&str, &str)] = &[];

fn read(path: &str) -> String {
    fs::read_to_string(path).expect("readable file")
}

fn ada_sources() -> String {
    let mut all = String::new();
    let mut paths: Vec<_> = fs::read_dir("ada/src")
        .expect("ada/src")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "ads"))
        .collect();
    paths.sort();
    for p in paths {
        all.push_str(&fs::read_to_string(p).expect("spec"));
        all.push('\n');
    }
    all
}

/// Base names of the functions that have an uncertainty form in the header.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for tok in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = tok.strip_prefix("rm_chemprops_") else {
            continue;
        };
        let rest = rest.strip_suffix("_f32").unwrap_or(rest);
        for suffix in ["_u", "_propagate", "_f32_u"] {
            if let Some(base) = rest.strip_suffix(suffix) {
                out.insert(base.to_string());
            }
        }
        if let Some(base) = tok
            .strip_prefix("rm_chemprops_")
            .and_then(|r| r.strip_suffix("_f32_u"))
        {
            out.insert(base.to_string());
        }
    }
    out
}

fn ada_name(base: &str) -> String {
    base.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// True when a declaration of `Name` in the sources takes a Measured argument.
fn has_measured_form(ada: &str, name: &str) -> bool {
    let key = format!("function {name}");
    let lower = ada.to_ascii_lowercase();
    let key = key.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(&key) {
        let at = from + i;
        let after = &lower[at + key.len()..];
        let boundary = after
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        if boundary {
            let ret = after.find("return").unwrap_or(0);
            let end = after[ret..].find(';').map_or(after.len(), |e| ret + e);
            if after[..end].contains("measured") {
                return true;
            }
        }
        from = at + key.len();
    }
    false
}

/// The names with no Ada measured form and no entry in the reasoned list.
fn missing(header: &str, ada: &str, exempt: &[(&str, &str)]) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !exempt.iter().any(|(e, _)| e == n))
        .filter(|n| !has_measured_form(ada, &ada_name(n)))
        .collect()
}

/// Given the C header and ada/, when the coverage runs, then no function is missing.
#[test]
fn every_uncertain_function_has_an_ada_form() {
    let header = read("capi/include/ricemath_chemprops_uncertain.h");
    let names = header_names(&header);
    assert!(names.len() > 30, "header parse found {} names", names.len());
    assert_eq!(
        missing(&header, &ada_sources(), NO_ADA_FORM),
        Vec::<String>::new()
    );
}

/// Given one Ada form is removed from the test input, when the coverage runs, then it fails
/// and names that function.
#[test]
fn removing_one_form_fails_and_names_it() {
    let header = read("capi/include/ricemath_chemprops_uncertain.h");
    let ada = ada_sources();
    let name = "Antoine_Pressure";
    let mut cut = String::new();
    let mut skip = false;
    for line in ada.lines() {
        if line
            .to_ascii_lowercase()
            .contains("function antoine_pressure")
        {
            // The multi-line measured declaration starts on the next line.
            skip = true;
        }
        if !skip {
            cut.push_str(line);
            cut.push('\n');
        }
        if skip && line.contains("return") && line.contains(';') {
            skip = false;
        }
    }
    // The plain form is removed too: the test checks the measured form only.
    let found = missing(&header, &cut, NO_ADA_FORM);
    assert!(
        found.contains(&"antoine_pressure".to_string()),
        "{found:?} for {name}"
    );
}

/// Given the reasoned list, when it is read, then each entry has a reason that is not a
/// "not written yet" text.
#[test]
fn reasoned_list_has_true_reasons() {
    for (name, reason) in NO_ADA_FORM {
        let r = reason.to_ascii_lowercase();
        assert!(reason.len() > 10, "{name}: reason too short");
        assert!(!r.contains("not written") && !r.contains("not yet") && !r.contains("todo"));
    }
}

/// Given tools/gate.sh, when it is read, then it runs this coverage test.
#[test]
fn gate_runs_the_coverage_test() {
    assert!(read("tools/gate.sh").contains("--test ada_uncertain_coverage"));
}

/// Given the generator of the Ada page, when it runs, then the page equals the committed file.
#[cfg(unix)]
#[test]
fn ada_page_is_generated() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let before = read("docs/ada.md");
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_ada_doc.py"])
        .status()
        .expect("python3");
    let after = read("docs/ada.md");
    fs::write("docs/ada.md", &before).expect("restore");
    assert!(status.success());
    if before != after {
        let line = before
            .lines()
            .zip(after.lines())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| before.lines().count().min(after.lines().count()));
        let show = |t: &str| {
            let l = t.lines().nth(line).unwrap_or("<end of page>");
            l.chars().take(200).collect::<String>()
        };
        panic!(
            "docs/ada.md differs from the generator at line {}:\n page: {}\n made: {}",
            line + 1,
            show(&before),
            show(&after)
        );
    }
}
