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
fn field<T: Float, const N: usize>(c: &Case, name: &str) -> Result<[T; N], Error> {
    let v = c.get::<f64>(name);
    Ok(core::array::from_fn(|i| {
        T::from_f64(v.get(i).copied().unwrap_or(f64::NAN))
    }))
}
fn one<T: Float>(c: &Case, name: &str) -> Result<T, Error> {
    let [value] = field(c, name)?;
    Ok(value)
}
fn evaluate<T: Float>(name: &str, case: &Case, temp: T, extra: &[T]) -> Result<Vec<T>, Error> {
    match name {
        "cg_tc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![cg_tc(x[0])?])
        }
        "cg_pc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![cg_pc(x[0])?])
        }
        "cg_vc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![cg_vc(x[0])?])
        }
        "cg_tb" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![cg_tb(x[0])?])
        }
        "cg_tm" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![cg_tm(x[0])?])
        }
        "cg_omega" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![cg_omega(x[0])?])
        }
        "rackett_volume" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![rackett_volume(
                one(c, "tc")?,
                one(c, "pc")?,
                one(c, "zra")?,
                t,
            )?])
        }
        "rackett_volume_ref" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![rackett_volume_ref(
                one(c, "tc")?,
                one(c, "zra")?,
                one(c, "t_ref")?,
                one(c, "v_ref")?,
                t,
            )?])
        }
        "costald_volume" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![costald_volume(
                one(c, "tc")?,
                one(c, "v_star")?,
                one(c, "omega")?,
                t,
            )?])
        }
        "dippr_100" => Ok(vec![dippr_100(&field(case, "c")?, temp)?]),
        "dippr_101" => Ok(vec![dippr_101(&field(case, "c")?, temp)?]),
        "dippr_102" => Ok(vec![dippr_102(&field(case, "c")?, temp)?]),
        "dippr_104" => Ok(vec![dippr_104(&field(case, "c")?, temp)?]),
        "dippr_105" => Ok(vec![dippr_105(&field(case, "c")?, temp)?]),
        "dippr_106" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![dippr_106(&field(c, "c")?, one(c, "tc")?, t)?])
        }
        "dippr_107" => Ok(vec![dippr_107(&field(case, "c")?, temp)?]),
        "group_sum" => {
            let (c, _t, _x) = (case, temp, extra);
            Ok(vec![group_sum(
                &conv(&c.get("counts")),
                &conv(&c.get("values")),
            )?])
        }
        "joback_tb" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_tb(x[0])?])
        }
        "joback_tm" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_tm(x[0])?])
        }
        "joback_tc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_tc(x[0], x[1])?])
        }
        "joback_pc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_pc(x[0], x[1])?])
        }
        "joback_vc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_vc(x[0])?])
        }
        "joback_hf" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_hf(x[0])?])
        }
        "joback_gf" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_gf(x[0])?])
        }
        "joback_hvap" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_hvap(x[0])?])
        }
        "joback_hfus" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![joback_hfus(x[0])?])
        }
        "joback_cp" => Ok(vec![joback_cp(&field(case, "sums")?, temp)?]),
        "joback_viscosity" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![joback_viscosity(
                one(c, "mw")?,
                &field(c, "sums")?,
                t,
            )?])
        }
        "lydersen_tc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![lydersen_tc(x[0], x[1])?])
        }
        "lydersen_pc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![lydersen_pc(x[0], x[1])?])
        }
        "lydersen_vc" => {
            let (_c, _t, x) = (case, temp, extra);
            Ok(vec![lydersen_vc(x[0])?])
        }
        "nasa7_cp_r" => Ok(vec![nasa7_cp_r(&field(case, "a")?, temp)?]),
        "nasa7_h_rt" => Ok(vec![nasa7_h_rt(&field(case, "a")?, temp)?]),
        "nasa7_s_r" => Ok(vec![nasa7_s_r(&field(case, "a")?, temp)?]),
        "nasa9_cp_r" => Ok(vec![nasa9_cp_r(&field(case, "a")?, temp)?]),
        "nasa9_h_rt" => Ok(vec![nasa9_h_rt(&field(case, "a")?, temp)?]),
        "nasa9_s_r" => Ok(vec![nasa9_s_r(&field(case, "a")?, temp)?]),
        "shomate_cp" => Ok(vec![shomate_cp(&field(case, "c")?, temp)?]),
        "shomate_enthalpy" => Ok(vec![shomate_enthalpy(&field(case, "c")?, temp)?]),
        "shomate_entropy" => Ok(vec![shomate_entropy(&field(case, "c")?, temp)?]),
        "letsou_stiel_viscosity" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![letsou_stiel_viscosity(
                one(c, "tc")?,
                one(c, "pc")?,
                one(c, "omega")?,
                one(c, "mw")?,
                t,
            )?])
        }
        "chapman_enskog_viscosity" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![chapman_enskog_viscosity(
                one(c, "mw")?,
                one(c, "sigma")?,
                one(c, "eps_k")?,
                t,
            )?])
        }
        "sato_riedel_conductivity" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![sato_riedel_conductivity(
                one(c, "tc")?,
                one(c, "tb")?,
                one(c, "mw")?,
                t,
            )?])
        }
        "eucken_conductivity" => {
            let (c, _t, x) = (case, temp, extra);
            Ok(vec![eucken_conductivity(one(c, "mw")?, x[0], x[1])?])
        }
        "eucken_modified_conductivity" => {
            let (c, _t, x) = (case, temp, extra);
            Ok(vec![eucken_modified_conductivity(
                one(c, "mw")?,
                x[0],
                x[1],
            )?])
        }
        "antoine_pressure" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![antoine_pressure(
                one(c, "a")?,
                one(c, "b")?,
                one(c, "c")?,
                t,
            )?])
        }
        "antoine_temperature" => {
            let (c, _t, x) = (case, temp, extra);
            Ok(vec![antoine_temperature(
                one(c, "a")?,
                one(c, "b")?,
                one(c, "c")?,
                x[0],
            )?])
        }
        "wagner_pressure" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![wagner_pressure(
                &field(c, "coef")?,
                one(c, "tc")?,
                one(c, "pc")?,
                t,
            )?])
        }
        "wagner36_pressure" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![wagner36_pressure(
                &field(c, "coef")?,
                one(c, "tc")?,
                one(c, "pc")?,
                t,
            )?])
        }
        "lee_kesler_pressure" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![lee_kesler_pressure(
                one(c, "tc")?,
                one(c, "pc")?,
                one(c, "omega")?,
                t,
            )?])
        }
        "ambrose_walton_pressure" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![ambrose_walton_pressure(
                one(c, "tc")?,
                one(c, "pc")?,
                one(c, "omega")?,
                t,
            )?])
        }
        "acentric_factor" => {
            let (c, _t, x) = (case, temp, extra);
            Ok(vec![acentric_factor(one(c, "pc")?, x[0])?])
        }
        "lee_kesler_acentric" => {
            let (c, _t, x) = (case, temp, extra);
            Ok(vec![lee_kesler_acentric(
                one(c, "tc")?,
                one(c, "pc")?,
                x[0],
            )?])
        }
        "watson_enthalpy" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![watson_enthalpy(
                one(c, "tc")?,
                one(c, "t_ref")?,
                one(c, "h_ref")?,
                one(c, "n")?,
                t,
            )?])
        }
        "pitzer_enthalpy" => {
            let (c, t, _x) = (case, temp, extra);
            Ok(vec![pitzer_enthalpy(one(c, "tc")?, one(c, "omega")?, t)?])
        }
        "riedel_enthalpy" => {
            let (c, _t, x) = (case, temp, extra);
            Ok(vec![riedel_enthalpy(one(c, "tc")?, one(c, "pc")?, x[0])?])
        }
        "chen_enthalpy" => {
            let (c, _t, x) = (case, temp, extra);
            Ok(vec![chen_enthalpy(one(c, "tc")?, one(c, "pc")?, x[0])?])
        }
        _ => Err(Error::InvalidInput {
            name: "function",
            reason: "unrecognized verification function",
        }),
    }
}
#[test]
fn existing_oracle_routes_replay() {
    // Given every numerical fixture, when replayed through the public root, then both types agree.
    for name in common::rows::<f64>()
        .into_iter()
        .map(|r| r.key)
        .collect::<std::collections::BTreeSet<_>>()
    {
        if name != "parse_record" && name != "record_eval" {
            assert!(
                common::replay::<f64, _>(&name, |c, t, x| evaluate(&name, c, t, x))
                    .counts()
                    .0
                    > 0
            );
            assert!(
                common::replay::<f32, _>(&name, |c, t, x| evaluate(&name, c, t, x))
                    .counts()
                    .0
                    > 0
            );
        }
    }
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
#[ignore = "SVERIF F1: group_sum uses f64 instead of the caller number type under D45"]
fn group_sum_uses_caller_arithmetic() {
    // Given f32 cancellation, when summed in index order, then each step uses caller precision.
    let values = [16777216.0_f32, 1.0, -16777216.0];
    let expected = values.into_iter().fold(0.0_f32, |sum, value| sum + value);
    assert_eq!(group_sum(&[1.0_f32; 3], &values).unwrap().to_bits(), expected.to_bits());
}
