//! Replay the invented fixtures and write deterministic route O measurements as JSON.
use core::any::type_name;
use core::str::FromStr;
use ricemath_chem_props::{
    Error, Float, Record, acentric_factor, ambrose_walton_pressure, antoine_pressure,
    antoine_temperature, cg_omega, cg_pc, cg_tb, cg_tc, cg_tm, cg_vc, chapman_enskog_viscosity,
    chen_enthalpy, costald_volume, dippr_100, dippr_101, dippr_102, dippr_104, dippr_105,
    dippr_106, dippr_107, eucken_conductivity, eucken_modified_conductivity, group_sum, joback_cp,
    joback_gf, joback_hf, joback_hfus, joback_hvap, joback_pc, joback_tb, joback_tc, joback_tm,
    joback_vc, joback_viscosity, lee_kesler_acentric, lee_kesler_pressure, letsou_stiel_viscosity,
    lydersen_pc, lydersen_tc, lydersen_vc, nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r,
    nasa9_h_rt, nasa9_s_r, parse_record, pitzer_enthalpy, rackett_volume, rackett_volume_ref,
    record_eval, riedel_enthalpy, sato_riedel_conductivity, shomate_cp, shomate_enthalpy,
    shomate_entropy, wagner_pressure, wagner36_pressure, watson_enthalpy,
};
use std::collections::HashMap;
use std::io::{self, Write};
// This executable reports malformed fixtures through its normal error return.
// The shared test helper remains unchanged and continues to validate test replays.
type Failure = Box<dyn core::error::Error>;

struct Case {
    fields: HashMap<String, String>,
}

impl Case {
    fn get<V: FromStr>(&self, name: &str) -> Result<Vec<V>, Error> {
        self.fields.get(name).map_or_else(
            || Ok(Vec::new()),
            |text| {
                list(text).map_err(|_| Error::InvalidInput {
                    name: "fixture",
                    reason: "bad case field",
                })
            },
        )
    }
}

fn list<V: FromStr>(text: &str) -> Result<Vec<V>, &'static str> {
    if text == "-" {
        Ok(Vec::new())
    } else {
        text.split(',')
            .map(|field| field.parse().map_err(|_| "bad fixture value"))
            .collect()
    }
}

fn conv<T: Float>(values: &[f64]) -> Vec<T> {
    values.iter().map(|&x| T::from_f64(x)).collect()
}

fn fixture(name: &str, columns: &str) -> Result<String, Failure> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let text = std::fs::read_to_string(path)?;
    if text.lines().find(|line| !line.starts_with('#')) != Some(columns) {
        return Err(format!("{name}: bad column line").into());
    }
    Ok(text)
}

fn cases() -> Result<HashMap<usize, Case>, Failure> {
    let text = fixture("cases.tsv", "case\tfield\tvalues")?;
    let mut cases: HashMap<usize, Case> = HashMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, name, values] = fields.as_slice() else {
            return Err("cases.tsv: bad row".into());
        };
        cases
            .entry(id.parse()?)
            .or_insert_with(|| Case {
                fields: HashMap::new(),
            })
            .fields
            .insert((*name).to_owned(), (*values).to_owned());
    }
    Ok(cases)
}

struct Row {
    key: String,
    case: usize,
    t: f64,
    x: Vec<f64>,
    i: Option<usize>,
    error: Option<String>,
    o: f64,
    scale: f64,
    k: f64,
}

fn row(line: &str) -> Result<Row, Failure> {
    let fields: Vec<_> = line.split('\t').collect();
    let [key, case, t, x, i, error, o, scale, k] = fields.as_slice() else {
        return Err("values fixture: bad row".into());
    };
    let value = *error == "-";
    let number = |text: &str| -> Result<f64, Failure> {
        if value {
            Ok(text.parse()?)
        } else {
            Ok(f64::NAN)
        }
    };
    Ok(Row {
        key: (*key).to_owned(),
        case: case.parse()?,
        t: if *t == "-" { f64::NAN } else { t.parse()? },
        x: list(x)?,
        i: if *i == "-" { None } else { Some(i.parse()?) },
        error: (!value).then(|| (*error).to_owned()),
        o: number(o)?,
        scale: number(scale)?,
        k: number(k)?,
    })
}

fn rows<T: Float>() -> Result<Vec<Row>, Failure> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    };
    let text = fixture(name, "function\tcase\tt\tx\ti\terror\to\tscale\tk")?;
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(row)
        .collect()
}

fn replay<T: Float>(
    cases: &HashMap<usize, Case>,
    rows: &[Row],
    name: &str,
    f: &impl Fn(&Case, T, &[T]) -> Result<Vec<T>, Error>,
) -> Result<(usize, usize), Failure> {
    let mut count = 0;
    let mut error_rows = 0;
    for row in rows.iter().filter(|row| row.key == name) {
        count += 1;
        let case = cases.get(&row.case).ok_or("missing fixture case")?;
        let got = f(case, T::from_f64(row.t), &conv(&row.x));
        if let Some(want) = &row.error {
            error_rows += 1;
            let matches = if let Some(name) = want.strip_prefix("InvalidInput:") {
                matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name)
            } else {
                matches!(got, Err(Error::NoValue { .. }))
            };
            if !matches {
                return Err(
                    format!("{name} case {}: expected {want}, got {got:?}", row.case).into(),
                );
            }
        } else {
            let values = got?;
            let y = row
                .i
                .and_then(|i| values.get(i))
                .map_or(f64::NAN, |y| y.to_f64());
            let bound = row.k * T::EPSILON.to_f64() * row.scale;
            let within = (y - row.o).abs() <= bound;
            if !within {
                return Err(format!("{name} case {}: failed route O", row.case).into());
            }
        }
    }
    if count == 0 {
        return Err(format!("no rows of {name}").into());
    }
    Ok((count, error_rows))
}

#[test]
fn checked_fixture_inputs_reject_malformed_values() {
    // Given malformed fixture text, when parsed, then it returns an error.
    for text in ["", "missing\tcolumns", "-\t-\t-\t-\t-\t-\t-\t-\t-"] {
        assert!(row(text).is_err());
    }
    let case = Case {
        fields: HashMap::from([("bad".to_owned(), "invalid".to_owned())]),
    };
    assert!(case.get::<f64>("bad").is_err());
    assert!(case.get::<f64>("missing").unwrap().is_empty());
    assert!(list::<f64>("-").unwrap().is_empty());
}

#[test]
fn checked_replay_rejects_bad_results() -> Result<(), Failure> {
    // Given real fixture rows, when results or case references are wrong, then replay fails.
    let cases = cases()?;
    let mut rows = rows::<f64>()?;
    let value = rows
        .iter_mut()
        .find(|row| row.error.is_none())
        .ok_or("no value row")?;
    let name = value.key.clone();
    value.i = None;
    assert!(replay::<f64>(&cases, &rows, &name, &|_, _, _| Ok(Vec::new())).is_err());
    assert!(replay::<f64>(&HashMap::new(), &rows, &name, &|_, _, _| Ok(Vec::new())).is_err());
    assert!(replay::<f64>(&cases, &rows, "missing", &|_, _, _| Ok(Vec::new())).is_err());
    let errors: Vec<_> = rows.into_iter().filter(|row| row.error.is_some()).collect();
    let name = errors.first().ok_or("no error row")?.key.clone();
    assert!(replay::<f64>(&cases, &errors, &name, &|_, _, _| Ok(Vec::new())).is_err());
    Ok(())
}

fn field<T: Float, const N: usize>(c: &Case, name: &str) -> Result<[T; N], Error> {
    let v = c.get::<f64>(name)?;
    Ok(core::array::from_fn(|i| {
        T::from_f64(v.get(i).copied().unwrap_or(f64::NAN))
    }))
}
fn one<T: Float>(c: &Case, name: &str) -> Result<T, Error> {
    let [value] = field(c, name)?;
    Ok(value)
}
fn argument<T: Float>(x: &[T], i: usize) -> T {
    x.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN))
}
fn entry<T: Float>(
    out: &mut Vec<String>,
    name: &str,
    f: impl Fn(&Case, T, &[T]) -> Result<Vec<T>, Error>,
) -> Result<(), Box<dyn core::error::Error>> {
    let cases = cases()?;
    let rows = rows::<T>()?;
    let (rows_count, error_rows) = replay(&cases, &rows, name, &f)?;
    let mut worst = 0.0_f64;
    for row in rows
        .into_iter()
        .filter(|r| r.key == name && r.error.is_none())
    {
        if let (Some(c), Some(i)) = (cases.get(&row.case), row.i) {
            if let Ok(values) = f(c, T::from_f64(row.t), &conv(&row.x)) {
                if let Some(y) = values.get(i) {
                    let error = (y.to_f64() - row.o).abs();
                    if row.scale > 0.0 {
                        worst = worst.max(error / (T::EPSILON.to_f64() * row.scale));
                    }
                }
            }
        }
    }
    let rows = rows_count;
    out.push(format!(
        "{{\"name\":\"{name}\",\"type\":\"{}\",\"rows\":{rows},\"error_rows\":{error_rows},\"worst\":{worst:.3e}}}",
        type_name::<T>()
   ));
    Ok(())
}
macro_rules! scalar {
    ($out:expr, $name:ident, $c:ident, $t:ident, $x:ident; $value:expr) => {
        entry::<f64>($out, stringify!($name), |$c, $t, $x| Ok(vec![$value?]))?;
        entry::<f32>($out, stringify!($name), |$c, $t, $x| Ok(vec![$value?]))?;
    };
}
macro_rules! polynomial {
    ($out:expr, $name:ident, $field:literal) => {
        scalar!($out, $name, c, t, _x; $name(&field(c, $field)?, t));
    };
}
fn record<'a>(c: &Case, lines: &'a HashMap<usize, String>) -> Result<Record<'a>, Error> {
    let invalid = || Error::InvalidInput {
        name: "record",
        reason: "missing fixture record",
    };
    let id = c
        .get::<usize>("record")?
        .first()
        .copied()
        .ok_or_else(invalid)?;
    let line = lines.get(&id).ok_or_else(invalid)?;
    parse_record(line)?.ok_or_else(invalid)
}
fn loader(out: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/records.tsv"
    ))?;
    let mut lines = HashMap::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && *l != "record\tline")
    {
        let (id, text) = line.split_once('\t').ok_or("missing record separator")?;
        lines.insert(id.parse::<usize>()?, text.to_owned());
    }
    macro_rules! replay_loader {
        ($ty:ty) => {
            entry::<$ty>(out, "parse_record", |c, _, _| {
                let r = record(c, &lines)?;
                let mut values = vec![r.tmin, r.tmax];
                values.extend(r.coefficients.iter().take(r.count));
                Ok(conv(&values))
            })?;
        };
    }
    replay_loader!(f64);
    replay_loader!(f32);
    scalar!(out, record_eval, c, t, _x; record_eval( &record(c, &lines)?, t));
    Ok(())
}
fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report OUTPUT")?;
    let entries = measurements()?;
    let mut out = io::BufWriter::new(std::fs::File::create(path)?);
    // The array delimiters share the first and last entry lines: exactly 118 lines.
    writeln!(out, "[{}]", entries.join(",\n"))?;
    out.flush()?;
    Ok(())
}
fn measurements() -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let mut entries = Vec::new();
    scalar!(&mut entries, cg_tc, _c, _t, x; cg_tc(argument(x, 0)));
    scalar!(&mut entries, cg_pc, _c, _t, x; cg_pc(argument(x, 0)));
    scalar!(&mut entries, cg_vc, _c, _t, x; cg_vc(argument(x, 0)));
    scalar!(&mut entries, cg_tb, _c, _t, x; cg_tb(argument(x, 0)));
    scalar!(&mut entries, cg_tm, _c, _t, x; cg_tm(argument(x, 0)));
    scalar!(&mut entries, cg_omega, _c, _t, x; cg_omega(argument(x, 0)));
    scalar!(&mut entries, rackett_volume, c, t, _x; rackett_volume(one(c, "tc")?, one(c, "pc")?, one(c, "zra")?, t));
    scalar!(&mut entries, rackett_volume_ref, c, t, _x; rackett_volume_ref(one(c, "tc")?, one(c, "zra")?, one(c, "t_ref")?, one(c, "v_ref")?, t));
    scalar!(&mut entries, costald_volume, c, t, _x; costald_volume(one(c, "tc")?, one(c, "v_star")?, one(c, "omega")?, t));
    polynomial!(&mut entries, dippr_100, "c");
    polynomial!(&mut entries, dippr_101, "c");
    polynomial!(&mut entries, dippr_102, "c");
    polynomial!(&mut entries, dippr_104, "c");
    polynomial!(&mut entries, dippr_105, "c");
    scalar!(&mut entries, dippr_106, c, t, _x; dippr_106(&field(c, "c")?, one(c, "tc")?, t));
    polynomial!(&mut entries, dippr_107, "c");
    scalar!(&mut entries, group_sum, c, _t, _x; group_sum( &conv(&c.get("counts")?), &conv(&c.get("values")?)));
    scalar!(&mut entries, joback_tb, _c, _t, x; joback_tb(argument(x, 0)));
    scalar!(&mut entries, joback_tm, _c, _t, x; joback_tm(argument(x, 0)));
    scalar!(&mut entries, joback_tc, _c, _t, x; joback_tc( argument(x, 0), argument(x, 1)));
    scalar!(&mut entries, joback_pc, _c, _t, x; joback_pc( argument(x, 0), argument(x, 1)));
    scalar!(&mut entries, joback_vc, _c, _t, x; joback_vc(argument(x, 0)));
    scalar!(&mut entries, joback_hf, _c, _t, x; joback_hf(argument(x, 0)));
    scalar!(&mut entries, joback_gf, _c, _t, x; joback_gf(argument(x, 0)));
    scalar!(&mut entries, joback_hvap, _c, _t, x; joback_hvap(argument(x, 0)));
    scalar!(&mut entries, joback_hfus, _c, _t, x; joback_hfus(argument(x, 0)));
    polynomial!(&mut entries, joback_cp, "sums");
    scalar!(&mut entries, joback_viscosity, c, t, _x; joback_viscosity(one(c, "mw")?, &field(c, "sums")?, t));
    loader(&mut entries)?;
    scalar!(&mut entries, lydersen_tc, _c, _t, x; lydersen_tc( argument(x, 0), argument(x, 1)));
    scalar!(&mut entries, lydersen_pc, _c, _t, x; lydersen_pc( argument(x, 0), argument(x, 1)));
    scalar!(&mut entries, lydersen_vc, _c, _t, x; lydersen_vc(argument(x, 0)));
    polynomial!(&mut entries, nasa7_cp_r, "a");
    polynomial!(&mut entries, nasa7_h_rt, "a");
    polynomial!(&mut entries, nasa7_s_r, "a");
    polynomial!(&mut entries, nasa9_cp_r, "a");
    polynomial!(&mut entries, nasa9_h_rt, "a");
    polynomial!(&mut entries, nasa9_s_r, "a");
    polynomial!(&mut entries, shomate_cp, "c");
    polynomial!(&mut entries, shomate_enthalpy, "c");
    polynomial!(&mut entries, shomate_entropy, "c");
    scalar!(&mut entries, letsou_stiel_viscosity, c, t, _x; letsou_stiel_viscosity(one(c, "tc")?, one(c, "pc")?, one(c, "omega")?, one(c, "mw")?, t));
    scalar!(&mut entries, chapman_enskog_viscosity, c, t, _x; chapman_enskog_viscosity(one(c, "mw")?, one(c, "sigma")?, one(c, "eps_k")?, t));
    scalar!(&mut entries, sato_riedel_conductivity, c, t, _x; sato_riedel_conductivity(one(c, "tc")?, one(c, "tb")?, one(c, "mw")?, t));
    scalar!(&mut entries, eucken_conductivity, c, _t, x; eucken_conductivity(one(c, "mw")?, argument(x, 0), argument(x, 1)));
    scalar!(&mut entries, eucken_modified_conductivity, c, _t, x; eucken_modified_conductivity(one(c, "mw")?, argument(x, 0), argument(x, 1)));
    scalar!(&mut entries, antoine_pressure, c, t, _x; antoine_pressure(one(c, "a")?, one(c, "b")?, one(c, "c")?, t));
    scalar!(&mut entries, antoine_temperature, c, _t, x; antoine_temperature(one(c, "a")?, one(c, "b")?, one(c, "c")?, argument(x, 0)));
    scalar!(&mut entries, wagner_pressure, c, t, _x; wagner_pressure(&field(c, "coef")?, one(c, "tc")?, one(c, "pc")?, t));
    scalar!(&mut entries, wagner36_pressure, c, t, _x; wagner36_pressure(&field(c, "coef")?, one(c, "tc")?, one(c, "pc")?, t));
    scalar!(&mut entries, lee_kesler_pressure, c, t, _x; lee_kesler_pressure(one(c, "tc")?, one(c, "pc")?, one(c, "omega")?, t));
    scalar!(&mut entries, ambrose_walton_pressure, c, t, _x; ambrose_walton_pressure(one(c, "tc")?, one(c, "pc")?, one(c, "omega")?, t));
    scalar!(&mut entries, acentric_factor, c, _t, x; acentric_factor(one(c, "pc")?, argument(x, 0)));
    scalar!(&mut entries, lee_kesler_acentric, c, _t, x; lee_kesler_acentric(one(c, "tc")?, one(c, "pc")?, argument(x, 0)));
    scalar!(&mut entries, watson_enthalpy, c, t, _x; watson_enthalpy(one(c, "tc")?, one(c, "t_ref")?, one(c, "h_ref")?, one(c, "n")?, t));
    scalar!(&mut entries, pitzer_enthalpy, c, t, _x; pitzer_enthalpy(one(c, "tc")?, one(c, "omega")?, t));
    scalar!(&mut entries, riedel_enthalpy, c, _t, x; riedel_enthalpy(one(c, "tc")?, one(c, "pc")?, argument(x, 0)));
    scalar!(&mut entries, chen_enthalpy, c, _t, x; chen_enthalpy(one(c, "tc")?, one(c, "pc")?, argument(x, 0)));
    assert_eq!(entries.len(), 118);
    Ok(entries)
}
#[test]
fn complete_ordered_report() -> Result<(), Box<dyn core::error::Error>> {
    // Given all fixtures, when measured twice, then all 118 entries are stable and paired.
    let entries = measurements()?;
    assert_eq!(entries, measurements()?);
    assert_eq!(
        format!("[{}]\n", entries.join(",\n")),
        include_str!("../docs/validation-report.json")
    );
    let mut names = std::collections::HashSet::new();
    for pair in entries.chunks_exact(2) {
        let [a, b] = pair else {
            return Err("missing pair".into());
        };
        let name = a.split(',').next().ok_or("missing name")?;
        assert!(names.insert(name));
        assert!(b.starts_with(name));
        assert!(a.contains("\"type\":\"f64\""));
        assert!(b.contains("\"type\":\"f32\""));
    }
    assert_eq!(names.len(), 59);
    Ok(())
}
