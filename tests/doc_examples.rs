//! Runnable README examples and documentation acceptance checks.

use ricemath_chem_props::Error;

/// Given invented coefficients, when Antoine pressure is inverted, then temperature is recovered.
#[test]
fn readme_quick_start_block_1() -> Result<(), Error> {
    use ricemath_chem_props::{Error, antoine_pressure, antoine_temperature};

    // Invented test coefficients, not property data; choose consistent units.
    let temperature = 400.0_f64;
    let pressure = antoine_pressure(4.5_f64, 1500.0, -60.0, temperature)?;
    let recovered = antoine_temperature(4.5_f64, 1500.0, -60.0, pressure)?;
    assert!((recovered - temperature).abs() < 1e-9);
    let pressure_f32 = antoine_pressure(4.5_f32, 1500.0, -60.0, 400.0)?;
    assert!(pressure_f32 > 0.0);
    Ok::<(), Error>(())
}

/// Given README example blocks, when each is run, then it prints the result that follows it.
#[test]
fn readme_examples_print_the_shown_result() -> Result<(), Box<dyn core::error::Error>> {
    let both = [
        include_str!("../README.md"),
        include_str!("../docs/guide/numbers-with-an-uncertainty.md"),
    ]
    .join("\n");
    let readme = both.as_str();
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    let mut rest = readme;
    while let Some((_, after)) = rest.split_once("```rust\n") {
        let (code, after_code) = after.split_once("\n```\n").ok_or("unclosed block")?;
        rest = after_code;
        if let Some(shown) = after_code.strip_prefix("\nPrinted result:\n\n```text\n") {
            let (text, _) = shown.split_once("\n```").ok_or("unclosed result")?;
            pairs.push((code, text));
        }
    }
    assert!(pairs.len() >= 60, "too few examples: {}", pairs.len());
    let mut parts: Vec<String> = Vec::new();
    for (index, (code, _)) in pairs.iter().enumerate() {
        if code.contains("fn main") {
            let body = code.replace("fn main", "pub fn main");
            parts.push(format!("mod ex{index} {{\n{body}\n}}\n"));
        } else {
            parts.push(format!(
                "mod ex{index} {{\npub fn main() -> Result<(), ricemath_chem_props::Error> {{\n{code}\nOk(())\n}}\n}}\n"
            ));
        }
    }
    parts.push("fn main() {\n".to_string());
    for index in 0..pairs.len() {
        parts.push(format!(
            "println!(\"@@{index}\");\nlet _ = ex{index}::main();\n"
        ));
    }
    parts.push("}\n".to_string());
    let program = parts.concat();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme_examples");
    std::fs::create_dir_all(dir.join("src"))?;
    let manifest = format!(
        "[package]\nname = \"readme-examples\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\nricemath-chem-props = {{ path = {:?} }}\n\n[patch.crates-io]\nricemath-core = {{ path = {:?} }}\n\n[workspace]\n",
        env!("CARGO_MANIFEST_DIR"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/generated/num-core")
    );
    std::fs::write(dir.join("Cargo.toml"), manifest)?;
    std::fs::write(dir.join("src/main.rs"), program)?;
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = std::process::Command::new(cargo)
        .args(["run", "--offline", "--quiet", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .output()?;
    assert!(
        output.status.success(),
        "examples do not build: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout)?;
    let mut printed = stdout.split("@@").skip(1);
    for (index, (_, expected)) in pairs.iter().enumerate() {
        let part = printed.next().ok_or("missing output")?;
        let (_, text) = part.split_once('\n').ok_or("bad output")?;
        assert_eq!(text.trim_end(), expected.trim_end(), "example {index}");
    }
    Ok(())
}

/// Given crate-root exports, when reading the index, then every free function has a table row.
#[test]
fn readme_indexes_all_root_functions() {
    let root = include_str!("../src/lib.rs");
    let both = [
        include_str!("../README.md"),
        include_str!("../docs/guide/numbers-with-an-uncertainty.md"),
    ]
    .join("\n");
    let readme = both.as_str();
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let Some((_, names)) = statement.split_once("::") else {
            continue;
        };
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            if name.chars().next().is_some_and(char::is_lowercase) {
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): ")),
                    "missing index line {name}"
                );
                assert!(
                    readme.contains(&format!("\n### `{name}`\n")),
                    "missing section {name}"
                );
            }
        }
    }
}

/// Given public Float and constants, when their docs are read, then source status and f32 rule are stated.
#[test]
fn public_items_document_contract_and_example() {
    let float = include_str!("../src/float.rs");
    assert!(float.contains("Source-read status") && float.contains("predictive accuracy"));
    assert!(float.contains("/// ```"));
    let root = include_str!("../src/lib.rs");
    assert!(root.contains("Source-read status: derived from exact SI"));
    assert!(root.contains("/// assert!(!ricemath_chem_props::VERSION.is_empty());"));
}

/// Given `t_ref` equal to `tc`, when the plan and spec are read, then both allow it.
#[test]
fn plan_and_spec_allow_density_t_ref_at_tc() {
    assert!(include_str!("../spec/density.yaml").contains("t_ref <= tc"));
    assert!(include_str!("../PLAN.md").contains("`t_ref = tc` is accepted"));
}

/// Given the requested README sections, when rendered, then they appear in task order.
#[test]
fn readme_sections_follow_task_order() {
    let both = [
        include_str!("../README.md"),
        include_str!("../docs/guide/numbers-with-an-uncertainty.md"),
    ]
    .join("\n");
    let readme = both.as_str();
    let mut remaining = readme;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let (_, after) = remaining.split_once(heading).unwrap_or_default();
        assert!(
            !after.is_empty(),
            "missing or out-of-order section {heading}"
        );
        remaining = after;
    }
}

/// Given package and repository metadata, when checked, then search fields meet their limits.
#[test]
fn search_metadata_meets_limits() -> Result<(), Box<dyn core::error::Error>> {
    let package = include_str!("../Cargo.toml");
    let metadata =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"))?;
    for (text, limit) in [(package, 200), (metadata.as_str(), 350)] {
        let description = text
            .lines()
            .find_map(|line| line.strip_prefix("description = \""))
            .unwrap_or_default();
        assert_ne!(description, "");
        assert!(description.trim_end_matches('"').len() <= limit);
    }
    for (text, key, min, max) in [
        (package, "keywords", 1, 5),
        (metadata.as_str(), "topics", 1, 20),
        (metadata.as_str(), "search_phrases", 10, 20),
    ] {
        let (_, after) = text.split_once(&format!("{key} = [")).unwrap_or_default();
        let array = after.split(']').next().unwrap_or_default();
        let entries: Vec<_> = array.split('"').skip(1).step_by(2).collect();
        assert!((min..=max).contains(&entries.len()), "invalid {key} count");
        if key != "search_phrases" {
            for entry in entries {
                assert!(
                    entry
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                );
            }
        }
    }
    Ok(())
}

/// Given each guide, when read, then it has task sections and an identical runnable Rust block.
#[test]
fn guide_pages_have_sections_and_tested_blocks() -> Result<(), Box<dyn core::error::Error>> {
    let tests = include_str!("doc_examples.rs");
    for page in [
        "vapor-pressure-and-saturation-temperature",
        "dippr-equation-forms",
        "ideal-gas-heat-capacity-enthalpy-entropy",
        "saturated-liquid-molar-volume",
        "viscosity-and-thermal-conductivity",
        "enthalpy-of-vaporization",
        "properties-from-group-contributions",
        "load-and-evaluate-caller-coefficients",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path)?;
        assert!(guide.lines().count() <= 70, "guide too long: {page}");
        for section in [
            "## Compute",
            "## Check inputs",
            "## Handle errors",
            "## Accuracy",
            "## Avoid pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(section), "missing {section}: {page}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "one complete example per guide: {page}");
        for block in blocks {
            let body = block.split("```").next().unwrap_or_default().trim_end();
            let indented = body
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        String::new()
                    } else {
                        format!("    {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                tests.contains(&indented),
                "example must match its test: {page}"
            );
        }
    }
    Ok(())
}

/// Given the guide inputs, when its example runs, then its public API calls succeed.
#[test]
fn dippr_equation_forms_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_chem_props::dippr_100;
    use std::io::Write;

    let c = [30.0_f64, 0.01, 0.0, 0.0, 0.0]; // Invented heat-capacity fit
    let t = 400.0_f64; // K
    let cp = dippr_100(&c, t)?; // J/(mol K) for this fit
    assert!(cp.is_finite() && cp > 0.0);
    writeln!(std::io::stdout(), "heat capacity = {cp} J/(mol K)")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

/// Given the guide inputs, when its example runs, then its public API calls succeed.
#[test]
fn ideal_gas_heat_capacity_enthalpy_entropy_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_chem_props::{GAS_CONSTANT, nasa7_cp_r, nasa7_h_rt, nasa7_s_r};
    use std::io::Write;

    let a = [3.5_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]; // Invented coefficients
    let t = 400.0_f64; // K
    let cp = GAS_CONSTANT * nasa7_cp_r(&a, t)?; // J/(mol K)
    let h = GAS_CONSTANT * t * nasa7_h_rt(&a, t)?; // J/mol
    let s = GAS_CONSTANT * nasa7_s_r(&a, t)?; // J/(mol K)
    assert!(cp.is_finite() && h.is_finite() && s.is_finite());
    writeln!(
        std::io::stdout(),
        "cp = {cp} J/(mol K); h = {h} J/mol; s = {s} J/(mol K)"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

/// Given the guide inputs, when its example runs, then its public API calls succeed.
#[test]
fn saturated_liquid_molar_volume_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_chem_props::{rackett_volume, rackett_volume_ref};
    use std::io::Write;

    let tc = 640.0_f64; // K; invented critical temperature
    let pc = 3.2e6_f64; // Pa; invented critical pressure
    let zra = 0.27_f64; // Dimensionless invented Rackett factor
    let t_ref = 320.0_f64; // K
    let t = 400.0_f64; // K
    let v_ref = rackett_volume(tc, pc, zra, t_ref)?; // m^3/mol
    let v = rackett_volume_ref(tc, zra, t_ref, v_ref, t)?;
    let direct = rackett_volume(tc, pc, zra, t)?;
    assert!((v - direct).abs() <= 16.0 * f64::EPSILON * direct.abs());
    writeln!(
        std::io::stdout(),
        "saturated liquid molar volume = {v} m^3/mol"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

/// Given the guide inputs, when its example runs, then its public API calls succeed.
#[test]
fn vapor_pressure_and_saturation_temperature_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_chem_props::{antoine_pressure, antoine_temperature};
    use std::io::Write;

    let t = 400.0_f64; // K
    let p = antoine_pressure(4.5_f64, 1500.0, -60.0, t)?; // Pa for this fit
    let recovered = antoine_temperature(4.5_f64, 1500.0, -60.0, p)?;
    assert!((recovered - t).abs() < 1e-9);
    writeln!(
        std::io::stdout(),
        "pressure = {p} Pa; saturation temperature = {recovered} K"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

/// Given README task groups, when browsing the index, then each has a page or a pending entry.
#[test]
fn guide_index_covers_readme_tasks() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    let both = [
        include_str!("../README.md"),
        include_str!("../docs/guide/numbers-with-an-uncertainty.md"),
    ]
    .join("\n");
    let readme = both.as_str();
    let tasks = readme
        .split("Guides by task:")
        .nth(1)
        .unwrap_or_default()
        .split("Index of the functions:")
        .next()
        .unwrap_or_default();
    for line in tasks.lines().filter(|line| line.starts_with("- [")) {
        let (title, after) = line
            .trim_start_matches("- [")
            .split_once("](")
            .ok_or("link")?;
        let target = after.split(')').next().ok_or("target")?;
        let target = target
            .strip_prefix("https://github.com/ricemath/ricemath-chem-props/blob/main/")
            .ok_or("absolute link")?;
        let filename = target.strip_prefix("docs/guide/").ok_or("guide path")?;
        assert!(index.contains(title), "index missing {title}");
        if root.join(target).is_file() {
            assert!(index.contains(&format!("]({filename})")));
        } else {
            let pending = index
                .split("## Pages still to write")
                .nth(1)
                .unwrap_or_default();
            assert!(pending.contains(title), "unlisted pending guide: {title}");
        }
    }
    Ok(())
}

/// Given README and all guides, when checking their links, then each resolves inside the repo.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().ok_or("link target")?;
            let is_readme =
                page.ends_with("README.md") || page.ends_with("numbers-with-an-uncertainty.md");
            let stripped = target
                .strip_prefix("https://github.com/ricemath/ricemath-chem-props/blob/main/")
                .filter(|_| is_readme);
            let absolute = stripped.is_some() && !page.ends_with("README.md");
            let target = stripped.unwrap_or(target);
            if is_readme && target.starts_with("https://") {
                continue;
            }
            let path = target.split('#').next().ok_or("link path")?;
            assert!(!path.contains(':'), "external link in {}", page.display());
            let base = if absolute {
                root.clone()
            } else {
                page.parent().ok_or("page parent")?.to_path_buf()
            };
            let resolved = base.join(path);
            assert!(
                resolved.exists(),
                "broken link {target} in {}",
                page.display()
            );
            assert!(resolved.canonicalize()?.starts_with(&root));
        }
    }
    Ok(())
}

/// Given invented guide inputs, when evaluated, then the public API example succeeds.
#[test]
fn viscosity_and_thermal_conductivity_block_1() -> Result<(), Error> {
    use ricemath_chem_props::{Error, chapman_enskog_viscosity, eucken_conductivity};

    let mw = 44.0_f64; // g/mol; invented molar mass
    let sigma = 3.5_f64; // angstrom; invented collision diameter
    let eps_k = 200.0_f64; // K; invented Lennard-Jones epsilon/k
    let t = 400.0_f64; // K
    let cv = 25.0_f64; // J/(mol K); invented molar constant-volume heat capacity
    let eta = chapman_enskog_viscosity(mw, sigma, eps_k, t)?; // Pa s
    let conductivity = eucken_conductivity(mw, cv, eta)?; // W/(m K)
    assert!(eta.is_finite() && eta > 0.0);
    assert!(conductivity.is_finite() && conductivity > 0.0);
    Ok::<(), Error>(())
}

/// Given invented guide inputs, when evaluated, then the public API example succeeds.
#[test]
fn enthalpy_of_vaporization_block_1() -> Result<(), Error> {
    use ricemath_chem_props::{Error, watson_enthalpy};

    let tc = 560.0_f64; // K; invented critical temperature
    let t_ref = 300.0_f64; // K
    let h_ref = 30_000.0_f64; // J/mol; invented reference enthalpy
    let n = 0.38_f64; // Dimensionless caller exponent
    let h = watson_enthalpy(tc, t_ref, h_ref, n, 400.0)?; // J/mol
    assert!(h > 0.0 && h < h_ref);
    assert_eq!(watson_enthalpy(tc, t_ref, h_ref, n, tc)?, 0.0);
    Ok::<(), Error>(())
}

/// Given invented guide inputs, when evaluated, then the public API example succeeds.
#[test]
fn properties_from_group_contributions_block_1() -> Result<(), Error> {
    use ricemath_chem_props::{Error, group_sum, joback_tb};

    let counts = [2.0_f64, 1.0]; // Invented group counts
    let contributions = [12.0_f64, 20.0]; // Invented Joback boiling contributions, K
    let sum = group_sum(&counts, &contributions)?;
    let tb = joback_tb(sum)?; // K
    assert!(tb.is_finite() && tb > 0.0);
    Ok::<(), Error>(())
}

/// Given invented guide inputs, when evaluated, then the public API example succeeds.
#[test]
fn load_and_evaluate_caller_coefficients_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_chem_props::{Error, parse_record, record_eval};

    let line = "example;;;cp J/(mol K);dippr100;200;400;30 0.01 0 0 0";
    let record = parse_record(line)?.ok_or("invented record is not blank")?;
    let cp = record_eval(&record, 300.0_f64)?; // J/(mol K) for this invented fit
    assert!(cp.is_finite() && cp > 0.0);
    assert!(matches!(
        record_eval(&record, 401.0_f64),
        Err(Error::InvalidInput { .. })
    ));
    assert!(parse_record("# caller comment")?.is_none());
    Ok::<(), Box<dyn core::error::Error>>(())
}

/// Given `INCHIKEY_LEN`, when its example runs, then it checks the standard length of 27.
#[test]
fn inchikey_len_has_compiling_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_chem_props::INCHIKEY_LEN;

    assert_eq!(INCHIKEY_LEN, 27);
    let compound = include_str!("../src/compound.rs");
    let docs = compound
        .split("pub const INCHIKEY_LEN")
        .next()
        .ok_or("constant docs")?;
    assert!(docs.contains("/// ```\n/// use ricemath_chem_props::INCHIKEY_LEN;"));
    assert!(docs.contains("/// assert_eq!(INCHIKEY_LEN, 27);\n/// ```"));
    Ok(())
}

/// Given public correlations, when reading root rustdoc, then numerical and predictive limits differ.
#[test]
fn every_correlation_documents_accuracy_limits() -> Result<(), Box<dyn core::error::Error>> {
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().ok_or("export statement")?;
        let (module, names) = statement.split_once("::").ok_or("export path")?;
        if matches!(module, "compound" | "error" | "float" | "loader") {
            continue;
        }
        let declaration = format!("pub use {statement};");
        let preceding = root.split_once(&declaration).ok_or("declaration")?.0;
        let docs = preceding.rsplit_once("\n\n").ok_or("export docs")?.1;
        assert!(docs.contains("#[doc(inline)]"), "not inlined: {module}");
        assert!(
            docs.contains("Numerical accuracy:"),
            "missing numerical limits: {module}"
        );
        assert!(
            docs.contains("invented inputs"),
            "missing validation scope: {module}"
        );
        assert!(
            docs.contains("Predictive accuracy:"),
            "missing physical limits: {module}"
        );
        assert!(
            docs.contains("not guaranteed"),
            "missing predictive limit: {module}"
        );
        let source =
            std::fs::read_to_string(format!("{}/src/{module}.rs", env!("CARGO_MANIFEST_DIR")))?;
        for function in source.split("pub fn ").skip(1) {
            let name = function.split(['<', '(']).next().ok_or("function name")?;
            assert!(
                names
                    .trim_matches(['{', '}'])
                    .split(',')
                    .any(|item| item.trim() == name),
                "undocumented correlation: {module}::{name}"
            );
        }
    }
    Ok(())
}
