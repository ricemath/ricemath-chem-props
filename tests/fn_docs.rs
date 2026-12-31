//! Given/When/Then checks for the function documentation gate.
use std::io::Write;
use std::process::{Command, Stdio};

fn python_available() -> bool {
    match Command::new("python3").arg("--version").output() {
        Ok(output) => {
            assert!(output.status.success(), "{output:?}");
            true
        }
        Err(error) => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
            eprintln!("Package-only check omitted: python3: {error}");
            false
        }
    }
}

fn check(source: &str) -> std::process::Output {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import pathlib, runpy, sys; m = runpy.run_path(sys.argv[1]); faults = m['check_source'](pathlib.Path('src/probe.rs'), sys.stdin.read()); print('\\n'.join(faults)); sys.exit(bool(faults))",
            script,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const DOCS: &str = "/// # Usage\n/// Call it.\n/// # Examples\n/// ```\n/// sample();\n/// ```\n/// # See also\n/// Related functions.\n";

#[test]
fn missing_sections_report_file_line_and_names() {
    if !python_available() {
        return;
    }
    // Given a bare public function, when checked, then all missing sections are named.
    let result = check("pub fn sample() -> Result<(), Error> { Ok(()) }\n");
    assert_eq!(result.status.code(), Some(1));
    let output = String::from_utf8(result.stdout).unwrap();
    for expected in [
        "src/probe.rs:1",
        "sample",
        "Usage",
        "Examples",
        "See also",
        "Errors",
    ] {
        assert!(output.contains(expected), "{output}");
    }
}

#[test]
fn result_requires_errors_and_non_result_does_not() {
    if !python_available() {
        return;
    }
    // Given the common sections, when return types differ, then only Result needs Errors.
    assert!(
        check(&format!("{DOCS}pub fn sample() -> bool {{ true }}"))
            .status
            .success()
    );
    let result = check(&format!(
        "{DOCS}pub fn sample()\n -> core::result::Result<(), Error> {{ Ok(()) }}"
    ));
    assert_eq!(result.status.code(), Some(1));
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(output.contains("Errors"));
    assert!(!output.contains("Usage"));
    assert!(check(&format!("{DOCS}/// # Errors\n/// Invalid input.\npub fn sample() -> Result<(), Error> {{ Ok(()) }}")).status.success());
}

#[test]
fn attached_docs_attributes_and_lexical_decoys() {
    if !python_available() {
        return;
    }
    // Given comments, strings and restricted functions, when checked, then only public items count.
    let source = format!(
        r##"
/* outer /* nested */ pub fn decoy() {{}} */
const TEXT: &str = r#"
pub fn decoy() {{}}
"#;
// pub fn decoy() {{}}
pub(crate) fn internal() {{}}
fn private() {{}}
{DOCS}#[must_use = "result"]
pub const fn sample() -> bool {{ true }}
"##
    );
    let result = check(&source);
    assert!(result.status.success(), "{result:?}");
    // Given headings only inside a code fence, when checked, then they do not supply sections.
    assert!(!check("/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn sample() {}\n").status.success());
    // Given docs on a different item, when checked, then they do not carry to the function.
    assert!(
        !check(&format!("{DOCS}struct Other;\npub fn sample() {{}}"))
            .status
            .success()
    );
}

#[test]
fn crate_and_gate_enforce_function_docs() {
    if !python_available() {
        return;
    }
    // Given the crate, when checked, then docs pass and both doc checks are gate commands.
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let gate = include_str!("../tools/gate.sh");
    assert!(
        gate.lines()
            .any(|line| line == "python3 -I tools/lint/check_fn_docs.py")
    );
    assert!(gate.lines().any(
        |line| line.starts_with("RUSTDOCFLAGS=\"-D warnings\" cargo doc")
            && line.contains("--no-deps")
    ));
    assert!(!gate.contains("check_lints.py &&"));
}

#[test]
fn generic_bounds_and_each_required_section() {
    if !python_available() {
        return;
    }
    // Given generic Fn bounds, when Result is returned, then Errors is still required.
    let result = check(&format!(
        "{DOCS}pub fn sample<F: Fn() -> bool>(f: F) -> Result<(), Error> {{ Ok(()) }}"
    ));
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8(result.stdout).unwrap().contains("Errors"));
    // Given each common heading removed in turn, when checked, then its absence is reported.
    for section in ["Usage", "Examples", "See also"] {
        let docs = DOCS.replace(&format!("# {section}"), "Other heading");
        let result = check(&format!("{docs}pub fn sample() {{}}"));
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8(result.stdout).unwrap().contains(section));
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
        .filter(|line| line.starts_with("| `") && line.contains("_batch` |"))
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

/// Given the plain measurements, when read, then each function and type has one timing.
#[test]
fn plain_benchmark_table_and_repeat_command() {
    let document =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
            .unwrap();
    let (_, section) = document
        .split_once("## Plain scalar calls before uncertainty support")
        .unwrap();
    let rows: Vec<Vec<&str>> = section
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| line.split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 6);
    for function in ["antoine_pressure", "dippr_100", "nasa7_cp_r"] {
        for kind in ["f32", "f64"] {
            let matches: Vec<_> = rows
                .iter()
                .filter(|row| row[1] == format!("`{function}`") && row[2] == kind)
                .collect();
            assert_eq!(matches.len(), 1, "{function} {kind}");
            let row = matches[0];
            assert_eq!(row.len(), 5);
            let ns: f64 = row[3].parse().unwrap();
            assert!(ns.is_finite() && ns > 0.0);
        }
    }
    assert!(section.contains("cargo bench --offline --locked -j 2 --bench plain_calls"));
    assert!(section.contains("--test --ignored --nocapture"));
    assert!(section.contains("seven samples of 200000 calls"));
    assert!(section.contains("black_box"));
}
