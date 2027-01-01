//! Fresh oracle replay and focused checks of the release contract.
mod common;
use common::{Case, conv};
use ricemath_chem_props::{
    Error, Float, acentric_factor, ambrose_walton_pressure, antoine_pressure, antoine_temperature,
    cg_omega, cg_pc, cg_tb, cg_tc, cg_tm, cg_vc, chapman_enskog_viscosity, chen_enthalpy,
    costald_volume, dippr_100, dippr_101, dippr_102, dippr_104, dippr_105, dippr_106, dippr_107,
    eucken_conductivity, eucken_modified_conductivity, group_sum, joback_cp, joback_gf, joback_hf,
    joback_hfus, joback_hvap, joback_pc, joback_tb, joback_tc, joback_tm, joback_vc,
    joback_viscosity, lee_kesler_acentric, lee_kesler_pressure, letsou_stiel_viscosity,
    lydersen_pc, lydersen_tc, lydersen_vc, nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r,
    nasa9_h_rt, nasa9_s_r, pitzer_enthalpy, rackett_volume, rackett_volume_ref, riedel_enthalpy,
    sato_riedel_conductivity, shomate_cp, shomate_enthalpy, shomate_entropy, wagner_pressure,
    wagner36_pressure, watson_enthalpy,
};
fn field<T: Float, const N: usize>(c: &Case, name: &str) -> [T; N] {
    let v = c.get::<f64>(name);
    core::array::from_fn(|i| T::from_f64(v.get(i).copied().unwrap_or(f64::NAN)))
}
fn one<T: Float>(c: &Case, name: &str) -> T {
    let [value] = field(c, name);
    value
}
macro_rules! dispatch {
    ($name:expr, $case:expr, $temp:expr, $extra:expr; $( $key:ident, $c:ident, $t:ident, $x:ident; $value:expr; )*) => {
        match $name {
            $(stringify!($key) => { let ($c, $t, $x) = ($case, $temp, $extra); Ok(vec![$value?]) },)*
            _ => Err(Error::InvalidInput { name: "function", reason: "unknown verification key" }),
        }
    };
}
fn evaluate<T: Float>(name: &str, case: &Case, temp: T, extra: &[T]) -> Result<Vec<T>, Error> {
    if name == "group_sum" {
        return Ok(vec![group_sum(&conv(&case.get("counts")), extra)?]);
    }
    if name == "record_eval" {
        let id = case.get::<usize>("record")[0].to_string();
        let line = include_str!("fixtures/records.tsv")
            .lines()
            .find_map(|l| l.split_once('\t').filter(|(n, _)| *n == id).map(|(_, v)| v))
            .unwrap();
        return Ok(vec![ricemath_chem_props::record_eval(
            &ricemath_chem_props::parse_record(line)?.unwrap(),
            temp,
        )?]);
    }
    dispatch! {name, case, temp, extra;
        cg_tc, _c, _t, x; cg_tc(x[0]);
        cg_pc, _c, _t, x; cg_pc(x[0]);
        cg_vc, _c, _t, x; cg_vc(x[0]);
        cg_tb, _c, _t, x; cg_tb(x[0]);
        cg_tm, _c, _t, x; cg_tm(x[0]);
        cg_omega, _c, _t, x; cg_omega(x[0]);
        rackett_volume, c, t, _x; rackett_volume(one(c, "tc"), one(c, "pc"), one(c, "zra"), t);
        rackett_volume_ref, c, t, _x; rackett_volume_ref(one(c, "tc"), one(c, "zra"), one(c, "t_ref"), one(c, "v_ref"), t);
        costald_volume, c, t, _x; costald_volume(one(c, "tc"), one(c, "v_star"), one(c, "omega"), t);
        dippr_100, c, t, _x; dippr_100(&field(c, "c"), t);
        dippr_101, c, t, _x; dippr_101(&field(c, "c"), t);
        dippr_102, c, t, _x; dippr_102(&field(c, "c"), t);
        dippr_104, c, t, _x; dippr_104(&field(c, "c"), t);
        dippr_105, c, t, _x; dippr_105(&field(c, "c"), t);
        dippr_106, c, t, _x; dippr_106(&field(c, "c"), one(c, "tc"), t);
        dippr_107, c, t, _x; dippr_107(&field(c, "c"), t);
        joback_tb, _c, _t, x; joback_tb(x[0]);
        joback_tm, _c, _t, x; joback_tm(x[0]);
        joback_tc, _c, _t, x; joback_tc( x[0], x[1]);
        joback_pc, _c, _t, x; joback_pc( x[0], x[1]);
        joback_vc, _c, _t, x; joback_vc(x[0]);
        joback_hf, _c, _t, x; joback_hf(x[0]);
        joback_gf, _c, _t, x; joback_gf(x[0]);
        joback_hvap, _c, _t, x; joback_hvap(x[0]);
        joback_hfus, _c, _t, x; joback_hfus(x[0]);
        joback_cp, c, t, _x; joback_cp(&field(c, "sums"), t);
        joback_viscosity, c, t, _x; joback_viscosity(one(c, "mw"), &field(c, "sums"), t);
        lydersen_tc, _c, _t, x; lydersen_tc( x[0], x[1]);
        lydersen_pc, _c, _t, x; lydersen_pc( x[0], x[1]);
        lydersen_vc, _c, _t, x; lydersen_vc(x[0]);
        nasa7_cp_r, c, t, _x; nasa7_cp_r(&field(c, "a"), t);
        nasa7_h_rt, c, t, _x; nasa7_h_rt(&field(c, "a"), t);
        nasa7_s_r, c, t, _x; nasa7_s_r(&field(c, "a"), t);
        nasa9_cp_r, c, t, _x; nasa9_cp_r(&field(c, "a"), t);
        nasa9_h_rt, c, t, _x; nasa9_h_rt(&field(c, "a"), t);
        nasa9_s_r, c, t, _x; nasa9_s_r(&field(c, "a"), t);
        shomate_cp, c, t, _x; shomate_cp(&field(c, "c"), t);
        shomate_enthalpy, c, t, _x; shomate_enthalpy(&field(c, "c"), t);
        shomate_entropy, c, t, _x; shomate_entropy(&field(c, "c"), t);
        letsou_stiel_viscosity, c, t, _x; letsou_stiel_viscosity(one(c, "tc"), one(c, "pc"), one(c, "omega"), one(c, "mw"), t);
        chapman_enskog_viscosity, c, t, _x; chapman_enskog_viscosity(one(c, "mw"), one(c, "sigma"), one(c, "eps_k"), t);
        sato_riedel_conductivity, c, t, _x; sato_riedel_conductivity(one(c, "tc"), one(c, "tb"), one(c, "mw"), t);
        eucken_conductivity, c, _t, x; eucken_conductivity(one(c, "mw"), x[0], x[1]);
        eucken_modified_conductivity, c, _t, x; eucken_modified_conductivity(one(c, "mw"), x[0], x[1]);
        antoine_pressure, c, t, _x; antoine_pressure(one(c, "a"), one(c, "b"), one(c, "c"), t);
        antoine_temperature, c, _t, x; antoine_temperature(one(c, "a"), one(c, "b"), one(c, "c"), x[0]);
        wagner_pressure, c, t, _x; wagner_pressure(&field(c, "coef"), one(c, "tc"), one(c, "pc"), t);
        wagner36_pressure, c, t, _x; wagner36_pressure(&field(c, "coef"), one(c, "tc"), one(c, "pc"), t);
        lee_kesler_pressure, c, t, _x; lee_kesler_pressure(one(c, "tc"), one(c, "pc"), one(c, "omega"), t);
        ambrose_walton_pressure, c, t, _x; ambrose_walton_pressure(one(c, "tc"), one(c, "pc"), one(c, "omega"), t);
        acentric_factor, c, _t, x; acentric_factor(one(c, "pc"), x[0]);
        lee_kesler_acentric, c, _t, x; lee_kesler_acentric(one(c, "tc"), one(c, "pc"), x[0]);
        watson_enthalpy, c, t, _x; watson_enthalpy(one(c, "tc"), one(c, "t_ref"), one(c, "h_ref"), one(c, "n"), t);
        pitzer_enthalpy, c, t, _x; pitzer_enthalpy(one(c, "tc"), one(c, "omega"), t);
        riedel_enthalpy, c, _t, x; riedel_enthalpy(one(c, "tc"), one(c, "pc"), x[0]);
        chen_enthalpy, c, _t, x; chen_enthalpy(one(c, "tc"), one(c, "pc"), x[0]);
    }
}
fn scale_of(key: &str, reference: f64) -> f64 {
    let mixed = key.starts_with("nasa")
        || key.starts_with("shomate")
        || matches!(
            key,
            "dippr_100"
                | "dippr_104"
                | "dippr_107"
                | "group_sum"
                | "acentric_factor"
                | "lee_kesler_acentric"
                | "joback_hf"
                | "joback_gf"
                | "joback_hfus"
                | "joback_cp"
        );
    if mixed {
        reference.abs().max(1.0)
    } else {
        reference.abs()
    }
}
fn fresh_lines(text: &str) -> Vec<&str> {
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(text.lines().next().unwrap().contains(" mpmath "));
    assert!(
        !text.contains("mpmath unavailable"),
        "fresh oracle is required"
    );
    assert!(
        !text.contains("# SKIPPED"),
        "fresh points cannot be skipped"
    );
    let lines: Vec<_> = text.lines().skip(2).collect();
    assert!(!lines.is_empty(), "available oracle must generate points");
    let mut points = std::collections::HashMap::<_, std::collections::HashSet<_>>::new();
    for line in &lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 8);
        points
            .entry(f[0])
            .or_default()
            .insert((f[1], f[2], f[3], f[7]));
    }
    let keys: std::collections::HashSet<_> =
        common::rows::<f64>().into_iter().map(|r| r.key).collect();
    assert_eq!(
        points.len(),
        keys.len(),
        "fresh keys must match fixture keys"
    );
    for key in keys {
        assert!((3..=6).contains(&points[key.as_str()].len()), "{key}");
    }
    lines
}
#[test]
fn fresh_table_requires_complete_distinct_points() {
    // Given incomplete or repeated points, when coverage is checked, then replay rejects the table.
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let first = text.lines().nth(2).unwrap();
    let key = first.split('\t').next().unwrap();
    let incomplete = text
        .lines()
        .filter(|line| *line != first)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(std::panic::catch_unwind(|| fresh_lines(&incomplete)).is_err());
    let repeated = text
        .lines()
        .map(|line| {
            if line.starts_with(&format!("{key}\t")) {
                first
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(std::panic::catch_unwind(|| fresh_lines(&repeated)).is_err());
    let empty = text.lines().take(2).collect::<Vec<_>>().join("\n");
    assert!(std::panic::catch_unwind(|| fresh_lines(&empty)).is_err());
}
#[test]
fn generated_status_and_fresh_replay() -> Result<(), Box<dyn core::error::Error>> {
    // Given generated points, when replayed in both types, then fixture bounds apply.
    let lines = fresh_lines(include_str!("sverif/generated/fresh_points.tsv"));
    let all = common::cases();
    let rows64 = common::rows::<f64>();
    let rows32 = common::rows::<f32>();
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        let case = &all[&f[1].parse::<usize>()?];
        let t = f[2].parse::<f64>().unwrap_or(f64::NAN);
        let x: Vec<f64> = if f[3] == "-" {
            Vec::new()
        } else {
            f[3].split(',').map(str::parse).collect::<Result<_, _>>()?
        };
        let reference: f64 = f[5].parse()?;
        assert!(t.is_nan() || <f32 as Float>::from_f64(t).to_f64().to_bits() == t.to_bits());
        assert!(
            x.iter()
                .all(|v| <f32 as Float>::from_f64(*v).to_f64().to_bits() == v.to_bits())
        );
        if f[0] == "parse_record" {
            assert!(
                !include_str!("fixtures/records.tsv")
                    .lines()
                    .any(|l| l.split_once('\t').is_some_and(|(_, r)| r == f[7]))
            );
            let r = ricemath_chem_props::parse_record(f[7])?.unwrap();
            let mut outputs = vec![r.tmin, r.tmax];
            outputs.extend(r.coefficients.iter().take(r.count));
            assert_eq!(
                outputs[f[4].parse::<usize>()?].to_bits(),
                reference.to_bits()
            );
            continue;
        }
        for (y, eps, rows) in [
            (
                evaluate(f[0], case, t, &x)?[f[4].parse::<usize>()?],
                f64::EPSILON,
                &rows64,
            ),
            (
                evaluate::<f32>(f[0], case, Float::from_f64(t), &conv(&x))?
                    [f[4].parse::<usize>()?]
                .to_f64(),
                f64::from(f32::EPSILON),
                &rows32,
            ),
        ] {
            let bound = rows
                .iter()
                .find(|r| r.key == f[0] && r.case == case.id() && r.error.is_none())
                .unwrap();
            let scale = scale_of(f[0], reference);
            assert!(
                (y - reference).abs() <= bound.k * eps * scale,
                "{line}: {y}"
            );
            assert!(!rows.iter().any(|r| r.key == f[0]
                && r.case == case.id()
                && (r.t.to_bits() == t.to_bits() || (r.t.is_nan() && t.is_nan()))
                && r.x == x));
        }
    }
    assert!(
        common::replay::<f64, _>("antoine_pressure", |c, t, x| evaluate(
            "antoine_pressure",
            c,
            t,
            x
        ))
        .counts()
        .0 > 0
    );
    Ok(())
}
#[test]
fn special_values_and_error_details() {
    // Given special inputs, when evaluated, then errors retain their argument and reason.
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for i in 0..5 {
            let mut c = [1.0; 5];
            c[i] = bad;
            assert!(
                matches!(dippr_100(&c, 300.0), Err(Error::InvalidInput { name: "c", reason }) if !reason.is_empty())
            );
        }
    }
    assert!(
        matches!(antoine_pressure(400.0_f32, 1.0, 0.0, 300.0), Err(Error::NoValue { reason }) if !reason.is_empty())
    );
    assert_eq!(antoine_pressure(-400.0_f64, 1.0, 0.0, 300.0), Ok(0.0));
    assert!(matches!(
        dippr_100(&[f64::from_bits(1), 0.0, 0.0, 0.0, 0.0], 1.0),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn costald_adjacent_boundaries() {
    // Given range endpoints, when moved one representable value outside, then temperature is rejected.
    for t in [160.0_f64, 608.0] {
        assert!(costald_volume(640.0, 0.00021, 0.18, t).is_ok());
        let outside = f64::from_bits(if t < 200.0 {
            t.to_bits() - 1
        } else {
            t.to_bits() + 1
        });
        assert!(matches!(
            costald_volume(640.0, 0.00021, 0.18, outside),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
}

#[test]
fn group_sum_uses_caller_arithmetic() {
    // Given f32 cancellation, when summed in index order, then each step uses caller precision.
    let values = [16_777_216.0_f32, 1.0, -16_777_216.0];
    let expected = values.into_iter().fold(0.0_f32, |sum, value| sum + value);
    assert_eq!(
        group_sum(&[1.0_f32; 3], &values).unwrap().to_bits(),
        expected.to_bits()
    );
}

#[test]
fn report_covers_release_statements() {
    // Given release criteria, when the report is parsed, then each ID has one evidenced result.
    let report = include_str!("../docs/sverif/report.md");
    let mut results = std::collections::BTreeMap::new();
    for line in report.lines().filter(|l| l.starts_with("| D")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        assert!(matches!(cells[2], "yes" | "no" | "SKIPPED"));
        assert_ne!(cells[3], "");
        for id in cells[1].split(", ") {
            assert!(results.insert(id, cells[2]).is_none(), "duplicate {id}");
        }
    }
    let dod = include_str!("../docs/sverif/dod.md");
    let ids: Vec<_> = dod
        .lines()
        .filter(|l| l.starts_with("| D"))
        .map(|l| l.split('|').nth(1).unwrap().trim())
        .collect();
    assert_eq!(results.len(), ids.len());
    assert!(ids.iter().all(|id| results.contains_key(id)));
    let footer: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(footer.len(), 4);
    assert_eq!(footer[0], "SVERIF:");
    assert!(matches!(footer[1], "A" | "B" | "C" | "D" | "F"));
    assert_eq!(footer[3].len(), 40);
}
fn zero_and_extreme_edges() {
    // dippr_100 is a plain polynomial: c0 + c1 t + c2 t^2 + c3 t^3 + c4 t^4.
    for z in [0.0_f64, -0.0] {
        assert_eq!(dippr_100(&[1.0, z, z, z, z], 2.0), Ok(1.0));
        for t in [0.0_f64, -0.0] {
            assert!(matches!(
                dippr_100(&[1.0, z, z, z, z], t),
                Err(Error::InvalidInput { name: "t", .. })
            ));
        }
    }
    assert_eq!(dippr_100(&[0.0; 5], 300.0), Ok(0.0));
    // Largest finite and subnormal coefficients with t = 1 give the coefficient itself.
    assert_eq!(
        dippr_100(&[f64::MAX, 0.0, 0.0, 0.0, 0.0], 1.0),
        Ok(f64::MAX)
    );
    assert!(matches!(
        dippr_100(&[f64::MIN_POSITIVE / 2.0, 0.0, 0.0, 0.0, 0.0], 1.0),
        Err(Error::NoValue { .. })
    ));
}
fn nonfinite_edges() {
    for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for i in 0..5 {
            let mut c = [0.0_f64; 5];
            c[i] = bad;
            assert!(matches!(
                dippr_100(&c, 1.0),
                Err(Error::InvalidInput { name: "c", .. })
            ));
        }
        assert!(dippr_100(&[1.0; 5], bad).is_err());
    }
    // Same edges in single precision.
    assert_eq!(dippr_100(&[1.0_f32, -0.0, 0.0, 0.0, 0.0], 2.0), Ok(1.0));
    assert!(dippr_100(&[1.0_f32, 0.0, 0.0, 0.0, 0.0], -0.0).is_err());
    assert!(dippr_100(&[f32::INFINITY, 0.0, 0.0, 0.0, 0.0], 1.0).is_err());
}
fn antoine_edges() {
    // Antoine pressure: zero inputs and infinite temperature are rejected, never silently returned.
    for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert!(antoine_pressure(bad, 1.0, 0.0, 300.0).is_err());
        assert!(antoine_pressure(1.0, bad, 0.0, 300.0).is_err());
        assert!(antoine_pressure(1.0, 1.0, 0.0, bad).is_err());
    }
}
#[test]
fn argument_edges() {
    // Given float arguments at edges, when evaluated, then results equal independent values or are named errors.
    zero_and_extreme_edges();
    nonfinite_edges();
    antoine_edges();
}
#[test]
fn report_grade_matches_open_findings() {
    // Given finding dispositions, when the final grade is read, then it is the lowest open grade.
    let report = include_str!("../docs/sverif/report.md");
    let grades = ["A", "B", "C", "D", "F"];
    let mut worst = 0;
    let mut findings = 0;
    for line in report.lines().filter(|line| line.starts_with('F')) {
        let Some((_, disposition)) = line.split_once(", ") else {
            continue;
        };
        let Some((_, grade)) = line.split_once(" (") else {
            continue;
        };
        let grade = grade.split_once(')').unwrap().0;
        let rank = grades.iter().position(|value| *value == grade).unwrap();
        findings += 1;
        if disposition.starts_with("OPEN:") || disposition.starts_with("LIMIT:") {
            worst = worst.max(rank);
        } else {
            assert!(disposition.starts_with("CLOSED:"), "{line}");
        }
    }
    assert_eq!(findings, 3);
    let footer: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(footer[1], grades[worst]);
}

#[test]
fn source_audit_status() {
    // Given the report, when checked, then each recalled constant has a read locator or an unresolved record.
    let report = include_str!("../docs/sverif/report.md");
    assert!(report.contains("Route X: unsupported"));
    assert!(report.contains("ctypes exception-construction"));
    let d213 = report.lines().find(|l| l.starts_with("| D2.13")).unwrap();
    assert!(d213.contains("read:none") && d213.contains("locator:missing"));
    assert!(d213.contains("SKIPPED"));
}

/// Flat call of one function: the arguments in call order, arrays flattened.
fn flat_call<T: Float>(key: &str, a: &[T]) -> Result<T, Error> {
    let n = a.len();
    macro_rules! head {
        () => {
            core::array::from_fn(|i| a[i])
        };
    }
    macro_rules! mid {
        ($o:expr) => {
            core::array::from_fn(|i| a[$o + i])
        };
    }
    match key {
        "cg_tc" => cg_tc(a[0]),
        "cg_pc" => cg_pc(a[0]),
        "cg_vc" => cg_vc(a[0]),
        "cg_tb" => cg_tb(a[0]),
        "cg_tm" => cg_tm(a[0]),
        "cg_omega" => cg_omega(a[0]),
        "rackett_volume" => rackett_volume(a[0], a[1], a[2], a[3]),
        "rackett_volume_ref" => rackett_volume_ref(a[0], a[1], a[2], a[3], a[4]),
        "costald_volume" => costald_volume(a[0], a[1], a[2], a[3]),
        "dippr_100" => dippr_100(&head!(), a[n - 1]),
        "dippr_101" => dippr_101(&head!(), a[n - 1]),
        "dippr_102" => dippr_102(&head!(), a[n - 1]),
        "dippr_104" => dippr_104(&head!(), a[n - 1]),
        "dippr_105" => dippr_105(&head!(), a[n - 1]),
        "dippr_106" => dippr_106(&head!(), a[n - 2], a[n - 1]),
        "dippr_107" => dippr_107(&head!(), a[n - 1]),
        "joback_tb" => joback_tb(a[0]),
        "joback_tm" => joback_tm(a[0]),
        "joback_tc" => joback_tc(a[0], a[1]),
        "joback_pc" => joback_pc(a[0], a[1]),
        "joback_vc" => joback_vc(a[0]),
        "joback_hf" => joback_hf(a[0]),
        "joback_gf" => joback_gf(a[0]),
        "joback_hvap" => joback_hvap(a[0]),
        "joback_hfus" => joback_hfus(a[0]),
        "joback_cp" => joback_cp(&head!(), a[n - 1]),
        "joback_viscosity" => joback_viscosity(a[0], &mid!(1), a[n - 1]),
        "lydersen_tc" => lydersen_tc(a[0], a[1]),
        "lydersen_pc" => lydersen_pc(a[0], a[1]),
        "lydersen_vc" => lydersen_vc(a[0]),
        "nasa7_cp_r" => nasa7_cp_r(&head!(), a[n - 1]),
        "nasa7_h_rt" => nasa7_h_rt(&head!(), a[n - 1]),
        "nasa7_s_r" => nasa7_s_r(&head!(), a[n - 1]),
        "nasa9_cp_r" => nasa9_cp_r(&head!(), a[n - 1]),
        "nasa9_h_rt" => nasa9_h_rt(&head!(), a[n - 1]),
        "nasa9_s_r" => nasa9_s_r(&head!(), a[n - 1]),
        "shomate_cp" => shomate_cp(&head!(), a[n - 1]),
        "shomate_enthalpy" => shomate_enthalpy(&head!(), a[n - 1]),
        "shomate_entropy" => shomate_entropy(&head!(), a[n - 1]),
        "letsou_stiel_viscosity" => letsou_stiel_viscosity(a[0], a[1], a[2], a[3], a[4]),
        "chapman_enskog_viscosity" => chapman_enskog_viscosity(a[0], a[1], a[2], a[3]),
        "sato_riedel_conductivity" => sato_riedel_conductivity(a[0], a[1], a[2], a[3]),
        "eucken_conductivity" => eucken_conductivity(a[0], a[1], a[2]),
        "eucken_modified_conductivity" => eucken_modified_conductivity(a[0], a[1], a[2]),
        "antoine_pressure" => antoine_pressure(a[0], a[1], a[2], a[3]),
        "antoine_temperature" => antoine_temperature(a[0], a[1], a[2], a[3]),
        "wagner_pressure" => wagner_pressure(&head!(), a[n - 3], a[n - 2], a[n - 1]),
        "wagner36_pressure" => wagner36_pressure(&head!(), a[n - 3], a[n - 2], a[n - 1]),
        "lee_kesler_pressure" => lee_kesler_pressure(a[0], a[1], a[2], a[3]),
        "ambrose_walton_pressure" => ambrose_walton_pressure(a[0], a[1], a[2], a[3]),
        "acentric_factor" => acentric_factor(a[0], a[1]),
        "lee_kesler_acentric" => lee_kesler_acentric(a[0], a[1], a[2]),
        "watson_enthalpy" => watson_enthalpy(a[0], a[1], a[2], a[3], a[4]),
        "pitzer_enthalpy" => pitzer_enthalpy(a[0], a[1], a[2]),
        "riedel_enthalpy" => riedel_enthalpy(a[0], a[1], a[2]),
        "chen_enthalpy" => chen_enthalpy(a[0], a[1], a[2]),
        _ => Err(Error::InvalidInput {
            name: "function",
            reason: "unknown verification key",
        }),
    }
}
/// Case fields in call order, and whether the call ends with the temperature.
fn layout(key: &str) -> (&'static [&'static str], bool) {
    match key {
        "rackett_volume" => (&["tc", "pc", "zra"], true),
        "rackett_volume_ref" => (&["tc", "zra", "t_ref", "v_ref"], true),
        "costald_volume" => (&["tc", "v_star", "omega"], true),
        "dippr_100" | "dippr_101" | "dippr_102" | "dippr_104" | "dippr_105" | "dippr_107"
        | "shomate_cp" | "shomate_enthalpy" | "shomate_entropy" => (&["c"], true),
        "dippr_106" => (&["c", "tc"], true),
        "nasa7_cp_r" | "nasa7_h_rt" | "nasa7_s_r" | "nasa9_cp_r" | "nasa9_h_rt" | "nasa9_s_r" => {
            (&["a"], true)
        }
        "joback_cp" => (&["sums"], true),
        "joback_viscosity" => (&["mw", "sums"], true),
        "letsou_stiel_viscosity" => (&["tc", "pc", "omega", "mw"], true),
        "chapman_enskog_viscosity" => (&["mw", "sigma", "eps_k"], true),
        "sato_riedel_conductivity" => (&["tc", "tb", "mw"], true),
        "eucken_conductivity" | "eucken_modified_conductivity" => (&["mw"], false),
        "antoine_pressure" => (&["a", "b", "c"], true),
        "antoine_temperature" => (&["a", "b", "c"], false),
        "wagner_pressure" | "wagner36_pressure" => (&["coef", "tc", "pc"], true),
        "lee_kesler_pressure" | "ambrose_walton_pressure" => (&["tc", "pc", "omega"], true),
        "acentric_factor" => (&["pc"], false),
        "lee_kesler_acentric" | "riedel_enthalpy" | "chen_enthalpy" => (&["tc", "pc"], false),
        "watson_enthalpy" => (&["tc", "t_ref", "h_ref", "n"], true),
        "pitzer_enthalpy" => (&["tc", "omega"], true),
        _ => (&[], false),
    }
}
fn same_outcome<T: Float>(x: &Result<T, Error>, y: &Result<T, Error>) -> bool {
    match (x, y) {
        (Ok(p), Ok(q)) => (p.to_f64() - q.to_f64()).abs() <= 0.0,
        (Err(p), Err(q)) => p == q,
        _ => false,
    }
}
fn edge_matrix<T: Float>(smallest: f64, largest: f64) -> usize {
    let all = common::cases();
    let rows = common::rows::<f64>();
    let mut calls = 0;
    let mut keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
    keys.sort_unstable();
    keys.dedup();
    for key in keys {
        if matches!(key, "group_sum" | "record_eval" | "parse_record") {
            continue;
        }
        let row = rows
            .iter()
            .find(|r| r.key == key && r.error.is_none())
            .unwrap();
        let (names, has_t) = layout(key);
        let mut base: Vec<f64> = Vec::new();
        for name in names {
            base.extend(all[&row.case].get::<f64>(name));
        }
        if has_t {
            base.push(row.t);
        } else {
            base.extend(row.x.iter().copied());
        }
        let run = |v: &[f64]| flat_call::<T>(key, &conv::<T>(v));
        assert!(run(&base).is_ok(), "{key}: base point");
        for i in 0..base.len() {
            let with = |value: f64| {
                let mut v = base.clone();
                v[i] = value;
                run(&v)
            };
            // Given -infinity, then the documented error.
            calls += 1;
            assert!(
                matches!(with(f64::NEG_INFINITY), Err(Error::InvalidInput { .. })),
                "{key}[{i}] -inf"
            );
            // Given signed zero, then both signs give one outcome.
            let (pz, nz) = (with(0.0), with(-0.0));
            assert!(
                same_outcome(&pz, &nz),
                "{key}[{i}] signed zero {pz:?} {nz:?}"
            );
            // Given subnormal or largest finite, then a finite value or a named error.
            for v in [smallest, -smallest, largest, -largest] {
                calls += 1;
                match with(v) {
                    Ok(y) => assert!(y.to_f64().is_finite(), "{key}[{i}] {v:e}"),
                    Err(Error::InvalidInput { name, reason }) => {
                        assert!(!name.is_empty() && !reason.is_empty());
                    }
                    Err(Error::NoValue { reason }) => assert_ne!(reason, ""),
                    Err(_) => {}
                }
            }
        }
    }
    calls
}
#[test]
fn every_argument_edge_matrix() {
    // Given every argument of every function, when it is -inf, signed zero, subnormal or the
    // largest finite value, then the result is the documented error or a finite value.
    assert!(edge_matrix::<f64>(f64::from_bits(1), f64::MAX) > 300);
    assert!(edge_matrix::<f32>(f64::from(f32::from_bits(1)), f64::from(f32::MAX)) > 300);
}
fn probe<T: Float>(a: f64, b: f64, c: f64) {
    // Given inputs within 64 steps of a singular value, then an error or a finite checked value.
    let steps = |centre: f64| (0..=128u64).map(move |k| f64::from_bits(centre.to_bits() - 64 + k));
    let p_singular = libm::pow(10.0, a);
    for p in steps(p_singular) {
        match antoine_temperature(
            T::from_f64(a),
            T::from_f64(b),
            T::from_f64(c),
            T::from_f64(p),
        ) {
            Ok(t) => assert!(t.to_f64().is_finite() && t.to_f64() > -c),
            Err(Error::NoValue { reason }) => assert_ne!(reason, ""),
            Err(Error::InvalidInput { .. }) => {}
            Err(e) => panic!("{e:?}"),
        }
    }
    for t in steps(-c) {
        match antoine_pressure(
            T::from_f64(a),
            T::from_f64(b),
            T::from_f64(c),
            T::from_f64(t),
        ) {
            Ok(p) => assert!(p.to_f64().is_finite() && p.to_f64() >= 0.0),
            Err(Error::InvalidInput { name: "t", .. } | Error::NoValue { .. }) => {}
            Err(e) => panic!("{e:?}"),
        }
    }
}
#[test]
fn inverse_vapor_singular_neighbours() {
    // Given antoine inputs next to t + c = 0 and a = log10(p), then error or finite checked value.
    let rows = common::rows::<f64>();
    let all = common::cases();
    let row = rows
        .iter()
        .find(|r| r.key == "antoine_pressure" && r.error.is_none())
        .unwrap();
    let case = &all[&row.case];
    let (a, b, c) = (
        one::<f64>(case, "a"),
        one::<f64>(case, "b"),
        one::<f64>(case, "c"),
    );
    probe::<f64>(a, b, c);
    probe::<f32>(a, b, c);
}
#[test]
fn d59_wrapper_mapping_source() {
    // Given the wrapper source, when its status table is read, then kinds 3 and 4 map to the documented classes and other kinds fall back to UnknownError.
    let src = include_str!("../python/pyrmathchemprops/_errors.py");
    assert!(src.contains("3: NullPointerError,"));
    assert!(src.contains("4: PanicError,"));
    assert!(src.contains("_CLASSES.get(kind, UnknownError)"));
    // Given the report, when read, then D5.9 names the executable wrapper mapping proof.
    let report = include_str!("../docs/sverif/report.md");
    let d59 = report.lines().find(|l| l.starts_with("| D5.9")).unwrap();
    assert!(d59.contains("yes"));
    assert!(d59.contains("test_status_exception_classes"));
}

#[test]
fn source_audit_records_are_explicit() {
    // Given unavailable sources, when the report is read, then each limit has a reason and owner action.
    let report = include_str!("../docs/sverif/report.md");
    for id in ["D1.15", "D2.13", "D2.14"] {
        let row = report
            .lines()
            .find(|line| line.starts_with(&format!("| {id} |")))
            .unwrap();
        assert!(row.contains("SKIPPED"), "{id}");
        assert!(
            row.contains("spec_citations_record_read_and_locator"),
            "{id}"
        );
        assert!(row.contains("Owner decision:"), "{id}");
    }
}

#[test]
fn spec_citations_record_read_and_locator() {
    // Given every spec citation, when audited, then read status and locator are present and consistent.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let mut specs = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        specs += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        let citations = text.split_once("citations:\n").unwrap().1;
        let citations = citations.split_once("\nvalidation:").unwrap().0;
        let mut count = 0;
        for citation in citations.split("  - source:").skip(1) {
            count += 1;
            let value = |key: &str| {
                citation
                    .lines()
                    .find_map(|line| line.trim().strip_prefix(key))
                    .map_or_else(
                        || panic!("{} missing {key}", path.display()),
                        |v| v.trim().trim_matches('"'),
                    )
            };
            let read = value("read:");
            let locator = value("locator:");
            assert!(
                matches!(read, "none" | "direct" | "via"),
                "{}",
                path.display()
            );
            assert!(!locator.is_empty(), "{}", path.display());
            if read == "none" {
                assert_eq!(locator, "missing", "{}", path.display());
            } else {
                assert_ne!(locator, "missing", "{}", path.display());
            }
        }
        assert!(count > 0, "{}", path.display());
    }
    assert!(specs >= 12, "all release specs must be audited");
}
