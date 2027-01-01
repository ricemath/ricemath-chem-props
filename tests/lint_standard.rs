//! Given/When/Then regression checks for lint standard v1.
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn exceptions(source: &str) -> Option<(usize, String)> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_lints.py");
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; m = runpy.run_path(sys.argv[1]); faults = []; count = m['rust_exceptions'](sys.stdin.read(), 'src/probe.rs', faults); print(count); print('\\n'.join(faults))",
            script,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
            eprintln!("Package-only check omitted: python3: {error}");
        })
        .ok()?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{result:?}");
    let output = String::from_utf8(result.stdout).unwrap();
    let (count, faults) = output.split_once('\n').unwrap();
    Some((count.parse().unwrap(), faults.trim().to_owned()))
}

fn checker(arguments: &[&str]) -> Option<Output> {
    // The baseline is a joined file that is not in git: make it, as the gate does.
    let joined = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .map_err(|error| {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
        })
        .ok()?;
    assert!(joined.status.success(), "{joined:?}");
    Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .map_err(|error| {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
            eprintln!("Package-only check omitted: python3: {error}");
        })
        .ok()
}

#[test]
fn reasons_are_text_and_each_lint_is_counted() {
    // Given a reason containing lint syntax, when checked, then only actual lint names count.
    let Some((count, faults)) = exceptions(
        r#"#[expect(dead_code, unused_imports, reason = "replace allow(x), expect(y) later")]
#[cfg_attr(test, expect(clippy::unwrap_used, reason = "a (nested) explanation"))]
fn probe() {}"#,
    ) else {
        return;
    };
    assert_eq!(count, 3);
    assert!(faults.is_empty(), "{faults}");
}

#[test]
fn forbidden_and_unexplained_attributes_are_rejected() {
    // Given direct or conditional allow attributes, when checked, then each is rejected.
    for source in [
        "#[allow(dead_code)]",
        "#![allow(dead_code)]",
        "#[cfg_attr(test, allow(dead_code))]",
    ] {
        let Some((count, faults)) = exceptions(source) else {
            return;
        };
        assert_eq!(count, 0);
        assert!(faults.contains("src/probe.rs: allow attribute is forbidden"));
    }
    // Given an expect without a reason, when checked, then it is counted and rejected.
    let Some((count, faults)) = exceptions("#[expect(dead_code, unused_imports)]") else {
        return;
    };
    assert_eq!(count, 2);
    assert!(faults.contains("expect attribute needs a reason string"));
}

#[test]
fn comments_and_strings_do_not_create_attributes() {
    // Given attribute syntax in source text, when checked, then it creates no exceptions.
    let Some((count, faults)) = exceptions(
        r##"// #[allow(dead_code)]
/* #[expect(dead_code)] */
const TEXT: &str = r#"#[allow(dead_code)] #[expect(dead_code)]"#;
const OTHER: &str = "#[allow(dead_code)]";"##,
    ) else {
        return;
    };
    assert_eq!(count, 0);
    assert!(faults.is_empty(), "{faults}");
}

#[test]
fn validation_report_has_no_lint_exceptions() {
    // Given the report example, when checked, then no lint exception remains.
    let Some((count, faults)) = exceptions(include_str!("../examples/validation_report.rs")) else {
        return;
    };
    assert_eq!(count, 0);
    assert!(faults.is_empty(), "{faults}");
}

#[test]
fn standard_and_mutation_self_test_pass() {
    // Given the repository, when checked, then configurations and exact baselines pass.
    let Some(result) = checker(&[]) else {
        return;
    };
    assert!(result.status.success(), "{result:?}");
    // Given a passing copy, when the self-test mutates it, then each regression is rejected.
    let Some(result) = checker(&["--self-test"]) else {
        return;
    };
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn gate_runs_all_standard_steps() {
    // Given the gate, when inspected, then every lint stage and both checker modes run.
    let gate = include_str!("../tools/gate.sh");
    for stage in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{stage}\"")));
    }
    assert!(
        gate.lines()
            .any(|line| line == "python3 -I tools/lint/check_lints.py")
    );
    assert!(
        gate.lines()
            .any(|line| line == "python3 -I tools/lint/check_lints.py --self-test")
    );
}
