//! Loader fixture replays (routes O and S) and direct-dispatch properties (route P).
mod common;

use common::{Case, conv};
use ricemath_chem_props::loader::{Form, Record, parse_record, record_eval};
use ricemath_chem_props::{Error, Float, dippr, nasa, vapor};
use std::collections::HashMap;

fn records() -> HashMap<usize, String> {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/records.tsv"
    ))
    .unwrap()
    .lines()
    .filter(|line| !line.starts_with('#') && *line != "record\tline")
    .map(|line| {
        let (id, text) = line.split_once('\t').unwrap();
        (id.parse().unwrap(), text.to_owned())
    })
    .collect()
}

fn parsed<T: Float>(c: &Case, lines: &HashMap<usize, String>) -> Result<Vec<T>, Error> {
    let r = parse_record(&lines[&c.get::<usize>("record")[0]])?.unwrap();
    let mut values = vec![r.tmin, r.tmax];
    values.extend(r.coefficients.iter().take(r.count));
    Ok(conv(&values))
}

#[test]
fn replay_parse_record() {
    let lines = records();
    assert_eq!(
        common::replay::<f64, _>("parse_record", |c, _, _| parsed(c, &lines)).counts(),
        (104, 16)
    );
    assert_eq!(
        common::replay::<f32, _>("parse_record", |c, _, _| parsed(c, &lines)).counts(),
        (104, 16)
    );
}

#[test]
fn replay_record_eval() {
    let lines = records();
    let eval64 = |c: &Case, t, _: &[f64]| {
        let r = parse_record(&lines[&c.get::<usize>("record")[0]])?.unwrap();
        Ok(vec![record_eval(&r, t)?])
    };
    let eval32 = |c: &Case, t, _: &[f32]| {
        let r = parse_record(&lines[&c.get::<usize>("record")[0]])?.unwrap();
        Ok(vec![record_eval(&r, t)?])
    };
    assert_eq!(
        common::replay::<f64, _>("record_eval", eval64).counts(),
        (60, 24)
    );
    assert_eq!(
        common::replay::<f32, _>("record_eval", eval32).counts(),
        (60, 24)
    );
}

fn direct(r: &Record<'_>, t: f64) -> Result<f64, Error> {
    let [a, b, c, d, e, f, g, h] = r.coefficients;
    match r.form {
        Form::Antoine => vapor::antoine_pressure(a, b, c, t),
        Form::Wagner25 => vapor::wagner_pressure(&[a, b, c, d], e, f, t),
        Form::Wagner36 => vapor::wagner36_pressure(&[a, b, c, d], e, f, t),
        Form::Dippr100 => dippr::dippr_100(&[a, b, c, d, e], t),
        Form::Dippr101 => dippr::dippr_101(&[a, b, c, d, e], t),
        Form::Dippr102 => dippr::dippr_102(&[a, b, c, d], t),
        Form::Dippr104 => dippr::dippr_104(&[a, b, c, d, e], t),
        Form::Dippr105 => dippr::dippr_105(&[a, b, c, d], t),
        Form::Dippr106 => dippr::dippr_106(&[a, b, c, d, e], f, t),
        Form::Dippr107 => dippr::dippr_107(&[a, b, c, d, e], t),
        Form::Nasa7 => nasa::nasa7_cp_r(&[a, b, c, d, e, f, g], t),
        Form::Shomate => nasa::shomate_cp(&[a, b, c, d, e, f, g, h], t),
        _ => panic!("unhandled form"),
    }
}

#[test]
fn direct_dispatch_and_f32_rounding() {
    let mut forms = Vec::new();
    for line in records().values() {
        let Ok(Some(r)) = parse_record(line) else {
            continue;
        };
        forms.push(r.form);
        for t in [r.tmin, r.tmin.midpoint(r.tmax), r.tmax] {
            assert_eq!(
                record_eval(&r, t).map(f64::to_bits),
                direct(&r, t).map(f64::to_bits)
            );
            let t32 = <f32 as Float>::from_f64(t);
            let result64 = record_eval(&r, f64::from(t32)).unwrap();
            assert_eq!(
                record_eval(&r, t32).unwrap().to_bits(),
                <f32 as Float>::from_f64(result64).to_bits()
            );
        }
    }
    assert_eq!(forms.len(), 12);
}

#[test]
fn blank_comments_and_field_whitespace() {
    for line in ["", "   \t ", "# comment", " \t # comment"] {
        assert_eq!(parse_record(line), Ok(None));
    }
    for line in records().values() {
        let Ok(Some(r)) = parse_record(line) else {
            continue;
        };
        let padded = line
            .split(';')
            .map(|f| format!(" \t{f} \t"))
            .collect::<Vec<_>>()
            .join(";");
        assert_eq!(parse_record(&padded).unwrap(), Some(r));
        assert!(
            r.coefficients
                .iter()
                .skip(r.count)
                .all(|v| v.to_bits() == 0)
        );
    }
}

#[test]
fn ordered_errors_and_temperature_bounds() {
    // Invented inputs exercise multiple bad fields and the parser's first-error rule.
    for (line, want) in [
        (";bad;bad;p;bad;bad;bad;bad", "name"),
        ("x;bad;bad;p;bad;bad;bad;bad", "inchikey"),
        ("x;;18446744073709551616;p;bad;bad;bad;bad", "cid"),
        ("x;;;p;bad;bad;bad;bad", "form"),
        ("x;;;p;antoine;NaN;bad;bad", "tmin"),
        ("x;;;p;antoine;1;0;bad", "tmax"),
        ("x;;;p;antoine;1;2;1 2 inf", "coefficients"),
    ] {
        assert!(
            matches!(parse_record(line), Err(Error::InvalidInput { name, .. }) if name == want)
        );
    }
    let r = parse_record("invented;;;p;antoine;1;2;1 2 3")
        .unwrap()
        .unwrap();
    for t in [f64::NAN, f64::INFINITY, 0.0, -1.0, 0.5, 2.5] {
        assert!(matches!(
            record_eval(&r, t),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
}
