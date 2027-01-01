//! Given/When/Then type check of the JavaScript wrapper under the lint standard v1 options.
//!
//! `tsc -p tools/lint/tsconfig.lint.json` takes `chem-props.d.ts` and leaves out the `.js` file of
//! the same name, so this test names the `.js` file in a project of its own.
use std::path::Path;
use std::process::Command;

#[test]
fn wrapper_source_has_no_type_error() {
    // Given the wrapper source, when tsc checks it with the lint options, then there is no error.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let wrapper = root.join("wasm/js/chem-props.js");
    if !wrapper.exists() || Command::new("tsc").arg("--version").output().is_err() {
        // The published crate has no wasm/ folder, and its users need no tsc.
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: tsc or wasm/js/chem-props.js"
        );
        eprintln!("Package-only check omitted: tsc or wasm/js/chem-props.js");
        return;
    }
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join("chem-props-js-types.json");
    let options = root.join("tools/lint/tsconfig.lint.json");
    let config = format!(
        r#"{{"extends":"{}","include":[],"files":["{}"]}}"#,
        options.display(),
        wrapper.display()
    );
    std::fs::write(&project, config).unwrap();
    let result = Command::new("tsc")
        .arg("-p")
        .arg(&project)
        .arg("--listFiles")
        .output()
        .unwrap();
    let output = String::from_utf8_lossy(&result.stdout);
    assert!(result.status.success(), "{output}");
    assert!(
        output.lines().any(|line| line.ends_with("/chem-props.js")),
        "tsc did not check the wrapper:\n{output}"
    );
}
