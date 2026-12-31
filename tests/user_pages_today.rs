//! Given/When/Then checks that the user pages say only what works today.

use std::fs;
use std::path::PathBuf;

fn read(path: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn unsafe_claim_names_feature_simd() {
    // Given the Rust readme, when it speaks of unsafe code, then it names the feature simd.
    let text = read("README.md");
    assert!(!text.contains("- No unsafe code.\n"));
    assert!(!text.contains("forbids unsafe code."));
    assert!(text.contains(
        "No unsafe code in the default build. The optional feature `simd` uses unsafe code"
    ));
}

#[test]
fn csharp_and_java_put_install_command_first() {
    // Given each page, when read, then the install command comes before the build steps,
    // and the page never says that the registry lacks the package.
    for (page, cmd) in [
        (
            "csharp/README.md",
            "dotnet add package RiceMath.ChemProps --version 0.1.2",
        ),
        (
            "vb/README.md",
            "dotnet add package RiceMath.ChemProps --version 0.1.2",
        ),
        ("java/README.md", "<dependency>"),
    ] {
        let text = read(page);
        let install = text.find(cmd).unwrap();
        let sentence =
            text.find("If the registry does not have this version, build it from the source:");
        let source = text.find("Build the C library").unwrap();
        assert!(install < sentence.unwrap(), "{page}");
        assert!(sentence.unwrap() < source, "{page}");
        assert!(text.contains("cargo build --release -p ricemath-chem-props-capi"));
        assert!(text.contains("RICEMATH_CHEM_PROPS_LIB") || page == "java/README.md");
    }
    let cs = read("csharp/README.md");
    assert!(cs.contains("dotnet build csharp/src/RiceMath.ChemProps.csproj"));
    assert!(cs.contains("dotnet add reference"));
    let java = read("java/README.md");
    assert!(java.contains("javac --release 22"));
    assert!(java.contains("jar --create"));
    assert!(java.contains("ricemath.chem-props.lib"));
    assert!(java.contains("implementation 'com.ricemath:ricemath-chem-props:0.1.2'"));
}

#[test]
fn source_steps_name_existing_paths() {
    // Given the source steps, when the paths are checked, then each exists.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for p in [
        "csharp/src/RiceMath.ChemProps.csproj",
        "java/src/main/java",
        "capi/Cargo.toml",
        "ada/alire.toml",
        "ada/ricemath_chem_props.gpr",
    ] {
        assert!(root.join(p).exists(), "{p}");
    }
}

#[test]
fn ada_page_uses_use_flag() {
    // Given the Ada page, when read, then alr with always has --use.
    let text = read("docs/ada.md");
    for line in text.lines().filter(|l| l.starts_with("alr with")) {
        assert!(line.contains("--use="), "{line}");
    }
    assert!(
        text.contains("name = \"ricemath_chem_props\"")
            || read("ada/alire.toml").contains("name = \"ricemath_chem_props\"")
    );
    assert!(text.contains("alr with ricemath_chem_props --use="));
}
