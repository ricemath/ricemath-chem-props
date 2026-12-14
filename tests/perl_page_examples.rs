//! The examples of `docs/perl.md` run through the Rust core.
//!
//! The Perl module calls the same core through the C library. Each marked example of the page
//! has a call and a printed result. This test parses the call, runs the same function of the
//! crate and compares the printed result with the page. It also checks the shape of the page.
//! The Perl test `perl/t/20-docs.t` runs the same blocks through the module when
//! FFI::Platypus is installed.

use ricemath_chem_props as rm;

const PAGE: &str = include_str!("../docs/perl.md");
const NAMES: &[&str] = &[
    "acentric_factor",
    "ambrose_walton_pressure",
    "antoine_pressure",
    "antoine_temperature",
    "cg_omega",
    "cg_pc",
    "cg_tb",
    "cg_tc",
    "cg_tm",
    "cg_vc",
    "chapman_enskog_viscosity",
    "chen_enthalpy",
    "costald_volume",
    "dippr_100",
    "dippr_101",
    "dippr_102",
    "dippr_104",
    "dippr_105",
    "dippr_106",
    "dippr_107",
    "eucken_conductivity",
    "eucken_modified_conductivity",
    "group_sum",
    "is_inchikey",
    "joback_cp",
    "joback_gf",
    "joback_hf",
    "joback_hfus",
    "joback_hvap",
    "joback_pc",
    "joback_tb",
    "joback_tc",
    "joback_tm",
    "joback_vc",
    "joback_viscosity",
    "lee_kesler_acentric",
    "lee_kesler_pressure",
    "letsou_stiel_viscosity",
    "lydersen_pc",
    "lydersen_tc",
    "lydersen_vc",
    "nasa7_cp_r",
    "nasa7_h_rt",
    "nasa7_s_r",
    "nasa9_cp_r",
    "nasa9_h_rt",
    "nasa9_s_r",
    "parse_record",
    "pitzer_enthalpy",
    "rackett_volume",
    "rackett_volume_ref",
    "record_eval",
    "riedel_enthalpy",
    "sato_riedel_conductivity",
    "shomate_cp",
    "shomate_enthalpy",
    "shomate_entropy",
    "wagner36_pressure",
    "wagner_pressure",
    "watson_enthalpy",
];

enum Arg {
    S(f64),
    A(Vec<f64>),
}

fn number(text: &str) -> f64 {
    text.trim()
        .parse::<f64>()
        .expect("a number in an example call")
}

fn parse_args(text: &str) -> Vec<Arg> {
    let mut out = Vec::new();
    let mut depth = 0_usize;
    let mut cur = String::new();
    let mut flush = |cur: &mut String, out: &mut Vec<Arg>| {
        let t = cur.trim();
        if !t.is_empty() {
            if let Some(inner) = t.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                out.push(Arg::A(inner.split(',').map(number).collect()));
            } else {
                out.push(Arg::S(number(t)));
            }
        }
        cur.clear();
    };
    for ch in text.chars() {
        match ch {
            '[' => {
                depth += 1;
                cur.push(ch);
            }
            ']' => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => flush(&mut cur, &mut out),
            _ => cur.push(ch),
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn s(a: &[Arg], i: usize) -> Result<f64, rm::Error> {
    match a.get(i) {
        Some(Arg::S(x)) => Ok(*x),
        _ => panic!("argument {i} is not a number"),
    }
}

fn v(a: &[Arg], i: usize) -> Result<Vec<f64>, rm::Error> {
    match a.get(i) {
        Some(Arg::A(x)) => Ok(x.clone()),
        _ => panic!("argument {i} is not an array"),
    }
}

fn arr<const N: usize>(a: &[Arg], i: usize) -> Result<[f64; N], rm::Error> {
    let x = v(a, i)?;
    Ok(x.try_into().expect("array of the length of the signature"))
}

fn call(name: &str, a: &[Arg]) -> Result<f64, rm::Error> {
    match name {
        "acentric_factor" => rm::acentric_factor(s(a, 0)?, s(a, 1)?),
        "ambrose_walton_pressure" => {
            rm::ambrose_walton_pressure(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?)
        }
        "antoine_pressure" => rm::antoine_pressure(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?),
        "antoine_temperature" => rm::antoine_temperature(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?),
        "cg_omega" => rm::cg_omega(s(a, 0)?),
        "cg_pc" => rm::cg_pc(s(a, 0)?),
        "cg_tb" => rm::cg_tb(s(a, 0)?),
        "cg_tc" => rm::cg_tc(s(a, 0)?),
        "cg_tm" => rm::cg_tm(s(a, 0)?),
        "cg_vc" => rm::cg_vc(s(a, 0)?),
        "chapman_enskog_viscosity" => {
            rm::chapman_enskog_viscosity(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?)
        }
        "chen_enthalpy" => rm::chen_enthalpy(s(a, 0)?, s(a, 1)?, s(a, 2)?),
        "costald_volume" => rm::costald_volume(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?),
        "dippr_100" => rm::dippr_100(&arr::<5>(a, 0)?, s(a, 1)?),
        "dippr_101" => rm::dippr_101(&arr::<5>(a, 0)?, s(a, 1)?),
        "dippr_102" => rm::dippr_102(&arr::<4>(a, 0)?, s(a, 1)?),
        "dippr_104" => rm::dippr_104(&arr::<5>(a, 0)?, s(a, 1)?),
        "dippr_105" => rm::dippr_105(&arr::<4>(a, 0)?, s(a, 1)?),
        "dippr_106" => rm::dippr_106(&arr::<5>(a, 0)?, s(a, 1)?, s(a, 2)?),
        "dippr_107" => rm::dippr_107(&arr::<5>(a, 0)?, s(a, 1)?),
        "eucken_conductivity" => rm::eucken_conductivity(s(a, 0)?, s(a, 1)?, s(a, 2)?),
        "eucken_modified_conductivity" => {
            rm::eucken_modified_conductivity(s(a, 0)?, s(a, 1)?, s(a, 2)?)
        }
        "group_sum" => rm::group_sum(&v(a, 0)?, &v(a, 1)?),
        "joback_cp" => rm::joback_cp(&arr::<4>(a, 0)?, s(a, 1)?),
        "joback_gf" => rm::joback_gf(s(a, 0)?),
        "joback_hf" => rm::joback_hf(s(a, 0)?),
        "joback_hfus" => rm::joback_hfus(s(a, 0)?),
        "joback_hvap" => rm::joback_hvap(s(a, 0)?),
        "joback_pc" => rm::joback_pc(s(a, 0)?, s(a, 1)?),
        "joback_tb" => rm::joback_tb(s(a, 0)?),
        "joback_tc" => rm::joback_tc(s(a, 0)?, s(a, 1)?),
        "joback_tm" => rm::joback_tm(s(a, 0)?),
        "joback_vc" => rm::joback_vc(s(a, 0)?),
        "joback_viscosity" => rm::joback_viscosity(s(a, 0)?, &arr::<2>(a, 1)?, s(a, 2)?),
        "lee_kesler_acentric" => rm::lee_kesler_acentric(s(a, 0)?, s(a, 1)?, s(a, 2)?),
        "lee_kesler_pressure" => rm::lee_kesler_pressure(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?),
        "letsou_stiel_viscosity" => {
            rm::letsou_stiel_viscosity(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?, s(a, 4)?)
        }
        "lydersen_pc" => rm::lydersen_pc(s(a, 0)?, s(a, 1)?),
        "lydersen_tc" => rm::lydersen_tc(s(a, 0)?, s(a, 1)?),
        "lydersen_vc" => rm::lydersen_vc(s(a, 0)?),
        "nasa7_cp_r" => rm::nasa7_cp_r(&arr::<7>(a, 0)?, s(a, 1)?),
        "nasa7_h_rt" => rm::nasa7_h_rt(&arr::<7>(a, 0)?, s(a, 1)?),
        "nasa7_s_r" => rm::nasa7_s_r(&arr::<7>(a, 0)?, s(a, 1)?),
        "nasa9_cp_r" => rm::nasa9_cp_r(&arr::<9>(a, 0)?, s(a, 1)?),
        "nasa9_h_rt" => rm::nasa9_h_rt(&arr::<9>(a, 0)?, s(a, 1)?),
        "nasa9_s_r" => rm::nasa9_s_r(&arr::<9>(a, 0)?, s(a, 1)?),
        "pitzer_enthalpy" => rm::pitzer_enthalpy(s(a, 0)?, s(a, 1)?, s(a, 2)?),
        "rackett_volume" => rm::rackett_volume(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?),
        "rackett_volume_ref" => {
            rm::rackett_volume_ref(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?, s(a, 4)?)
        }
        "riedel_enthalpy" => rm::riedel_enthalpy(s(a, 0)?, s(a, 1)?, s(a, 2)?),
        "sato_riedel_conductivity" => {
            rm::sato_riedel_conductivity(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?)
        }
        "shomate_cp" => rm::shomate_cp(&arr::<8>(a, 0)?, s(a, 1)?),
        "shomate_enthalpy" => rm::shomate_enthalpy(&arr::<8>(a, 0)?, s(a, 1)?),
        "shomate_entropy" => rm::shomate_entropy(&arr::<8>(a, 0)?, s(a, 1)?),
        "wagner36_pressure" => {
            rm::wagner36_pressure(&arr::<4>(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?)
        }
        "wagner_pressure" => rm::wagner_pressure(&arr::<4>(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?),
        "watson_enthalpy" => rm::watson_enthalpy(s(a, 0)?, s(a, 1)?, s(a, 2)?, s(a, 3)?, s(a, 4)?),
        _ => panic!("no replay for {name}"),
    }
}

/// The text between `open` and `close` in `text`.
fn cut<'a>(text: &'a str, open: &str, close: &str) -> &'a str {
    let i = text.find(open).expect("open marker") + open.len();
    let j = text[i..].find(close).expect("close marker") + i;
    &text[i..j]
}

/// Replays one example and returns the text that it prints.
fn replay(marker: &str, code: &str) -> String {
    match marker {
        "is_inchikey" => {
            let key = cut(code, "is_inchikey(\"", "\")");
            format!("{}", u8::from(rm::is_inchikey(key)))
        }
        "parse_record" | "record_eval" => {
            let line = cut(code, "parse_record(\"", "\")");
            let r = rm::parse_record(line)
                .expect("valid line")
                .expect("a record");
            if marker == "parse_record" {
                format!("1 {} {} {} {}", r.form as u8, r.count, r.tmin, r.tmax)
            } else {
                let t = number(cut(code, "record_eval( $record,", ");"));
                format!("{:.10}", rm::record_eval(&r, t).expect("in range"))
            }
        }
        "quick-error" => {
            let args = parse_args(cut(code, "eval { antoine_pressure(", ") }"));
            match call("antoine_pressure", &args) {
                Err(rm::Error::InvalidInput { name, .. }) => {
                    format!(
                        "Caught Math::RiceMath::ChemProps::Error::InvalidInput: invalid_input {name}"
                    )
                }
                other => panic!("expected an input error, got {other:?}"),
            }
        }
        _ => {
            let rest = cut(code, "printf \"%.10f\\n\", ", ";");
            let (name, args) = rest.split_once('(').expect("a call");
            let args = parse_args(args.trim_end().trim_end_matches(')'));
            format!(
                "{:.10}",
                call(name.trim(), &args).expect("the call succeeds")
            )
        }
    }
}

/// The text without the indent of the list item that holds it.
fn flat(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_start).collect();
    lines.join("\n").trim_end().to_string()
}

/// All examples: (marker, code, printed result as the page shows it).
fn examples() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for chunk in PAGE.split("<!-- example: ").skip(1) {
        let (marker, rest) = chunk.split_once(" -->").expect("marker end");
        let code = flat(cut(rest, "```perl example\n", "```"));
        let printed = flat(cut(rest, "```text\n", "```"));
        out.push((marker.to_string(), code, printed));
    }
    out
}

#[test]
fn every_example_prints_what_the_page_shows() {
    for (marker, code, printed) in examples() {
        assert_eq!(replay(&marker, &code), printed, "example {marker}");
    }
}

/// Prints the replayed results; run it with `--ignored --nocapture` to write the page.
#[test]
#[ignore = "prints the results that the page shows"]
fn print_example_results() {
    for (marker, code, _) in examples() {
        println!("OUT\t{marker}\t{}", replay(&marker, &code));
    }
}

#[test]
fn every_function_has_its_section_and_an_example() {
    let marks: Vec<String> = examples().into_iter().map(|e| e.0).collect();
    for name in NAMES {
        let header = format!("\n### `{name}`\n");
        let at = PAGE
            .find(&header)
            .unwrap_or_else(|| panic!("no section for {name}"));
        let end = PAGE[at + 1..]
            .find("\n### ")
            .map_or(PAGE.len(), |k| k + at + 1);
        let body = &PAGE[at..end];
        for label in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            assert!(
                body.contains(&format!("- **{label}:**")),
                "{name}: no {label}"
            );
        }
        assert!(
            marks.iter().any(|m| m == name),
            "{name}: no replayed example"
        );
        assert!(
            body.contains(&format!("`{name}_f32`")),
            "{name}: no single-precision text"
        );
    }
}

#[test]
fn page_has_its_parts_and_only_absolute_links() {
    for head in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
        "## Technical notes",
    ] {
        assert!(PAGE.contains(&format!("\n{head}\n")), "missing {head}");
    }
    for part in PAGE.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or("");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link: {target}"
        );
    }
    assert!(PAGE.trim_end().ends_with("<!-- user-page -->"));
}
