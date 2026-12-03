//! Fixture replay and concurrent calls through the exported C boundary.
#![cfg(test)]
use ricemath_chem_props::{Error, Float};
use ricemath_chem_props::loader::{Form, Record};
use ricemath_chem_props_capi as c;
use c::{RmChempropsErrorDetail as Detail, RmChempropsRecord as CRecord};
use std::collections::HashMap;

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.starts_with('#')).skip(1)
}
fn number(s: &str) -> f64 { if s == "-" { f64::NAN } else { s.parse().unwrap() } }
fn list<T: Float>(s: &str) -> Vec<T> {
    if s == "-" { Vec::new() } else { s.split(',').map(|v| T::from_f64(number(v))).collect() }
}
struct Fixtures {
    cases: HashMap<(&'static str, &'static str), &'static str>,
    records: HashMap<&'static str, &'static str>,
}
impl Fixtures {
    fn new() -> Self {
        let cases = lines(include_str!("../../tests/fixtures/cases.tsv")).map(|l| {
            let f: Vec<_> = l.split('\t').collect(); ((f[0], f[1]), f[2])
        }).collect();
        let records = lines(include_str!("../../tests/fixtures/records.tsv"))
            .map(|l| l.split_once('\t').unwrap()).collect();
        Self { cases, records }
    }
    fn values<T: Float>(&self, id: &str, field: &str) -> Vec<T> {
        self.cases.get(&(id, field)).map_or_else(Vec::new, |s| list(s))
    }
    fn one<T: Float>(&self, id: &str, field: &str) -> T { self.values::<T>(id, field)[0] }
    fn array<T: Float, const N: usize>(&self, id: &str, field: &str) -> [T; N] {
        self.values(id, field).try_into().ok().unwrap()
    }
    fn record(&self, id: &str) -> &str { self.records[self.cases[&(id, "record")]] }
}
#[derive(Debug, PartialEq, Eq)]
struct Snapshot { code: i32, bits: Vec<u64>, field: Vec<u8> }
fn snapshot(code: i32, bits: Vec<u64>, d: &Detail) -> Snapshot {
    Snapshot { code, bits, field: d.field.iter().take_while(|v| **v != 0).map(|v| v.to_ne_bytes()[0]).collect() }
}
fn expected(error: &Error, positions: &[(&str, i32)]) -> (i32, &str) {
    match error {
        Error::InvalidInput { name, .. } => (
            positions.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("unmapped core error {name}")).1, name),
        Error::NoValue { .. } => (2, ""),
        _ => panic!("unmapped core error {error:?}"),
    }
}
fn compare<T: Float>(core: Result<Vec<T>, Error>, got: &Snapshot, initial: &[u64], positions: &[(&str, i32)]) -> bool {
    match core {
        Ok(v) => got.code == 0 && got.bits == v.into_iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>() && got.field.is_empty(),
        Err(e) => { let (code, field) = expected(&e, positions); got.code == code && got.bits == initial && got.field == field.as_bytes() }
    }
}
macro_rules! argument {
    (core, real, $v:expr) => { $v }; (c, real, $v:expr) => { $v };
    (core, array, $v:expr) => { &$v }; (c, array, $v:expr) => { $v.as_ptr() };
}
macro_rules! call {
    ($ty:ty, $module:ident, $function:ident, $cfn:ident, ($($i:tt $kind:ident $value:expr),*), $positions:expr) => {{
        let core_args = ($($value,)*);
        let c_args = ($($value,)*);
        let core = ricemath_chem_props::$module::$function($(argument!(core, $kind, core_args.$i)),*).map(|v| vec![v]);
        let mut out = <$ty>::NAN;
        let initial = vec![f64::from(out).to_bits()];
        let mut detail = Detail::default();
        // SAFETY: arrays remain live; output and detail are writable and disjoint.
        let code = unsafe { c::$cfn($(argument!(c, $kind, c_args.$i),)* &raw mut out, &raw mut detail) };
        let got = snapshot(code, vec![f64::from(out).to_bits()], &detail);
        (compare(core, &got, &initial, $positions), got)
    }};
}
// The only function-name table; each entry supplies both calls and an independent code table.
macro_rules! functions {
    ($emit:ident, $f:ident, $id:ident, $t:ident, $x:ident, $ty:ty) => { $emit! {
        constantinou_gani::cg_tc, rm_chemprops_cg_tc, rm_chemprops_cg_tc_f32, (0 real $x[0]), &[("sum", 257)];
        constantinou_gani::cg_pc, rm_chemprops_cg_pc, rm_chemprops_cg_pc_f32, (0 real $x[0]), &[("sum", 257)];
        constantinou_gani::cg_vc, rm_chemprops_cg_vc, rm_chemprops_cg_vc_f32, (0 real $x[0]), &[("sum", 257)];
        constantinou_gani::cg_tb, rm_chemprops_cg_tb, rm_chemprops_cg_tb_f32, (0 real $x[0]), &[("sum", 257)];
        constantinou_gani::cg_tm, rm_chemprops_cg_tm, rm_chemprops_cg_tm_f32, (0 real $x[0]), &[("sum", 257)];
        constantinou_gani::cg_omega, rm_chemprops_cg_omega, rm_chemprops_cg_omega_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_tb, rm_chemprops_joback_tb, rm_chemprops_joback_tb_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_tm, rm_chemprops_joback_tm, rm_chemprops_joback_tm_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_vc, rm_chemprops_joback_vc, rm_chemprops_joback_vc_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_hf, rm_chemprops_joback_hf, rm_chemprops_joback_hf_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_gf, rm_chemprops_joback_gf, rm_chemprops_joback_gf_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_hvap, rm_chemprops_joback_hvap, rm_chemprops_joback_hvap_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_hfus, rm_chemprops_joback_hfus, rm_chemprops_joback_hfus_f32, (0 real $x[0]), &[("sum", 257)];
        lydersen::lydersen_vc, rm_chemprops_lydersen_vc, rm_chemprops_lydersen_vc_f32, (0 real $x[0]), &[("sum", 257)];
        joback::joback_tc, rm_chemprops_joback_tc, rm_chemprops_joback_tc_f32, (0 real $x[0], 1 real $x[1]), &[("tb", 257), ("sum", 513)];
        joback::joback_pc, rm_chemprops_joback_pc, rm_chemprops_joback_pc_f32, (0 real $x[0], 1 real $x[1]), &[("atoms", 257), ("sum", 513)];
        lydersen::lydersen_tc, rm_chemprops_lydersen_tc, rm_chemprops_lydersen_tc_f32, (0 real $x[0], 1 real $x[1]), &[("tb", 257), ("sum", 513)];
        lydersen::lydersen_pc, rm_chemprops_lydersen_pc, rm_chemprops_lydersen_pc_f32, (0 real $x[0], 1 real $x[1]), &[("mw", 257), ("sum", 513)];
        density::rackett_volume, rm_chemprops_rackett_volume, rm_chemprops_rackett_volume_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "pc"), 2 real $f.one::<$ty>($id, "zra"), 3 real $t), &[("tc", 257), ("pc", 513), ("zra", 769), ("t", 1025)];
        density::rackett_volume_ref, rm_chemprops_rackett_volume_ref, rm_chemprops_rackett_volume_ref_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "zra"), 2 real $f.one::<$ty>($id, "t_ref"), 3 real $f.one::<$ty>($id, "v_ref"), 4 real $t), &[("tc", 257), ("zra", 513), ("t_ref", 769), ("v_ref", 1025), ("t", 1281)];
        density::costald_volume, rm_chemprops_costald_volume, rm_chemprops_costald_volume_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "v_star"), 2 real $f.one::<$ty>($id, "omega"), 3 real $t), &[("tc", 257), ("v_star", 513), ("omega", 769), ("t", 1025)];
        dippr::dippr_100, rm_chemprops_dippr_100, rm_chemprops_dippr_100_f32, (0 array $f.array::<$ty, 5>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        dippr::dippr_101, rm_chemprops_dippr_101, rm_chemprops_dippr_101_f32, (0 array $f.array::<$ty, 5>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        dippr::dippr_102, rm_chemprops_dippr_102, rm_chemprops_dippr_102_f32, (0 array $f.array::<$ty, 4>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        dippr::dippr_104, rm_chemprops_dippr_104, rm_chemprops_dippr_104_f32, (0 array $f.array::<$ty, 5>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        dippr::dippr_105, rm_chemprops_dippr_105, rm_chemprops_dippr_105_f32, (0 array $f.array::<$ty, 4>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        dippr::dippr_106, rm_chemprops_dippr_106, rm_chemprops_dippr_106_f32, (0 array $f.array::<$ty, 5>($id, "c"), 1 real $f.one::<$ty>($id, "tc"), 2 real $t), &[("c", 257), ("tc", 513), ("t", 769)];
        dippr::dippr_107, rm_chemprops_dippr_107, rm_chemprops_dippr_107_f32, (0 array $f.array::<$ty, 5>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        nasa::nasa7_cp_r, rm_chemprops_nasa7_cp_r, rm_chemprops_nasa7_cp_r_f32, (0 array $f.array::<$ty, 7>($id, "a"), 1 real $t), &[("a", 257), ("t", 513)];
        nasa::nasa7_h_rt, rm_chemprops_nasa7_h_rt, rm_chemprops_nasa7_h_rt_f32, (0 array $f.array::<$ty, 7>($id, "a"), 1 real $t), &[("a", 257), ("t", 513)];
        nasa::nasa7_s_r, rm_chemprops_nasa7_s_r, rm_chemprops_nasa7_s_r_f32, (0 array $f.array::<$ty, 7>($id, "a"), 1 real $t), &[("a", 257), ("t", 513)];
        nasa::nasa9_cp_r, rm_chemprops_nasa9_cp_r, rm_chemprops_nasa9_cp_r_f32, (0 array $f.array::<$ty, 9>($id, "a"), 1 real $t), &[("a", 257), ("t", 513)];
        nasa::nasa9_h_rt, rm_chemprops_nasa9_h_rt, rm_chemprops_nasa9_h_rt_f32, (0 array $f.array::<$ty, 9>($id, "a"), 1 real $t), &[("a", 257), ("t", 513)];
        nasa::nasa9_s_r, rm_chemprops_nasa9_s_r, rm_chemprops_nasa9_s_r_f32, (0 array $f.array::<$ty, 9>($id, "a"), 1 real $t), &[("a", 257), ("t", 513)];
        nasa::shomate_cp, rm_chemprops_shomate_cp, rm_chemprops_shomate_cp_f32, (0 array $f.array::<$ty, 8>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        nasa::shomate_enthalpy, rm_chemprops_shomate_enthalpy, rm_chemprops_shomate_enthalpy_f32, (0 array $f.array::<$ty, 8>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        nasa::shomate_entropy, rm_chemprops_shomate_entropy, rm_chemprops_shomate_entropy_f32, (0 array $f.array::<$ty, 8>($id, "c"), 1 real $t), &[("c", 257), ("t", 513)];
        joback::joback_cp, rm_chemprops_joback_cp, rm_chemprops_joback_cp_f32, (0 array $f.array::<$ty, 4>($id, "sums"), 1 real $t), &[("sums", 257), ("t", 513)];
        joback::joback_viscosity, rm_chemprops_joback_viscosity, rm_chemprops_joback_viscosity_f32, (0 real $f.one::<$ty>($id, "mw"), 1 array $f.array::<$ty, 2>($id, "sums"), 2 real $t), &[("mw", 257), ("sums", 513), ("t", 769)];
        transport::letsou_stiel_viscosity, rm_chemprops_letsou_stiel_viscosity, rm_chemprops_letsou_stiel_viscosity_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "pc"), 2 real $f.one::<$ty>($id, "omega"), 3 real $f.one::<$ty>($id, "mw"), 4 real $t), &[("tc", 257), ("pc", 513), ("omega", 769), ("mw", 1025), ("t", 1281)];
        transport::chapman_enskog_viscosity, rm_chemprops_chapman_enskog_viscosity, rm_chemprops_chapman_enskog_viscosity_f32, (0 real $f.one::<$ty>($id, "mw"), 1 real $f.one::<$ty>($id, "sigma"), 2 real $f.one::<$ty>($id, "eps_k"), 3 real $t), &[("mw", 257), ("sigma", 513), ("eps_k", 769), ("t", 1025)];
        transport::sato_riedel_conductivity, rm_chemprops_sato_riedel_conductivity, rm_chemprops_sato_riedel_conductivity_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "tb"), 2 real $f.one::<$ty>($id, "mw"), 3 real $t), &[("tc", 257), ("tb", 513), ("mw", 769), ("t", 1025)];
        transport::eucken_conductivity, rm_chemprops_eucken_conductivity, rm_chemprops_eucken_conductivity_f32, (0 real $f.one::<$ty>($id, "mw"), 1 real $x[0], 2 real $x[1]), &[("mw", 257), ("cv", 513), ("eta", 769)];
        transport::eucken_modified_conductivity, rm_chemprops_eucken_modified_conductivity, rm_chemprops_eucken_modified_conductivity_f32, (0 real $f.one::<$ty>($id, "mw"), 1 real $x[0], 2 real $x[1]), &[("mw", 257), ("cv", 513), ("eta", 769)];
        vapor::antoine_pressure, rm_chemprops_antoine_pressure, rm_chemprops_antoine_pressure_f32, (0 real $f.one::<$ty>($id, "a"), 1 real $f.one::<$ty>($id, "b"), 2 real $f.one::<$ty>($id, "c"), 3 real $t), &[("a", 257), ("b", 513), ("c", 769), ("t", 1025)];
        vapor::antoine_temperature, rm_chemprops_antoine_temperature, rm_chemprops_antoine_temperature_f32, (0 real $f.one::<$ty>($id, "a"), 1 real $f.one::<$ty>($id, "b"), 2 real $f.one::<$ty>($id, "c"), 3 real $x[0]), &[("a", 257), ("b", 513), ("c", 769), ("p", 1025)];
        vapor::wagner_pressure, rm_chemprops_wagner_pressure, rm_chemprops_wagner_pressure_f32, (0 array $f.array::<$ty, 4>($id, "coef"), 1 real $f.one::<$ty>($id, "tc"), 2 real $f.one::<$ty>($id, "pc"), 3 real $t), &[("coef", 257), ("tc", 513), ("pc", 769), ("t", 1025)];
        vapor::wagner36_pressure, rm_chemprops_wagner36_pressure, rm_chemprops_wagner36_pressure_f32, (0 array $f.array::<$ty, 4>($id, "coef"), 1 real $f.one::<$ty>($id, "tc"), 2 real $f.one::<$ty>($id, "pc"), 3 real $t), &[("coef", 257), ("tc", 513), ("pc", 769), ("t", 1025)];
        vapor_cs::lee_kesler_pressure, rm_chemprops_lee_kesler_pressure, rm_chemprops_lee_kesler_pressure_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "pc"), 2 real $f.one::<$ty>($id, "omega"), 3 real $t), &[("tc", 257), ("pc", 513), ("omega", 769), ("t", 1025)];
        vapor_cs::ambrose_walton_pressure, rm_chemprops_ambrose_walton_pressure, rm_chemprops_ambrose_walton_pressure_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "pc"), 2 real $f.one::<$ty>($id, "omega"), 3 real $t), &[("tc", 257), ("pc", 513), ("omega", 769), ("t", 1025)];
        vapor_cs::acentric_factor, rm_chemprops_acentric_factor, rm_chemprops_acentric_factor_f32, (0 real $f.one::<$ty>($id, "pc"), 1 real $x[0]), &[("pc", 257), ("psat", 513)];
        vapor_cs::lee_kesler_acentric, rm_chemprops_lee_kesler_acentric, rm_chemprops_lee_kesler_acentric_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "pc"), 2 real $x[0]), &[("tc", 257), ("pc", 513), ("tb", 769)];
        vaporization::watson_enthalpy, rm_chemprops_watson_enthalpy, rm_chemprops_watson_enthalpy_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "t_ref"), 2 real $f.one::<$ty>($id, "h_ref"), 3 real $f.one::<$ty>($id, "n"), 4 real $t), &[("tc", 257), ("t_ref", 513), ("h_ref", 769), ("n", 1025), ("t", 1281)];
        vaporization::pitzer_enthalpy, rm_chemprops_pitzer_enthalpy, rm_chemprops_pitzer_enthalpy_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "omega"), 2 real $t), &[("tc", 257), ("omega", 513), ("t", 769)];
        vaporization::riedel_enthalpy, rm_chemprops_riedel_enthalpy, rm_chemprops_riedel_enthalpy_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "pc"), 2 real $x[0]), &[("tc", 257), ("pc", 513), ("tb", 769)];
        vaporization::chen_enthalpy, rm_chemprops_chen_enthalpy, rm_chemprops_chen_enthalpy_f32, (0 real $f.one::<$ty>($id, "tc"), 1 real $f.one::<$ty>($id, "pc"), 2 real $x[0]), &[("tc", 257), ("pc", 513), ("tb", 769)];
    } };
}
