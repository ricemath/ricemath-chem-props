//! Replay the invented fixtures and write deterministic route O measurements as JSON.
#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    reason = "the unchanged test helper checks fixture structure and panics on failed rows"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use common::{Case, conv};
use core::any::type_name;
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

fn field<T: Float, const N: usize>(c: &Case, name: &str) -> [T; N] {
    let values = conv::<T>(&c.get(name));
    core::array::from_fn(|i| {
        values
            .get(i)
            .copied()
            .unwrap_or_else(|| T::from_f64(f64::NAN))
    })
}
fn one<T: Float>(c: &Case, name: &str) -> T {
    let [value] = field(c, name);
    value
}
fn argument<T: Float>(x: &[T], i: usize) -> T {
    x.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN))
}

fn entry<T: Float>(
    out: &mut Vec<String>,
    name: &str,
    f: impl Fn(&Case, T, &[T]) -> Result<Vec<T>, Error>,
) {
    let report = common::replay::<T, _>(name, &f);
    let cases = common::cases();
    let mut worst = 0.0_f64;
    for row in common::rows::<T>()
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
    let (rows, error_rows) = report.counts();
    out.push(format!(
        "{{\"name\":\"{name}\",\"type\":\"{}\",\"rows\":{rows},\"error_rows\":{error_rows},\"worst\":{worst:.3e}}}",
        type_name::<T>()
    ));
}

macro_rules! scalar {
    ($out:ident, $name:ident, $c:ident, $t:ident, $x:ident; $value:expr) => {
        entry::<f64>($out, stringify!($name), |$c, $t, $x| Ok(vec![$value?]));
        entry::<f32>($out, stringify!($name), |$c, $t, $x| Ok(vec![$value?]));
    };
}
macro_rules! polynomial {
    ($out:ident, $name:ident, $field:literal) => {
        scalar!($out, $name, c, t, _x; $name(&field(c, $field), t));
    };
}

fn constantinou_gani(out: &mut Vec<String>) {
    scalar!(out, cg_tc, _c, _t, x; cg_tc(argument(x, 0)));
    scalar!(out, cg_pc, _c, _t, x; cg_pc(argument(x, 0)));
    scalar!(out, cg_vc, _c, _t, x; cg_vc(argument(x, 0)));
    scalar!(out, cg_tb, _c, _t, x; cg_tb(argument(x, 0)));
    scalar!(out, cg_tm, _c, _t, x; cg_tm(argument(x, 0)));
    scalar!(out, cg_omega, _c, _t, x; cg_omega(argument(x, 0)));
}
fn density(out: &mut Vec<String>) {
    scalar!(out, rackett_volume, c, t, _x; rackett_volume( one(c, "tc"), one(c, "pc"), one(c, "zra"), t ));
    scalar!(out, rackett_volume_ref, c, t, _x; rackett_volume_ref( one(c, "tc"), one(c, "zra"), one(c, "t_ref"), one(c, "v_ref"), t ));
    scalar!(out, costald_volume, c, t, _x; costald_volume( one(c, "tc"), one(c, "v_star"), one(c, "omega"), t ));
}
fn dippr(out: &mut Vec<String>) {
    polynomial!(out, dippr_100, "c");
    polynomial!(out, dippr_101, "c");
    polynomial!(out, dippr_102, "c");
    polynomial!(out, dippr_104, "c");
    polynomial!(out, dippr_105, "c");
    scalar!(out, dippr_106, c, t, _x; dippr_106( &field(c, "c"), one(c, "tc"), t ));
    polynomial!(out, dippr_107, "c");
}
fn groups(out: &mut Vec<String>) {
    scalar!(out, group_sum, c, _t, _x; group_sum( &conv(&c.get("counts")), &conv(&c.get("values")) ));
}
fn joback(out: &mut Vec<String>) {
    scalar!(out, joback_tb, _c, _t, x; joback_tb(argument(x, 0)));
    scalar!(out, joback_tm, _c, _t, x; joback_tm(argument(x, 0)));
    scalar!(out, joback_tc, _c, _t, x; joback_tc( argument(x, 0), argument(x, 1) ));
    scalar!(out, joback_pc, _c, _t, x; joback_pc( argument(x, 0), argument(x, 1) ));
    scalar!(out, joback_vc, _c, _t, x; joback_vc(argument(x, 0)));
    scalar!(out, joback_hf, _c, _t, x; joback_hf(argument(x, 0)));
    scalar!(out, joback_gf, _c, _t, x; joback_gf(argument(x, 0)));
    scalar!(out, joback_hvap, _c, _t, x; joback_hvap(argument(x, 0)));
    scalar!(out, joback_hfus, _c, _t, x; joback_hfus(argument(x, 0)));
    polynomial!(out, joback_cp, "sums");
    scalar!(out, joback_viscosity, c, t, _x; joback_viscosity( one(c, "mw"), &field(c, "sums"), t ));
}

fn record<'a>(c: &Case, lines: &'a HashMap<usize, String>) -> Result<Record<'a>, Error> {
    let invalid = || Error::InvalidInput {
        name: "record",
        reason: "missing fixture record",
    };
    let id = c
        .get::<usize>("record")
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
            });
        };
    }
    replay_loader!(f64);
    replay_loader!(f32);
    scalar!(out, record_eval, c, t, _x; record_eval( &record(c, &lines)?, t ));
    Ok(())
}
fn lydersen(out: &mut Vec<String>) {
    scalar!(out, lydersen_tc, _c, _t, x; lydersen_tc( argument(x, 0), argument(x, 1) ));
    scalar!(out, lydersen_pc, _c, _t, x; lydersen_pc( argument(x, 0), argument(x, 1) ));
    scalar!(out, lydersen_vc, _c, _t, x; lydersen_vc(argument(x, 0)));
}
fn nasa(out: &mut Vec<String>) {
    polynomial!(out, nasa7_cp_r, "a");
    polynomial!(out, nasa7_h_rt, "a");
    polynomial!(out, nasa7_s_r, "a");
    polynomial!(out, nasa9_cp_r, "a");
    polynomial!(out, nasa9_h_rt, "a");
    polynomial!(out, nasa9_s_r, "a");
    polynomial!(out, shomate_cp, "c");
    polynomial!(out, shomate_enthalpy, "c");
    polynomial!(out, shomate_entropy, "c");
}
fn transport(out: &mut Vec<String>) {
    scalar!(out, letsou_stiel_viscosity, c, t, _x; { letsou_stiel_viscosity(one(c, "tc"), one(c, "pc"), one(c, "omega"), one(c, "mw"), t) });
    scalar!(out, chapman_enskog_viscosity, c, t, _x; { chapman_enskog_viscosity(one(c, "mw"), one(c, "sigma"), one(c, "eps_k"), t) });
    scalar!(out, sato_riedel_conductivity, c, t, _x; { sato_riedel_conductivity(one(c, "tc"), one(c, "tb"), one(c, "mw"), t) });
    scalar!(out, eucken_conductivity, c, _t, x; eucken_conductivity( one(c, "mw"), argument(x, 0), argument(x, 1) ));
    scalar!(out, eucken_modified_conductivity, c, _t, x; { eucken_modified_conductivity(one(c, "mw"), argument(x, 0), argument(x, 1)) });
}
fn vapor(out: &mut Vec<String>) {
    scalar!(out, antoine_pressure, c, t, _x; antoine_pressure( one(c, "a"), one(c, "b"), one(c, "c"), t ));
    scalar!(out, antoine_temperature, c, _t, x; antoine_temperature( one(c, "a"), one(c, "b"), one(c, "c"), argument(x, 0) ));
    scalar!(out, wagner_pressure, c, t, _x; wagner_pressure( &field(c, "coef"), one(c, "tc"), one(c, "pc"), t ));
    scalar!(out, wagner36_pressure, c, t, _x; wagner36_pressure( &field(c, "coef"), one(c, "tc"), one(c, "pc"), t ));
}
fn vapor_cs(out: &mut Vec<String>) {
    scalar!(out, lee_kesler_pressure, c, t, _x; lee_kesler_pressure( one(c, "tc"), one(c, "pc"), one(c, "omega"), t ));
    scalar!(out, ambrose_walton_pressure, c, t, _x; { ambrose_walton_pressure(one(c, "tc"), one(c, "pc"), one(c, "omega"), t) });
    scalar!(out, acentric_factor, c, _t, x; acentric_factor( one(c, "pc"), argument(x, 0) ));
    scalar!(out, lee_kesler_acentric, c, _t, x; lee_kesler_acentric( one(c, "tc"), one(c, "pc"), argument(x, 0) ));
}
fn vaporization(out: &mut Vec<String>) {
    scalar!(out, watson_enthalpy, c, t, _x; watson_enthalpy( one(c, "tc"), one(c, "t_ref"), one(c, "h_ref"), one(c, "n"), t ));
    scalar!(out, pitzer_enthalpy, c, t, _x; pitzer_enthalpy( one(c, "tc"), one(c, "omega"), t ));
    scalar!(out, riedel_enthalpy, c, _t, x; riedel_enthalpy( one(c, "tc"), one(c, "pc"), argument(x, 0) ));
    scalar!(out, chen_enthalpy, c, _t, x; chen_enthalpy( one(c, "tc"), one(c, "pc"), argument(x, 0) ));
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
    for module in [constantinou_gani, density, dippr, groups, joback] {
        module(&mut entries);
    }
    loader(&mut entries)?;
    for module in [lydersen, nasa, transport, vapor, vapor_cs, vaporization] {
        module(&mut entries);
    }
    assert_eq!(entries.len(), 118);
    Ok(entries)
}

#[test]
fn complete_ordered_report() -> Result<(), Box<dyn core::error::Error>> {
    // Given all fixtures, when measured twice, then all 118 entries are stable and paired.
    let entries = measurements()?;
    assert_eq!(entries, measurements()?);
    let mut names = std::collections::HashSet::new();
    for pair in entries.chunks_exact(2) {
        let mut items = pair.iter();
        let a = items.next().ok_or("missing f64 entry")?;
        let b = items.next().ok_or("missing f32 entry")?;
        let (name, _) = a.split_once(",\"type\":").ok_or("missing type")?;
        assert!(names.insert(name));
        assert_eq!(
            a.replace("f64", "f32")
                .split_once(",\"rows\":")
                .map(|v| v.0),
            b.split_once(",\"rows\":").map(|v| v.0)
        );
    }
    assert_eq!(names.len(), 59);
    Ok(())
}
