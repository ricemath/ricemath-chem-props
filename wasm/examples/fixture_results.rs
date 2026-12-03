//! Native results of every fixture row, one `R` line per row, for the replay under Node.
//!
//! Run: `cargo run --offline --locked -p ricemath-chem-props-wasm --example fixture_results`.
//! Every row of `values.tsv` (type f64) and `values_f32.tsv` (type f32) calls the numbered
//! function of the module with the arguments of the row. A row without an error must give `Ok`;
//! a row with an error must give the error of its column; a `BadCall` is a failure (message on
//! stderr, exit 1). Stdout: one line per row, tab separated: `R`, type, function number, case,
//! arguments (16 hex digits of `to_bits`, comma separated), results (the same, `-` if none),
//! status, detail field (`-` if none); the last line is `END <count>`.
use core::fmt::Write as _;
use ricemath_chem_props_wasm::{FUNCTION_NAMES, Fault, call};
use std::collections::HashMap;
use std::io::Write as _;
use std::process::ExitCode;

const CASES: &str = include_str!("../../tests/fixtures/cases.tsv");
const RECORDS: &str = include_str!("../../tests/fixtures/records.tsv");
const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");
const VALUES_F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");

/// Arguments in signature order: `t`, `x` (the extra values of the row), or a case field
/// (`name:n` takes the first `n` values, `name` all of them).
const SPEC: &[(&str, &str)] = &[
    ("cg_tc", "x"),
    ("cg_pc", "x"),
    ("cg_vc", "x"),
    ("cg_tb", "x"),
    ("cg_tm", "x"),
    ("cg_omega", "x"),
    ("rackett_volume", "tc pc zra t"),
    ("rackett_volume_ref", "tc zra t_ref v_ref t"),
    ("costald_volume", "tc v_star omega t"),
    ("dippr_100", "c:5 t"),
    ("dippr_101", "c:5 t"),
    ("dippr_102", "c:4 t"),
    ("dippr_104", "c:5 t"),
    ("dippr_105", "c:4 t"),
    ("dippr_106", "c:5 tc t"),
    ("dippr_107", "c:5 t"),
    ("joback_tb", "x"),
    ("joback_tm", "x"),
    ("joback_tc", "x"),
    ("joback_pc", "x"),
    ("joback_vc", "x"),
    ("joback_hf", "x"),
    ("joback_gf", "x"),
    ("joback_hvap", "x"),
    ("joback_hfus", "x"),
    ("joback_cp", "sums:4 t"),
    ("joback_viscosity", "mw sums:2 t"),
    ("lydersen_tc", "x"),
    ("lydersen_pc", "x"),
    ("lydersen_vc", "x"),
    ("nasa7_cp_r", "a:7 t"),
    ("nasa7_h_rt", "a:7 t"),
    ("nasa7_s_r", "a:7 t"),
    ("nasa9_cp_r", "a:9 t"),
    ("nasa9_h_rt", "a:9 t"),
    ("nasa9_s_r", "a:9 t"),
    ("shomate_cp", "c:8 t"),
    ("shomate_enthalpy", "c:8 t"),
    ("shomate_entropy", "c:8 t"),
    ("letsou_stiel_viscosity", "tc pc omega mw t"),
    ("chapman_enskog_viscosity", "mw sigma eps_k t"),
    ("sato_riedel_conductivity", "tc tb mw t"),
    ("eucken_conductivity", "mw x"),
    ("eucken_modified_conductivity", "mw x"),
    ("antoine_pressure", "a b c t"),
    ("antoine_temperature", "a b c x"),
    ("wagner_pressure", "coef:4 tc pc t"),
    ("wagner36_pressure", "coef:4 tc pc t"),
    ("lee_kesler_pressure", "tc pc omega t"),
    ("ambrose_walton_pressure", "tc pc omega t"),
    ("acentric_factor", "pc x"),
    ("lee_kesler_acentric", "tc pc x"),
    ("watson_enthalpy", "tc t_ref h_ref n t"),
    ("pitzer_enthalpy", "tc omega t"),
    ("riedel_enthalpy", "tc pc x"),
    ("chen_enthalpy", "tc pc x"),
];

type Fields = HashMap<String, Vec<f64>>;

fn number(text: &str) -> Result<f64, String> {
    text.parse().map_err(|_| format!("bad number {text:?}"))
}

fn list(text: &str) -> Result<Vec<f64>, String> {
    if text == "-" {
        Ok(Vec::new())
    } else {
        text.split(',').map(number).collect()
    }
}

fn data_lines(text: &str, columns: &str) -> Result<Vec<String>, String> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    if lines.next() != Some(columns) {
        return Err(format!("column line is not {columns:?}"));
    }
    Ok(lines.map(String::from).collect())
}

fn read_cases() -> Result<HashMap<usize, Fields>, String> {
    let mut cases: HashMap<usize, Fields> = HashMap::new();
    for line in data_lines(CASES, "case\tfield\tvalues")? {
        let parts: Vec<&str> = line.split('\t').collect();
        let [id, name, values] = parts.as_slice() else {
            return Err(format!("bad case row {line:?}"));
        };
        let id = id.parse().map_err(|_| format!("bad case {id:?}"))?;
        cases
            .entry(id)
            .or_default()
            .insert(name.to_string(), list(values)?);
    }
    Ok(cases)
}

fn read_records() -> Result<HashMap<usize, String>, String> {
    let mut records = HashMap::new();
    for line in data_lines(RECORDS, "record\tline")? {
        let (id, text) = line
            .split_once('\t')
            .ok_or_else(|| format!("bad record row {line:?}"))?;
        let id = id.parse().map_err(|_| format!("bad record {id:?}"))?;
        records.insert(id, text.to_string());
    }
    Ok(records)
}

fn invoke(is_f32: bool, function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if is_f32 {
        call::<f32>(function, args, out)
    } else {
        call::<f64>(function, args, out)
    }
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return String::from("-");
    }
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    parts.join(",")
}

struct Context<'a> {
    cases: &'a HashMap<usize, Fields>,
    records: &'a HashMap<usize, String>,
    is_f32: bool,
}

/// The line bytes of the record of the case, and the arguments of its call.
fn record_line(ctx: &Context<'_>, fields: &Fields) -> Result<Vec<f64>, String> {
    let id = fields
        .get("record")
        .and_then(|v| v.first())
        .ok_or("case has no record")?;
    let id = (0_u16..=u16::MAX).find(|&n| f64::from(n).to_bits() == id.to_bits());
    let id = id.map(usize::from);
    let line = id
        .and_then(|id| ctx.records.get(&id))
        .ok_or("no such record")?;
    Ok(line.bytes().map(f64::from).collect())
}

fn field_values(fields: &Fields, token: &str) -> Result<Vec<f64>, String> {
    let (name, count) = token.split_once(':').unzip();
    let name = name.unwrap_or(token);
    let all = fields
        .get(name)
        .ok_or_else(|| format!("case has no field {name}"))?;
    match count {
        None => Ok(all.clone()),
        Some(n) => {
            let n: usize = n.parse().map_err(|_| format!("bad count in {token}"))?;
            all.get(..n)
                .map(<[f64]>::to_vec)
                .ok_or_else(|| format!("field {name} has fewer than {n} values"))
        }
    }
}

/// The function number and the flat arguments of a row.
fn arguments(
    ctx: &Context<'_>,
    name: &str,
    fields: &Fields,
    t: f64,
    x: &[f64],
) -> Result<(u32, Vec<f64>), String> {
    let number = FUNCTION_NAMES
        .iter()
        .zip(0_u32..)
        .find(|(n, _)| n.to_bytes() == name.as_bytes())
        .map(|(_, n)| n)
        .ok_or_else(|| format!("unknown function {name}"))?;
    let args = match name {
        "group_sum" => {
            let counts = field_values(fields, "counts")?;
            let mut args = vec![f64::from(
                u32::try_from(counts.len()).map_err(|e| e.to_string())?,
            )];
            args.extend(counts);
            args.extend(field_values(fields, "values")?);
            args
        }
        "parse_record" => record_line(ctx, fields)?,
        "record_eval" => {
            let mut record = Vec::new();
            invoke(ctx.is_f32, 58, &record_line(ctx, fields)?, &mut record)
                .map_err(|e| format!("record does not parse: {e:?}"))?;
            record.push(t);
            record
        }
        _ => {
            let spec = SPEC
                .iter()
                .find(|(n, _)| *n == name)
                .ok_or_else(|| format!("no argument rule for {name}"))?;
            let mut args = Vec::new();
            for token in spec.1.split(' ') {
                match token {
                    "t" => args.push(t),
                    "x" => args.extend_from_slice(x),
                    _ => args.extend(field_values(fields, token)?),
                }
            }
            args
        }
    };
    Ok((number, args))
}

fn detail_text(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn row(ctx: &Context<'_>, line: &str) -> Result<String, String> {
    let fields: Vec<&str> = line.split('\t').collect();
    let [name, case, t, x, _i, error, ..] = *fields.as_slice() else {
        return Err(format!("bad row {line:?}"));
    };
    let case_id: usize = case.parse().map_err(|_| format!("bad case {case:?}"))?;
    let t = if t == "-" { f64::NAN } else { number(t)? };
    let case_fields = ctx
        .cases
        .get(&case_id)
        .ok_or_else(|| format!("no case {case_id}"))?;
    let (function, args) = arguments(ctx, name, case_fields, t, &list(x)?)?;
    let at = format!(
        "{} {name} case {case_id}",
        if ctx.is_f32 { "f32" } else { "f64" }
    );
    let mut out = Vec::new();
    let result = invoke(ctx.is_f32, function, &args, &mut out);
    let (status, detail, kind) = match &result {
        Ok(()) => (0, String::from("-"), 0),
        Err(Fault::BadCall(why)) => return Err(format!("{at}: bad call: {why}")),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            (d.code, detail_text(&d.field), d.code & 255)
        }
    };
    let expected_ok = match error {
        "-" => result.is_ok(),
        "NoValue" => kind == 2,
        _ => error
            .strip_prefix("InvalidInput:")
            .is_some_and(|field| kind == 1 && detail == field),
    };
    if !expected_ok {
        return Err(format!(
            "{at}: expected {error:?}, got status {status} field {detail:?}"
        ));
    }
    let detail = if detail.is_empty() { "-" } else { &detail };
    let kind = if ctx.is_f32 { "f32" } else { "f64" };
    Ok(format!(
        "R\t{kind}\t{function}\t{case_id}\t{}\t{}\t{status}\t{detail}\n",
        hex(&args),
        hex(&out)
    ))
}

fn run() -> Result<String, String> {
    let cases = read_cases()?;
    let records = read_records()?;
    let columns = "function\tcase\tt\tx\ti\terror\to\tscale\tk";
    let mut text = String::new();
    let mut count = 0_usize;
    for (is_f32, file) in [(false, VALUES), (true, VALUES_F32)] {
        let ctx = Context {
            cases: &cases,
            records: &records,
            is_f32,
        };
        for line in data_lines(file, columns)? {
            text.push_str(&row(&ctx, &line)?);
            count += 1;
        }
    }
    writeln!(text, "END {count}").map_err(|e| e.to_string())?;
    Ok(text)
}

fn main() -> ExitCode {
    match run() {
        Ok(text) => match std::io::stdout().write_all(text.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Err(message) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {message}");
            ExitCode::FAILURE
        }
    }
}
