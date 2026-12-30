//! Plain API compatibility pins. Regenerate explicitly with:
//! `nice -n 10 cargo test --offline --locked -j 2 --test plain_api_unchanged -- --ignored --nocapture | python3 tools/oracle/gen_plain_api.py`.
//! The tests read sources and pins; they never write the data file.
use core::fmt::Write as _;
use ricemath_chem_props::{self as chem, Float};
use std::io::Write as _;
use std::{fs, path::Path};

fn samples<T: Float>() -> Vec<(String, T)> {
    let mut out = Vec::new();
    for (point, t) in [300.0, 350.0, 400.0].into_iter().enumerate() {
        sample_vapor(point, t, &mut out);
        sample_properties(point, t, &mut out);
        sample_estimates(point, t, &mut out);
        sample_extra(point, t, &mut out);
    }
    out
}

fn sample_vapor<T: Float>(point: usize, t: f64, out: &mut Vec<(String, T)>) {
    let v = T::from_f64;
    macro_rules! pin {
            ($name:ident, $($arg:expr),+ $(,)?) => {
                out.push((format!("{}:{point}", stringify!($name)), chem::$name($($arg),+).unwrap()));
            };
        }
    pin!(antoine_pressure, v(4.5), v(1500.0), v(-60.0), v(t));
    pin!(antoine_temperature, v(4.5), v(1500.0), v(-60.0), v(t));
    let w = [-7.8, 1.6, -2.1, -2.9].map(v);
    pin!(wagner_pressure, &w, v(560.0), v(4.5e6), v(t));
    pin!(wagner36_pressure, &w, v(560.0), v(4.5e6), v(t));
    pin!(lee_kesler_pressure, v(560.0), v(4.5e6), v(0.2), v(t));
    pin!(ambrose_walton_pressure, v(560.0), v(4.5e6), v(0.2), v(t));
    pin!(acentric_factor, v(4.5e6), v(t));
    pin!(lee_kesler_acentric, v(560.0), v(4.5e6), v(t));
    pin!(dippr_100, &[2.0, 0.5, 0.001, 0.0, 0.0].map(v), v(t));
    pin!(dippr_101, &[2.0, -500.0, 0.2, 0.0, 1.0].map(v), v(t));
    pin!(dippr_102, &[1.0, 0.5, 1.0, 1.0].map(v), v(t));
    pin!(dippr_104, &[2.0, 100.0, 200.0, 300.0, 400.0].map(v), v(t));
    pin!(dippr_105, &[1.0, 0.3, 600.0, 0.3].map(v), v(t));
    pin!(
        dippr_106,
        &[100.0, 0.4, 0.1, 0.0, 0.0].map(v),
        v(560.0),
        v(t)
    );
    pin!(dippr_107, &[2.0, 1.0, 300.0, 2.0, 200.0].map(v), v(t));
}

fn sample_properties<T: Float>(point: usize, t: f64, out: &mut Vec<(String, T)>) {
    let v = T::from_f64;
    macro_rules! pin {
            ($name:ident, $($arg:expr),+ $(,)?) => {
                out.push((format!("{}:{point}", stringify!($name)), chem::$name($($arg),+).unwrap()));
            };
        }
    let a7 = [3.0, 0.001, 0.000_001, 0.0, 0.0, 100.0, 2.0].map(v);
    pin!(nasa7_cp_r, &a7, v(t));
    pin!(nasa7_h_rt, &a7, v(t));
    pin!(nasa7_s_r, &a7, v(t));
    let a9 = [100.0, 2.0, 3.0, 0.001, 0.000_001, 0.0, 0.0, 100.0, 2.0].map(v);
    pin!(nasa9_cp_r, &a9, v(t));
    pin!(nasa9_h_rt, &a9, v(t));
    pin!(nasa9_s_r, &a9, v(t));
    let sh = [30.0, 1.0, 2.0, 3.0, 0.1, 4.0, 5.0, 6.0].map(v);
    pin!(shomate_cp, &sh, v(t));
    pin!(shomate_enthalpy, &sh, v(t));
    pin!(shomate_entropy, &sh, v(t));
    pin!(rackett_volume, v(560.0), v(4.5e6), v(0.27), v(t));
    pin!(
        rackett_volume_ref,
        v(560.0),
        v(0.27),
        v(300.0),
        v(0.0001),
        v(t)
    );
    pin!(costald_volume, v(560.0), v(0.0002), v(0.2), v(t));
    pin!(
        letsou_stiel_viscosity,
        v(560.0),
        v(4.5e6),
        v(0.2),
        v(44.0),
        v(t)
    );
    pin!(chapman_enskog_viscosity, v(44.0), v(3.5), v(200.0), v(t));
    pin!(sato_riedel_conductivity, v(560.0), v(300.0), v(44.0), v(t));
    pin!(eucken_conductivity, v(44.0), v(t), v(0.000_01));
    pin!(eucken_modified_conductivity, v(44.0), v(t), v(0.000_01));
    pin!(
        watson_enthalpy,
        v(560.0),
        v(300.0),
        v(30000.0),
        v(0.38),
        v(t)
    );
    pin!(pitzer_enthalpy, v(560.0), v(0.2), v(t));
    pin!(riedel_enthalpy, v(560.0), v(4.5e6), v(t));
    pin!(chen_enthalpy, v(560.0), v(4.5e6), v(t));
}

fn sample_estimates<T: Float>(point: usize, t: f64, out: &mut Vec<(String, T)>) {
    let v = T::from_f64;
    macro_rules! pin {
            ($name:ident, $($arg:expr),+ $(,)?) => {
                out.push((format!("{}:{point}", stringify!($name)), chem::$name($($arg),+).unwrap()));
            };
        }
    pin!(joback_tb, v(t));
    pin!(joback_tm, v(t));
    pin!(joback_tc, v(t), v(0.2));
    pin!(joback_pc, v(t / 20.0), v(0.01));
    pin!(joback_vc, v(t));
    pin!(joback_hf, v(t));
    pin!(joback_gf, v(t));
    pin!(joback_hvap, v(t));
    pin!(joback_hfus, v(t));
    pin!(joback_cp, &[30.0, 0.1, 0.001, 0.000_001].map(v), v(t));
    pin!(joback_viscosity, v(44.0), &[500.0, -10.0].map(v), v(t));
    pin!(lydersen_tc, v(t), v(0.2));
    pin!(lydersen_pc, v(t), v(0.2));
    pin!(lydersen_vc, v(t));
    pin!(cg_tc, v(t / 100.0));
    pin!(cg_pc, v(t / 100.0));
    pin!(cg_vc, v(t / 100.0));
    pin!(cg_tb, v(t / 100.0));
    pin!(cg_tm, v(t / 100.0));
    pin!(cg_omega, v(t / 100.0));
    pin!(group_sum, &[v(1.0), v(2.0)], &[v(t), v(3.0)]);
    let record = chem::parse_record("invented;;1;cp;dippr100;200;500;2 0.5 0 0 0")
        .unwrap()
        .unwrap();
    pin!(record_eval, &record, v(t));
}

fn sample_extra<T: Float>(point: usize, t: f64, out: &mut Vec<(String, T)>) {
    use chem::inverse::*;
    use chem::mixture::{berthelot_epsilon, kay_omega, kay_pc, kay_tc, lorentz_sigma};
    let v = T::from_f64;
    macro_rules! extra {
            ($name:ident, $($arg:expr),+ $(,)?) => {
                out.push((format!("{}:{point}", stringify!($name)), $name($($arg),+).unwrap()));
            };
        }
    extra!(lorentz_sigma, v(t / 100.0), v(4.0));
    extra!(berthelot_epsilon, v(t), v(200.0), v(0.1));
    extra!(kay_tc, &[v(0.25), v(0.75)], &[v(t), v(600.0)]);
    extra!(kay_pc, &[v(0.25), v(0.75)], &[v(t), v(600.0)]);
    extra!(kay_omega, &[v(0.25), v(0.75)], &[v(t / 1000.0), v(0.2)]);
    let w = [-7.8, 1.6, -2.1, -2.9].map(v);
    let p = chem::wagner_pressure(&w, v(560.0), v(4.5e6), v(t)).unwrap();
    extra!(
        wagner_temperature,
        &w,
        v(560.0),
        v(4.5e6),
        p,
        v(250.0),
        v(450.0)
    );
    let p = chem::wagner36_pressure(&w, v(560.0), v(4.5e6), v(t)).unwrap();
    extra!(
        wagner36_temperature,
        &w,
        v(560.0),
        v(4.5e6),
        p,
        v(250.0),
        v(450.0)
    );
    macro_rules! inverse {
            ($forward:ident, $back:ident, $c:expr $(, $tc:expr)?) => {{
                let c = $c.map(v);
                let y = chem::$forward(&c, $(v($tc),)? v(t)).unwrap();
                extra!($back, &c, $(v($tc),)? y, v(250.0), v(450.0));
            }};
        }
    inverse!(dippr_100, dippr_100_temperature, [2.0, 0.5, 0.0, 0.0, 0.0]);
    inverse!(
        dippr_101,
        dippr_101_temperature,
        [2.0, -500.0, 0.2, 0.0, 1.0]
    );
    inverse!(dippr_102, dippr_102_temperature, [1.0, 0.5, 1.0, 1.0]);
    inverse!(
        dippr_104,
        dippr_104_temperature,
        [2.0, 100.0, 200.0, 300.0, 400.0]
    );
    inverse!(dippr_105, dippr_105_temperature, [1.0, 0.3, 600.0, 0.3]);
    inverse!(
        dippr_106,
        dippr_106_temperature,
        [100.0, 0.4, 0.1, 0.0, 0.0],
        560.0
    );
    inverse!(
        dippr_107,
        dippr_107_temperature,
        [2.0, 1.0, 300.0, 2.0, 200.0]
    );
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn signatures() -> Vec<String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if !line.trim_start().starts_with("pub fn ") {
                continue;
            }
            let mut declaration = line.trim().to_owned();
            while !declaration.contains('{') {
                declaration.push(' ');
                declaration.push_str(lines.next().unwrap());
            }
            let declaration = declaration.split('{').next().unwrap();
            out.push(format!(
                "rust:{}:{}",
                path.file_stem().unwrap().to_str().unwrap(),
                normalized(declaration)
            ));
        }
    }
    let float = read("src/float.rs");
    for line in float
        .lines()
        .filter(|line| line.trim_start().starts_with("fn ") && line.trim_end().ends_with(';'))
    {
        out.push(format!("trait:Float:{}", normalized(line)));
    }
    let header = read("capi/include/ricemath_chemprops.h");
    for line in header.lines() {
        let declaration = line.split("/*").next().unwrap().trim();
        if declaration.contains("rm_chemprops_")
            && declaration.contains('(')
            && declaration.ends_with(';')
        {
            out.push(format!("c:{}", normalized(declaration)));
        }
    }
    out.sort();
    out
}

fn snapshot() -> Vec<String> {
    let mut lines = signatures();
    for ((name64, value64), (name32, value32)) in samples::<f64>().into_iter().zip(samples::<f32>())
    {
        assert_eq!(name64, name32);
        lines.push(format!(
            "bits:{name64}:{:016x}:{:08x}",
            value64.to_bits(),
            value32.to_bits()
        ));
    }
    lines
}

fn missing(pinned: &str, actual: &[String]) -> Vec<String> {
    pinned
        .lines()
        .filter(|line| {
            !line.starts_with('#') && !line.is_empty() && !actual.iter().any(|a| a == line)
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn plain_signatures_and_result_bits_are_unchanged() {
    // Given pinned calls, when replayed, then every old signature and result bit remains.
    let pins = read("tests/data/plain_api.txt");
    assert_ne!(pins, "");
    let absent = missing(&pins, &snapshot());
    assert!(
        absent.is_empty(),
        "changed or missing plain functions:\n{}",
        absent.join("\n")
    );
}

#[test]
fn changed_or_missing_pin_names_the_function_and_additions_are_allowed() {
    let old =
        "rust:vapor:pub fn antoine_pressure(a: f64) -> f64\nbits:antoine_pressure:0:1234:5678";
    let actual = vec![
        "rust:vapor:pub fn antoine_pressure(a: f32) -> f32".into(),
        "bits:antoine_pressure:0:1235:5678".into(),
        "new function".into(),
    ];
    assert_eq!(missing(old, &actual).len(), 2);
    assert!(
        missing(old, &actual)
            .iter()
            .all(|line| line.contains("antoine_pressure"))
    );
    assert_eq!(missing(old, &[]).len(), 2);
    let mut actual: Vec<String> = old.lines().map(str::to_owned).collect();
    actual.push("new function".into());
    assert_eq!(missing(old, &actual), Vec::<String>::new());
}

#[test]
fn each_pinned_scalar_has_three_points_for_both_types() {
    let pins = read("tests/data/plain_api.txt");
    for signature in pins
        .lines()
        .filter(|line| line.starts_with("rust:") && line.contains("-> Result<T, Error>"))
    {
        let (_, declaration) = signature.split_once(":pub fn ").unwrap();
        let name = declaration.split(['<', '(']).next().unwrap();
        let prefix = format!("bits:{name}:");
        let points: Vec<_> = pins
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(points.len(), 3, "{name}: three normal points required");
        for point in 0..3 {
            let row = points
                .iter()
                .find(|line| line.starts_with(&format!("{prefix}{point}:")))
                .unwrap_or_else(|| panic!("{name}: missing point {point}"));
            let (_, bits) = row.strip_prefix(&prefix).unwrap().split_once(':').unwrap();
            let (bits64, bits32) = bits.split_once(':').unwrap();
            assert_eq!(bits64.len(), 16, "{name}: missing f64 bits");
            assert_eq!(bits32.len(), 8, "{name}: missing f32 bits");
        }
    }
}

#[test]
fn uncertainty_table_covers_public_functions() {
    // Given the source API, when the table is checked, then each function has a decision.
    let table = read("docs/uncertainty-scope.md");
    for signature in signatures()
        .iter()
        .filter(|s| s.starts_with("rust:") || s.starts_with("trait:"))
    {
        let (module, rest) = if let Some(rest) = signature.strip_prefix("trait:Float:fn ") {
            ("float", rest)
        } else {
            let (prefix, rest) = signature.split_once(":pub fn ").unwrap();
            (prefix.strip_prefix("rust:").unwrap(), rest)
        };
        let name = rest.split(['<', '(']).next().unwrap();
        let key = format!("| `{module}::{name}` |");
        let row = table
            .lines()
            .find(|line| line.starts_with(&key))
            .unwrap_or_else(|| panic!("missing scope row: {module}::{name}"));
        let columns: Vec<_> = row.split('|').map(str::trim).collect();
        let decision = columns[2];
        assert!(
            decision == "In scope"
                || decision
                    .strip_prefix("Out: ")
                    .is_some_and(|reason| !reason.trim().is_empty()),
            "missing decision: {row}"
        );
        assert_ne!(columns[3], "", "missing limits: {row}");
        assert_ne!(columns[4], "", "missing seams: {row}");
    }
}

#[test]
fn inherited_hyperbolic_clamps_have_no_plain_jump() {
    // Given an isolated Dippr107 term, when crossing its overflow clamp, then both outputs stay A.
    for (line, temperatures) in [
        ("invented;;1;cp;dippr107;0.1;1;2 1 300 0 200", [0.42, 0.43]),
        ("invented;;1;cp;dippr107;0.1;1;2 0 300 1 200", [0.28, 0.29]),
    ] {
        let record = chem::parse_record(line).unwrap().unwrap();
        for t in temperatures {
            let y: f64 = chem::record_eval(&record, t).unwrap();
            assert_eq!(y.to_bits(), 2.0_f64.to_bits());
            let y = chem::record_eval(&record, <f32 as Float>::from_f64(t)).unwrap();
            assert_eq!(y.to_bits(), 2.0_f32.to_bits());
        }
    }
}

#[test]
#[ignore = "explicit snapshot output for the generator"]
fn emit_plain_api_snapshot() {
    let mut output = String::new();
    for line in snapshot() {
        writeln!(output, "PIN {line}").unwrap();
    }
    std::io::stdout().write_all(output.as_bytes()).unwrap();
}

// not here: batch_kernel: gives a text and has no numbers
// not here: force_scalar_kernel: a switch with no numbers; the batch tests cover both kernels
// not here: is_inchikey: takes a text only
// not here: error_kind: helper of the C and binding layers; it maps an error to a code
// not here: error_kind_name: helper of the C and binding layers; it gives a text
// not here: note_text: helper of the C and binding layers; it gives a text
// not here: version: helper of the C and binding layers; it gives a text

#[test]
fn libm_version_is_exact() {
    // Given Cargo.toml, when it is read, then libm is fixed to the version of the stored results.
    let manifest = read("Cargo.toml");
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .expect("Cargo.toml names libm");
    assert!(line.contains("\"=0.2.16\""), "libm is not exact: {line}");
    assert!(!manifest.contains("force-soft-floats"));
}
