//! Stateless C boundary for chemical property functions.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_chem_props::loader::{Form, Record};
use ricemath_chem_props::uncertain::{Measured, Propagated, Uncertain, UncertainError, Warning};
use ricemath_chem_props::{Compound, Error, Float};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_CHEMPROPS_OK: i32 = 0;
/// Core invalid input.
pub const RM_CHEMPROPS_INVALID_INPUT: i32 = 1;
/// Core result unavailable.
pub const RM_CHEMPROPS_NO_VALUE: i32 = 2;
/// Null required pointer.
pub const RM_CHEMPROPS_NULL_POINTER: i32 = 3;
/// Caught internal panic.
pub const RM_CHEMPROPS_PANIC: i32 = 4;
/// Unrecognized core error.
pub const RM_CHEMPROPS_UNKNOWN_ERROR: i32 = 5;
/// Expected integer is present.
pub const RM_CHEMPROPS_DETAIL_EXPECTED: u32 = 1;
/// Found integer is present.
pub const RM_CHEMPROPS_DETAIL_FOUND: u32 = 2;
/// Index is present.
pub const RM_CHEMPROPS_DETAIL_INDEX: u32 = 4;
/// Expected real value is present.
pub const RM_CHEMPROPS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Found real value is present.
pub const RM_CHEMPROPS_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error information; unset fields are zero.
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct RmChempropsErrorDetail {
    /// Encoded error.
    pub code: i32,
    /// Presence bits for numeric fields.
    pub set: u32,
    /// Expected integer.
    pub expected: u64,
    /// Found integer.
    pub found: u64,
    /// Failing index.
    pub index: u64,
    /// Expected real value.
    pub expected_value: f64,
    /// Found real value.
    pub found_value: f64,
    /// Zero-terminated field name.
    pub field: [c_char; 32],
    /// Zero-terminated reason.
    pub reason: [c_char; 128],
}
impl Default for RmChempropsErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}
/// A stateless boundary failure.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
fn located(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1)?.checked_mul(256)?.checked_add(kind))
        .unwrap_or(kind)
}
/// Maps core error names to their C parameter positions.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => located(
            RM_CHEMPROPS_INVALID_INPUT,
            params.iter().position(|names| names.contains(name)),
        ),
        Error::NoValue { .. } => RM_CHEMPROPS_NO_VALUE,
        _ => RM_CHEMPROPS_UNKNOWN_ERROR,
    }
}
/// Preserves the core error field and reason.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", "unknown error"),
    };
    Fault {
        code: error_code(e, params),
        field,
        reason,
    }
}
fn copy_text<const N: usize>(text: &str) -> [c_char; N] {
    let mut result = [0; N];
    let mut end = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (dest, byte) in result.iter_mut().zip(text.bytes().take(end)) {
        *dest = c_char::from_ne_bytes([byte]);
    }
    result
}
impl Fault {
    /// Makes a zero-filled detail with UTF-8 texts truncated at character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmChempropsErrorDetail {
        RmChempropsErrorDetail {
            code: self.code,
            field: copy_text(self.field),
            reason: copy_text(self.reason),
            ..RmChempropsErrorDetail::default()
        }
    }
}
fn run(
    checks: &[(bool, &'static str)],
    call: impl FnOnce() -> Result<(), Fault>,
) -> Result<(), Fault> {
    if let Some((position, &(_, field))) = checks.iter().enumerate().find(|(_, (null, _))| *null) {
        return Err(Fault {
            code: located(RM_CHEMPROPS_NULL_POINTER, Some(position)),
            field,
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or(Err(Fault {
            code: RM_CHEMPROPS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }))
    }
    #[cfg(not(feature = "std"))]
    call()
}
unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the caller guarantees a writable aligned output, checked for null by run.
    unsafe {
        out.write(value);
    }
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmChempropsErrorDetail) -> i32 {
    let value = result
        .err()
        .map_or_else(RmChempropsErrorDetail::default, |fault| fault.detail());
    let code = value.code;
    if !detail.is_null() {
        // SAFETY: the caller guarantees a writable aligned detail when nonnull.
        unsafe {
            detail.write(value);
        }
    }
    code
}
/// C argument mapping: `f64` is `double`; generic `T` has `double` and `_f32` `float` entries.
/// Integers retain width: `u64/uint64_t`, `i64/int64_t`, `usize/size_t`, `u32/uint32_t`.
/// A `bool` is `int32_t`, 0 or 1. A slice is a pointer and `size_t` length; even an
/// empty slice requires a nonnull pointer. Fixed arrays are pointers to N elements.
/// Result structs are `#[repr(C)]` mirrors with `From` conversions from core structs.
/// `Option` results use a value and `int32_t` presence flag. `Vec` results use a caller
/// buffer, capacity and written count. Callbacks are C function pointers with a
/// `void *ctx`; enums without data are `int32_t` codes. Outputs precede optional detail.
macro_rules! abi {
    (text, $ty:ty) => { *const c_char }; (len, $ty:ty) => { usize };
    (boolean, $ty:ty) => { *mut i32 }; (real, $ty:ty) => { $ty };
    (output, $ty:ty) => { *mut $ty };
    (c4, $ty:ty) => { *const $ty }; (c5, $ty:ty) => { *const $ty };
    (c2, $ty:ty) => { *const $ty }; (slice, $ty:ty) => { *const $ty };
    (c7, $ty:ty) => { *const $ty }; (c8, $ty:ty) => { *const $ty };
    (c9, $ty:ty) => { *const $ty };
    (rec_in, $ty:ty) => { *const RmChempropsRecord }; (rec_out, $ty:ty) => { *mut RmChempropsRecord };
    (meas, $ty:ty) => { RmMeasured<$ty> }; (m_out, $ty:ty) => { *mut RmMeasuredOut<$ty> };
    (x_in, $ty:ty) => { *const $ty }; (r_in, $ty:ty) => { *const $ty };
    (g_out, $ty:ty) => { *mut $ty };
}
macro_rules! null {
    ($p:ident, real) => {
        false
    };
    ($p:ident, len) => {
        false
    };
    ($p:ident, meas) => {
        false
    };
    ($p:ident, r_in) => {
        false
    };
    ($p:ident, $kind:ident) => {
        $p.is_null()
    };
}
macro_rules! names {
    ($p:ident) => {
        &[stringify!($p)]
    };
}
macro_rules! export {
    ($doc:literal, $name:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        export!(@one $doc, $name, f64, ($($p: $kind),*), $body);
        export!(@one $doc, $f32, f32, ($($p: $kind),*), $body);
    };
    (@one $doc:literal, $name:ident, $ty:ty, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Input buffers must be aligned and readable for their lengths or fixed array sizes;
        /// outputs and optional detail must be aligned, writable and disjoint from inputs
        /// and each other. Required pointers must be nonnull, including empty slices.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: abi!($kind, $ty),)* detail: *mut RmChempropsErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || $body);
            // SAFETY: detail obeys this function's caller contract.
            unsafe { finish(result, detail) }
        }
    };
}
macro_rules! scalar {
    ($module:ident, $function:ident, $out:ident, ($($p:ident),*)) => {{
        let value = ricemath_chem_props::$module::$function($($p),*)
            .map_err(|e| fault_of(&e, &[$(names!($p),)* names!($out)]))?;
        // SAFETY: run checked null; the caller guarantees a writable output.
        unsafe { put($out, value); }
        Ok(())
    }};
}
macro_rules! coefficients {
    ($function:ident, $n:literal, $c:ident, $out:ident, ($($p:ident),*)) => {{
        // SAFETY: run checked null; the caller guarantees an aligned, readable fixed array.
        let c = unsafe { &*$c.cast::<[_; $n]>() };
        let value = ricemath_chem_props::dippr::$function(c, $($p),*)
            .map_err(|e| fault_of(&e, &[names!($c), $(names!($p),)* names!($out)]))?;
        // SAFETY: run checked null; the caller guarantees a writable output.
        unsafe { put($out, value); }
        Ok(())
    }};
}
macro_rules! fixed {
    ($module:ident, $function:ident, ($($b:ident),*), $c:ident, $n:literal, ($($a:ident),*), $out:ident) => {{
        // SAFETY: run checked null; the caller guarantees an aligned, readable fixed array.
        let c = unsafe { &*$c.cast::<[_; $n]>() };
        let value = ricemath_chem_props::$module::$function($($b,)* c, $($a),*)
            .map_err(|e| fault_of(&e, &[$(names!($b),)* names!($c), $(names!($a),)* names!($out)]))?;
        // SAFETY: run checked null; the caller guarantees a writable output.
        unsafe { put($out, value); }
        Ok(())
    }};
}
/// A measured number: a value and its standard deviation (C `rm_measured`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMeasured<T> {
    /// The value.
    pub value: T,
    /// The standard deviation; finite and not negative.
    pub std_dev: T,
}
/// An uncertain result: value, standard deviation and note (C `rm_measured_out`).
/// A note of 0 reports nothing; else it is kind + 256 * (input position + 1).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}
/// Note kind: an input interval of two standard deviations leaves its range.
pub const RM_CHEMPROPS_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (value and `std_dev` are NaN).
pub const RM_CHEMPROPS_NOTE_UNAVAILABLE: i32 = 2;
const BAD_STD_DEV: &str = "must be finite and not negative";
fn std_dev_fault(position: Option<usize>) -> Fault {
    Fault {
        code: located(RM_CHEMPROPS_INVALID_INPUT, position),
        field: "std_dev",
        reason: BAD_STD_DEV,
    }
}
fn measured<T: Float, const N: usize>(m: [RmMeasured<T>; N]) -> Result<[Measured<T>; N], Fault> {
    let mut out = [Measured::exact(T::from_f64(0.0)); N];
    for (i, (slot, a)) in out.iter_mut().zip(m).enumerate() {
        *slot = Measured::new(a.value, a.std_dev).map_err(|_| std_dev_fault(Some(i)))?;
    }
    Ok(out)
}
fn unc_fault(e: UncertainError, names: &[&str]) -> Fault {
    let at = |name: &str| names.iter().position(|n| *n == name);
    match e {
        UncertainError::BadStdDev { input } => std_dev_fault(at(input)),
        UncertainError::BadCorrelation { reason } => Fault {
            code: located(RM_CHEMPROPS_INVALID_INPUT, Some(2)),
            field: "r",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_CHEMPROPS_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(Error::InvalidInput { name, reason }) => Fault {
            code: located(RM_CHEMPROPS_INVALID_INPUT, at(name)),
            field: name,
            reason,
        },
        UncertainError::Plain(other) => fault_of(&other, &[]),
        _ => Fault {
            code: RM_CHEMPROPS_UNKNOWN_ERROR,
            field: "",
            reason: "unknown error",
        },
    }
}
fn note_of(names: &[&str], warning: Option<Warning>) -> i32 {
    warning.map_or(0, |w| {
        located(
            RM_CHEMPROPS_NOTE_NEAR_LIMIT,
            names.iter().position(|n| *n == w.input),
        )
    })
}
unsafe fn put_unc<T: Float>(
    result: Result<Uncertain<T>, UncertainError>,
    names: &[&str],
    out: *mut RmMeasuredOut<T>,
) -> Result<(), Fault> {
    let u = result.map_err(|e| unc_fault(e, names))?;
    let value = RmMeasuredOut {
        value: u.value,
        std_dev: u.std_dev,
        note: note_of(names, u.warning),
    };
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value) };
    Ok(())
}
unsafe fn put_prop<T: Float, const N: usize>(
    result: Result<Propagated<T, N>, UncertainError>,
    names: &[&str],
    out: *mut RmMeasuredOut<T>,
    gradient: *mut T,
) -> Result<(), Fault> {
    let p = result.map_err(|e| unc_fault(e, names))?;
    // SAFETY: run checked null; the caller guarantees N writable gradient elements.
    unsafe { put(gradient.cast::<[T; N]>(), p.gradient) };
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put_unc(Ok(p.output), names, out) }
}
type Inputs<'a, T, const N: usize> = ([T; N], [T; N], Option<&'a [[T; N]; N]>);
unsafe fn arr<T: Copy, const N: usize>(p: *const T) -> [T; N] {
    // SAFETY: the caller guarantees N readable aligned elements.
    unsafe { *p.cast::<[T; N]>() }
}
unsafe fn mat<'a, T, const N: usize>(p: *const T) -> Option<&'a [[T; N]; N]> {
    // SAFETY: the caller guarantees null or N * N readable aligned elements.
    unsafe { p.cast::<[[T; N]; N]>().as_ref() }
}
unsafe fn inputs<'a, T: Copy, const N: usize>(
    x: *const T,
    u: *const T,
    r: *const T,
) -> Inputs<'a, T, N> {
    // SAFETY: the caller guarantees N readable elements at x.
    let xs = unsafe { arr(x) };
    // SAFETY: the caller guarantees N readable elements at u.
    let us = unsafe { arr(u) };
    // SAFETY: the caller guarantees null or N * N readable elements at r.
    let rs = unsafe { mat(r) };
    (xs, us, rs)
}
macro_rules! unc {
    ($module:ident, $function:ident, $out:ident, ($($p:ident),*)) => {{
        let names: &[&str] = &[$(stringify!($p)),*];
        let [$($p),*] = measured([$($p),*])?;
        let result = ricemath_chem_props::$module::$function($($p),*);
        // SAFETY: the caller guarantees a writable output, checked for null by run.
        unsafe { put_unc(result, names, $out) }
    }};
}
macro_rules! prop {
    ($module:ident, $function:ident, $n:literal, $x:ident, $u:ident, $r:ident, $out:ident, $g:ident, ($($p:ident),*)) => {{
        let names: &[&str] = &[$(stringify!($p)),*];
        // SAFETY: run checked null; the caller guarantees readable arrays of the stated length.
        let (xs, us, rs) = unsafe { inputs::<_, $n>($x, $u, $r) };
        let result = ricemath_chem_props::$module::$function(xs, us, rs);
        // SAFETY: run checked null; the caller guarantees writable outputs.
        unsafe { put_prop(result, names, $out, $g) }
    }};
}
/// Returns a static zero-terminated text for the kind of a note, without units.
#[unsafe(no_mangle)]
pub extern "C" fn rm_chemprops_note_text(note: i32) -> *const c_char {
    match note & 255 {
        0 => c"".as_ptr(),
        RM_CHEMPROPS_NOTE_NEAR_LIMIT => c"near_limit".as_ptr(),
        RM_CHEMPROPS_NOTE_UNAVAILABLE => c"unavailable".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}
/// Returns the low-byte error kind, without units.
#[unsafe(no_mangle)]
pub extern "C" fn rm_chemprops_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static zero-terminated error kind name, without units.
#[unsafe(no_mangle)]
pub extern "C" fn rm_chemprops_error_kind_name(code: i32) -> *const c_char {
    match rm_chemprops_error_kind(code) {
        RM_CHEMPROPS_OK => c"ok".as_ptr(),
        RM_CHEMPROPS_INVALID_INPUT => c"invalid_input".as_ptr(),
        RM_CHEMPROPS_NO_VALUE => c"no_value".as_ptr(),
        RM_CHEMPROPS_NULL_POINTER => c"null_pointer".as_ptr(),
        RM_CHEMPROPS_PANIC => c"panic".as_ptr(),
        RM_CHEMPROPS_UNKNOWN_ERROR => c"unknown_error".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}
static VERSION: [u8; ricemath_chem_props::VERSION.len() + 1] = {
    let mut bytes = [0; ricemath_chem_props::VERSION.len() + 1];
    let mut source = ricemath_chem_props::VERSION.as_bytes();
    let mut target: &mut [u8] = &mut bytes;
    while let (Some((byte, rest)), Some((slot, tail))) =
        (source.split_first(), target.split_first_mut())
    {
        *slot = *byte;
        source = rest;
        target = tail;
    }
    bytes
};
/// Returns the static zero-terminated crate version, without units.
#[unsafe(no_mangle)]
pub extern "C" fn rm_chemprops_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
export!("Checks `InChIKey` syntax; output is dimensionless (0 or 1).", rm_chemprops_is_inchikey, rm_chemprops_is_inchikey_f32,
(key: text, key_len: len, out: boolean), {
    // SAFETY: run checked null; the caller guarantees key_len readable bytes.
    let bytes = unsafe { core::slice::from_raw_parts(key.cast::<u8>(), key_len) };
    let key = core::str::from_utf8(bytes).map_err(|_| fault_of(&Error::InvalidInput {
        name: "key", reason: "must be UTF-8" }, &[names!(key), names!(key_len), names!(out)]))?;
    let value = i32::from(ricemath_chem_props::is_inchikey(key));
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value); }
    Ok(())
});
export!("Core `cg_tc`; result in K.", rm_chemprops_cg_tc, rm_chemprops_cg_tc_f32, (sum: real, out: output), scalar!(constantinou_gani, cg_tc, out, (sum)));
export!("Core `cg_pc`; result in Pa.", rm_chemprops_cg_pc, rm_chemprops_cg_pc_f32, (sum: real, out: output), scalar!(constantinou_gani, cg_pc, out, (sum)));
export!("Core `cg_vc`; result in m^3/mol.", rm_chemprops_cg_vc, rm_chemprops_cg_vc_f32, (sum: real, out: output), scalar!(constantinou_gani, cg_vc, out, (sum)));
export!("Core `cg_tb`; result in K.", rm_chemprops_cg_tb, rm_chemprops_cg_tb_f32, (sum: real, out: output), scalar!(constantinou_gani, cg_tb, out, (sum)));
export!("Core `cg_tm`; result in K.", rm_chemprops_cg_tm, rm_chemprops_cg_tm_f32, (sum: real, out: output), scalar!(constantinou_gani, cg_tm, out, (sum)));
export!("Core `cg_omega`; result in dimensionless.", rm_chemprops_cg_omega, rm_chemprops_cg_omega_f32, (sum: real, out: output), scalar!(constantinou_gani, cg_omega, out, (sum)));
export!("Core `rackett_volume`; result in m^3/mol.", rm_chemprops_rackett_volume, rm_chemprops_rackett_volume_f32, (tc: real, pc: real, zra: real, t: real, out: output), scalar!(density, rackett_volume, out, (tc, pc, zra, t)));
export!("Core `rackett_volume_ref`; result in m^3/mol.", rm_chemprops_rackett_volume_ref, rm_chemprops_rackett_volume_ref_f32, (tc: real, zra: real, t_ref: real, v_ref: real, t: real, out: output), scalar!(density, rackett_volume_ref, out, (tc, zra, t_ref, v_ref, t)));
export!("Core `costald_volume`; result in m^3/mol.", rm_chemprops_costald_volume, rm_chemprops_costald_volume_f32, (tc: real, v_star: real, omega: real, t: real, out: output), scalar!(density, costald_volume, out, (tc, v_star, omega, t)));
export!("Core `dippr_100`; result in caller coefficient units.", rm_chemprops_dippr_100, rm_chemprops_dippr_100_f32, (c: c5, t: real, out: output), coefficients!(dippr_100, 5, c, out, (t)));
export!("Core `dippr_101`; result in caller coefficient units.", rm_chemprops_dippr_101, rm_chemprops_dippr_101_f32, (c: c5, t: real, out: output), coefficients!(dippr_101, 5, c, out, (t)));
export!("Core `dippr_102`; result in caller coefficient units.", rm_chemprops_dippr_102, rm_chemprops_dippr_102_f32, (c: c4, t: real, out: output), coefficients!(dippr_102, 4, c, out, (t)));
export!("Core `dippr_104`; result in caller coefficient units.", rm_chemprops_dippr_104, rm_chemprops_dippr_104_f32, (c: c5, t: real, out: output), coefficients!(dippr_104, 5, c, out, (t)));
export!("Core `dippr_105`; result in caller coefficient units.", rm_chemprops_dippr_105, rm_chemprops_dippr_105_f32, (c: c4, t: real, out: output), coefficients!(dippr_105, 4, c, out, (t)));
export!("Core `dippr_106`; result in caller coefficient units.", rm_chemprops_dippr_106, rm_chemprops_dippr_106_f32, (c: c5, tc: real, t: real, out: output), coefficients!(dippr_106, 5, c, out, (tc, t)));
export!("Core `dippr_107`; result in caller coefficient units.", rm_chemprops_dippr_107, rm_chemprops_dippr_107_f32, (c: c5, t: real, out: output), coefficients!(dippr_107, 5, c, out, (t)));
export!("Core `group_sum`; result in caller contribution units.", rm_chemprops_group_sum, rm_chemprops_group_sum_f32,
(counts: slice, counts_len: len, values: slice, values_len: len, out: output), {
    // SAFETY: run checked null; the caller guarantees counts_len readable elements.
    let counts_slice = unsafe { core::slice::from_raw_parts(counts, counts_len) };
    // SAFETY: run checked null; the caller guarantees values_len readable elements.
    let values_slice = unsafe { core::slice::from_raw_parts(values, values_len) };
    let value = ricemath_chem_props::groups::group_sum(counts_slice, values_slice).map_err(|e| {
        fault_of(&e, &[names!(counts), names!(counts_len), names!(values), names!(values_len), names!(out)])
    })?;
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value); }
    Ok(())
});
export!("Core `joback_tb`; result in K.", rm_chemprops_joback_tb, rm_chemprops_joback_tb_f32, (sum: real, out: output), scalar!(joback, joback_tb, out, (sum)));
export!("Core `joback_tm`; result in K.", rm_chemprops_joback_tm, rm_chemprops_joback_tm_f32, (sum: real, out: output), scalar!(joback, joback_tm, out, (sum)));
export!("Core `joback_tc`; result in K.", rm_chemprops_joback_tc, rm_chemprops_joback_tc_f32, (tb: real, sum: real, out: output), scalar!(joback, joback_tc, out, (tb, sum)));
export!("Core `joback_pc`; result in Pa.", rm_chemprops_joback_pc, rm_chemprops_joback_pc_f32, (atoms: real, sum: real, out: output), scalar!(joback, joback_pc, out, (atoms, sum)));
export!("Core `joback_vc`; result in m^3/mol.", rm_chemprops_joback_vc, rm_chemprops_joback_vc_f32, (sum: real, out: output), scalar!(joback, joback_vc, out, (sum)));
export!("Core `joback_hf`; result in J/mol.", rm_chemprops_joback_hf, rm_chemprops_joback_hf_f32, (sum: real, out: output), scalar!(joback, joback_hf, out, (sum)));
export!("Core `joback_gf`; result in J/mol.", rm_chemprops_joback_gf, rm_chemprops_joback_gf_f32, (sum: real, out: output), scalar!(joback, joback_gf, out, (sum)));
export!("Core `joback_hvap`; result in J/mol.", rm_chemprops_joback_hvap, rm_chemprops_joback_hvap_f32, (sum: real, out: output), scalar!(joback, joback_hvap, out, (sum)));
export!("Core `joback_hfus`; result in J/mol.", rm_chemprops_joback_hfus, rm_chemprops_joback_hfus_f32, (sum: real, out: output), scalar!(joback, joback_hfus, out, (sum)));
export!("Core `joback_cp`; result in J/(mol K).", rm_chemprops_joback_cp, rm_chemprops_joback_cp_f32, (sums: c4, t: real, out: output), fixed!(joback, joback_cp, (), sums, 4, (t), out));
export!("Core `joback_viscosity`; result in Pa s.", rm_chemprops_joback_viscosity, rm_chemprops_joback_viscosity_f32, (mw: real, sums: c2, t: real, out: output), fixed!(joback, joback_viscosity, (mw), sums, 2, (t), out));
export!("Core `lydersen_tc`; result in K.", rm_chemprops_lydersen_tc, rm_chemprops_lydersen_tc_f32, (tb: real, sum: real, out: output), scalar!(lydersen, lydersen_tc, out, (tb, sum)));
export!("Core `lydersen_pc`; result in Pa.", rm_chemprops_lydersen_pc, rm_chemprops_lydersen_pc_f32, (mw: real, sum: real, out: output), scalar!(lydersen, lydersen_pc, out, (mw, sum)));
export!("Core `lydersen_vc`; result in m^3/mol.", rm_chemprops_lydersen_vc, rm_chemprops_lydersen_vc_f32, (sum: real, out: output), scalar!(lydersen, lydersen_vc, out, (sum)));
export!("Core `nasa7_cp_r`; result dimensionless.", rm_chemprops_nasa7_cp_r, rm_chemprops_nasa7_cp_r_f32, (a: c7, t: real, out: output), fixed!(nasa, nasa7_cp_r, (), a, 7, (t), out));
export!("Core `nasa7_h_rt`; result dimensionless.", rm_chemprops_nasa7_h_rt, rm_chemprops_nasa7_h_rt_f32, (a: c7, t: real, out: output), fixed!(nasa, nasa7_h_rt, (), a, 7, (t), out));
export!("Core `nasa7_s_r`; result dimensionless.", rm_chemprops_nasa7_s_r, rm_chemprops_nasa7_s_r_f32, (a: c7, t: real, out: output), fixed!(nasa, nasa7_s_r, (), a, 7, (t), out));
export!("Core `nasa9_cp_r`; result dimensionless.", rm_chemprops_nasa9_cp_r, rm_chemprops_nasa9_cp_r_f32, (a: c9, t: real, out: output), fixed!(nasa, nasa9_cp_r, (), a, 9, (t), out));
export!("Core `nasa9_h_rt`; result dimensionless.", rm_chemprops_nasa9_h_rt, rm_chemprops_nasa9_h_rt_f32, (a: c9, t: real, out: output), fixed!(nasa, nasa9_h_rt, (), a, 9, (t), out));
export!("Core `nasa9_s_r`; result dimensionless.", rm_chemprops_nasa9_s_r, rm_chemprops_nasa9_s_r_f32, (a: c9, t: real, out: output), fixed!(nasa, nasa9_s_r, (), a, 9, (t), out));
export!("Core `shomate_cp`; result in J/(mol K).", rm_chemprops_shomate_cp, rm_chemprops_shomate_cp_f32, (c: c8, t: real, out: output), fixed!(nasa, shomate_cp, (), c, 8, (t), out));
export!("Core `shomate_enthalpy`; result in kJ/mol.", rm_chemprops_shomate_enthalpy, rm_chemprops_shomate_enthalpy_f32, (c: c8, t: real, out: output), fixed!(nasa, shomate_enthalpy, (), c, 8, (t), out));
export!("Core `shomate_entropy`; result in J/(mol K).", rm_chemprops_shomate_entropy, rm_chemprops_shomate_entropy_f32, (c: c8, t: real, out: output), fixed!(nasa, shomate_entropy, (), c, 8, (t), out));
export!("Core `letsou_stiel_viscosity`; result in Pa s.", rm_chemprops_letsou_stiel_viscosity, rm_chemprops_letsou_stiel_viscosity_f32, (tc: real, pc: real, omega: real, mw: real, t: real, out: output), scalar!(transport, letsou_stiel_viscosity, out, (tc, pc, omega, mw, t)));
export!("Core `chapman_enskog_viscosity`; result in Pa s.", rm_chemprops_chapman_enskog_viscosity, rm_chemprops_chapman_enskog_viscosity_f32, (mw: real, sigma: real, eps_k: real, t: real, out: output), scalar!(transport, chapman_enskog_viscosity, out, (mw, sigma, eps_k, t)));
export!("Core `sato_riedel_conductivity`; result in W/(m K).", rm_chemprops_sato_riedel_conductivity, rm_chemprops_sato_riedel_conductivity_f32, (tc: real, tb: real, mw: real, t: real, out: output), scalar!(transport, sato_riedel_conductivity, out, (tc, tb, mw, t)));
export!("Core `eucken_conductivity`; result in W/(m K).", rm_chemprops_eucken_conductivity, rm_chemprops_eucken_conductivity_f32, (mw: real, cv: real, eta: real, out: output), scalar!(transport, eucken_conductivity, out, (mw, cv, eta)));
export!("Core `eucken_modified_conductivity`; result in W/(m K).", rm_chemprops_eucken_modified_conductivity, rm_chemprops_eucken_modified_conductivity_f32, (mw: real, cv: real, eta: real, out: output), scalar!(transport, eucken_modified_conductivity, out, (mw, cv, eta)));
export!("Core `antoine_pressure`; result in Pa.", rm_chemprops_antoine_pressure, rm_chemprops_antoine_pressure_f32, (a: real, b: real, c: real, t: real, out: output), scalar!(vapor, antoine_pressure, out, (a, b, c, t)));
export!("Core `antoine_temperature`; result in K.", rm_chemprops_antoine_temperature, rm_chemprops_antoine_temperature_f32, (a: real, b: real, c: real, p: real, out: output), scalar!(vapor, antoine_temperature, out, (a, b, c, p)));
export!("Core `wagner_pressure`; result in Pa.", rm_chemprops_wagner_pressure, rm_chemprops_wagner_pressure_f32, (coef: c4, tc: real, pc: real, t: real, out: output), fixed!(vapor, wagner_pressure, (), coef, 4, (tc, pc, t), out));
export!("Core `wagner36_pressure`; result in Pa.", rm_chemprops_wagner36_pressure, rm_chemprops_wagner36_pressure_f32, (coef: c4, tc: real, pc: real, t: real, out: output), fixed!(vapor, wagner36_pressure, (), coef, 4, (tc, pc, t), out));
export!("Core `lee_kesler_pressure`; result in Pa.", rm_chemprops_lee_kesler_pressure, rm_chemprops_lee_kesler_pressure_f32, (tc: real, pc: real, omega: real, t: real, out: output), scalar!(vapor_cs, lee_kesler_pressure, out, (tc, pc, omega, t)));
export!("Core `ambrose_walton_pressure`; result in Pa.", rm_chemprops_ambrose_walton_pressure, rm_chemprops_ambrose_walton_pressure_f32, (tc: real, pc: real, omega: real, t: real, out: output), scalar!(vapor_cs, ambrose_walton_pressure, out, (tc, pc, omega, t)));
export!("Core `acentric_factor`; result dimensionless.", rm_chemprops_acentric_factor, rm_chemprops_acentric_factor_f32, (pc: real, psat: real, out: output), scalar!(vapor_cs, acentric_factor, out, (pc, psat)));
export!("Core `lee_kesler_acentric`; result dimensionless.", rm_chemprops_lee_kesler_acentric, rm_chemprops_lee_kesler_acentric_f32, (tc: real, pc: real, tb: real, out: output), scalar!(vapor_cs, lee_kesler_acentric, out, (tc, pc, tb)));
export!("Core `watson_enthalpy`; result in the unit of `h_ref`.", rm_chemprops_watson_enthalpy, rm_chemprops_watson_enthalpy_f32, (tc: real, t_ref: real, h_ref: real, n: real, t: real, out: output), scalar!(vaporization, watson_enthalpy, out, (tc, t_ref, h_ref, n, t)));
export!("Core `pitzer_enthalpy`; result in J/mol.", rm_chemprops_pitzer_enthalpy, rm_chemprops_pitzer_enthalpy_f32, (tc: real, omega: real, t: real, out: output), scalar!(vaporization, pitzer_enthalpy, out, (tc, omega, t)));
export!("Core `riedel_enthalpy`; result in J/mol.", rm_chemprops_riedel_enthalpy, rm_chemprops_riedel_enthalpy_f32, (tc: real, pc: real, tb: real, out: output), scalar!(vaporization, riedel_enthalpy, out, (tc, pc, tb)));
export!("Core `chen_enthalpy`; result in J/mol.", rm_chemprops_chen_enthalpy, rm_chemprops_chen_enthalpy_f32, (tc: real, pc: real, tb: real, out: output), scalar!(vaporization, chen_enthalpy, out, (tc, pc, tb)));
export!("Uncertain `cg_tc`; one measured number per input; result in K.", rm_chemprops_cg_tc_u, rm_chemprops_cg_tc_u_f32, (sum: meas, out: m_out), unc!(constantinou_gani, cg_tc_u, out, (sum)));
export!("Propagation of `cg_tc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K.", rm_chemprops_cg_tc_propagate, rm_chemprops_cg_tc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(constantinou_gani, cg_tc_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `cg_pc`; one measured number per input; result in Pa.", rm_chemprops_cg_pc_u, rm_chemprops_cg_pc_u_f32, (sum: meas, out: m_out), unc!(constantinou_gani, cg_pc_u, out, (sum)));
export!("Propagation of `cg_pc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in Pa.", rm_chemprops_cg_pc_propagate, rm_chemprops_cg_pc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(constantinou_gani, cg_pc_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `cg_vc`; one measured number per input; result in m^3/mol.", rm_chemprops_cg_vc_u, rm_chemprops_cg_vc_u_f32, (sum: meas, out: m_out), unc!(constantinou_gani, cg_vc_u, out, (sum)));
export!("Propagation of `cg_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol.", rm_chemprops_cg_vc_propagate, rm_chemprops_cg_vc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(constantinou_gani, cg_vc_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `cg_tb`; one measured number per input; result in K.", rm_chemprops_cg_tb_u, rm_chemprops_cg_tb_u_f32, (sum: meas, out: m_out), unc!(constantinou_gani, cg_tb_u, out, (sum)));
export!("Propagation of `cg_tb`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K.", rm_chemprops_cg_tb_propagate, rm_chemprops_cg_tb_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(constantinou_gani, cg_tb_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `cg_tm`; one measured number per input; result in K.", rm_chemprops_cg_tm_u, rm_chemprops_cg_tm_u_f32, (sum: meas, out: m_out), unc!(constantinou_gani, cg_tm_u, out, (sum)));
export!("Propagation of `cg_tm`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K.", rm_chemprops_cg_tm_propagate, rm_chemprops_cg_tm_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(constantinou_gani, cg_tm_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `cg_omega`; one measured number per input; result in dimensionless.", rm_chemprops_cg_omega_u, rm_chemprops_cg_omega_u_f32, (sum: meas, out: m_out), unc!(constantinou_gani, cg_omega_u, out, (sum)));
export!("Propagation of `cg_omega`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in dimensionless.", rm_chemprops_cg_omega_propagate, rm_chemprops_cg_omega_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(constantinou_gani, cg_omega_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `rackett_volume`; one measured number per input; result in m^3/mol.", rm_chemprops_rackett_volume_u, rm_chemprops_rackett_volume_u_f32, (tc: meas, pc: meas, zra: meas, t: meas, out: m_out), unc!(density, rackett_volume_u, out, (tc, pc, zra, t)));
export!("Propagation of `rackett_volume`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in m^3/mol.", rm_chemprops_rackett_volume_propagate, rm_chemprops_rackett_volume_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(density, rackett_volume_propagate, 4, x, u, r, out, gradient, (tc, pc, zra, t)));
export!("Uncertain `rackett_volume_ref`; one measured number per input; result in m^3/mol.", rm_chemprops_rackett_volume_ref_u, rm_chemprops_rackett_volume_ref_u_f32, (tc: meas, zra: meas, t_ref: meas, v_ref: meas, t: meas, out: m_out), unc!(density, rackett_volume_ref_u, out, (tc, zra, t_ref, v_ref, t)));
export!("Propagation of `rackett_volume_ref`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in m^3/mol.", rm_chemprops_rackett_volume_ref_propagate, rm_chemprops_rackett_volume_ref_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(density, rackett_volume_ref_propagate, 5, x, u, r, out, gradient, (tc, zra, t_ref, v_ref, t)));
export!("Uncertain `costald_volume`; one measured number per input; result in m^3/mol.", rm_chemprops_costald_volume_u, rm_chemprops_costald_volume_u_f32, (tc: meas, v_star: meas, omega: meas, t: meas, out: m_out), unc!(density, costald_volume_u, out, (tc, v_star, omega, t)));
export!("Propagation of `costald_volume`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in m^3/mol.", rm_chemprops_costald_volume_propagate, rm_chemprops_costald_volume_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(density, costald_volume_propagate, 4, x, u, r, out, gradient, (tc, v_star, omega, t)));
export!("Uncertain `joback_tb`; one measured number per input; result in K.", rm_chemprops_joback_tb_u, rm_chemprops_joback_tb_u_f32, (sum: meas, out: m_out), unc!(joback, joback_tb_u, out, (sum)));
export!("Propagation of `joback_tb`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K.", rm_chemprops_joback_tb_propagate, rm_chemprops_joback_tb_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_tb_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `joback_tm`; one measured number per input; result in K.", rm_chemprops_joback_tm_u, rm_chemprops_joback_tm_u_f32, (sum: meas, out: m_out), unc!(joback, joback_tm_u, out, (sum)));
export!("Propagation of `joback_tm`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K.", rm_chemprops_joback_tm_propagate, rm_chemprops_joback_tm_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_tm_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `joback_tc`; one measured number per input; result in K.", rm_chemprops_joback_tc_u, rm_chemprops_joback_tc_u_f32, (tb: meas, sum: meas, out: m_out), unc!(joback, joback_tc_u, out, (tb, sum)));
export!("Propagation of `joback_tc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in K.", rm_chemprops_joback_tc_propagate, rm_chemprops_joback_tc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_tc_propagate, 2, x, u, r, out, gradient, (tb, sum)));
export!("Uncertain `joback_pc`; one measured number per input; result in Pa.", rm_chemprops_joback_pc_u, rm_chemprops_joback_pc_u_f32, (atoms: meas, sum: meas, out: m_out), unc!(joback, joback_pc_u, out, (atoms, sum)));
export!("Propagation of `joback_pc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in Pa.", rm_chemprops_joback_pc_propagate, rm_chemprops_joback_pc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_pc_propagate, 2, x, u, r, out, gradient, (atoms, sum)));
export!("Uncertain `joback_vc`; one measured number per input; result in m^3/mol.", rm_chemprops_joback_vc_u, rm_chemprops_joback_vc_u_f32, (sum: meas, out: m_out), unc!(joback, joback_vc_u, out, (sum)));
export!("Propagation of `joback_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol.", rm_chemprops_joback_vc_propagate, rm_chemprops_joback_vc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_vc_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `joback_hf`; one measured number per input; result in J/mol.", rm_chemprops_joback_hf_u, rm_chemprops_joback_hf_u_f32, (sum: meas, out: m_out), unc!(joback, joback_hf_u, out, (sum)));
export!("Propagation of `joback_hf`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol.", rm_chemprops_joback_hf_propagate, rm_chemprops_joback_hf_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_hf_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `joback_gf`; one measured number per input; result in J/mol.", rm_chemprops_joback_gf_u, rm_chemprops_joback_gf_u_f32, (sum: meas, out: m_out), unc!(joback, joback_gf_u, out, (sum)));
export!("Propagation of `joback_gf`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol.", rm_chemprops_joback_gf_propagate, rm_chemprops_joback_gf_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_gf_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `joback_hvap`; one measured number per input; result in J/mol.", rm_chemprops_joback_hvap_u, rm_chemprops_joback_hvap_u_f32, (sum: meas, out: m_out), unc!(joback, joback_hvap_u, out, (sum)));
export!("Propagation of `joback_hvap`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol.", rm_chemprops_joback_hvap_propagate, rm_chemprops_joback_hvap_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_hvap_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `joback_hfus`; one measured number per input; result in J/mol.", rm_chemprops_joback_hfus_u, rm_chemprops_joback_hfus_u_f32, (sum: meas, out: m_out), unc!(joback, joback_hfus_u, out, (sum)));
export!("Propagation of `joback_hfus`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol.", rm_chemprops_joback_hfus_propagate, rm_chemprops_joback_hfus_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(joback, joback_hfus_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `lydersen_tc`; one measured number per input; result in K.", rm_chemprops_lydersen_tc_u, rm_chemprops_lydersen_tc_u_f32, (tb: meas, sum: meas, out: m_out), unc!(lydersen, lydersen_tc_u, out, (tb, sum)));
export!("Propagation of `lydersen_tc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in K.", rm_chemprops_lydersen_tc_propagate, rm_chemprops_lydersen_tc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(lydersen, lydersen_tc_propagate, 2, x, u, r, out, gradient, (tb, sum)));
export!("Uncertain `lydersen_pc`; one measured number per input; result in Pa.", rm_chemprops_lydersen_pc_u, rm_chemprops_lydersen_pc_u_f32, (mw: meas, sum: meas, out: m_out), unc!(lydersen, lydersen_pc_u, out, (mw, sum)));
export!("Propagation of `lydersen_pc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in Pa.", rm_chemprops_lydersen_pc_propagate, rm_chemprops_lydersen_pc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(lydersen, lydersen_pc_propagate, 2, x, u, r, out, gradient, (mw, sum)));
export!("Uncertain `lydersen_vc`; one measured number per input; result in m^3/mol.", rm_chemprops_lydersen_vc_u, rm_chemprops_lydersen_vc_u_f32, (sum: meas, out: m_out), unc!(lydersen, lydersen_vc_u, out, (sum)));
export!("Propagation of `lydersen_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol.", rm_chemprops_lydersen_vc_propagate, rm_chemprops_lydersen_vc_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(lydersen, lydersen_vc_propagate, 1, x, u, r, out, gradient, (sum)));
export!("Uncertain `letsou_stiel_viscosity`; one measured number per input; result in Pa s.", rm_chemprops_letsou_stiel_viscosity_u, rm_chemprops_letsou_stiel_viscosity_u_f32, (tc: meas, pc: meas, omega: meas, mw: meas, t: meas, out: m_out), unc!(transport, letsou_stiel_viscosity_u, out, (tc, pc, omega, mw, t)));
export!("Propagation of `letsou_stiel_viscosity`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in Pa s.", rm_chemprops_letsou_stiel_viscosity_propagate, rm_chemprops_letsou_stiel_viscosity_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(transport, letsou_stiel_viscosity_propagate, 5, x, u, r, out, gradient, (tc, pc, omega, mw, t)));
export!("Uncertain `chapman_enskog_viscosity`; one measured number per input; result in Pa s.", rm_chemprops_chapman_enskog_viscosity_u, rm_chemprops_chapman_enskog_viscosity_u_f32, (mw: meas, sigma: meas, eps_k: meas, t: meas, out: m_out), unc!(transport, chapman_enskog_viscosity_u, out, (mw, sigma, eps_k, t)));
export!("Propagation of `chapman_enskog_viscosity`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa s.", rm_chemprops_chapman_enskog_viscosity_propagate, rm_chemprops_chapman_enskog_viscosity_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(transport, chapman_enskog_viscosity_propagate, 4, x, u, r, out, gradient, (mw, sigma, eps_k, t)));
export!("Uncertain `sato_riedel_conductivity`; one measured number per input; result in W/(m K).", rm_chemprops_sato_riedel_conductivity_u, rm_chemprops_sato_riedel_conductivity_u_f32, (tc: meas, tb: meas, mw: meas, t: meas, out: m_out), unc!(transport, sato_riedel_conductivity_u, out, (tc, tb, mw, t)));
export!("Propagation of `sato_riedel_conductivity`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in W/(m K).", rm_chemprops_sato_riedel_conductivity_propagate, rm_chemprops_sato_riedel_conductivity_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(transport, sato_riedel_conductivity_propagate, 4, x, u, r, out, gradient, (tc, tb, mw, t)));
export!("Uncertain `eucken_conductivity`; one measured number per input; result in W/(m K).", rm_chemprops_eucken_conductivity_u, rm_chemprops_eucken_conductivity_u_f32, (mw: meas, cv: meas, eta: meas, out: m_out), unc!(transport, eucken_conductivity_u, out, (mw, cv, eta)));
export!("Propagation of `eucken_conductivity`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in W/(m K).", rm_chemprops_eucken_conductivity_propagate, rm_chemprops_eucken_conductivity_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(transport, eucken_conductivity_propagate, 3, x, u, r, out, gradient, (mw, cv, eta)));
export!("Uncertain `eucken_modified_conductivity`; one measured number per input; result in W/(m K).", rm_chemprops_eucken_modified_conductivity_u, rm_chemprops_eucken_modified_conductivity_u_f32, (mw: meas, cv: meas, eta: meas, out: m_out), unc!(transport, eucken_modified_conductivity_u, out, (mw, cv, eta)));
export!("Propagation of `eucken_modified_conductivity`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in W/(m K).", rm_chemprops_eucken_modified_conductivity_propagate, rm_chemprops_eucken_modified_conductivity_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(transport, eucken_modified_conductivity_propagate, 3, x, u, r, out, gradient, (mw, cv, eta)));
export!("Uncertain `antoine_pressure`; one measured number per input; result in Pa.", rm_chemprops_antoine_pressure_u, rm_chemprops_antoine_pressure_u_f32, (a: meas, b: meas, c: meas, t: meas, out: m_out), unc!(vapor, antoine_pressure_u, out, (a, b, c, t)));
export!("Propagation of `antoine_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa.", rm_chemprops_antoine_pressure_propagate, rm_chemprops_antoine_pressure_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vapor, antoine_pressure_propagate, 4, x, u, r, out, gradient, (a, b, c, t)));
export!("Uncertain `antoine_temperature`; one measured number per input; result in K.", rm_chemprops_antoine_temperature_u, rm_chemprops_antoine_temperature_u_f32, (a: meas, b: meas, c: meas, p: meas, out: m_out), unc!(vapor, antoine_temperature_u, out, (a, b, c, p)));
export!("Propagation of `antoine_temperature`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in K.", rm_chemprops_antoine_temperature_propagate, rm_chemprops_antoine_temperature_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vapor, antoine_temperature_propagate, 4, x, u, r, out, gradient, (a, b, c, p)));
export!("Uncertain `lee_kesler_pressure`; one measured number per input; result in Pa.", rm_chemprops_lee_kesler_pressure_u, rm_chemprops_lee_kesler_pressure_u_f32, (tc: meas, pc: meas, omega: meas, t: meas, out: m_out), unc!(vapor_cs, lee_kesler_pressure_u, out, (tc, pc, omega, t)));
export!("Propagation of `lee_kesler_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa.", rm_chemprops_lee_kesler_pressure_propagate, rm_chemprops_lee_kesler_pressure_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vapor_cs, lee_kesler_pressure_propagate, 4, x, u, r, out, gradient, (tc, pc, omega, t)));
export!("Uncertain `ambrose_walton_pressure`; one measured number per input; result in Pa.", rm_chemprops_ambrose_walton_pressure_u, rm_chemprops_ambrose_walton_pressure_u_f32, (tc: meas, pc: meas, omega: meas, t: meas, out: m_out), unc!(vapor_cs, ambrose_walton_pressure_u, out, (tc, pc, omega, t)));
export!("Propagation of `ambrose_walton_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa.", rm_chemprops_ambrose_walton_pressure_propagate, rm_chemprops_ambrose_walton_pressure_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vapor_cs, ambrose_walton_pressure_propagate, 4, x, u, r, out, gradient, (tc, pc, omega, t)));
export!("Uncertain `acentric_factor`; one measured number per input; result dimensionless.", rm_chemprops_acentric_factor_u, rm_chemprops_acentric_factor_u_f32, (pc: meas, psat: meas, out: m_out), unc!(vapor_cs, acentric_factor_u, out, (pc, psat)));
export!("Propagation of `acentric_factor`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result dimensionless.", rm_chemprops_acentric_factor_propagate, rm_chemprops_acentric_factor_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vapor_cs, acentric_factor_propagate, 2, x, u, r, out, gradient, (pc, psat)));
export!("Uncertain `lee_kesler_acentric`; one measured number per input; result dimensionless.", rm_chemprops_lee_kesler_acentric_u, rm_chemprops_lee_kesler_acentric_u_f32, (tc: meas, pc: meas, tb: meas, out: m_out), unc!(vapor_cs, lee_kesler_acentric_u, out, (tc, pc, tb)));
export!("Propagation of `lee_kesler_acentric`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result dimensionless.", rm_chemprops_lee_kesler_acentric_propagate, rm_chemprops_lee_kesler_acentric_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vapor_cs, lee_kesler_acentric_propagate, 3, x, u, r, out, gradient, (tc, pc, tb)));
export!("Uncertain `watson_enthalpy`; one measured number per input; result in the unit of `h_ref`.", rm_chemprops_watson_enthalpy_u, rm_chemprops_watson_enthalpy_u_f32, (tc: meas, t_ref: meas, h_ref: meas, n: meas, t: meas, out: m_out), unc!(vaporization, watson_enthalpy_u, out, (tc, t_ref, h_ref, n, t)));
export!("Propagation of `watson_enthalpy`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in the unit of `h_ref`.", rm_chemprops_watson_enthalpy_propagate, rm_chemprops_watson_enthalpy_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vaporization, watson_enthalpy_propagate, 5, x, u, r, out, gradient, (tc, t_ref, h_ref, n, t)));
export!("Uncertain `pitzer_enthalpy`; one measured number per input; result in J/mol.", rm_chemprops_pitzer_enthalpy_u, rm_chemprops_pitzer_enthalpy_u_f32, (tc: meas, omega: meas, t: meas, out: m_out), unc!(vaporization, pitzer_enthalpy_u, out, (tc, omega, t)));
export!("Propagation of `pitzer_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol.", rm_chemprops_pitzer_enthalpy_propagate, rm_chemprops_pitzer_enthalpy_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vaporization, pitzer_enthalpy_propagate, 3, x, u, r, out, gradient, (tc, omega, t)));
export!("Uncertain `riedel_enthalpy`; one measured number per input; result in J/mol.", rm_chemprops_riedel_enthalpy_u, rm_chemprops_riedel_enthalpy_u_f32, (tc: meas, pc: meas, tb: meas, out: m_out), unc!(vaporization, riedel_enthalpy_u, out, (tc, pc, tb)));
export!("Propagation of `riedel_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol.", rm_chemprops_riedel_enthalpy_propagate, rm_chemprops_riedel_enthalpy_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vaporization, riedel_enthalpy_propagate, 3, x, u, r, out, gradient, (tc, pc, tb)));
export!("Uncertain `chen_enthalpy`; one measured number per input; result in J/mol.", rm_chemprops_chen_enthalpy_u, rm_chemprops_chen_enthalpy_u_f32, (tc: meas, pc: meas, tb: meas, out: m_out), unc!(vaporization, chen_enthalpy_u, out, (tc, pc, tb)));
export!("Propagation of `chen_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol.", rm_chemprops_chen_enthalpy_propagate, rm_chemprops_chen_enthalpy_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(vaporization, chen_enthalpy_propagate, 3, x, u, r, out, gradient, (tc, pc, tb)));
export!("Uncertain `lorentz_sigma`; one measured number per input; result in caller input units.", rm_chemprops_lorentz_sigma_u, rm_chemprops_lorentz_sigma_u_f32, (sigma_i: meas, sigma_j: meas, out: m_out), unc!(mixture, lorentz_sigma_u, out, (sigma_i, sigma_j)));
export!("Propagation of `lorentz_sigma`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in caller input units.", rm_chemprops_lorentz_sigma_propagate, rm_chemprops_lorentz_sigma_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(mixture, lorentz_sigma_propagate, 2, x, u, r, out, gradient, (sigma_i, sigma_j)));
export!("Uncertain `berthelot_epsilon`; one measured number per input; result in caller input units.", rm_chemprops_berthelot_epsilon_u, rm_chemprops_berthelot_epsilon_u_f32, (eps_i: meas, eps_j: meas, k_ij: meas, out: m_out), unc!(mixture, berthelot_epsilon_u, out, (eps_i, eps_j, k_ij)));
export!("Propagation of `berthelot_epsilon`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in caller input units.", rm_chemprops_berthelot_epsilon_propagate, rm_chemprops_berthelot_epsilon_propagate_f32, (x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), prop!(mixture, berthelot_epsilon_propagate, 3, x, u, r, out, gradient, (eps_i, eps_j, k_ij)));
export!("Uncertain `record_eval`; one measured temperature; result in the unit of the record form.", rm_chemprops_record_eval_u, rm_chemprops_record_eval_u_f32,
(record: rec_in, t: meas, out: m_out), {
    // SAFETY: run checked null; the caller guarantees an aligned readable record.
    let source = unsafe { &*record };
    let params: &[&[&str]] = &[names!(record), names!(t), names!(out)];
    let parsed = record_from_c(source, params)?;
    let [tm] = measured([t])?;
    let result = ricemath_chem_props::loader::record_eval_u(&parsed, tm);
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put_unc(result, &["t"], out) }
});
export!("Propagation of `record_eval`; 1 value, 1 standard deviation, optional 1x1 correlation, full gradient; result in the unit of the record form.", rm_chemprops_record_eval_propagate, rm_chemprops_record_eval_propagate_f32,
(record: rec_in, x: x_in, u: x_in, r: r_in, out: m_out, gradient: g_out), {
    // SAFETY: run checked null; the caller guarantees an aligned readable record.
    let source = unsafe { &*record };
    let params: &[&[&str]] = &[names!(record), names!(x), names!(u), names!(r), names!(out), names!(gradient)];
    let parsed = record_from_c(source, params)?;
    // SAFETY: run checked null; the caller guarantees readable arrays of one element.
    let (xs, us, rs) = unsafe { inputs::<_, 1>(x, u, r) };
    let result = ricemath_chem_props::loader::record_eval_propagate(&parsed, xs, us, rs);
    // SAFETY: run checked null; the caller guarantees writable outputs.
    unsafe { put_prop(result, &["t"], out, gradient) }
});
/// Numeric part of a parsed loader record; `present` is 0 for a blank or comment line.
/// Texts of the line are not copied. Form codes follow the core order, 0 `antoine` to 11 `shomate`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmChempropsRecord {
    /// 1 when a record was read, else 0.
    pub present: i32,
    /// Form code.
    pub form: i32,
    /// Number of coefficients used.
    pub count: u64,
    /// Lower bound in K.
    pub tmin: f64,
    /// Upper bound in K.
    pub tmax: f64,
    /// Coefficients in form order.
    pub coefficients: [f64; 8],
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
fn record_to_c(r: &Record<'_>) -> Result<RmChempropsRecord, Fault> {
    let unknown = || Fault {
        code: RM_CHEMPROPS_UNKNOWN_ERROR,
        field: "",
        reason: "unknown error",
    };
    let form = FORMS
        .iter()
        .position(|f| *f == r.form)
        .and_then(|p| i32::try_from(p).ok());
    Ok(RmChempropsRecord {
        present: 1,
        form: form.ok_or_else(unknown)?,
        count: u64::try_from(r.count).map_err(|_| unknown())?,
        tmin: r.tmin,
        tmax: r.tmax,
        coefficients: r.coefficients,
    })
}
fn record_from_c(r: &RmChempropsRecord, params: &[&[&str]]) -> Result<Record<'static>, Fault> {
    let bad = |name: &'static str, reason: &'static str| {
        fault_of(&Error::InvalidInput { name, reason }, params)
    };
    if r.present != 1 {
        return Err(bad("record", "must hold a parsed record"));
    }
    let form = usize::try_from(r.form)
        .ok()
        .and_then(|p| FORMS.get(p).copied());
    let compound = Compound::new("record", None, None).map_err(|e| fault_of(&e, params))?;
    Ok(Record {
        compound,
        property: "",
        form: form.ok_or_else(|| bad("form", "must be a form code"))?,
        tmin: r.tmin,
        tmax: r.tmax,
        coefficients: r.coefficients,
        count: usize::try_from(r.count).map_err(|_| bad("count", "must fit usize"))?,
    })
}
export!("Core `parse_record`; reads `line_len` UTF-8 bytes, writes the numeric record (K, caller units).", rm_chemprops_parse_record, rm_chemprops_parse_record_f32,
(line: text, line_len: len, out: rec_out), {
    // SAFETY: run checked null; the caller guarantees line_len readable bytes.
    let bytes = unsafe { core::slice::from_raw_parts(line.cast::<u8>(), line_len) };
    let params: &[&[&str]] = &[names!(line), names!(line_len), names!(out)];
    let text = core::str::from_utf8(bytes).map_err(|_| fault_of(&Error::InvalidInput {
        name: "line", reason: "must be UTF-8" }, params))?;
    let parsed = ricemath_chem_props::loader::parse_record(text).map_err(|e| fault_of(&e, params))?;
    let value = parsed.as_ref().map_or_else(|| Ok(RmChempropsRecord::default()), record_to_c)?;
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value); }
    Ok(())
});
export!("Core `record_eval`; result in the unit of the record form.", rm_chemprops_record_eval, rm_chemprops_record_eval_f32,
(record: rec_in, t: real, out: output), {
    // SAFETY: run checked null; the caller guarantees an aligned readable record.
    let source = unsafe { &*record };
    let params: &[&[&str]] = &[names!(record), names!(t), names!(out)];
    let parsed = record_from_c(source, params)?;
    let value = ricemath_chem_props::loader::record_eval(&parsed, t).map_err(|e| fault_of(&e, params))?;
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value); }
    Ok(())
});

export!("Core `wagner_temperature`; result in K.", rm_chemprops_wagner_temperature, rm_chemprops_wagner_temperature_f32, (coef: c4, tc: real, pc: real, p: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, wagner_temperature, (), coef, 4, (tc, pc, p, t_lo, t_hi), out));
export!("Core `wagner36_temperature`; result in K.", rm_chemprops_wagner36_temperature, rm_chemprops_wagner36_temperature_f32, (coef: c4, tc: real, pc: real, p: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, wagner36_temperature, (), coef, 4, (tc, pc, p, t_lo, t_hi), out));
export!("Core `dippr_100_temperature`; result in K.", rm_chemprops_dippr_100_temperature, rm_chemprops_dippr_100_temperature_f32, (c: c5, y: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, dippr_100_temperature, (), c, 5, (y, t_lo, t_hi), out));
export!("Core `dippr_101_temperature`; result in K.", rm_chemprops_dippr_101_temperature, rm_chemprops_dippr_101_temperature_f32, (c: c5, y: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, dippr_101_temperature, (), c, 5, (y, t_lo, t_hi), out));
export!("Core `dippr_102_temperature`; result in K.", rm_chemprops_dippr_102_temperature, rm_chemprops_dippr_102_temperature_f32, (c: c4, y: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, dippr_102_temperature, (), c, 4, (y, t_lo, t_hi), out));
export!("Core `dippr_104_temperature`; result in K.", rm_chemprops_dippr_104_temperature, rm_chemprops_dippr_104_temperature_f32, (c: c5, y: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, dippr_104_temperature, (), c, 5, (y, t_lo, t_hi), out));
export!("Core `dippr_105_temperature`; result in K.", rm_chemprops_dippr_105_temperature, rm_chemprops_dippr_105_temperature_f32, (c: c4, y: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, dippr_105_temperature, (), c, 4, (y, t_lo, t_hi), out));
export!("Core `dippr_106_temperature`; result in K.", rm_chemprops_dippr_106_temperature, rm_chemprops_dippr_106_temperature_f32, (c: c5, tc: real, y: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, dippr_106_temperature, (), c, 5, (tc, y, t_lo, t_hi), out));
export!("Core `dippr_107_temperature`; result in K.", rm_chemprops_dippr_107_temperature, rm_chemprops_dippr_107_temperature_f32, (c: c5, y: real, t_lo: real, t_hi: real, out: output), fixed!(inverse, dippr_107_temperature, (), c, 5, (y, t_lo, t_hi), out));
export!("Core `kay_tc`; result in the units of `tc`.", rm_chemprops_kay_tc, rm_chemprops_kay_tc_f32,
(x: slice, x_len: len, tc: slice, tc_len: len, out: output), {
    // SAFETY: run checked null; the caller guarantees x_len readable elements.
    let xs = unsafe { core::slice::from_raw_parts(x, x_len) };
    // SAFETY: run checked null; the caller guarantees tc_len readable elements.
    let values = unsafe { core::slice::from_raw_parts(tc, tc_len) };
    let value = ricemath_chem_props::mixture::kay_tc(xs, values).map_err(|e|
        fault_of(&e, &[names!(x), names!(x_len), names!(tc), names!(tc_len), names!(out)]))?;
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value); }
    Ok(())
});
export!("Core `kay_pc`; result in the units of `pc`.", rm_chemprops_kay_pc, rm_chemprops_kay_pc_f32,
(x: slice, x_len: len, pc: slice, pc_len: len, out: output), {
    // SAFETY: run checked null; the caller guarantees x_len readable elements.
    let xs = unsafe { core::slice::from_raw_parts(x, x_len) };
    // SAFETY: run checked null; the caller guarantees pc_len readable elements.
    let values = unsafe { core::slice::from_raw_parts(pc, pc_len) };
    let value = ricemath_chem_props::mixture::kay_pc(xs, values).map_err(|e|
        fault_of(&e, &[names!(x), names!(x_len), names!(pc), names!(pc_len), names!(out)]))?;
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value); }
    Ok(())
});
export!("Core `kay_omega`; result in the units of `omega`.", rm_chemprops_kay_omega, rm_chemprops_kay_omega_f32,
(x: slice, x_len: len, omega: slice, omega_len: len, out: output), {
    // SAFETY: run checked null; the caller guarantees x_len readable elements.
    let xs = unsafe { core::slice::from_raw_parts(x, x_len) };
    // SAFETY: run checked null; the caller guarantees omega_len readable elements.
    let values = unsafe { core::slice::from_raw_parts(omega, omega_len) };
    let value = ricemath_chem_props::mixture::kay_omega(xs, values).map_err(|e|
        fault_of(&e, &[names!(x), names!(x_len), names!(omega), names!(omega_len), names!(out)]))?;
    // SAFETY: run checked null; the caller guarantees a writable output.
    unsafe { put(out, value); }
    Ok(())
});
export!("Core `lorentz_sigma`; result in caller input units.", rm_chemprops_lorentz_sigma, rm_chemprops_lorentz_sigma_f32, (sigma_i: real, sigma_j: real, out: output), scalar!(mixture, lorentz_sigma, out, (sigma_i, sigma_j)));
export!("Core `berthelot_epsilon`; result in caller input units.", rm_chemprops_berthelot_epsilon, rm_chemprops_berthelot_epsilon_f32, (eps_i: real, eps_j: real, k_ij: real, out: output), scalar!(mixture, berthelot_epsilon, out, (eps_i, eps_j, k_ij)));

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr;
    #[test]
    fn copy_text_truncates_at_char_boundary_with_final_nul() {
        // Each "é" has 2 bytes; a cut at byte 3 is inside a character and must step back to 2.
        let out: [c_char; 4] = copy_text("ééé");
        assert_eq!(out.map(|c| c.to_ne_bytes()[0]), [0xC3, 0xA9, 0, 0]);
        let exact: [c_char; 4] = copy_text("abcd");
        assert_eq!(exact.map(|c| c.to_ne_bytes()[0]), [b'a', b'b', b'c', 0]);
        let short: [c_char; 4] = copy_text("ab");
        assert_eq!(short.map(|c| c.to_ne_bytes()[0]), [b'a', b'b', 0, 0]);
    }
    macro_rules! predicate_test {
        ($test:ident, $function:ident) => {
            #[test]
            fn $test() {
                let record = include_str!("../../tests/fixtures/records.tsv")
                    .lines()
                    .find(|line| line.starts_with("616\t"))
                    .unwrap();
                let key = record.split(';').nth(1).unwrap();
                let k = key.as_ptr().cast();
                let n = key.len();
                let mut out = -1;
                let mut detail = RmChempropsErrorDetail::default();
                // SAFETY: key bytes and both writable outputs are valid for this call.
                let code = unsafe { $function(k, n, &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!(out, i32::from(ricemath_chem_props::is_inchikey(key)));
                assert_eq!(detail, RmChempropsErrorDetail::default());
                let bad = [255_u8];
                let b = bad.as_ptr().cast();
                out = -1;
                // SAFETY: bad is readable and outputs are writable.
                let code = unsafe { $function(b, bad.len(), &raw mut out, &raw mut detail) };
                assert_eq!(code, 257);
                assert_eq!(out, -1);
                assert_eq!(text(&detail.field), "key");
                assert_eq!(text(&detail.reason), "must be UTF-8");
                // SAFETY: bad is readable, out writable, and null detail is permitted.
                let without_detail = unsafe { $function(b, 1, &raw mut out, ptr::null_mut()) };
                assert_eq!(without_detail, code);
                // SAFETY: null pointers are rejected before access.
                let code = unsafe { $function(ptr::null(), 0, ptr::null_mut(), &raw mut detail) };
                assert_eq!(code, 259);
                assert_eq!(text(&detail.field), "key");
                assert_eq!(text(&detail.reason), "the pointer is null");
                // SAFETY: key is readable and the null output is rejected before access.
                let code = unsafe { $function(k, n, ptr::null_mut(), &raw mut detail) };
                assert_eq!(code, 771);
                assert_eq!(text(&detail.field), "out");
                // SAFETY: null output is rejected and null detail is permitted.
                let code = unsafe { $function(k, n, ptr::null_mut(), ptr::null_mut()) };
                assert_eq!(code, 771);
            }
        };
    }

    struct Fixture<'a> {
        case: &'a str,
        t: &'a str,
        x: &'a str,
    }
    impl Fixture<'_> {
        fn field(&self, name: &str) -> &str {
            if name == "t" {
                return self.t;
            }
            if name == "sum" {
                return self.x;
            }
            include_str!("../../tests/fixtures/cases.tsv")
                .lines()
                .find_map(|line| {
                    let mut cols = line.split('\t');
                    (cols.next() == Some(self.case) && cols.next() == Some(name))
                        .then(|| cols.next().unwrap())
                })
                .unwrap()
        }
        fn scalar<T: core::str::FromStr>(&self, name: &str) -> T
        where
            T::Err: core::fmt::Debug,
        {
            self.field(name).parse().unwrap()
        }
        fn pair<T: core::str::FromStr>(&self, index: usize) -> T
        where
            T::Err: core::fmt::Debug,
        {
            self.x.split(',').nth(index).unwrap().parse().unwrap()
        }
        fn list<T: core::str::FromStr>(&self, name: &str) -> Vec<T>
        where
            T::Err: core::fmt::Debug,
        {
            self.field(name)
                .split(',')
                .filter(|v| !v.is_empty() && *v != "-")
                .map(|v| v.parse().unwrap())
                .collect()
        }
        fn array<T: core::str::FromStr, const N: usize>(&self) -> [T; N]
        where
            T::Err: core::fmt::Debug,
        {
            self.named_array("c")
        }
        fn named_array<T: core::str::FromStr, const N: usize>(&self, name: &str) -> [T; N]
        where
            T::Err: core::fmt::Debug,
        {
            let mut values = self.field(name).split(',');
            let result = core::array::from_fn(|_| values.next().unwrap().parse().unwrap());
            assert!(values.next().is_none());
            result
        }
    }
    macro_rules! core_arg {
        ($p:ident, real) => {
            $p
        };
        ($p:ident, coefficients) => {
            &$p
        };
    }
    macro_rules! c_arg {
        ($p:ident, real) => {
            $p
        };
        ($p:ident, coefficients) => {
            $p.as_ptr()
        };
    }
    macro_rules! check_input_null {
        ($ffi:ident, $ty:ty, ($c:ident: coefficients, $($p:ident: real),*)) => {{
            let mut out: $ty = -123.0;
            let sentinel = out.to_bits();
            let mut detail = RmChempropsErrorDetail::default();
            // SAFETY: null coefficient pointer is rejected before access; outputs are valid.
            let code = unsafe { $ffi(ptr::null(), $($p,)* &raw mut out, &raw mut detail) };
            assert_eq!(code, 259);
            assert_eq!(detail.code, code);
            assert_eq!(text(&detail.field), stringify!($c));
            assert_eq!(text(&detail.reason), "the pointer is null");
            assert_eq!(out.to_bits(), sentinel);
            // SAFETY: null required pointers are rejected; null detail is permitted.
            let code = unsafe { $ffi(ptr::null(), $($p,)* ptr::null_mut(), ptr::null_mut()) };
            assert_eq!(code, 259);
        }};
        ($ffi:ident, $ty:ty, ($($rest:tt)*)) => {};
    }
    macro_rules! fixture_values {
        (f64) => {
            include_str!("../../tests/fixtures/values.tsv")
        };
        (f32) => {
            include_str!("../../tests/fixtures/values_f32.tsv")
        };
    }
    macro_rules! numeric_test {
        ($test:ident, $ty:ident, $module:ident, $core:ident, $ffi:ident,
         $fixture:ident, ($($p:ident: $kind:ident = $input:expr),*)) => {
            #[test]
            fn $test() {
                let mut successes = 0;
                let mut errors = 0;
                for line in fixture_values!($ty).lines() {
                    let mut columns = line.split('\t');
                    if columns.next() != Some(stringify!($core)) { continue; }
                    let $fixture = Fixture { case: columns.next().unwrap(),
                        t: columns.next().unwrap(), x: columns.next().unwrap() };
                    $(let $p = $input;)*
                    let expected = ricemath_chem_props::$module::$core($(core_arg!($p, $kind)),*);
                    let mut out: $ty = -123.0;
                    let mut detail = RmChempropsErrorDetail::default();
                    // SAFETY: fixture arrays are readable; outputs are writable and disjoint.
                    let code = unsafe { $ffi($(c_arg!($p, $kind),)* &raw mut out, &raw mut detail) };
                    let expected_detail = match expected {
                        Ok(value) => {
                            successes += 1;
                            assert_eq!(out.to_bits(), value.to_bits());
                            RmChempropsErrorDetail::default()
                        }
                        Err(error) => {
                            errors += 1;
                            assert_eq!(out.to_bits(), { let sentinel: $ty = -123.0; sentinel.to_bits() });
                            let (code, field, reason) = match error {
                                Error::InvalidInput { name, reason } => {
                                    let position = [$(stringify!($p)),*].iter()
                                        .position(|&p| p == name).unwrap();
                                    (256 * (i32::try_from(position).unwrap() + 1) + 1, name, reason)
                                }
                                Error::NoValue { reason } => (2, "", reason),
                                _ => panic!("unexpected core error"),
                            };
                            RmChempropsErrorDetail { code, field: copy_text(field),
                                reason: copy_text(reason), ..RmChempropsErrorDetail::default() }
                        }
                    };
                    assert_eq!(code, expected_detail.code);
                    assert_eq!(detail, expected_detail);
                    let mut without_detail: $ty = -123.0;
                    // SAFETY: fixture inputs and output are valid; null detail is permitted.
                    let no_detail = unsafe { $ffi($(c_arg!($p, $kind),)* &raw mut without_detail, ptr::null_mut()) };
                    assert_eq!(no_detail, code);
                    assert_eq!(without_detail.to_bits(), out.to_bits());
                    // SAFETY: null output is rejected before any output access.
                    let null_out = unsafe { $ffi($(c_arg!($p, $kind),)* ptr::null_mut(), &raw mut detail) };
                    let position = [$(stringify!($p)),*].len() + 1;
                    assert_eq!(null_out, 256 * i32::try_from(position).unwrap() + 3);
                    assert_eq!(detail, Fault { code: null_out, field: "out", reason: "the pointer is null" }.detail());
                    // SAFETY: null output is rejected; null detail is permitted.
                    let null_both = unsafe { $ffi($(c_arg!($p, $kind),)* ptr::null_mut(), ptr::null_mut()) };
                    assert_eq!(null_both, null_out);
                    check_input_null!($ffi, $ty, ($($p: $kind),*));
                }
                assert!(successes > 0 && errors > 0);
            }
        };
    }
    numeric_test!(cg_tc_f64, f64, constantinou_gani, cg_tc, rm_chemprops_cg_tc, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(cg_tc_f32, f32, constantinou_gani, cg_tc, rm_chemprops_cg_tc_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(cg_pc_f64, f64, constantinou_gani, cg_pc, rm_chemprops_cg_pc, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(cg_pc_f32, f32, constantinou_gani, cg_pc, rm_chemprops_cg_pc_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(cg_vc_f64, f64, constantinou_gani, cg_vc, rm_chemprops_cg_vc, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(cg_vc_f32, f32, constantinou_gani, cg_vc, rm_chemprops_cg_vc_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(cg_tb_f64, f64, constantinou_gani, cg_tb, rm_chemprops_cg_tb, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(cg_tb_f32, f32, constantinou_gani, cg_tb, rm_chemprops_cg_tb_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(cg_tm_f64, f64, constantinou_gani, cg_tm, rm_chemprops_cg_tm, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(cg_tm_f32, f32, constantinou_gani, cg_tm, rm_chemprops_cg_tm_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(cg_omega_f64, f64, constantinou_gani, cg_omega, rm_chemprops_cg_omega, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(cg_omega_f32, f32, constantinou_gani, cg_omega, rm_chemprops_cg_omega_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(rackett_volume_f64, f64, density, rackett_volume, rm_chemprops_rackett_volume, f, (tc: real = f.scalar::<f64>("tc"), pc: real = f.scalar::<f64>("pc"), zra: real = f.scalar::<f64>("zra"), t: real = f.scalar::<f64>("t")));
    numeric_test!(rackett_volume_f32, f32, density, rackett_volume, rm_chemprops_rackett_volume_f32, f, (tc: real = f.scalar::<f32>("tc"), pc: real = f.scalar::<f32>("pc"), zra: real = f.scalar::<f32>("zra"), t: real = f.scalar::<f32>("t")));
    numeric_test!(rackett_volume_ref_f64, f64, density, rackett_volume_ref, rm_chemprops_rackett_volume_ref, f, (tc: real = f.scalar::<f64>("tc"), zra: real = f.scalar::<f64>("zra"), t_ref: real = f.scalar::<f64>("t_ref"), v_ref: real = f.scalar::<f64>("v_ref"), t: real = f.scalar::<f64>("t")));
    numeric_test!(rackett_volume_ref_f32, f32, density, rackett_volume_ref, rm_chemprops_rackett_volume_ref_f32, f, (tc: real = f.scalar::<f32>("tc"), zra: real = f.scalar::<f32>("zra"), t_ref: real = f.scalar::<f32>("t_ref"), v_ref: real = f.scalar::<f32>("v_ref"), t: real = f.scalar::<f32>("t")));
    numeric_test!(costald_volume_f64, f64, density, costald_volume, rm_chemprops_costald_volume, f, (tc: real = f.scalar::<f64>("tc"), v_star: real = f.scalar::<f64>("v_star"), omega: real = f.scalar::<f64>("omega"), t: real = f.scalar::<f64>("t")));
    numeric_test!(costald_volume_f32, f32, density, costald_volume, rm_chemprops_costald_volume_f32, f, (tc: real = f.scalar::<f32>("tc"), v_star: real = f.scalar::<f32>("v_star"), omega: real = f.scalar::<f32>("omega"), t: real = f.scalar::<f32>("t")));
    numeric_test!(dippr_100_f64, f64, dippr, dippr_100, rm_chemprops_dippr_100, f, (c: coefficients = f.array::<f64, 5>(), t: real = f.scalar::<f64>("t")));
    numeric_test!(dippr_100_f32, f32, dippr, dippr_100, rm_chemprops_dippr_100_f32, f, (c: coefficients = f.array::<f32, 5>(), t: real = f.scalar::<f32>("t")));
    numeric_test!(dippr_101_f64, f64, dippr, dippr_101, rm_chemprops_dippr_101, f, (c: coefficients = f.array::<f64, 5>(), t: real = f.scalar::<f64>("t")));
    numeric_test!(dippr_101_f32, f32, dippr, dippr_101, rm_chemprops_dippr_101_f32, f, (c: coefficients = f.array::<f32, 5>(), t: real = f.scalar::<f32>("t")));
    numeric_test!(dippr_102_f64, f64, dippr, dippr_102, rm_chemprops_dippr_102, f, (c: coefficients = f.array::<f64, 4>(), t: real = f.scalar::<f64>("t")));
    numeric_test!(dippr_102_f32, f32, dippr, dippr_102, rm_chemprops_dippr_102_f32, f, (c: coefficients = f.array::<f32, 4>(), t: real = f.scalar::<f32>("t")));
    numeric_test!(dippr_104_f64, f64, dippr, dippr_104, rm_chemprops_dippr_104, f, (c: coefficients = f.array::<f64, 5>(), t: real = f.scalar::<f64>("t")));
    numeric_test!(dippr_104_f32, f32, dippr, dippr_104, rm_chemprops_dippr_104_f32, f, (c: coefficients = f.array::<f32, 5>(), t: real = f.scalar::<f32>("t")));
    numeric_test!(dippr_105_f64, f64, dippr, dippr_105, rm_chemprops_dippr_105, f, (c: coefficients = f.array::<f64, 4>(), t: real = f.scalar::<f64>("t")));
    numeric_test!(dippr_105_f32, f32, dippr, dippr_105, rm_chemprops_dippr_105_f32, f, (c: coefficients = f.array::<f32, 4>(), t: real = f.scalar::<f32>("t")));
    numeric_test!(dippr_106_f64, f64, dippr, dippr_106, rm_chemprops_dippr_106, f, (c: coefficients = f.array::<f64, 5>(), tc: real = f.scalar::<f64>("tc"), t: real = f.scalar::<f64>("t")));
    numeric_test!(dippr_106_f32, f32, dippr, dippr_106, rm_chemprops_dippr_106_f32, f, (c: coefficients = f.array::<f32, 5>(), tc: real = f.scalar::<f32>("tc"), t: real = f.scalar::<f32>("t")));
    numeric_test!(dippr_107_f64, f64, dippr, dippr_107, rm_chemprops_dippr_107, f, (c: coefficients = f.array::<f64, 5>(), t: real = f.scalar::<f64>("t")));
    numeric_test!(dippr_107_f32, f32, dippr, dippr_107, rm_chemprops_dippr_107_f32, f, (c: coefficients = f.array::<f32, 5>(), t: real = f.scalar::<f32>("t")));
    macro_rules! group_test {
        ($test:ident, $ty:ident, $ffi:ident) => {
            #[test]
            fn $test() {
                let sentinel: $ty = -123.0;
                let (mut successes, mut errors) = (0, 0);
                for line in fixture_values!($ty).lines() {
                    let mut columns = line.split('\t');
                    if columns.next() != Some("group_sum") {
                        continue;
                    }
                    let f = Fixture {
                        case: columns.next().unwrap(),
                        t: columns.next().unwrap(),
                        x: columns.next().unwrap(),
                    };
                    let counts: Vec<$ty> = f.list("counts");
                    let values: Vec<$ty> = f.list("values");
                    let (c, v) = (counts.as_ptr(), values.as_ptr());
                    let (cn, vn) = (counts.len(), values.len());
                    let nul: *const $ty = ptr::null();
                    let mut out = sentinel;
                    let mut detail = RmChempropsErrorDetail::default();
                    // SAFETY: the vectors are readable for their lengths; outputs are writable.
                    let code = unsafe { $ffi(c, cn, v, vn, &raw mut out, &raw mut detail) };
                    match ricemath_chem_props::groups::group_sum(&counts, &values) {
                        Ok(value) => {
                            successes += 1;
                            assert_eq!(code, 0);
                            assert_eq!(out.to_bits(), value.to_bits());
                            assert_eq!(detail, RmChempropsErrorDetail::default());
                        }
                        Err(Error::InvalidInput { name, reason }) => {
                            errors += 1;
                            let position = ["counts", "counts_len", "values", "values_len"]
                                .iter()
                                .position(|&p| p == name)
                                .unwrap();
                            let expected = 256 * (i32::try_from(position).unwrap() + 1) + 1;
                            assert_eq!(code, expected);
                            assert_eq!(out.to_bits(), sentinel.to_bits());
                            assert_eq!(text(&detail.field), name);
                            assert_eq!(text(&detail.reason), reason);
                            // SAFETY: inputs are readable; null detail is permitted.
                            let nd = ptr::null_mut();
                            // SAFETY: inputs are readable; null detail is permitted.
                            let no_detail = unsafe { $ffi(c, cn, v, vn, &raw mut out, nd) };
                            assert_eq!(no_detail, code);
                        }
                        Err(Error::NoValue { .. }) => {
                            errors += 1;
                            assert_eq!(code, 2);
                            assert_eq!(out.to_bits(), sentinel.to_bits());
                        }
                        Err(_) => panic!("unexpected core error"),
                    }
                    // SAFETY: null output is rejected before access.
                    let code = unsafe { $ffi(c, cn, v, vn, ptr::null_mut(), &raw mut detail) };
                    assert_eq!(code, 1283);
                    assert_eq!(text(&detail.field), "out");
                    // SAFETY: null output and null detail are both handled.
                    let code = unsafe { $ffi(c, cn, v, vn, ptr::null_mut(), ptr::null_mut()) };
                    assert_eq!(code, 1283);
                    // SAFETY: null counts is rejected before access.
                    let code = unsafe { $ffi(nul, 0, v, vn, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 259);
                    assert_eq!(text(&detail.field), "counts");
                    // SAFETY: null values is rejected before access.
                    let code = unsafe { $ffi(c, cn, nul, 0, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 771);
                    assert_eq!(text(&detail.field), "values");
                }
                assert!(successes > 0 && errors > 0);
            }
        };
    }
    numeric_test!(joback_tb_f64, f64, joback, joback_tb, rm_chemprops_joback_tb, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(joback_tb_f32, f32, joback, joback_tb, rm_chemprops_joback_tb_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(joback_tm_f64, f64, joback, joback_tm, rm_chemprops_joback_tm, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(joback_tm_f32, f32, joback, joback_tm, rm_chemprops_joback_tm_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(joback_vc_f64, f64, joback, joback_vc, rm_chemprops_joback_vc, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(joback_vc_f32, f32, joback, joback_vc, rm_chemprops_joback_vc_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(joback_hf_f64, f64, joback, joback_hf, rm_chemprops_joback_hf, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(joback_hf_f32, f32, joback, joback_hf, rm_chemprops_joback_hf_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(joback_gf_f64, f64, joback, joback_gf, rm_chemprops_joback_gf, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(joback_gf_f32, f32, joback, joback_gf, rm_chemprops_joback_gf_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(joback_hvap_f64, f64, joback, joback_hvap, rm_chemprops_joback_hvap, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(joback_hvap_f32, f32, joback, joback_hvap, rm_chemprops_joback_hvap_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(joback_hfus_f64, f64, joback, joback_hfus, rm_chemprops_joback_hfus, f, (sum: real = f.scalar::<f64>("sum")));
    numeric_test!(joback_hfus_f32, f32, joback, joback_hfus, rm_chemprops_joback_hfus_f32, f, (sum: real = f.scalar::<f32>("sum")));
    numeric_test!(joback_tc_f64, f64, joback, joback_tc, rm_chemprops_joback_tc, f, (tb: real = f.pair::<f64>(0), sum: real = f.pair::<f64>(1)));
    numeric_test!(joback_tc_f32, f32, joback, joback_tc, rm_chemprops_joback_tc_f32, f, (tb: real = f.pair::<f32>(0), sum: real = f.pair::<f32>(1)));
    numeric_test!(joback_pc_f64, f64, joback, joback_pc, rm_chemprops_joback_pc, f, (atoms: real = f.pair::<f64>(0), sum: real = f.pair::<f64>(1)));
    numeric_test!(joback_pc_f32, f32, joback, joback_pc, rm_chemprops_joback_pc_f32, f, (atoms: real = f.pair::<f32>(0), sum: real = f.pair::<f32>(1)));
    numeric_test!(joback_cp_f64, f64, joback, joback_cp, rm_chemprops_joback_cp, f, (sums: coefficients = f.named_array::<f64, 4>("sums"), t: real = f.scalar::<f64>("t")));
    numeric_test!(joback_viscosity_f64, f64, joback, joback_viscosity, rm_chemprops_joback_viscosity, f, (mw: real = f.scalar::<f64>("mw"), sums: coefficients = f.named_array::<f64, 2>("sums"), t: real = f.scalar::<f64>("t")));
    numeric_test!(joback_cp_f32, f32, joback, joback_cp, rm_chemprops_joback_cp_f32, f, (sums: coefficients = f.named_array::<f32, 4>("sums"), t: real = f.scalar::<f32>("t")));
    numeric_test!(joback_viscosity_f32, f32, joback, joback_viscosity, rm_chemprops_joback_viscosity_f32, f, (mw: real = f.scalar::<f32>("mw"), sums: coefficients = f.named_array::<f32, 2>("sums"), t: real = f.scalar::<f32>("t")));
    macro_rules! both {
        ($t64:ident, $t32:ident, $module:ident, $core:ident, $f64:ident, $f32:ident,
         ($($p:ident: $kind:ident = $get:ident($($arg:tt)*)),*)) => {
            numeric_test!($t64, f64, $module, $core, $f64, f, ($($p: $kind = f.$get::<f64 $($arg)*),*));
            numeric_test!($t32, f32, $module, $core, $f32, f, ($($p: $kind = f.$get::<f32 $($arg)*),*));
        };
    }
    both!(lydersen_tc_f64, lydersen_tc_f32, lydersen, lydersen_tc, rm_chemprops_lydersen_tc, rm_chemprops_lydersen_tc_f32, (tb: real = pair(>(0)), sum: real = pair(>(1))));
    both!(lydersen_pc_f64, lydersen_pc_f32, lydersen, lydersen_pc, rm_chemprops_lydersen_pc, rm_chemprops_lydersen_pc_f32, (mw: real = pair(>(0)), sum: real = pair(>(1))));
    both!(lydersen_vc_f64, lydersen_vc_f32, lydersen, lydersen_vc, rm_chemprops_lydersen_vc, rm_chemprops_lydersen_vc_f32, (sum: real = scalar(>("sum"))));
    both!(nasa7_cp_r_f64, nasa7_cp_r_f32, nasa, nasa7_cp_r, rm_chemprops_nasa7_cp_r, rm_chemprops_nasa7_cp_r_f32, (a: coefficients = named_array(, 7>("a")), t: real = scalar(>("t"))));
    both!(nasa7_h_rt_f64, nasa7_h_rt_f32, nasa, nasa7_h_rt, rm_chemprops_nasa7_h_rt, rm_chemprops_nasa7_h_rt_f32, (a: coefficients = named_array(, 7>("a")), t: real = scalar(>("t"))));
    both!(nasa7_s_r_f64, nasa7_s_r_f32, nasa, nasa7_s_r, rm_chemprops_nasa7_s_r, rm_chemprops_nasa7_s_r_f32, (a: coefficients = named_array(, 7>("a")), t: real = scalar(>("t"))));
    both!(nasa9_cp_r_f64, nasa9_cp_r_f32, nasa, nasa9_cp_r, rm_chemprops_nasa9_cp_r, rm_chemprops_nasa9_cp_r_f32, (a: coefficients = named_array(, 9>("a")), t: real = scalar(>("t"))));
    both!(nasa9_h_rt_f64, nasa9_h_rt_f32, nasa, nasa9_h_rt, rm_chemprops_nasa9_h_rt, rm_chemprops_nasa9_h_rt_f32, (a: coefficients = named_array(, 9>("a")), t: real = scalar(>("t"))));
    both!(nasa9_s_r_f64, nasa9_s_r_f32, nasa, nasa9_s_r, rm_chemprops_nasa9_s_r, rm_chemprops_nasa9_s_r_f32, (a: coefficients = named_array(, 9>("a")), t: real = scalar(>("t"))));
    both!(shomate_cp_f64, shomate_cp_f32, nasa, shomate_cp, rm_chemprops_shomate_cp, rm_chemprops_shomate_cp_f32, (c: coefficients = named_array(, 8>("c")), t: real = scalar(>("t"))));
    both!(shomate_enthalpy_f64, shomate_enthalpy_f32, nasa, shomate_enthalpy, rm_chemprops_shomate_enthalpy, rm_chemprops_shomate_enthalpy_f32, (c: coefficients = named_array(, 8>("c")), t: real = scalar(>("t"))));
    both!(shomate_entropy_f64, shomate_entropy_f32, nasa, shomate_entropy, rm_chemprops_shomate_entropy, rm_chemprops_shomate_entropy_f32, (c: coefficients = named_array(, 8>("c")), t: real = scalar(>("t"))));
    both!(letsou_f64, letsou_f32, transport, letsou_stiel_viscosity, rm_chemprops_letsou_stiel_viscosity, rm_chemprops_letsou_stiel_viscosity_f32, (tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), omega: real = scalar(>("omega")), mw: real = scalar(>("mw")), t: real = scalar(>("t"))));
    both!(chapman_f64, chapman_f32, transport, chapman_enskog_viscosity, rm_chemprops_chapman_enskog_viscosity, rm_chemprops_chapman_enskog_viscosity_f32, (mw: real = scalar(>("mw")), sigma: real = scalar(>("sigma")), eps_k: real = scalar(>("eps_k")), t: real = scalar(>("t"))));
    both!(sato_f64, sato_f32, transport, sato_riedel_conductivity, rm_chemprops_sato_riedel_conductivity, rm_chemprops_sato_riedel_conductivity_f32, (tc: real = scalar(>("tc")), tb: real = scalar(>("tb")), mw: real = scalar(>("mw")), t: real = scalar(>("t"))));
    both!(eucken_f64, eucken_f32, transport, eucken_conductivity, rm_chemprops_eucken_conductivity, rm_chemprops_eucken_conductivity_f32, (mw: real = scalar(>("mw")), cv: real = pair(>(0)), eta: real = pair(>(1))));
    both!(eucken_mod_f64, eucken_mod_f32, transport, eucken_modified_conductivity, rm_chemprops_eucken_modified_conductivity, rm_chemprops_eucken_modified_conductivity_f32, (mw: real = scalar(>("mw")), cv: real = pair(>(0)), eta: real = pair(>(1))));
    both!(antoine_p_f64, antoine_p_f32, vapor, antoine_pressure, rm_chemprops_antoine_pressure, rm_chemprops_antoine_pressure_f32, (a: real = scalar(>("a")), b: real = scalar(>("b")), c: real = scalar(>("c")), t: real = scalar(>("t"))));
    both!(antoine_t_f64, antoine_t_f32, vapor, antoine_temperature, rm_chemprops_antoine_temperature, rm_chemprops_antoine_temperature_f32, (a: real = scalar(>("a")), b: real = scalar(>("b")), c: real = scalar(>("c")), p: real = scalar(>("sum"))));
    both!(wagner_f64, wagner_f32, vapor, wagner_pressure, rm_chemprops_wagner_pressure, rm_chemprops_wagner_pressure_f32, (coef: coefficients = named_array(, 4>("coef")), tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), t: real = scalar(>("t"))));
    both!(wagner36_f64, wagner36_f32, vapor, wagner36_pressure, rm_chemprops_wagner36_pressure, rm_chemprops_wagner36_pressure_f32, (coef: coefficients = named_array(, 4>("coef")), tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), t: real = scalar(>("t"))));
    both!(lee_kesler_p_f64, lee_kesler_p_f32, vapor_cs, lee_kesler_pressure, rm_chemprops_lee_kesler_pressure, rm_chemprops_lee_kesler_pressure_f32, (tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), omega: real = scalar(>("omega")), t: real = scalar(>("t"))));
    both!(ambrose_f64, ambrose_f32, vapor_cs, ambrose_walton_pressure, rm_chemprops_ambrose_walton_pressure, rm_chemprops_ambrose_walton_pressure_f32, (tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), omega: real = scalar(>("omega")), t: real = scalar(>("t"))));
    both!(acentric_f64, acentric_f32, vapor_cs, acentric_factor, rm_chemprops_acentric_factor, rm_chemprops_acentric_factor_f32, (pc: real = scalar(>("pc")), psat: real = scalar(>("sum"))));
    both!(lk_acentric_f64, lk_acentric_f32, vapor_cs, lee_kesler_acentric, rm_chemprops_lee_kesler_acentric, rm_chemprops_lee_kesler_acentric_f32, (tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), tb: real = scalar(>("sum"))));
    both!(watson_f64, watson_f32, vaporization, watson_enthalpy, rm_chemprops_watson_enthalpy, rm_chemprops_watson_enthalpy_f32, (tc: real = scalar(>("tc")), t_ref: real = scalar(>("t_ref")), h_ref: real = scalar(>("h_ref")), n: real = scalar(>("n")), t: real = scalar(>("t"))));
    both!(pitzer_f64, pitzer_f32, vaporization, pitzer_enthalpy, rm_chemprops_pitzer_enthalpy, rm_chemprops_pitzer_enthalpy_f32, (tc: real = scalar(>("tc")), omega: real = scalar(>("omega")), t: real = scalar(>("t"))));
    both!(riedel_f64, riedel_f32, vaporization, riedel_enthalpy, rm_chemprops_riedel_enthalpy, rm_chemprops_riedel_enthalpy_f32, (tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), tb: real = scalar(>("sum"))));
    both!(chen_f64, chen_f32, vaporization, chen_enthalpy, rm_chemprops_chen_enthalpy, rm_chemprops_chen_enthalpy_f32, (tc: real = scalar(>("tc")), pc: real = scalar(>("pc")), tb: real = scalar(>("sum"))));
    macro_rules! loader_test {
        ($test:ident, $ty:ident, $parse:ident, $eval:ident) => {
            mod $test {
                use super::*;

                #[test]
                fn round_trip_and_eval_errors() {
                    let line = include_str!("../../tests/fixtures/records.tsv")
                        .lines()
                        .find(|l| l.starts_with("615\t"))
                        .unwrap()
                        .split_once('\t')
                        .unwrap()
                        .1;
                    let expected = ricemath_chem_props::loader::parse_record(line)
                        .unwrap()
                        .unwrap();
                    let mut rec = RmChempropsRecord {
                        present: -1,
                        ..RmChempropsRecord::default()
                    };
                    let mut detail = RmChempropsErrorDetail::default();
                    // SAFETY: the line is readable; outputs are writable.
                    let code = unsafe {
                        $parse(
                            line.as_ptr().cast(),
                            line.len(),
                            &raw mut rec,
                            &raw mut detail,
                        )
                    };
                    assert_eq!(code, 0);
                    assert_eq!(detail, RmChempropsErrorDetail::default());
                    assert_eq!(
                        (rec.present, rec.form, rec.count),
                        (1, 0, u64::try_from(expected.count).unwrap())
                    );
                    assert_eq!(rec.tmin.to_bits(), expected.tmin.to_bits());
                    assert_eq!(rec.tmax.to_bits(), expected.tmax.to_bits());
                    for (a, b) in rec.coefficients.iter().zip(expected.coefficients.iter()) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                    let t: $ty = 300.0;
                    let core_value =
                        ricemath_chem_props::loader::record_eval(&expected, t).unwrap();
                    let mut out: $ty = -123.0;
                    // SAFETY: the record and outputs are valid.
                    let code = unsafe { $eval(&raw const rec, t, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 0);
                    assert_eq!(out.to_bits(), core_value.to_bits());
                    out = -123.0;
                    // SAFETY: out of range t gives a core error; outputs are valid.
                    let code = unsafe { $eval(&raw const rec, 1.0, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 513);
                    let sentinel: $ty = -123.0;
                    assert_eq!(out.to_bits(), sentinel.to_bits());
                    assert_eq!(text(&detail.field), "t");
                    assert_eq!(
                        text(&detail.reason),
                        "must be in the record temperature range"
                    );
                    // SAFETY: valid pointers; null detail is permitted.
                    let code = unsafe { $eval(&raw const rec, 1.0, &raw mut out, ptr::null_mut()) };
                    assert_eq!(code, 513);
                    let code =
                        // SAFETY: null output is rejected before access.
                        unsafe { $eval(&raw const rec, t, ptr::null_mut(), &raw mut detail) };
                    assert_eq!(code, 771);
                    assert_eq!(text(&detail.field), "out");
                    // SAFETY: null record is rejected before access.
                    let code = unsafe { $eval(ptr::null(), t, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 259);
                    assert_eq!(text(&detail.field), "record");
                    let code =
                        // SAFETY: null output and null detail are both handled.
                        unsafe { $eval(&raw const rec, t, ptr::null_mut(), ptr::null_mut()) };
                    assert_eq!(code, 771);
                }

                #[test]
                fn parse_errors_and_blank() {
                    let mut rec = RmChempropsRecord {
                        present: -1,
                        ..RmChempropsRecord::default()
                    };
                    let mut detail = RmChempropsErrorDetail::default();
                    let bad = "a;b";
                    let before = rec;
                    // SAFETY: the line is readable; outputs are writable.
                    let code = unsafe {
                        $parse(
                            bad.as_ptr().cast(),
                            bad.len(),
                            &raw mut rec,
                            &raw mut detail,
                        )
                    };
                    assert_eq!(code, 1);
                    assert_eq!(text(&detail.field), "fields");
                    assert!(!text(&detail.reason).is_empty());
                    assert_eq!(rec, before);
                    // SAFETY: valid line and output; null detail is permitted.
                    let code = unsafe {
                        $parse(
                            bad.as_ptr().cast(),
                            bad.len(),
                            &raw mut rec,
                            ptr::null_mut(),
                        )
                    };
                    assert_eq!(code, 1);
                    // SAFETY: null output is rejected before access.
                    let code = unsafe {
                        $parse(
                            bad.as_ptr().cast(),
                            bad.len(),
                            ptr::null_mut(),
                            &raw mut detail,
                        )
                    };
                    assert_eq!(code, 771);
                    assert_eq!(text(&detail.field), "out");
                    // SAFETY: null line is rejected before access.
                    let code = unsafe { $parse(ptr::null(), 0, &raw mut rec, &raw mut detail) };
                    assert_eq!(code, 259);
                    assert_eq!(text(&detail.field), "line");
                    // SAFETY: null output and null detail are both handled.
                    let code = unsafe {
                        $parse(
                            bad.as_ptr().cast(),
                            bad.len(),
                            ptr::null_mut(),
                            ptr::null_mut(),
                        )
                    };
                    assert_eq!(code, 771);
                    // SAFETY: a blank line is readable and parses to an absent record.
                    let code = unsafe { $parse(c"".as_ptr(), 0, &raw mut rec, &raw mut detail) };
                    assert_eq!((code, rec.present), (0, 0));
                }
            }
        };
    }
    loader_test!(
        loader_f64,
        f64,
        rm_chemprops_parse_record,
        rm_chemprops_record_eval
    );
    loader_test!(
        loader_f32,
        f32,
        rm_chemprops_parse_record_f32,
        rm_chemprops_record_eval_f32
    );
    #[test]
    fn record_layout() {
        assert_eq!(size_of::<RmChempropsRecord>(), 96);
        assert_eq!(offset_of!(RmChempropsRecord, present), 0);
        assert_eq!(offset_of!(RmChempropsRecord, form), 4);
        assert_eq!(offset_of!(RmChempropsRecord, count), 8);
        assert_eq!(offset_of!(RmChempropsRecord, tmin), 16);
        assert_eq!(offset_of!(RmChempropsRecord, tmax), 24);
        assert_eq!(offset_of!(RmChempropsRecord, coefficients), 32);
    }
    group_test!(group_sum_f64, f64, rm_chemprops_group_sum);
    group_test!(group_sum_f32, f32, rm_chemprops_group_sum_f32);
    fn text(bytes: &[c_char]) -> String {
        let bytes = bytes.iter().take_while(|&&b| b != 0);
        String::from_utf8(bytes.map(|b| b.to_ne_bytes()[0]).collect()).unwrap()
    }
    predicate_test!(predicate_f64, rm_chemprops_is_inchikey);
    predicate_test!(predicate_f32, rm_chemprops_is_inchikey_f32);
    #[test]
    fn detail_layout() {
        macro_rules! offsets {
            ($($field:ident => $offset:literal),*) => {
                $(assert_eq!(offset_of!(RmChempropsErrorDetail, $field), $offset);)*
            };
        }
        assert_eq!(size_of::<RmChempropsErrorDetail>(), 208);
        offsets!(code => 0, set => 4, expected => 8, found => 16, index => 24,
            expected_value => 32, found_value => 40, field => 48, reason => 80);
    }
    #[test]
    fn errors_and_fixed_functions() {
        let e = Error::InvalidInput {
            name: "alias",
            reason: "bad",
        };
        assert_eq!(error_code(&e, &[&[], &["x", "alias"], &["alias"]]), 513);
        assert_eq!(error_code(&e, &[]), RM_CHEMPROPS_INVALID_INPUT);
        let fault = fault_of(&e, &[&["alias"]]);
        assert_eq!(text(&fault.detail().field), "alias");
        assert_eq!(text(&fault.detail().reason), "bad");
        let e = Error::NoValue {
            reason: "no result",
        };
        assert_eq!(error_code(&e, &[]), RM_CHEMPROPS_NO_VALUE);
        assert_eq!(text(&fault_of(&e, &[]).detail().reason), "no result");
        assert_eq!(text(&copy_text::<4>("éé")), "é");
        assert_eq!(rm_chemprops_error_kind(771), 3);
        // SAFETY: the fixed functions return static zero-terminated strings.
        let name = unsafe { core::ffi::CStr::from_ptr(rm_chemprops_error_kind_name(771)) };
        assert_eq!(name, c"null_pointer");
        // SAFETY: the version is a static zero-terminated string.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_chemprops_version()) };
        assert_eq!(version.to_bytes(), ricemath_chem_props::VERSION.as_bytes());
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_becomes_fault() {
        let result = run(&[], || std::panic::resume_unwind(Box::new(())));
        let fault = result.unwrap_err();
        assert_eq!(fault.code, RM_CHEMPROPS_PANIC);
        let detail = fault.detail();
        assert_eq!(text(&detail.reason), "the library had an internal error");
    }
}
