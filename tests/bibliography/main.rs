//! Given/When/Then checks of `tools/bibliography.py` on a small sample tree.
//! The sample texts are test inputs for the checker; they are not property data.
use core::sync::atomic::{AtomicUsize, Ordering};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

static COUNTER: AtomicUsize = AtomicUsize::new(0);
type Files = BTreeMap<&'static str, String>;

fn base() -> Files {
    let mut f = Files::new();
    f.insert(
        "src/m.rs",
        "pub fn alpha(x: f64) -> f64 { x }\npub fn beta(x: f64) -> f64 { x }\n".into(),
    );
    f.insert(
        "docs/bibliography/works.toml",
        "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"A sample\"\nyear = 2000\nchecked = \"no\"\n".into(),
    );
    f.insert(
        "docs/bibliography/functions.toml",
        "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [ { work = \"smith2000\", locator = \"p. 1\", read = \"direct\", role = \"formula\" } ]\n\n[\"beta\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#beta\"\n".into(),
    );
    f.insert(
        "docs/methods/m.md",
        "# m\n\n## alpha\n\ntext\n\n## beta\n\ntext\n".into(),
    );
    f.insert("docs/missing-citations.txt", String::new());
    f.insert("docs/bibliography/first-gaps.txt", String::new());
    f
}

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool())
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .expect("python3 starts");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn tree(files: &Files) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!("bibtest-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in files {
        let full = root.join(path);
        fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        fs::write(full, text).expect("write");
    }
    root
}

/// Writes the generated files, then applies `edit` and checks.
fn failure(edit: impl FnOnce(&mut Files)) -> String {
    let files = base();
    let root = tree(&files);
    assert!(run(&root, "--write").0, "write");
    let mut files = files;
    edit(&mut files);
    for (path, text) in &files {
        fs::create_dir_all(root.join(path).parent().expect("parent")).expect("mkdir");
        fs::write(root.join(path), text).expect("rewrite");
    }
    let (ok, err) = run(&root, "--check");
    assert!(!ok, "the check must fail");
    fs::remove_dir_all(&root).expect("clean");
    err
}

#[test]
fn good_sample_passes() {
    let root = tree(&base());
    assert!(run(&root, "--write").0);
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    fs::remove_dir_all(&root).expect("clean");
}

#[test]
fn new_function_without_entry_fails_and_names_it() {
    let err = failure(|f| {
        f.get_mut("src/m.rs")
            .expect("src")
            .push_str("pub fn gamma() {}\n");
    });
    assert!(err.contains("gamma"), "{err}");
}

#[test]
fn read_none_function_must_be_a_gap_and_a_new_gap_name_fails() {
    let err = failure(|f| {
        let t =
            f["docs/bibliography/functions.toml"].replace("read = \"direct\"", "read = \"none\"");
        f.insert("docs/bibliography/functions.toml", t);
    });
    assert!(
        err.contains("alpha") && err.contains("missing-citations"),
        "{err}"
    );
    let err = failure(|f| {
        let t =
            f["docs/bibliography/functions.toml"].replace("read = \"direct\"", "read = \"none\"");
        f.insert("docs/bibliography/functions.toml", t);
        f.insert("docs/missing-citations.txt", "alpha\tnot read\n".into());
    });
    assert!(err.contains("alpha") && err.contains("first-gaps"), "{err}");
}

#[test]
fn complete_function_in_the_gap_list_fails() {
    let err = failure(|f| {
        f.insert("docs/missing-citations.txt", "beta\tno reason\n".into());
        f.insert("docs/bibliography/first-gaps.txt", "beta\n".into());
    });
    assert!(err.contains("beta") && err.contains("complete"), "{err}");
}

#[test]
fn name_not_in_src_fails() {
    let err = failure(|f| {
        f.get_mut("docs/bibliography/functions.toml")
            .expect("toml")
            .push_str(
                "\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#beta\"\n",
            );
    });
    assert!(err.contains("ghost"), "{err}");
}

#[test]
fn ref_with_no_work_fails() {
    let err = failure(|f| {
        let t = f["docs/bibliography/functions.toml"]
            .replace("work = \"smith2000\"", "work = \"nobody1999\"");
        f.insert("docs/bibliography/functions.toml", t);
    });
    assert!(err.contains("nobody1999"), "{err}");
}

#[test]
fn via_without_key_and_missing_heading_fail() {
    let err = failure(|f| {
        let t =
            f["docs/bibliography/functions.toml"].replace("read = \"direct\"", "read = \"via\"");
        f.insert("docs/bibliography/functions.toml", t);
    });
    assert!(err.contains("via"), "{err}");
    let err = failure(|f| {
        f.insert("docs/methods/m.md", "# m\n\n## alpha\n".into());
    });
    assert!(err.contains("beta") && err.contains("section"), "{err}");
}

#[test]
fn direct_ref_without_locator_fails() {
    let err = failure(|f| {
        let t = f["docs/bibliography/functions.toml"]
            .replace("locator = \"p. 1\"", "locator = \"missing\"");
        f.insert("docs/bibliography/functions.toml", t);
    });
    assert!(err.contains("locator"), "{err}");
}

#[test]
fn check_writes_the_made_files_and_does_not_compare_them() {
    let mut files = base();
    files.insert("docs/bibliography/works.bib", "stale\n".into());
    let root = tree(&files);
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).expect("bib");
    assert!(bib.contains("@"), "{bib}");
    assert!(!root.join("README.md").exists());
    fs::remove_dir_all(&root).expect("clean");
}

#[test]
fn spec_may_not_claim_more_than_the_register() {
    let err = failure(|f| {
        let t = f["docs/bibliography/functions.toml"]
            .replace("read = \"direct\"", "read = \"none\"")
            .replace("p. 1", "missing");
        f.insert("docs/bibliography/functions.toml", t);
        f.insert("docs/missing-citations.txt", "alpha\tnot read\n".into());
        f.insert("docs/bibliography/first-gaps.txt", "alpha\n".into());
        f.insert("spec/m.yaml", "citations:\n  - source: \"x\"\n    work: smith2000\n    locator: \"p. 1\"\n    read: direct\n".into());
    });
    assert!(err.contains("says more than the register"), "{err}");
}

#[test]
fn this_repository_register_is_consistent() {
    // The joined files are not in git: make them here, as the gate does.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let joined = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(root)
        .output()
        .expect("python3 starts");
    assert!(joined.status.success(), "{joined:?}");
    let (ok, err) = run(Path::new(env!("CARGO_MANIFEST_DIR")), "--check");
    assert!(ok, "{err}");
}
