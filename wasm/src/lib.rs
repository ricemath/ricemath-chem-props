//! Numbered WebAssembly calls with caller-owned linear-memory buffers.
use core::cell::RefCell;
use core::ffi::CStr;
use core_api::mixture::{kay_omega, kay_pc, kay_tc};
use ricemath_chem_props::{self as core_api, Float};
use ricemath_chem_props_capi::{self as capi, RmChempropsErrorDetail};
/// Invalid call number, shape, or buffer size.
pub const RM_CHEMPROPS_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
macro_rules! names {
    ($($name:literal),* $(,)?) => {
        /// Stable function numbers, in C export declaration order.
        pub const FUNCTION_NAMES: [&CStr; 74] = [$($name),*];
    };
}
names! {
    c"is_inchikey", c"cg_tc", c"cg_pc", c"cg_vc", c"cg_tb", c"cg_tm", c"cg_omega", c"rackett_volume",
    c"rackett_volume_ref", c"costald_volume", c"dippr_100", c"dippr_101", c"dippr_102", c"dippr_104", c"dippr_105", c"dippr_106",
    c"dippr_107", c"group_sum", c"joback_tb", c"joback_tm", c"joback_tc", c"joback_pc", c"joback_vc", c"joback_hf",
    c"joback_gf", c"joback_hvap", c"joback_hfus", c"joback_cp", c"joback_viscosity", c"lydersen_tc", c"lydersen_pc", c"lydersen_vc",
    c"nasa7_cp_r", c"nasa7_h_rt", c"nasa7_s_r", c"nasa9_cp_r", c"nasa9_h_rt", c"nasa9_s_r", c"shomate_cp", c"shomate_enthalpy",
    c"shomate_entropy", c"letsou_stiel_viscosity", c"chapman_enskog_viscosity", c"sato_riedel_conductivity", c"eucken_conductivity", c"eucken_modified_conductivity", c"antoine_pressure", c"antoine_temperature",
    c"wagner_pressure", c"wagner36_pressure", c"lee_kesler_pressure", c"ambrose_walton_pressure", c"acentric_factor", c"lee_kesler_acentric", c"watson_enthalpy", c"pitzer_enthalpy",
    c"riedel_enthalpy", c"chen_enthalpy", c"parse_record", c"record_eval",
    c"wagner_temperature", c"wagner36_temperature", c"dippr_100_temperature", c"dippr_101_temperature", c"dippr_102_temperature", c"dippr_104_temperature", c"dippr_105_temperature", c"dippr_106_temperature", c"dippr_107_temperature", c"kay_tc", c"kay_pc", c"kay_omega", c"lorentz_sigma", c"berthelot_epsilon",
}

/// A malformed call or an encoded core failure.
#[derive(Debug)]
pub enum Fault {
    /// Invalid ABI input.
    BadCall(&'static str),
    /// Core error with C parameter positions.
    Core(capi::Fault),
}
struct Args<'a>(&'a [f64]);
impl Args<'_> {
    fn array<T: Float, const N: usize>(&mut self) -> Result<[T; N], Fault> {
        let chunks = self.0.split_first_chunk::<N>();
        let (head, tail) = chunks.ok_or(Fault::BadCall("argument count"))?;
        self.0 = tail;
        Ok(head.map(T::from_f64))
    }
}
macro_rules! take {
    ($args:ident, scalar) => {{
        let [value] = $args.array::<T, 1>()?;
        value
    }};
    ($args:ident, $size:literal) => {
        &$args.array::<T, $size>()?
    };
}
macro_rules! dispatch {
    ($function:ident, $args:ident; $($n:literal => $($f:ident)::+($($p:ident: $kind:tt),*);)*) => {
        match $function {
            $($n => {
                let mut a = Args($args);
                $(let $p = take!(a, $kind);)*
                if !a.0.is_empty() { return Err(Fault::BadCall("argument count")); }
                $($f)::+($($p),*).map(Float::to_f64)
                    .map_err(|e| Fault::Core(capi::fault_of(&e, &[$(&[stringify!($p)]),*])))
            },)*
            _ => Err(Fault::BadCall("function number")),
        }
    };
}
/// Calls a numbered core function; replaces `out` only with a successful result.
/// # Errors
/// Returns `BadCall` for malformed calls or `Core` for property errors. Clears `out` on failure.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT {
        return Err(Fault::BadCall("argument limit"));
    }
    let value = match function {
        0 => {
            let mut key = String::new();
            for &value in args {
                let byte = (0_u8..=127)
                    .find(|&b| f64::from(b).to_bits() == value.to_bits())
                    .ok_or(Fault::BadCall("key must contain ASCII bytes"))?;
                key.push(char::from(byte));
            }
            f64::from(core_api::is_inchikey(&key))
        }
        17 | 69..=71 => {
            let (&count, tail) = args.split_first().ok_or(Fault::BadCall("counts length"))?;
            let n = (0..=tail.len())
                .find(|&n| {
                    f64::from(u32::try_from(n).unwrap_or(u32::MAX)).to_bits() == count.to_bits()
                })
                .ok_or(Fault::BadCall("counts length"))?;
            let (counts, values) = tail.split_at(n);
            let counts: Vec<T> = counts.iter().copied().map(T::from_f64).collect();
            let values: Vec<T> = values.iter().copied().map(T::from_f64).collect();
            let (result, params): (_, &[&[&str]]) = match function {
                69 => (kay_tc(&counts, &values), &[&["x"], &[], &["tc"]]),
                70 => (kay_pc(&counts, &values), &[&["x"], &[], &["pc"]]),
                71 => (kay_omega(&counts, &values), &[&["x"], &[], &["omega"]]),
                _ => (
                    core_api::group_sum(&counts, &values),
                    &[&["counts"], &[], &["values"]],
                ),
            };
            result
                .map_err(|e| Fault::Core(capi::fault_of(&e, params)))?
                .to_f64()
        }
        58 => return parse_line(args, out),
        59 => eval_record::<T>(args)?,
        _ => numeric::<T>(function, args)?,
    };
    out.push(value);
    Ok(())
}

fn numeric<T: Float>(function: u32, args: &[f64]) -> Result<f64, Fault> {
    dispatch!(function, args;
            1 => core_api::cg_tc(sum: scalar);
            2 => core_api::cg_pc(sum: scalar);
            3 => core_api::cg_vc(sum: scalar);
            4 => core_api::cg_tb(sum: scalar);
            5 => core_api::cg_tm(sum: scalar);
            6 => core_api::cg_omega(sum: scalar);
            7 => core_api::rackett_volume(tc: scalar, pc: scalar, zra: scalar, t: scalar);
            8 => core_api::rackett_volume_ref(tc: scalar, zra: scalar, t_ref: scalar, v_ref: scalar, t: scalar);
            9 => core_api::costald_volume(tc: scalar, v_star: scalar, omega: scalar, t: scalar);
            10 => core_api::dippr_100(c: 5, t: scalar);
            11 => core_api::dippr_101(c: 5, t: scalar);
            12 => core_api::dippr_102(c: 4, t: scalar);
            13 => core_api::dippr_104(c: 5, t: scalar);
            14 => core_api::dippr_105(c: 4, t: scalar);
            15 => core_api::dippr_106(c: 5, tc: scalar, t: scalar);
            16 => core_api::dippr_107(c: 5, t: scalar);
            18 => core_api::joback_tb(sum: scalar);
            19 => core_api::joback_tm(sum: scalar);
            20 => core_api::joback_tc(tb: scalar, sum: scalar);
            21 => core_api::joback_pc(atoms: scalar, sum: scalar);
            22 => core_api::joback_vc(sum: scalar);
            23 => core_api::joback_hf(sum: scalar);
            24 => core_api::joback_gf(sum: scalar);
            25 => core_api::joback_hvap(sum: scalar);
            26 => core_api::joback_hfus(sum: scalar);
            27 => core_api::joback_cp(sums: 4, t: scalar);
            28 => core_api::joback_viscosity(mw: scalar, sums: 2, t: scalar);
            29 => core_api::lydersen_tc(tb: scalar, sum: scalar);
            30 => core_api::lydersen_pc(mw: scalar, sum: scalar);
            31 => core_api::lydersen_vc(sum: scalar);
            32 => core_api::nasa7_cp_r(a: 7, t: scalar);
            33 => core_api::nasa7_h_rt(a: 7, t: scalar);
            34 => core_api::nasa7_s_r(a: 7, t: scalar);
            35 => core_api::nasa9_cp_r(a: 9, t: scalar);
            36 => core_api::nasa9_h_rt(a: 9, t: scalar);
            37 => core_api::nasa9_s_r(a: 9, t: scalar);
            38 => core_api::shomate_cp(c: 8, t: scalar);
            39 => core_api::shomate_enthalpy(c: 8, t: scalar);
            40 => core_api::shomate_entropy(c: 8, t: scalar);
            41 => core_api::letsou_stiel_viscosity(tc: scalar, pc: scalar, omega: scalar, mw: scalar, t: scalar);
            42 => core_api::chapman_enskog_viscosity(mw: scalar, sigma: scalar, eps_k: scalar, t: scalar);
            43 => core_api::sato_riedel_conductivity(tc: scalar, tb: scalar, mw: scalar, t: scalar);
            44 => core_api::eucken_conductivity(mw: scalar, cv: scalar, eta: scalar);
            45 => core_api::eucken_modified_conductivity(mw: scalar, cv: scalar, eta: scalar);
            46 => core_api::antoine_pressure(a: scalar, b: scalar, c: scalar, t: scalar);
            47 => core_api::antoine_temperature(a: scalar, b: scalar, c: scalar, p: scalar);
            48 => core_api::wagner_pressure(coef: 4, tc: scalar, pc: scalar, t: scalar);
            49 => core_api::wagner36_pressure(coef: 4, tc: scalar, pc: scalar, t: scalar);
            50 => core_api::lee_kesler_pressure(tc: scalar, pc: scalar, omega: scalar, t: scalar);
            51 => core_api::ambrose_walton_pressure(tc: scalar, pc: scalar, omega: scalar, t: scalar);
            52 => core_api::acentric_factor(pc: scalar, psat: scalar);
            53 => core_api::lee_kesler_acentric(tc: scalar, pc: scalar, tb: scalar);
            54 => core_api::watson_enthalpy(tc: scalar, t_ref: scalar, h_ref: scalar, n: scalar, t: scalar);
            55 => core_api::pitzer_enthalpy(tc: scalar, omega: scalar, t: scalar);
            56 => core_api::riedel_enthalpy(tc: scalar, pc: scalar, tb: scalar);
            57 => core_api::chen_enthalpy(tc: scalar, pc: scalar, tb: scalar);
            60 => core_api::inverse::wagner_temperature(coef: 4, tc: scalar, pc: scalar, p: scalar, t_lo: scalar, t_hi: scalar);
            61 => core_api::inverse::wagner36_temperature(coef: 4, tc: scalar, pc: scalar, p: scalar, t_lo: scalar, t_hi: scalar);
            62 => core_api::inverse::dippr_100_temperature(c: 5, y: scalar, t_lo: scalar, t_hi: scalar);
            63 => core_api::inverse::dippr_101_temperature(c: 5, y: scalar, t_lo: scalar, t_hi: scalar);
            64 => core_api::inverse::dippr_102_temperature(c: 4, y: scalar, t_lo: scalar, t_hi: scalar);
            65 => core_api::inverse::dippr_104_temperature(c: 5, y: scalar, t_lo: scalar, t_hi: scalar);
            66 => core_api::inverse::dippr_105_temperature(c: 4, y: scalar, t_lo: scalar, t_hi: scalar);
            67 => core_api::inverse::dippr_106_temperature(c: 5, tc: scalar, y: scalar, t_lo: scalar, t_hi: scalar);
            68 => core_api::inverse::dippr_107_temperature(c: 5, y: scalar, t_lo: scalar, t_hi: scalar);
            72 => core_api::mixture::lorentz_sigma(sigma_i: scalar, sigma_j: scalar);
            73 => core_api::mixture::berthelot_epsilon(eps_i: scalar, eps_j: scalar, k_ij: scalar);
    )
}

const FORMS: [core_api::loader::Form; 12] = {
    use core_api::loader::Form;
    [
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
    ]
};
fn parse_line(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let bytes: Result<Vec<_>, _> = args
        .iter()
        .map(|&value| {
            (0_u8..=255)
                .find(|&b| f64::from(b).to_bits() == value.to_bits())
                .ok_or(Fault::BadCall("line must contain bytes"))
        })
        .collect();
    let bytes = bytes?;
    let bad_utf8 = core_api::Error::InvalidInput {
        name: "line",
        reason: "must be UTF-8",
    };
    let text = core::str::from_utf8(&bytes)
        .map_err(|_| Fault::Core(capi::fault_of(&bad_utf8, &[&["line"]])))?;
    let parsed = core_api::parse_record(text)
        .map_err(|e| Fault::Core(capi::fault_of(&e, &[&["line"], &["line_len"]])))?;
    if let Some(r) = parsed {
        let form = FORMS
            .iter()
            .position(|&f| f == r.form)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or(Fault::BadCall("form"))?;
        let count = u32::try_from(r.count).map_err(|_| Fault::BadCall("count"))?;
        out.extend([1.0, f64::from(form), f64::from(count), r.tmin, r.tmax]);
        out.extend(r.coefficients);
    } else {
        out.resize(13, 0.0);
    }
    Ok(())
}
fn eval_record<T: Float>(args: &[f64]) -> Result<f64, Fault> {
    let (&t, head) = args.split_last().ok_or(Fault::BadCall("argument count"))?;
    let record = record_of(head)?;
    core_api::record_eval(&record, T::from_f64(t))
        .map(Float::to_f64)
        .map_err(|e| Fault::Core(capi::fault_of(&e, &[&["record"], &["t"]])))
}
fn record_of(args: &[f64]) -> Result<core_api::loader::Record<'static>, Fault> {
    let &[present, form, count, tmin, tmax, a, b, c, d, e, f, g, h] = args else {
        return Err(Fault::BadCall("argument count"));
    };
    if present.to_bits() != 1.0_f64.to_bits() {
        return Err(Fault::Core(capi::fault_of(
            &core_api::Error::InvalidInput {
                name: "record",
                reason: "must hold a parsed record",
            },
            &[&["record"]],
        )));
    }
    let form = FORMS
        .iter()
        .zip(0_u32..)
        .find(|&(_, n)| f64::from(n).to_bits() == form.to_bits())
        .map(|(&form, _)| form)
        .ok_or(Fault::BadCall("form code"))?;
    let count = (0_u32..=8)
        .find(|&n| f64::from(n).to_bits() == count.to_bits())
        .and_then(|n| usize::try_from(n).ok())
        .ok_or(Fault::BadCall("coefficient count"))?;
    let compound = core_api::Compound::new("record", None, None)
        .map_err(|e| Fault::Core(capi::fault_of(&e, &[&["record"], &["t"]])))?;
    Ok(core_api::loader::Record {
        compound,
        property: "",
        form,
        count,
        tmin,
        tmax,
        coefficients: [a, b, c, d, e, f, g, h],
    })
}

macro_rules! propagate_table {
    ($function:ident, $args:ident, $out:ident; $($n:literal => $($f:ident)::+[$size:literal]($($p:ident),*);)*) => {
        match $function {
            $($n => {
                let names: &[&str] = &[$(stringify!($p)),*];
                let (x, u, r) = split_propagate::<T, $size>($args)?;
                let result = $($f)::+(x, u, r.as_ref());
                put_propagated(result, names, $out)
            },)*
            _ => Err(Fault::BadCall("function number")),
        }
    };
}
type Split<T, const N: usize> = ([T; N], [T; N], Option<[[T; N]; N]>);
fn split_propagate<T: Float, const N: usize>(args: &[f64]) -> Result<Split<T, N>, Fault> {
    let bad = Fault::BadCall("argument count");
    let xs = args.get(..N).ok_or(Fault::BadCall("argument count"))?;
    let us = args.get(N..2 * N).ok_or(Fault::BadCall("argument count"))?;
    let rest = args.get(2 * N..).ok_or(bad)?;
    let x = core::array::from_fn(|i| T::from_f64(xs.get(i).copied().unwrap_or(0.0)));
    let u = core::array::from_fn(|i| T::from_f64(us.get(i).copied().unwrap_or(0.0)));
    let r = if rest.is_empty() {
        None
    } else if rest.len() == N * N {
        Some(core::array::from_fn(|i| {
            core::array::from_fn(|j| T::from_f64(rest.get(i * N + j).copied().unwrap_or(0.0)))
        }))
    } else {
        return Err(Fault::BadCall("argument count"));
    };
    Ok((x, u, r))
}
fn put_propagated<T: Float, const N: usize>(
    result: Result<core_api::uncertain::Propagated<T, N>, core_api::uncertain::UncertainError>,
    names: &[&str],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let p = result.map_err(|e| Fault::Core(capi::uncertain_fault(e, names)))?;
    let warning = p.output.warning.map_or(0.0, |w| {
        names
            .iter()
            .zip(1_u32..)
            .find(|(n, _)| **n == w.input)
            .map_or(0.0, |(_, k)| f64::from(k))
    });
    out.extend([p.output.value.to_f64(), p.output.std_dev.to_f64(), warning]);
    out.extend(p.gradient.iter().map(|g| g.to_f64()));
    Ok(())
}
/// Propagates uncertainty through a numbered scalar function.
///
/// `args` holds the values, the standard deviations and optionally the row-major correlation
/// matrix (record function 59: the 13 record numbers first). `out` receives the value, the
/// standard deviation, the 1-based position of the input named by a `near_limit` warning (0
/// for none) and the full gradient.
/// # Errors
/// `BadCall` for a malformed call, `Core` for an input or uncertainty failure. Clears `out`.
pub fn propagate<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use core_api::constantinou_gani as cg;
    use core_api::{density, joback, lydersen, mixture, transport, vapor, vapor_cs, vaporization};
    out.clear();
    if args.len() > LIMIT {
        return Err(Fault::BadCall("argument limit"));
    }
    if function == 59 {
        let (head, tail) = args
            .split_at_checked(13)
            .ok_or(Fault::BadCall("argument count"))?;
        let record = record_of(head)?;
        let (x, u, r) = split_propagate::<T, 1>(tail)?;
        let result = core_api::record_eval_propagate(&record, x, u, r.as_ref());
        return put_propagated(result, &["t"], out);
    }
    propagate_table!(function, args, out;
        1 => cg::cg_tc_propagate[1](sum);
        2 => cg::cg_pc_propagate[1](sum);
        3 => cg::cg_vc_propagate[1](sum);
        4 => cg::cg_tb_propagate[1](sum);
        5 => cg::cg_tm_propagate[1](sum);
        6 => cg::cg_omega_propagate[1](sum);
        7 => density::rackett_volume_propagate[4](tc, pc, zra, t);
        8 => density::rackett_volume_ref_propagate[5](tc, zra, t_ref, v_ref, t);
        9 => density::costald_volume_propagate[4](tc, v_star, omega, t);
        18 => joback::joback_tb_propagate[1](sum);
        19 => joback::joback_tm_propagate[1](sum);
        20 => joback::joback_tc_propagate[2](tb, sum);
        21 => joback::joback_pc_propagate[2](atoms, sum);
        22 => joback::joback_vc_propagate[1](sum);
        23 => joback::joback_hf_propagate[1](sum);
        24 => joback::joback_gf_propagate[1](sum);
        25 => joback::joback_hvap_propagate[1](sum);
        26 => joback::joback_hfus_propagate[1](sum);
        29 => lydersen::lydersen_tc_propagate[2](tb, sum);
        30 => lydersen::lydersen_pc_propagate[2](mw, sum);
        31 => lydersen::lydersen_vc_propagate[1](sum);
        41 => transport::letsou_stiel_viscosity_propagate[5](tc, pc, omega, mw, t);
        42 => transport::chapman_enskog_viscosity_propagate[4](mw, sigma, eps_k, t);
        43 => transport::sato_riedel_conductivity_propagate[4](tc, tb, mw, t);
        44 => transport::eucken_conductivity_propagate[3](mw, cv, eta);
        45 => transport::eucken_modified_conductivity_propagate[3](mw, cv, eta);
        46 => vapor::antoine_pressure_propagate[4](a, b, c, t);
        47 => vapor::antoine_temperature_propagate[4](a, b, c, p);
        50 => vapor_cs::lee_kesler_pressure_propagate[4](tc, pc, omega, t);
        51 => vapor_cs::ambrose_walton_pressure_propagate[4](tc, pc, omega, t);
        52 => vapor_cs::acentric_factor_propagate[2](pc, psat);
        53 => vapor_cs::lee_kesler_acentric_propagate[3](tc, pc, tb);
        54 => vaporization::watson_enthalpy_propagate[5](tc, t_ref, h_ref, n, t);
        55 => vaporization::pitzer_enthalpy_propagate[3](tc, omega, t);
        56 => vaporization::riedel_enthalpy_propagate[3](tc, pc, tb);
        57 => vaporization::chen_enthalpy_propagate[3](tc, pc, tb);
        72 => mixture::lorentz_sigma_propagate[2](sigma_i, sigma_j);
        73 => mixture::berthelot_epsilon_propagate[3](eps_i, eps_j, k_ij);
    )
}
fn run_propagate<T: Float>(function: u32) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.rejected {
            state.out.clear();
            return RM_CHEMPROPS_WASM_BAD_CALL;
        }
        let State { args, out, .. } = &mut *state;
        let result = propagate::<T>(function, args, out);
        if result.is_err() {
            out.clear();
        }
        state.detail = match result {
            Ok(()) => RmChempropsErrorDetail::default(),
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(_)) => RmChempropsErrorDetail {
                code: RM_CHEMPROPS_WASM_BAD_CALL,
                ..RmChempropsErrorDetail::default()
            },
        };
        state.detail.code
    })
}

#[derive(Default)]
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmChempropsErrorDetail,
    rejected: bool,
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.rejected {
            state.out.clear();
            return RM_CHEMPROPS_WASM_BAD_CALL;
        }
        let State { args, out, .. } = &mut *state;
        let result = call::<T>(function, args, out);
        state.detail = match result {
            Ok(()) => RmChempropsErrorDetail::default(),
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(_)) => RmChempropsErrorDetail {
                code: RM_CHEMPROPS_WASM_BAD_CALL,
                ..RmChempropsErrorDetail::default()
            },
        };
        state.detail.code
    })
}
fn address<T>(p: *const T) -> u32 {
    let bytes = (p as usize).to_le_bytes();
    let [a, b, c, d, ..] = bytes;
    u32::from_le_bytes([a, b, c, d])
}
/// Resizes the f64 argument buffer and returns its linear-memory address, or zero if too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_chemprops_wasm_args(count: u32) -> u32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.out.clear();
        s.detail = RmChempropsErrorDetail::default();
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        s.rejected = n > LIMIT;
        if s.rejected {
            s.detail.code = RM_CHEMPROPS_WASM_BAD_CALL;
            return 0;
        }
        s.args.resize(n, 0.0);
        address(s.args.as_ptr())
    })
}
macro_rules! export {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty = $body:expr;)*) => {$(
        /// WebAssembly ABI entry point; see docs/wasm.md for call order and lifetime rules.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    )*};
}
export! {
    rm_chemprops_wasm_call(function: u32) -> i32 = run::<f64>(function);
    rm_chemprops_wasm_call_f32(function: u32) -> i32 = run::<f32>(function);
    rm_chemprops_wasm_propagate(function: u32) -> i32 = run_propagate::<f64>(function);
    rm_chemprops_wasm_propagate_f32(function: u32) -> i32 = run_propagate::<f32>(function);
    rm_chemprops_wasm_result_ptr() -> u32 = STATE.with(|s| address(s.borrow().out.as_ptr()));
    rm_chemprops_wasm_result_len() -> u32 = STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0));
    rm_chemprops_wasm_error_ptr() -> u32 = STATE.with(|s| address(&raw const s.borrow().detail));
    rm_chemprops_wasm_function_count() -> u32 = 74;
    rm_chemprops_wasm_function_name(function: u32) -> u32 = FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0, |s| address(s.as_ptr()));
    rm_chemprops_wasm_status_name(status: i32) -> u32 = if status == RM_CHEMPROPS_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_chemprops_error_kind_name(status)) };
    rm_chemprops_wasm_version() -> u32 = address(capi::rm_chemprops_version());
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn given_wrong_call_when_run_then_bad_call_and_no_results() {
        STATE.with(|s| s.borrow_mut().out.push(42.0));
        error(u32::MAX, &[], 100, "");
        error(29, &[], 100, "");
        error(1, &[], 100, "");
        error(1, &[2.0, 3.0], 100, "");
        error(17, &[-1.0], 100, "");
        error(17, &[0.5], 100, "");
        error(17, &[f64::NAN], 100, "");
        error(0, &[256.0], 100, "");
        assert_eq!(rm_chemprops_wasm_args(16_777_217), 0);
        assert_eq!(rm_chemprops_wasm_call(0), 100);
        rm_chemprops_wasm_args(0);
        assert_eq!(rm_chemprops_wasm_call_f32(0), 0);
        assert_eq!(rm_chemprops_wasm_result_len(), 1);
        STATE.with(|s| assert_eq!(s.borrow().detail, RmChempropsErrorDetail::default()));
    }

    #[test]
    fn given_new_functions_when_wrong_count_then_bad_call_and_no_results() {
        for n in (29..=73).filter(|&n| n != 58 && !(69..=71).contains(&n)) {
            error(n, &[1.0; 20], 100, "");
            error(n, &[], 100, "");
        }
        error(58, &[256.0], 100, "");
    }
    #[test]
    fn given_loader_line_when_parsed_and_evaluated_then_core_bits() {
        let line = "example;;;cp;dippr100;200.1;400.1;2.1 0.51 0 0 0";
        let args: Vec<_> = line.bytes().map(f64::from).collect();
        let r = core_api::parse_record(line).unwrap().unwrap();
        let mut expected = vec![1.0, 3.0, 5.0, r.tmin, r.tmax];
        expected.extend(r.coefficients);
        for is_f32 in [false, true] {
            let mut out = Vec::new();
            if is_f32 {
                call::<f32>(58, &args, &mut out).unwrap();
            } else {
                call::<f64>(58, &args, &mut out).unwrap();
            }
            assert_eq!(out, expected);
            let mut record = out;
            record.push(300.1);
            let value = if is_f32 {
                core_api::record_eval(&r, <f32 as Float>::from_f64(300.1))
                    .unwrap()
                    .to_f64()
            } else {
                core_api::record_eval(&r, 300.1_f64).unwrap()
            };
            let mut result = Vec::new();
            if is_f32 {
                call::<f32>(59, &record, &mut result).unwrap();
            } else {
                call::<f64>(59, &record, &mut result).unwrap();
            }
            assert_eq!(result[0].to_bits(), value.to_bits());
        }
        error(
            59,
            &[
                1.0, 3.0, 5.0, 200.1, 400.1, 2.1, 0.51, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 100.0,
            ],
            513,
            "t",
        );
    }
    #[test]
    fn given_loader_edge_inputs_when_called_then_encoding_and_errors() {
        for line in ["", "  # comment", "   "] {
            let args: Vec<_> = line.bytes().map(f64::from).collect();
            for run in [run::<f64>, run::<f32>] {
                STATE.with(|s| s.borrow_mut().args = args.clone());
                assert_eq!(run(58), 0);
                STATE.with(|s| assert_eq!(s.borrow().out, vec![0.0; 13]));
            }
        }
        for bad in [f64::NAN, f64::INFINITY, -1.0, 0.5, -0.0] {
            error(58, &[bad], 100, "");
        }
        error(58, &[255.0], 257, "line");
        error(59, &[0.0; 14], 257, "record");
        let mut args = [1.0; 14];
        for bad in [f64::NAN, 0.5, -1.0, 12.0] {
            args[1] = bad;
            error(59, &args, 100, "");
        }
        args[1] = 0.0;
        for bad in [f64::NAN, 0.5, -1.0, 9.0] {
            args[2] = bad;
            error(59, &args, 100, "");
        }
    }
    #[test]
    fn given_each_loader_form_when_round_tripped_then_core_bits() {
        let forms = [
            ("antoine", "8.1 1500.1 -20.1"),
            ("wagner25", "-7.1 1.1 -2.1 -3.1 640.1 3200000"),
            ("wagner36", "-7.1 1.1 -2.1 -3.1 640.1 3200000"),
            ("dippr100", "2.1 0.51 0 0 0"),
            ("dippr101", "1.1 0.02 0.003 0 1.1"),
            ("dippr102", "1.1 0.02 0.003 0.004"),
            ("dippr104", "1.1 0.02 0.003 0.004 0.005"),
            ("dippr105", "1.1 0.27 600.1 0.004"),
            ("dippr106", "1.1 0.02 0.003 0.004 0.005 600.1"),
            ("dippr107", "1.1 0.02 0.003 0.004 0.005"),
            ("nasa7", "1.1 0.002 0.00003 0 0 0 0"),
            ("shomate", "1.1 0.002 0.00003 0 0 0 0 0"),
        ];
        for ((form, coefficients), number) in forms.into_iter().zip(0_u32..) {
            let line = format!("exämple;;;property;{form};200.1;400.1;{coefficients}");
            let r = core_api::parse_record(&line).unwrap().unwrap();
            let args: Vec<_> = line.bytes().map(f64::from).collect();
            for is_f32 in [false, true] {
                let mut record = Vec::new();
                if is_f32 {
                    call::<f32>(58, &args, &mut record).unwrap();
                } else {
                    call::<f64>(58, &args, &mut record).unwrap();
                }
                let mut expected = vec![
                    1.0,
                    f64::from(number),
                    f64::from(u32::try_from(r.count).unwrap()),
                    r.tmin,
                    r.tmax,
                ];
                expected.extend(r.coefficients);
                assert_eq!(record, expected);
                record.push(300.1);
                let mut out = Vec::new();
                let expected = if is_f32 {
                    call::<f32>(59, &record, &mut out).unwrap();
                    core_api::record_eval(&r, <f32 as Float>::from_f64(300.1))
                        .unwrap()
                        .to_f64()
                } else {
                    call::<f64>(59, &record, &mut out).unwrap();
                    core_api::record_eval(&r, 300.1_f64).unwrap()
                };
                assert_eq!(out[0].to_bits(), expected.to_bits());
            }
        }
    }
    fn compare<T: Float>(n: u32, args: &[f64], expected: Result<T, core_api::Error>) {
        let mut out = Vec::new();
        call::<T>(n, args, &mut out).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].to_bits(), expected.unwrap().to_f64().to_bits());
    }
    macro_rules! cases {
        ($($n:literal => $f:ident($($arg:expr),*) = $flat:expr;)*) => {$(
            #[test]
            fn $f() {
                compare($n, &$flat, core_api::$f::<f64>($($arg),*));
                compare($n, &$flat, core_api::$f::<f32>($($arg),*));
            }
        )*};
    }
    cases! {
            1 => cg_tc(2.123) = [2.123];
            2 => cg_pc(2.123) = [2.123];
            3 => cg_vc(2.123) = [2.123];
            4 => cg_tb(2.123) = [2.123];
            5 => cg_tm(2.123) = [2.123];
            6 => cg_omega(2.123) = [2.123];
            7 => rackett_volume(640.1, 3.2e6, 0.27, 320.1) = [640.1, 3.2e6, 0.27, 320.1];
            8 => rackett_volume_ref(640.1, 0.27, 310.1, 0.0001, 320.1) = [640.1, 0.27, 310.1, 0.0001, 320.1];
            9 => costald_volume(640.1, 0.0001, 0.23, 320.1) = [640.1, 0.0001, 0.23, 320.1];
            10 => dippr_100(&[1.1, 0.02, 0.003, 0.0, 0.0], 300.1) = [1.1, 0.02, 0.003, 0.0, 0.0, 300.1];
            11 => dippr_101(&[1.1, 0.02, 0.003, 0.0, 1.1], 300.1) = [1.1, 0.02, 0.003, 0.0, 1.1, 300.1];
            12 => dippr_102(&[1.1, 0.02, 0.003, 0.004], 300.1) = [1.1, 0.02, 0.003, 0.004, 300.1];
            13 => dippr_104(&[1.1, 0.02, 0.003, 0.004, 0.005], 300.1) = [1.1, 0.02, 0.003, 0.004, 0.005, 300.1];
            14 => dippr_105(&[1.1, 0.27, 600.1, 0.004], 300.1) = [1.1, 0.27, 600.1, 0.004, 300.1];
            15 => dippr_106(&[1.1, 0.02, 0.003, 0.004, 0.005], 600.1, 300.1) = [1.1, 0.02, 0.003, 0.004, 0.005, 600.1, 300.1];
            16 => dippr_107(&[1.1, 0.02, 0.003, 0.004, 0.005], 300.1) = [1.1, 0.02, 0.003, 0.004, 0.005, 300.1];
            17 => group_sum(&[2.1, 3.1], &[0.23, 0.31]) = [2.0, 2.1, 3.1, 0.23, 0.31];
            18 => joback_tb(2.123) = [2.123];
            19 => joback_tm(2.123) = [2.123];
            20 => joback_tc(300.1, 0.123) = [300.1, 0.123];
            21 => joback_pc(12.1, 0.01) = [12.1, 0.01];
            22 => joback_vc(2.123) = [2.123];
            23 => joback_hf(2.123) = [2.123];
            24 => joback_gf(2.123) = [2.123];
            25 => joback_hvap(2.123) = [2.123];
            26 => joback_hfus(2.123) = [2.123];
            27 => joback_cp(&[30.1, 0.21, 0.003, 0.0004], 300.1) = [30.1, 0.21, 0.003, 0.0004, 300.1];
            28 => joback_viscosity(44.1, &[500.1, -10.1], 300.1) = [44.1, 500.1, -10.1, 300.1];
    }
    cases! {
            32 => nasa7_cp_r(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 300.1];
            33 => nasa7_h_rt(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 300.1];
            34 => nasa7_s_r(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 300.1];
            35 => nasa9_cp_r(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 300.1];
            36 => nasa9_h_rt(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 300.1];
            37 => nasa9_s_r(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 300.1];
            38 => shomate_cp(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 300.1];
            39 => shomate_enthalpy(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 300.1];
            40 => shomate_entropy(&[1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0], 300.1) = [1.1, 0.002, 0.00003, 0.0, 0.0, 0.0, 0.0, 0.0, 300.1];
            29 => lydersen_tc(300.1, 0.123) = [300.1, 0.123];
            30 => lydersen_pc(44.1, 0.12) = [44.1, 0.12];
            31 => lydersen_vc(2.123) = [2.123];
            41 => letsou_stiel_viscosity(640.1, 3.2e6, 0.23, 44.1, 500.1) = [640.1, 3.2e6, 0.23, 44.1, 500.1];
            42 => chapman_enskog_viscosity(44.1, 3.7, 200.1, 300.1) = [44.1, 3.7, 200.1, 300.1];
            43 => sato_riedel_conductivity(640.1, 350.1, 44.1, 300.1) = [640.1, 350.1, 44.1, 300.1];
            44 => eucken_conductivity(44.1, 30.1, 0.00001) = [44.1, 30.1, 0.00001];
            45 => eucken_modified_conductivity(44.1, 30.1, 0.00001) = [44.1, 30.1, 0.00001];
            46 => antoine_pressure(8.1, 1500.1, -20.1, 300.1) = [8.1, 1500.1, -20.1, 300.1];
            47 => antoine_temperature(8.1, 1500.1, -20.1, 1000.1) = [8.1, 1500.1, -20.1, 1000.1];
            50 => lee_kesler_pressure(640.1, 3.2e6, 0.23, 300.1) = [640.1, 3.2e6, 0.23, 300.1];
            51 => ambrose_walton_pressure(640.1, 3.2e6, 0.23, 300.1) = [640.1, 3.2e6, 0.23, 300.1];
            52 => acentric_factor(3.2e6, 10000.1) = [3.2e6, 10000.1];
            53 => lee_kesler_acentric(640.1, 3.2e6, 350.1) = [640.1, 3.2e6, 350.1];
            54 => watson_enthalpy(640.1, 350.1, 30000.1, 0.38, 400.1) = [640.1, 350.1, 30000.1, 0.38, 400.1];
            55 => pitzer_enthalpy(640.1, 0.23, 300.1) = [640.1, 0.23, 300.1];
            56 => riedel_enthalpy(640.1, 3.2e6, 350.1) = [640.1, 3.2e6, 350.1];
            57 => chen_enthalpy(640.1, 3.2e6, 350.1) = [640.1, 3.2e6, 350.1];
            48 => wagner_pressure(&[-7.1, 1.1, -2.1, -3.1], 640.1, 3.2e6, 300.1) = [-7.1, 1.1, -2.1, -3.1, 640.1, 3.2e6, 300.1];
            49 => wagner36_pressure(&[-7.1, 1.1, -2.1, -3.1], 640.1, 3.2e6, 300.1) = [-7.1, 1.1, -2.1, -3.1, 640.1, 3.2e6, 300.1];
    }
    #[test]
    fn given_key_when_dispatched_then_core_boolean() {
        let key = "AAAAAAAAAAAAAA-BBBBBBBBBB-N";
        let args: Vec<_> = key.bytes().map(f64::from).collect();
        let mut out = Vec::new();
        call::<f64>(0, &args, &mut out).unwrap();
        assert_eq!(out, vec![f64::from(core_api::is_inchikey(key))]);
        call::<f32>(0, &args, &mut out).unwrap();
        assert_eq!(out, vec![1.0]);
    }
    fn error(function: u32, args: &[f64], code: i32, field: &str) {
        for run in [run::<f64>, run::<f32>] {
            STATE.with(|s| s.borrow_mut().args = args.to_vec());
            assert_eq!(run(function), code);
            STATE.with(|s| {
                let s = s.borrow();
                assert_eq!(s.out, Vec::<f64>::new());
                assert_eq!(s.detail.code, code);
                for (actual, expected) in s.detail.field.iter().zip(field.bytes().chain([0])) {
                    assert_eq!(actual.to_ne_bytes()[0], expected);
                }
            });
        }
    }
    #[test]
    fn given_module_errors_when_run_then_c_code_and_field() {
        error(1, &[0.0], 257, "sum");
        error(1, &[0.5], 2, "");
        error(7, &[0.0; 4], 257, "tc");
        error(10, &[0.0; 6], 513, "t");
        error(17, &[1.0, -1.0, 2.0], 257, "counts");
        error(17, &[1.0, 1.0], 769, "values");
        error(18, &[f64::NAN], 257, "sum");
        error(29, &[0.0, 0.1], 257, "tb");
        error(32, &[0.0; 8], 513, "t");
        error(41, &[0.0; 5], 257, "tc");
        error(46, &[f64::NAN, 1.0, 1.0, 1.0], 257, "a");
        error(50, &[0.0; 4], 257, "tc");
        error(54, &[0.0; 5], 257, "tc");
        error(58, &[120.0], 1, "fields");
    }
    #[test]
    fn given_expansion_when_numbered_then_existing_numbers_stay_and_new_names_follow() {
        assert_eq!(FUNCTION_NAMES.len(), 74);
        assert_eq!(FUNCTION_NAMES[59], c"record_eval");
        assert_eq!(FUNCTION_NAMES[60], c"wagner_temperature");
        assert_eq!(FUNCTION_NAMES[73], c"berthelot_epsilon");
    }
    #[test]
    fn given_c_exports_when_numbered_then_names_match() {
        let exports = include_str!("../../capi/src/lib.rs")
            .lines()
            .filter(|s| s.starts_with("export!("));
        assert_eq!(exports.clone().count(), FUNCTION_NAMES.len());
        for (name, line) in FUNCTION_NAMES.iter().zip(exports) {
            let expected = line.split(", rm_chemprops_").nth(1).unwrap();
            assert_eq!(name.to_str().unwrap(), expected.split(',').next().unwrap());
        }
    }
}
