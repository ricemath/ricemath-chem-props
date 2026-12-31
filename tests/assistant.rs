//! Assistant metadata must remain complete, searchable and available as package data.

use std::process::Command;

#[test]
fn assistant_catalog_and_negative_checks() {
    let root = env!("CARGO_MANIFEST_DIR");
    for mode in ["--self-test", ""] {
        let mut command = Command::new("python3");
        command
            .current_dir(root)
            .env("PYTHONPATH", "python")
            .args(["tools/check_assistant.py", "pyrmathchemprops"]);
        if !mode.is_empty() {
            command.arg(mode);
        }
        let output = command.output().expect("run the assistant checker");
        assert!(
            output.status.success(),
            "assistant {mode}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn assistant_package_resource_matches_documentation() {
    let output = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PYTHONPATH", "python")
        .args([
            "-c",
            "from importlib.resources import files; from pathlib import Path; \
             assert files('pyrmathchemprops').joinpath('assistant.json').read_bytes() \
             == Path('docs/assistant/functions.json').read_bytes()",
        ])
        .output()
        .expect("read assistant package resource");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
