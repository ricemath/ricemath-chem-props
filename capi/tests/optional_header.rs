//! The optional header: split from the plain header, shared measured layouts, exports, release.
#![cfg(test)]
#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
use core::mem::{offset_of, size_of};
#[cfg(unix)]
use ricemath_chem_props_capi as c;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_default()
}

fn names(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in text.split("rm_chemprops_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if part[name.len()..].starts_with('(') {
            out.push(format!("rm_chemprops_{name}"));
        }
    }
    out
}

/// Given both headers, when names are read, then the plain header has no uncertain name.
#[test]
fn plain_header_has_no_uncertain_names() {
    let plain = read("capi/include/ricemath_chemprops.h");
    let optional = read("capi/include/ricemath_chemprops_uncertain.h");
    assert!(!plain.contains("measured") && !plain.contains("NOTE_"));
    for name in names(&plain) {
        assert!(!name.ends_with("_u") && !name.ends_with("_u_f32"), "{name}");
        assert!(
            !name.contains("_propagate") && !name.ends_with("note_text"),
            "{name}"
        );
    }
    assert!(optional.contains("#include \"ricemath_chemprops.h\""));
    assert!(names(&optional).iter().any(|n| n.ends_with("note_text")));
    assert!(names(&optional).iter().all(|n| {
        n.ends_with("_u")
            || n.ends_with("_u_f32")
            || n.contains("_propagate")
            || n.ends_with("note_text")
    }));
}

/// Given a second header with the same guarded types, when C99 and C++ include both in either order,
/// then both compile and the sizes and offsets equal the Rust layouts.
#[cfg(unix)]
#[test]
fn shared_measured_layouts() {
    let dir = std::env::temp_dir().join(format!("rm-optional-header-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    let other = "#ifndef RM_MEASURED_DEFINED\n#define RM_MEASURED_DEFINED\n\
typedef struct { double value, std_dev; } rm_measured;\n#endif\n\
#ifndef RM_MEASURED_F32_DEFINED\n#define RM_MEASURED_F32_DEFINED\n\
typedef struct { float value, std_dev; } rm_measured_f32;\n#endif\n\
#ifndef RM_MEASURED_OUT_DEFINED\n#define RM_MEASURED_OUT_DEFINED\n\
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;\n#endif\n\
#ifndef RM_MEASURED_OUT_F32_DEFINED\n#define RM_MEASURED_OUT_F32_DEFINED\n\
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;\n#endif\n";
    fs::write(dir.join("other.h"), format!("#include <stdint.h>\n{other}")).expect("write");
    let sizes = [
        (
            "rm_measured",
            size_of::<c::RmMeasured<f64>>(),
            offset_of!(c::RmMeasured<f64>, std_dev),
        ),
        (
            "rm_measured_f32",
            size_of::<c::RmMeasured<f32>>(),
            offset_of!(c::RmMeasured<f32>, std_dev),
        ),
        (
            "rm_measured_out",
            size_of::<c::RmMeasuredOut<f64>>(),
            offset_of!(c::RmMeasuredOut<f64>, note),
        ),
        (
            "rm_measured_out_f32",
            size_of::<c::RmMeasuredOut<f32>>(),
            offset_of!(c::RmMeasuredOut<f32>, note),
        ),
    ];
    let checks = sizes
        .iter()
        .map(|(name, size, offset)| {
            let field = if name.contains("out") {
                "note"
            } else {
                "std_dev"
            };
            format!(
                "typedef char size_{name}[sizeof({name}) == {size} ? 1 : -1];\n\
typedef char off_{name}[offsetof({name}, {field}) == {offset} ? 1 : -1];\n"
            )
        })
        .collect::<Vec<String>>()
        .concat();
    compile_all(&dir, &checks);
}

#[cfg(unix)]
fn compile_all(dir: &Path, checks: &str) {
    for compiler in ["cc", "c++"] {
        if !tool_present::tool_present(compiler, "--version") {
            return;
        }
    }
    let include = root().join("capi/include");
    for (compiler, std, ext) in [("cc", "-std=c99", "c"), ("c++", "-std=c++11", "cpp")] {
        for order in [
            ["other.h", "ricemath_chemprops_uncertain.h"],
            ["ricemath_chemprops_uncertain.h", "other.h"],
        ] {
            let includes = order
                .iter()
                .map(|h| format!("#include \"{h}\"\n"))
                .collect::<Vec<String>>()
                .concat();
            let text = format!(
                "#include <stddef.h>\n#include <stdint.h>\n{includes}{checks}int main(void) {{ return 0; }}\n"
            );
            let file = dir.join(format!("t.{ext}"));
            fs::write(&file, text).expect("write");
            let out = Command::new(compiler)
                .args([
                    std,
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-pedantic",
                    "-fsyntax-only",
                ])
                .arg("-I")
                .arg(&include)
                .arg("-I")
                .arg(dir)
                .arg(&file)
                .output()
                .expect("compiler runs");
            assert!(
                out.status.success(),
                "{compiler} {order:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
}

/// Given the release workflow, when it is read, then the archive gets and checks both headers.
#[test]
fn release_archive_has_both_headers() {
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("LIB_HEADER_UNCERTAIN: ricemath_chemprops_uncertain.h"));
    assert!(
        text.contains("cp capi/include/\"$LIB_HEADER\" capi/include/\"$LIB_HEADER_UNCERTAIN\"")
    );
    assert!(text.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
}

/// Given the gate script, when it is read, then the symbol check reads both headers.
#[test]
fn gate_reads_both_headers() {
    let gate = read("tools/gate.sh");
    assert!(
        gate.contains(
            "capi/include/ricemath_chemprops.h capi/include/ricemath_chemprops_uncertain.h"
        )
    );
}
