//! Numbered WebAssembly calls with caller-owned linear-memory buffers.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_chem_props::{self as core_api, Float};
use ricemath_chem_props_capi::{self as capi, RmChempropsErrorDetail};
/// Invalid call number, shape, or buffer size.
pub const RM_CHEMPROPS_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
macro_rules! names {
    ($($name:literal),* $(,)?) => {
        /// Stable function numbers, in C export declaration order.
        pub const FUNCTION_NAMES: [&CStr; 60] = [$($name),*];
    };
}
names! {
    c"is_inchikey", c"cg_tc", c"cg_pc", c"cg_vc",
    c"cg_tb", c"cg_tm", c"cg_omega", c"rackett_volume",
    c"rackett_volume_ref", c"costald_volume", c"dippr_100", c"dippr_101",
    c"dippr_102", c"dippr_104", c"dippr_105", c"dippr_106",
    c"dippr_107", c"group_sum", c"joback_tb", c"joback_tm",
    c"joback_tc", c"joback_pc", c"joback_vc", c"joback_hf",
    c"joback_gf", c"joback_hvap", c"joback_hfus", c"joback_cp",
    c"joback_viscosity", c"lydersen_tc", c"lydersen_pc", c"lydersen_vc",
    c"nasa7_cp_r", c"nasa7_h_rt", c"nasa7_s_r", c"nasa9_cp_r",
    c"nasa9_h_rt", c"nasa9_s_r", c"shomate_cp", c"shomate_enthalpy",
    c"shomate_entropy", c"letsou_stiel_viscosity", c"chapman_enskog_viscosity", c"sato_riedel_conductivity",
    c"eucken_conductivity", c"eucken_modified_conductivity", c"antoine_pressure", c"antoine_temperature",
    c"wagner_pressure", c"wagner36_pressure", c"lee_kesler_pressure", c"ambrose_walton_pressure",
    c"acentric_factor", c"lee_kesler_acentric", c"watson_enthalpy", c"pitzer_enthalpy",
    c"riedel_enthalpy", c"chen_enthalpy", c"parse_record", c"record_eval",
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
        let (head, tail) = self
            .0
            .split_first_chunk::<N>()
            .ok_or(Fault::BadCall("argument count"))?;
        self.0 = tail;
        Ok(head.map(T::from_f64))
    }
    fn scalar<T: Float>(&mut self) -> Result<T, Fault> {
        let [value] = self.array()?;
        Ok(value)
    }
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Fault::BadCall("argument count"))
        }
    }
}
macro_rules! take {
    ($args:ident, scalar) => {
        $args.scalar::<T>()?
    };
    ($args:ident, $size:literal) => {
        &$args.array::<T, $size>()?
    };
}
macro_rules! dispatch {
    ($function:ident, $args:ident; $($n:literal => $f:ident($($p:ident: $kind:tt),*);)*) => {
        match $function {
            $($n => {
                let mut a = Args($args);
                $(let $p = take!(a, $kind);)*
                a.end()?;
                core_api::$f($($p),*).map(Float::to_f64)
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
        17 => {
            let (&count, tail) = args.split_first().ok_or(Fault::BadCall("counts length"))?;
            let n = (0..=tail.len())
                .find(|&n| {
                    f64::from(u32::try_from(n).unwrap_or(u32::MAX)).to_bits() == count.to_bits()
                })
                .ok_or(Fault::BadCall("counts length"))?;
            let (counts, values) = tail.split_at(n);
            let counts: Vec<T> = counts.iter().copied().map(T::from_f64).collect();
            let values: Vec<T> = values.iter().copied().map(T::from_f64).collect();
            core_api::group_sum(&counts, &values)
                .map_err(|e| Fault::Core(capi::fault_of(&e, &[&["counts"], &[], &["values"]])))?
                .to_f64()
        }
        _ => dispatch!(function, args;
            1 => cg_tc(sum: scalar);
            2 => cg_pc(sum: scalar);
            3 => cg_vc(sum: scalar);
            4 => cg_tb(sum: scalar);
            5 => cg_tm(sum: scalar);
            6 => cg_omega(sum: scalar);
            7 => rackett_volume(tc: scalar, pc: scalar, zra: scalar, t: scalar);
            8 => rackett_volume_ref(tc: scalar, zra: scalar, t_ref: scalar, v_ref: scalar, t: scalar);
            9 => costald_volume(tc: scalar, v_star: scalar, omega: scalar, t: scalar);
            10 => dippr_100(c: 5, t: scalar);
            11 => dippr_101(c: 5, t: scalar);
            12 => dippr_102(c: 4, t: scalar);
            13 => dippr_104(c: 5, t: scalar);
            14 => dippr_105(c: 4, t: scalar);
            15 => dippr_106(c: 5, tc: scalar, t: scalar);
            16 => dippr_107(c: 5, t: scalar);
            18 => joback_tb(sum: scalar);
            19 => joback_tm(sum: scalar);
            20 => joback_tc(tb: scalar, sum: scalar);
            21 => joback_pc(atoms: scalar, sum: scalar);
            22 => joback_vc(sum: scalar);
            23 => joback_hf(sum: scalar);
            24 => joback_gf(sum: scalar);
            25 => joback_hvap(sum: scalar);
            26 => joback_hfus(sum: scalar);
            27 => joback_cp(sums: 4, t: scalar);
            28 => joback_viscosity(mw: scalar, sums: 2, t: scalar);
        )?,
    };
    out.push(value);
    Ok(())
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
        let State {
            args,
            out,
            detail,
            rejected,
        } = &mut *state.borrow_mut();
        let result = if *rejected {
            out.clear();
            Err(Fault::BadCall("argument limit"))
        } else {
            call::<T>(function, args, out)
        };
        *detail = match result {
            Ok(()) => RmChempropsErrorDetail::default(),
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(reason)) => {
                let mut d = RmChempropsErrorDetail {
                    code: RM_CHEMPROPS_WASM_BAD_CALL,
                    ..RmChempropsErrorDetail::default()
                };
                for (slot, byte) in d.reason.iter_mut().zip(reason.bytes()) {
                    *slot = core::ffi::c_char::from_ne_bytes([byte]);
                }
                d
            }
        };
        detail.code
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
    rm_chemprops_wasm_result_ptr() -> u32 = STATE.with(|s| address(s.borrow().out.as_ptr()));
    rm_chemprops_wasm_result_len() -> u32 = STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0));
    rm_chemprops_wasm_error_ptr() -> u32 = STATE.with(|s| address(&raw const s.borrow().detail));
    rm_chemprops_wasm_function_count() -> u32 = 60;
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
        assert_eq!(run::<f64>(u32::MAX), 100);
        STATE.with(|s| assert_eq!(s.borrow().out, Vec::<f64>::new()));
        assert_eq!(run::<f32>(1), 100);
        assert_eq!(FUNCTION_NAMES.len(), 60);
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
    #[test]
    fn given_module_errors_when_run_then_c_code_and_field() {
        for (function, args, code, field) in [
            (1, vec![0.0], 257, "sum"),
            (7, vec![0.0; 4], 257, "tc"),
            (10, vec![0.0; 6], 513, "t"),
            (17, vec![1.0, -1.0, 2.0], 257, "counts"),
            (18, vec![f64::NAN], 257, "sum"),
        ] {
            for run in [run::<f64>, run::<f32>] {
                STATE.with(|s| {
                    s.borrow_mut().args = args.clone();
                });
                assert_eq!(run(function), code);
                STATE.with(|s| {
                    let s = s.borrow();
                    assert_eq!(s.out, Vec::<f64>::new());
                    assert_eq!(s.detail.code, code);
                    let text: Vec<_> = s
                        .detail
                        .field
                        .iter()
                        .take_while(|&&b| b != 0)
                        .map(|b| b.to_ne_bytes()[0])
                        .collect();
                    assert_eq!(text, field.as_bytes());
                });
            }
        }
    }
    #[test]
    fn given_c_exports_when_numbered_then_names_match() {
        let exports = include_str!("../../capi/src/lib.rs")
            .lines()
            .filter(|s| s.starts_with("export!("));
        assert_eq!(exports.clone().count(), FUNCTION_NAMES.len());
        for (name, line) in FUNCTION_NAMES.iter().zip(exports) {
            let expected = line
                .split("rm_chemprops_")
                .nth(1)
                .unwrap()
                .split(',')
                .next()
                .unwrap();
            assert_eq!(name.to_str().unwrap(), expected);
        }
    }
}
