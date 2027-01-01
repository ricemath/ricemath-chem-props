//! Runs the self-test of `tools/gate_scope.py`, which leaves out the gate steps of the languages
//! that a review change does not touch. The test passes with a message when `python3` or the
//! script is not there, because the crate package has no `tools/` folder.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("SKIP gate_scope: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(output) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("Package-only check omitted: python3");
        return;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{text}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}

fn check_scope(code: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let source = format!(
        "import runpy\ng = runpy.run_path(\"tools/gate_scope.py\")\n{}",
        code
    );
    let output = Command::new("python3")
        .args(["-I", "-c", &source])
        .current_dir(root)
        .output()
        .expect("python3 is required for repository scope checks");
    assert!(
        output.status.success(),
        "scope check failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn language_change_keeps_dependencies_and_repository_checks() {
    // Given one language changes, when review steps are selected, then its dependencies and
    // repository checks stay while unrelated language tests leave.
    check_scope(
        r#"
assert g['kept'](['php/src/Functions.php']) == {'php'}
assert g['kept'](['kotlin/src/Main.kt']) == {'kotlin', 'java'}
assert g['kept'](['vb/Module.vb']) == {'vb', 'csharp'}
assert g['kept'](['excel-xll/src/main.c']) == {'xll', 'excel', 'wasm'}
short, omitted = g['shorten'](g['GATE'].read_text(), {'php'})
assert 'PHP package tests' not in omitted
assert 'Go: tests with the race detector, benchmarks once' in omitted
for title in ('repository basics:', 'user pages:', 'Python lint v1', 'shell lint v1',
              'languages: each language has each function of the C header'):
    assert 'step "' + title in short, title
"#,
    );
}

#[test]
fn tests_only_change_keeps_rust_and_core_change_runs_whole_gate() {
    // Given Rust tests alone change, when selecting review steps, then Rust stays without bindings;
    // given core sources change instead, then selection falls back to the whole gate.
    check_scope(
        r#"
assert g['kept'](['tests/vapor.rs']) == {'rust'}
assert g['kept'](['tests/common/mod.rs', 'tests/fixtures/vapor.csv']) == {'rust'}
for path in ('src/vapor.rs', 'capi/src/lib.rs', 'unknown/file', 'tools/gate_scope.py'):
    assert g['kept']([path]) is None, path
    assert g['kept'](['php/test.php', path]) is None, path
short, omitted = g['shorten'](g['GATE'].read_text(), {'rust'})
assert 'cargo test' not in omitted
assert 'cargo clippy -D warnings' not in omitted
assert 'C library: C99 smoke test' in omitted
assert 'C library: release build' not in omitted
assert not any(g['language'](title) for title, _ in g['sections'](short))
assert 'user pages:' in short
"#,
    );
}

#[test]
fn language_tooling_is_scoped_and_shared_gate_part_is_whole() {
    // Given language tooling changes, when ownership is resolved, then only that language is
    // selected; a shared or unknown gate part requires the whole gate.
    check_scope(
        r#"
for path in ('tools/gate.d/65-php.sh', 'tools/language_gaps/php.txt',
             'tools/language_gaps/php/missing.txt', 'tools/lint/php.toml',
             'tools/lint/php/check.php', 'tools/gen_php.py'):
    assert g['kept']([path]) == {'php'}, path
for path in ('tools/gate.d/64-language-gate-tools.sh', 'tools/gate.d/99-unknown.sh',
             'tools/language_gaps.txt', 'tools/lint/ruff.toml'):
    assert g['kept']([path]) is None, path
assert g['kept'](['tools/gate.d/65-php.sh', 'tools/lint/swift.toml']) == {'php', 'swift'}
"#,
    );
}

#[test]
fn neutral_documents_keep_their_repository_checks() {
    // Given neutral text changes, when review steps are selected, then repository checks stay
    // without a whole-gate fallback or unrelated language tests.
    check_scope(
        r#"
for path in ('AGENTS.md', 'README.md', 'docs/design.md', 'docs/worker-notes/task.md',
             'CHANGELOG.d/scope.md', 'PROVENANCE.d/scope.md'):
    assert g['kept']([path]) == set(), path
    assert g['kept'](['php/test.php', path]) == {'php'}, path
assert g['kept'](['docs/php.md']) == {'php'}
short, omitted = g['shorten'](g['GATE'].read_text(), set())
assert 'PHP package tests' in omitted
assert 'user pages:' in short
assert 'repository basics:' in short
assert 'Python lint v1' in short
assert g['kept']([]) is None
"#,
    );
}

#[test]
fn scoped_shell_keeps_path_setup_and_skips_unrelated_gate_parts() {
    // Given an unrelated step sets PATH and language gate parts exist, when the scoped shell runs,
    // then setup and shared checks work without executing the unrelated tests or parts.
    check_scope(
        r#"
import subprocess
import tempfile
from pathlib import Path

text = '''set -eu
step() { :; }
step "R: tests"
PATH_BEFORE_R="$PATH"
export PATH="$PATH:/unused"
exit 92
PATH="$PATH_BEFORE_R"
step "PHP package tests"
printf 'php step\\n'
# A step of a task
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\\nGATE GREEN\\n'
'''
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    parts = root / 'tools/gate.d'
    parts.mkdir(parents=True)
    (parts / '65-php.sh').write_text("printf 'php part\\n'\n")
    (parts / '66-swift.sh').write_text('exit 91\n')
    (parts / '67-shared.sh').write_text("printf 'shared check\\n'\n")
    g['shorten'].__globals__['ROOT'] = root
    short, omitted = g['shorten'](text, {'php'})
    assert 'R: tests' in omitted
    assert 'exit 92' not in short
    result = subprocess.run(['bash', '-c', short], cwd=root, capture_output=True, text=True,
                            timeout=2, check=False)
    assert result.returncode == 0, result.stderr
    assert 'php step' in result.stdout
    assert 'php part' in result.stdout
    assert 'shared check' in result.stdout
    assert 'GATE GREEN (SCOPED)' in result.stdout
"#,
    );
}
