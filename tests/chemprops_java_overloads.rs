//! Given/When/Then checks for the Java Measured overloads
//! (feature file `tests/features/chemprops_java_overloads.feature`).
mod tool_present;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn java_source() -> Option<String> {
    fs::read_to_string(root().join("java/src/main/java/com/ricemath/chemprops/ChemProps.java")).ok()
}

#[test]
fn every_propagate_method_has_a_same_name_measured_overload() {
    // Given the Java source, when each XPropagate method is read, then a method X with only
    // Measured numeric inputs returns Propagated, and the plain signatures stay.
    let Some(java) = java_source() else {
        return;
    };
    let mut count = 0;
    for line in java.lines() {
        let Some(rest) = line.trim().strip_prefix("public static Propagated ") else {
            continue;
        };
        let Some((name, _)) = rest.split_once("Propagate(") else {
            continue;
        };
        count += 1;
        let overload = format!("public static Propagated {name}(");
        assert!(java.contains(&overload), "{name}");
        let plain = format!("public static double {name}(");
        let plain_f32 = format!("public static float {name}(");
        assert!(java.contains(&plain) && java.contains(&plain_f32), "{name}");
    }
    assert!(count >= 39, "found {count}");
}

#[test]
fn overloads_do_no_work_on_the_plain_path() {
    // Given the plain methods, when read, then none calls Propagate or Measured.
    let Some(java) = java_source() else {
        return;
    };
    for line in java.lines() {
        if line.contains("Native.f64(") || line.contains("Native.f32(") {
            assert!(!line.contains("Measured") && !line.contains("Propagate"));
        }
    }
}

#[test]
fn java_overload_scenarios_run_in_under_one_minute() {
    // Given the built C library and a JDK, when OverloadTest runs, then it passes in under one
    // minute. The test does nothing when the JDK or the library is not there.
    let lib = root().join("target/release/libricemath_chem_props_capi.so");
    if !lib.exists()
        || !tool_present::tool_present("javac", "-version")
        || !tool_present::tool_present("java", "-version")
    {
        return;
    }
    let out = root().join("target/java-overloads");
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
        .arg(root().join("java/src/test/java/OverloadTest.java"))
        .status()
        .unwrap();
    assert!(status.success());
    let run = Command::new("java")
        .arg("--enable-native-access=ALL-UNNAMED")
        .arg(format!("-Dricemath.chem-props.lib={}", lib.display()))
        .arg("-cp")
        .arg(format!("{}:{}", classes.display(), tests.display()))
        .arg("OverloadTest")
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("OverloadTest ok"));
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
