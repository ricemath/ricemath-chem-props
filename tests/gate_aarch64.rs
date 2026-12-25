//! ARM64 prerequisite checks fail by name and accept either emulator executable.

#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
use std::io::Write;
#[cfg(unix)]
use std::process::{Command, Stdio};

#[cfg(unix)]
fn preflight(missing: &str) -> std::process::Output {
    let gate = include_str!("../tools/gate.sh");
    let helpers = gate.split_once("fail() {").unwrap().1;
    let helpers = helpers.split_once("for tool in \\\n").unwrap().0;
    let arm = gate.split_once("# ARM64 tools are required").unwrap().1;
    let arm = arm
        .split_once("step \"gate prerequisite regression tests\"")
        .unwrap()
        .0;
    let script = format!(
        r#"set -euo pipefail
fail() {{ {helpers}
command() {{
  if [[ "$2" == qemu-aarch64 && "$MISSING" == primary ]]; then return 1; fi
  if [[ "$2" == qemu-aarch64* && "$MISSING" == emulator ]]; then return 1; fi
  if [[ "$2" == aarch64-linux-gnu-gcc && "$MISSING" == compiler ]]; then return 1; fi
  return 0
}}
rustup() {{
  if [[ "$MISSING" != target ]]; then echo aarch64-unknown-linux-gnu; fi
}}
# ARM64 tools are required{arm}
echo "ARM64 READY: $AARCH64_QEMU"
"#
    );
    let mut child = Command::new("bash")
        .arg("-s")
        .env("MISSING", missing)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// Given missing ARM64 tools or target, when preflight runs, then it fails and names them.
#[cfg(unix)]
#[test]
fn missing_arm64_prerequisites_fail_by_name() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    for (missing, name) in [
        ("emulator", "qemu-aarch64-static"),
        ("compiler", "aarch64-linux-gnu-gcc"),
        ("target", "aarch64-unknown-linux-gnu"),
    ] {
        let out = preflight(missing);
        assert_eq!(out.status.code(), Some(1));
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(name), "{err}");
        assert!(!err.contains("SKIPPED"));
        assert_eq!(out.stdout.as_slice(), b"");
    }
}

/// Given either emulator, when preflight runs, then ARM64 prerequisites pass.
#[cfg(unix)]
#[test]
fn either_arm64_emulator_is_accepted() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    for (missing, name) in [("", "qemu-aarch64"), ("primary", "qemu-aarch64-static")] {
        let out = preflight(missing);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("ARM64 READY: {name}\n")
        );
    }
}
