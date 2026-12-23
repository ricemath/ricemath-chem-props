//! Fixture replay and concurrent calls through the exported C boundary.
#![cfg(test)]
use c::{RmChempropsErrorDetail as Detail, RmChempropsRecord as CRecord};
use ricemath_chem_props::loader::{Form, Record};
use ricemath_chem_props::{Error, Float};
use ricemath_chem_props_capi as c;
use std::collections::HashMap;
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.starts_with('#')).skip(1)
}
fn number(s: &str) -> f64 {
    s.parse().unwrap_or_else(|_| {
        assert_eq!(s, "-");
        f64::NAN
    })
}
fn list<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .filter(|v| *v != "-")
        .map(|v| T::from_f64(number(v)))
        .collect()
}
struct Fixtures {
    cases: HashMap<(&'static str, &'static str), &'static str>,
    records: HashMap<&'static str, &'static str>,
}
impl Fixtures {
    fn new() -> Self {
        let cases = lines(include_str!("../../tests/fixtures/cases.tsv"))
            .map(|l| {
                let f: Vec<_> = l.split('\t').collect();
                ((f[0], f[1]), f[2])
            })
            .collect();
        let records = lines(include_str!("../../tests/fixtures/records.tsv"))
            .map(|l| l.split_once('\t').unwrap())
            .collect();
        Self { cases, records }
    }
    fn values<T: Float>(&self, id: &str, field: &str) -> Vec<T> {
        list(self.cases.get(&(id, field)).copied().unwrap_or("-"))
    }
    fn one<T: Float>(&self, id: &str, field: &str) -> T {
        self.values::<T>(id, field)[0]
    }
    fn array<T: Float, const N: usize>(&self, id: &str, field: &str) -> [T; N] {
        self.values(id, field).try_into().ok().unwrap()
    }
    fn record(&self, id: &str) -> &str {
        self.records[self.cases[&(id, "record")]]
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    code: i32,
    bits: Vec<u64>,
    field: Vec<u8>,
}
fn bits<T: Into<u64>>(value: T) -> u64 {
    value.into()
}
fn snapshot(code: i32, bits: Vec<u64>, d: &Detail) -> Snapshot {
    Snapshot {
        code,
        bits,
        field: d
            .field
            .iter()
            .take_while(|v| **v != 0)
            .map(|v| v.to_ne_bytes()[0])
            .collect(),
    }
}
fn expected(error: &Error, positions: &[(&str, i32)]) -> (i32, &'static str) {
    match error {
        Error::InvalidInput { name, .. } => (
            positions
                .iter()
                .find(|(n, _)| n == name)
                .unwrap_or_else(|| panic!("unmapped core error {name}"))
                .1,
            name,
        ),
        Error::NoValue { .. } => (2, ""),
        _ => panic!("unmapped core error {error:?}"),
    }
}
fn compare(
    reference: Result<Vec<u64>, Error>,
    got: &Snapshot,
    initial: &[u64],
    positions: &[(&str, i32)],
) -> bool {
    match reference {
        Ok(v) => got.code == 0 && got.bits == v && got.field.is_empty(),
        Err(e) => {
            let (code, field) = expected(&e, positions);
            got.code == code && got.bits == initial && got.field == field.as_bytes()
        }
    }
}
macro_rules! argument {
    ($side:ident, real, $v:expr) => {
        $v
    };
    (core, array, $v:expr) => {
        &$v
    };
    (c, array, $v:expr) => {
        $v.as_ptr()
    };
}
macro_rules! call {
    ($ty:ty, $module:ident, $function:ident, $cfn:ident, ($($i:tt $kind:ident $value:expr),*), $positions:expr) => {{
        let core_args = ($($value,)*);
        let c_args = ($($value,)*);
        let core = ricemath_chem_props::$module::$function($(argument!(core, $kind, core_args.$i)),*).map(|v| vec![bits(v.to_bits())]);
        let mut out = <$ty>::NAN;
        let initial = vec![bits(out.to_bits())];
        let mut detail = Detail::default();
        // SAFETY: arrays remain live; output and detail are writable and disjoint.
        let code = unsafe { c::$cfn($(argument!(c, $kind, c_args.$i),)* &raw mut out, &raw mut detail) };
        let got = snapshot(code, vec![bits(out.to_bits())], &detail);
        (compare(core, &got, &initial, $positions), got)
    }};
}
// The only function-name table; each entry supplies both calls and an independent code table.
macro_rules! functions {
    ($emit:ident, $f:ident, $id:ident, $t:ident, $x:ident, $ty:ty, $name:ident, $pick:ident) => { $emit! { $name, $ty, $pick, $f, $id, $t, $x;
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
        groups::group_sum, rm_chemprops_group_sum, rm_chemprops_group_sum_f32, (group), &[("counts", 257), ("values", 769)];
        loader::parse_record, rm_chemprops_parse_record, rm_chemprops_parse_record_f32, (parse), &[("fields", 1), ("name", 1), ("inchikey", 1), ("cid", 1), ("form", 1), ("tmin", 1), ("tmax", 1), ("coefficients", 1)];
        loader::record_eval, rm_chemprops_record_eval, rm_chemprops_record_eval_f32, (eval), &[("t", 513)];
    } };
}
const FORMS: [Form; 12] = [
    Form::Antoine,
    Form::Wagner25,
    Form::Wagner36,
    Form::Dippr100,
    Form::Dippr101,
    Form::Dippr102,
    Form::Dippr104,
    Form::Dippr105,
    Form::Dippr106,
    Form::Dippr107,
    Form::Nasa7,
    Form::Shomate,
];
fn numeric(r: &Record<'_>) -> CRecord {
    CRecord {
        present: 1,
        form: i32::try_from(FORMS.iter().position(|v| *v == r.form).unwrap()).unwrap(),
        count: u64::try_from(r.count).unwrap(),
        tmin: r.tmin,
        tmax: r.tmax,
        coefficients: r.coefficients,
    }
}
fn record_bits(r: &CRecord) -> Vec<u64> {
    let mut bits: Vec<_> = [r.present, r.form]
        .map(|v| u64::try_from(v).unwrap())
        .into();
    bits.push(r.count);
    bits.extend([r.tmin, r.tmax].map(f64::to_bits));
    bits.extend(r.coefficients.map(f64::to_bits));
    bits
}
macro_rules! invoke {
    ($ty:ty, $module:ident, $function:ident, $cfn:ident, (group), $pos:expr, $f:ident, $id:ident, $t:ident) => {{
        let counts = $f.values::<$ty>($id, "counts");
        let values = $f.values::<$ty>($id, "values");
        let c_counts = counts.clone();
        let c_values = values.clone();
        let core = ricemath_chem_props::$module::$function(&counts, &values)
            .map(|v| vec![bits(v.to_bits())]);
        let mut out = <$ty>::NAN;
        let initial = vec![bits(out.to_bits())];
        let mut d = Detail::default();
        // SAFETY: separate live slices and disjoint writable outputs satisfy the C contract.
        let code = unsafe {
            c::$cfn(
                c_counts.as_ptr(),
                c_counts.len(),
                c_values.as_ptr(),
                c_values.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        let got = snapshot(code, vec![bits(out.to_bits())], &d);
        (compare(core, &got, &initial, $pos), got)
    }};
    ($ty:ty, $module:ident, $function:ident, $cfn:ident, (parse), $pos:expr, $f:ident, $id:ident, $t:ident) => {{
        let line = $f.record($id);
        let c_line = line.to_owned();
        let core = ricemath_chem_props::$module::$function(line)
            .map(|r| r.as_ref().map_or_else(CRecord::default, numeric));
        let mut out = CRecord {
            present: 7,
            form: 7,
            count: 7,
            tmin: -1.0,
            tmax: -1.0,
            coefficients: [-1.0; 8],
        };
        let initial = record_bits(&out);
        let mut d = Detail::default();
        // SAFETY: text and disjoint writable outputs are valid for the whole call.
        let code = unsafe {
            c::$cfn(
                c_line.as_ptr().cast(),
                c_line.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        let got = snapshot(code, record_bits(&out), &d);
        let valid = match core {
            Ok(r) => code == 0 && got.bits == record_bits(&r) && got.field.is_empty(),
            Err(e) => {
                let (want, field) = expected(&e, $pos);
                code == want && got.bits == initial && got.field == field.as_bytes()
            }
        };
        (valid, got)
    }};
    ($ty:ty, $module:ident, $function:ident, $cfn:ident, (eval), $pos:expr, $f:ident, $id:ident, $t:ident) => {{
        let record = ricemath_chem_props::loader::parse_record($f.record($id))
            .unwrap()
            .unwrap();
        let c_record = numeric(&record);
        let core =
            ricemath_chem_props::$module::$function(&record, $t).map(|v| vec![bits(v.to_bits())]);
        let mut out = <$ty>::NAN;
        let initial = vec![bits(out.to_bits())];
        let mut d = Detail::default();
        // SAFETY: independent record and disjoint writable outputs are live and aligned.
        let code = unsafe { c::$cfn(&raw const c_record, $t, &raw mut out, &raw mut d) };
        let got = snapshot(code, vec![bits(out.to_bits())], &d);
        (compare(core, &got, &initial, $pos), got)
    }};
    ($ty:ty, $module:ident, $function:ident, $cfn:ident, $args:tt, $pos:expr, $f:ident, $id:ident, $t:ident) => {
        call!($ty, $module, $function, $cfn, $args, $pos)
    };
}
macro_rules! select {
    (wide, $ty:ty, $module:ident, $function:ident, $c64:ident, $c32:ident, $args:tt, $pos:expr, $f:ident, $id:ident, $t:ident) => {
        invoke!($ty, $module, $function, $c64, $args, $pos, $f, $id, $t)
    };
    (narrow, $ty:ty, $module:ident, $function:ident, $c64:ident, $c32:ident, $args:tt, $pos:expr, $f:ident, $id:ident, $t:ident) => {
        invoke!($ty, $module, $function, $c32, $args, $pos, $f, $id, $t)
    };
}
macro_rules! dispatch {
    ($name:ident, $ty:ty, $pick:ident, $f:ident, $id:ident, $t:ident, $x:ident;
        $( $module:ident::$function:ident, $c64:ident, $c32:ident, $args:tt, $pos:expr; )*) => {
        fn $name($f: &Fixtures, row: &[&str]) -> Option<(bool, Snapshot)> {
            let $id = row[1]; let $t = <$ty>::from_f64(number(row[2])); let $x = list::<$ty>(row[3]);
            match row[0] { $(stringify!($function) => Some(select!($pick, $ty, $module, $function, $c64, $c32, $args, $pos, $f, $id, $t)),)* _ => None }
        }
    };
}
functions!(dispatch, f, id, t, x, f64, run64, wide);
functions!(dispatch, f, id, t, x, f32, run32, narrow);
type Runner = fn(&Fixtures, &[&str]) -> Option<(bool, Snapshot)>;
const RUNS: [(&str, &str, Runner); 2] = [
    (
        "f64",
        include_str!("../../tests/fixtures/values.tsv"),
        run64,
    ),
    (
        "f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        run32,
    ),
];
#[test]
fn replay_exported_fixtures() {
    let f = Fixtures::new();
    let mut failures = Vec::new();
    println!("cases={} records={}", f.cases.len(), f.records.len());
    for (ty, text, run) in RUNS {
        let (mut used, mut skipped, mut errors) = (0, 0, 0);
        for line in lines(text) {
            let row: Vec<_> = line.split('\t').collect();
            if let Some((valid, got)) = run(&f, &row) {
                used += 1;
                errors += usize::from(got.code != 0);
                if !valid {
                    failures.push(format!(
                        "{ty} {} case {} t {} x {}: {got:?}",
                        row[0], row[1], row[2], row[3]
                    ));
                }
            } else {
                skipped += 1;
            }
        }
        println!("{ty}: replayed={used} errors={errors} skipped={skipped}");
    }
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.into_iter().take(20).collect::<Vec<_>>().join("\n")
    );
}
#[test]
fn threads_match_serial() {
    let f = Fixtures::new();
    let names = [
        "antoine_pressure",
        "dippr_100",
        "nasa7_cp_r",
        "joback_viscosity",
    ];
    for (ty, text, run) in RUNS {
        let rows: Vec<Vec<_>> = lines(text)
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .filter(|r| names.contains(&r[0]))
            .collect();
        let serial: Vec<_> = rows.iter().map(|r| run(&f, r).unwrap().1).collect();
        std::thread::scope(|scope| {
            for start in 0..4 {
                let (f, rows, serial) = (&f, &rows, &serial);
                scope.spawn(move || {
                    for repeat in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (start + repeat + offset) % rows.len();
                            let (valid, got) = run(f, &rows[i]).unwrap();
                            assert!(valid, "{ty} {}", rows[i][0]);
                            assert_eq!(got, serial[i], "{ty} {}", rows[i][0]);
                        }
                    }
                });
            }
        });
    }
}

macro_rules! expansion_replay {
    ($test:ident, $ty:ty, $eps:expr, ($a:ident, $b:ident, $e:ident), $($name:literal => $export:ident($($arg:expr),*);)*) => {
        #[test]
        fn $test() {
            let mut rows = 0;
            for (file, inverse) in [(include_str!("../../tests/data/inverse.tsv"), true),
                                    (include_str!("../../tests/data/mixture.tsv"), false)] {
                for line in file.lines().filter(|l| !l.starts_with('#')) {
                    let f: Vec<_> = line.split('\t').collect();
                    let parse = |s: &str| s.split(' ').map(|v| v.parse::<$ty>().unwrap()).collect::<Vec<_>>();
                    let a = parse(f[1]);
                    let b = if inverse { Vec::new() } else { parse(f[2]) };
                    let extra: Vec<$ty> = if inverse {
                        f[3..6].iter().map(|v| v.parse().unwrap()).collect()
                    } else if f[3] == "-" { Vec::new() } else { parse(f[3]) };
                    let want: f64 = f[if inverse { 2 } else { 4 }].parse().unwrap();
                    let mut out: $ty = -123.0;
                    let mut detail = Detail::default();
                    // SAFETY: arrays are live for each call and outputs are writable and disjoint.
                    let code = unsafe { match (f[0], &a, &b, &extra) {
                        $(($name, $a, $b, $e) => { let _ = ($a, $b, $e); c::$export($($arg,)* &mut out, &mut detail) },)*
                        _ => panic!("unknown expansion function"),
                    }};
                    assert_eq!(code, 0, "{line}: {detail:?}");
                    let got = f64::from(out);
                    let tolerance = if inverse { (if core::mem::size_of::<$ty>() == 4 { 1e-5 } else { 1e-8 }) * want } else { 4.0 * $eps * want.abs().max(1e-300) };
                    assert!((got-want).abs() <= tolerance, "{line}: {got}");
                    rows += 1;
                    let mut a = a;
                    a[0] = <$ty>::NAN;
                    let before = out.to_bits();
                    // SAFETY: the same live buffers are reused, with a non-finite first input.
                    let code = unsafe { match (f[0], &a, &b, &extra) {
                        $(($name, $a, $b, $e) => { let _ = ($a, $b, $e); c::$export($($arg,)* &mut out, &mut detail) },)*
                        _ => unreachable!(),
                    }};
                    assert_eq!(code, 257, "{line}: {detail:?}");
                    assert_eq!(out.to_bits(), before);
                    assert_eq!(detail.code, code);
                }
            }
            assert_eq!(rows, 67);
        }
    };
}
expansion_replay!(given_expansion_f64_when_called_then_references_and_errors, f64, f64::EPSILON, (a, b, e),
    "wagner_temperature" => rm_chemprops_wagner_temperature(a.as_ptr(), a[4], a[5], e[0], e[1], e[2]);
    "wagner36_temperature" => rm_chemprops_wagner36_temperature(a.as_ptr(), a[4], a[5], e[0], e[1], e[2]);
    "dippr_100_temperature" => rm_chemprops_dippr_100_temperature(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_101_temperature" => rm_chemprops_dippr_101_temperature(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_102_temperature" => rm_chemprops_dippr_102_temperature(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_104_temperature" => rm_chemprops_dippr_104_temperature(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_105_temperature" => rm_chemprops_dippr_105_temperature(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_106_temperature" => rm_chemprops_dippr_106_temperature(a.as_ptr(), a[5], e[0], e[1], e[2]);
    "dippr_107_temperature" => rm_chemprops_dippr_107_temperature(a.as_ptr(), e[0], e[1], e[2]);
    "kay_tc" => rm_chemprops_kay_tc(a.as_ptr(), a.len(), b.as_ptr(), b.len());
    "kay_pc" => rm_chemprops_kay_pc(a.as_ptr(), a.len(), b.as_ptr(), b.len());
    "kay_omega" => rm_chemprops_kay_omega(a.as_ptr(), a.len(), b.as_ptr(), b.len());
    "lorentz_sigma" => rm_chemprops_lorentz_sigma(a[0], b[0]);
    "berthelot_epsilon" => rm_chemprops_berthelot_epsilon(a[0], b[0], e[0]);
);
expansion_replay!(given_expansion_f32_when_called_then_references_and_errors, f32, f64::from(f32::EPSILON), (a, b, e),
    "wagner_temperature" => rm_chemprops_wagner_temperature_f32(a.as_ptr(), a[4], a[5], e[0], e[1], e[2]);
    "wagner36_temperature" => rm_chemprops_wagner36_temperature_f32(a.as_ptr(), a[4], a[5], e[0], e[1], e[2]);
    "dippr_100_temperature" => rm_chemprops_dippr_100_temperature_f32(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_101_temperature" => rm_chemprops_dippr_101_temperature_f32(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_102_temperature" => rm_chemprops_dippr_102_temperature_f32(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_104_temperature" => rm_chemprops_dippr_104_temperature_f32(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_105_temperature" => rm_chemprops_dippr_105_temperature_f32(a.as_ptr(), e[0], e[1], e[2]);
    "dippr_106_temperature" => rm_chemprops_dippr_106_temperature_f32(a.as_ptr(), a[5], e[0], e[1], e[2]);
    "dippr_107_temperature" => rm_chemprops_dippr_107_temperature_f32(a.as_ptr(), e[0], e[1], e[2]);
    "kay_tc" => rm_chemprops_kay_tc_f32(a.as_ptr(), a.len(), b.as_ptr(), b.len());
    "kay_pc" => rm_chemprops_kay_pc_f32(a.as_ptr(), a.len(), b.as_ptr(), b.len());
    "kay_omega" => rm_chemprops_kay_omega_f32(a.as_ptr(), a.len(), b.as_ptr(), b.len());
    "lorentz_sigma" => rm_chemprops_lorentz_sigma_f32(a[0], b[0]);
    "berthelot_epsilon" => rm_chemprops_berthelot_epsilon_f32(a[0], b[0], e[0]);
);
