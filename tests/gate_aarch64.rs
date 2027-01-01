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
    let helpers = gate.split_once("require_tools() {").unwrap().1;
    let helpers = helpers.split_once("# End prerequisite helpers.").unwrap().0;
    let modules = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate-arm64-modules");
    for name in ["@types/node", "typescript-eslint"] {
        std::fs::create_dir_all(modules.join("node_modules").join(name)).unwrap();
    }
    let script = format!(
        r#"set -euo pipefail
require_tools() {{{helpers}
command() {{
  if [[ "$2" == qemu-aarch64 && "$MISSING" == primary ]]; then return 1; fi
  if [[ "$2" == qemu-aarch64* && "$MISSING" == emulator ]]; then return 1; fi
  if [[ "$2" == aarch64-linux-gnu-gcc && "$MISSING" == compiler ]]; then return 1; fi
  return 0
}}
cargo() {{ return 0; }}
perl() {{ return 0; }}
python3() {{ return 0; }}
Rscript() {{ return 0; }}
gprls() {{ return 0; }}
php() {{ return 0; }}
rustup() {{
  echo thumbv7em-none-eabihf
  echo wasm32-unknown-unknown
  echo x86_64-pc-windows-gnu
  if [[ "$MISSING" != target ]]; then echo aarch64-unknown-linux-gnu; fi
  return 0
}}
require_tools aarch64-linux-gnu-gcc
echo "ARM64 READY: $AARCH64_QEMU"
"#
    );
    let mut child = Command::new("bash")
        .arg("-s")
        .env("MISSING", missing)
        .env("JS_TOOLS", modules)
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
