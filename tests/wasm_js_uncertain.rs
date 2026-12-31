//! Given/When/Then checks of the JavaScript uncertainty calls: the Node tests of
//! `wasm/tests/uncertain.mjs` run on the built module, and the two pages show the plain call
//! first and the uncertainty in a later, separate section.
use std::path::Path;
use std::process::Command;

fn page(path: &str) -> Option<String> {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn given_the_built_module_when_node_tests_run_then_all_pass() {
    // Given the wasm module and Node, when the reference, error, warning and correlation tests run,
    // then they pass.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("wasm/tests/uncertain.mjs").exists()
        || Command::new("node").arg("--version").output().is_err()
    {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: node or wasm/"
        );
        eprintln!("Package-only check omitted: node or wasm/");
        return;
    }
    let wasm = root.join("target/wasm/chem-props.wasm");
    if !wasm.exists() {
        let built = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--release",
                "--target",
                "wasm32-unknown-unknown",
                "-p",
                "ricemath-chem-props-wasm",
            ])
            .current_dir(root)
            .status();
        let source =
            root.join("target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm");
        if !built.is_ok_and(|s| s.success()) || !source.exists() {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: wasm32-unknown-unknown build"
            );
            eprintln!("Package-only check omitted: wasm32-unknown-unknown build");
            return;
        }
        std::fs::create_dir_all(root.join("target/wasm")).unwrap();
        std::fs::copy(source, &wasm).unwrap();
    }
    let out = Command::new("node")
        .args(["--test", "wasm/tests/uncertain.mjs"])
        .current_dir(root)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("# pass 5"), "{text}");
}

#[test]
fn given_the_pages_when_read_then_plain_call_first_and_separate_section() {
    // Given the README and docs/wasm.md, when read in order, then the uncertainty section comes
    // late, shows both calls, and explains independence beside the example.
    for (path, heading, first_plain) in [
        (
            "wasm/js/README.md",
            "## Numbers with an uncertainty",
            "## Quick start",
        ),
        (
            "docs/wasm.md",
            "## Numbers with an uncertainty",
            "## Example",
        ),
    ] {
        let Some(text) = page(path) else {
            println!("SKIPPED: {path}");
            continue;
        };
        let at = text.find(heading).expect(path);
        assert!(text.find(first_plain).unwrap() < at, "{path}");
        assert!(
            !text[..at].contains("stdDev"),
            "{path}: uncertainty before its section"
        );
        let section = &text[at..];
        assert!(
            section.contains("do not change") || section.contains("does not change"),
            "{path}"
        );
        assert!(section.contains("independent"), "{path}");
        assert!(section.contains("gradient"), "{path}");
        let plain = section.find("lorentzSigma(3, 4)").expect(path);
        let measured = section.find("stdDev: 0.1").expect(path);
        assert!(plain < measured, "{path}");
        let independent = section.find("independent").unwrap();
        assert!(
            independent.abs_diff(measured) < 1200,
            "{path}: independence not beside example"
        );
    }
}
