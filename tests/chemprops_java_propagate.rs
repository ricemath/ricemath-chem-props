//! Given/When/Then checks for the Java propagation bindings
//! (feature file `tests/features/chemprops_java_propagate.feature`).
mod tool_present;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> Option<String> {
    fs::read_to_string(root().join(path)).ok()
}

fn camel(name: &str) -> String {
    let mut out = String::new();
    for (i, part) in name.split('_').enumerate() {
        if i == 0 {
            out.push_str(part);
        } else {
            let mut chars = part.chars();
            if let Some(first) = chars.next() {
                out.push(first.to_ascii_uppercase());
                out.push_str(chars.as_str());
            }
        }
    }
    out
}

#[test]
fn every_c_propagate_function_has_a_java_method() {
    // Given the C header, when the Java source is read, then each _propagate function
    // of the f64 form is called by a method ending in Propagate.
    let (Some(header), Some(java)) = (
        read("capi/include/ricemath_chemprops_uncertain.h"),
        read("java/src/main/java/com/ricemath/chemprops/ChemProps.java"),
    ) else {
        return;
    };
    let mut count = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_chemprops_") else {
            continue;
        };
        let Some((name, _)) = rest.split_once("_propagate(") else {
            continue;
        };
        count += 1;
        assert!(
            java.contains(&format!("rm_chemprops_{name}_propagate\"")),
            "{name}"
        );
        assert!(
            java.contains(&format!("{}Propagate(", camel(name))),
            "{name}"
        );
    }
    assert!(count >= 39, "found {count}");
}

#[test]
fn java_sources_import_only_the_jdk_and_the_package() {
    // Given the Java sources, when read, then they import only the JDK and the package.
    let dir = root().join("java/src/main/java/com/ricemath/chemprops");
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let text = fs::read_to_string(entry.path()).unwrap();
        for line in text.lines().filter(|l| l.starts_with("import ")) {
            assert!(
                line.starts_with("import java.") || line.starts_with("import com.ricemath."),
                "{line}"
            );
        }
    }
}

#[test]
fn java_propagate_scenarios_run_in_under_one_minute() {
    // Given the built C library and a JDK, when PropagateTest runs, then all scenarios pass in
    // under one minute. The test does nothing when the JDK or the library is not there.
    let lib = root().join("target/release/libricemath_chem_props_capi.so");
    if !lib.exists()
        || !tool_present::tool_present("javac", "-version")
        || !tool_present::tool_present("java", "-version")
    {
        return;
    }
    let out = root().join("target/java-propagate");
    let classes = out.join("classes");
    let tests = out.join("test-classes");
    fs::create_dir_all(&classes).unwrap();
    fs::create_dir_all(&tests).unwrap();
    let mut sources = Vec::new();
    collect(&root().join("java/src/main"), &mut sources);
    let started = Instant::now();
    let status = Command::new("javac")
        .args(["--release", "22", "-d"])
        .arg(&classes)
        .args(&sources)
        .status()
        .unwrap();
    assert!(status.success());
    let status = Command::new("javac")
        .args(["--release", "22", "-cp"])
        .arg(&classes)
        .arg("-d")
        .arg(&tests)
        .arg(root().join("java/src/test/java/PropagateTest.java"))
        .status()
        .unwrap();
    assert!(status.success());
    let run = Command::new("java")
        .arg("--enable-native-access=ALL-UNNAMED")
        .arg(format!("-Dricemath.chem-props.lib={}", lib.display()))
        .arg("-cp")
        .arg(format!("{}:{}", classes.display(), tests.display()))
        .arg("PropagateTest")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("PropagateTest ok"));
    assert!(started.elapsed().as_secs() < 60);
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "java") {
            out.push(path);
        }
    }
}
