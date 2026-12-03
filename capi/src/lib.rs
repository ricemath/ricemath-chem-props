//! Stateless C boundary for chemical property functions.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_chem_props::Error;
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
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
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
macro_rules! abi {
    (text) => { *const c_char }; (len) => { usize }; (boolean) => { *mut i32 };
}
macro_rules! null {
    ($p:ident, text) => {
        $p.is_null()
    };
    ($p:ident, len) => {
        false
    };
    ($p:ident, boolean) => {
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
        #[doc = $doc]
        /// # Safety
        /// Input buffers must be readable for their lengths; outputs and optional detail
        /// must be aligned, writable and disjoint from inputs and each other.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: abi!($kind),)* detail: *mut RmChempropsErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || $body);
            // SAFETY: detail obeys this function's caller contract.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        /// # Safety
        /// Same pointer and buffer requirements as the double-precision entry point.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($p: abi!($kind),)* detail: *mut RmChempropsErrorDetail) -> i32 {
            // SAFETY: both entry points have identical pointer contracts and types.
            unsafe { $name($($p,)* detail) }
        }
    };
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
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr;
    macro_rules! predicate_test {
        ($test:ident, $function:ident) => {
            #[test]
            fn $test() {
                // Given a fixture key, when called through C, then the core predicate agrees.
                let record = include_str!("../../tests/fixtures/records.tsv")
                    .lines()
                    .find(|line| line.starts_with("616\t"))
                    .unwrap();
                let key = record.split(';').nth(1).unwrap();
                let mut out = -1;
                let mut detail = RmChempropsErrorDetail::default();
                // SAFETY: key bytes and both writable outputs are valid for this call.
                let code = unsafe {
                    $function(
                        key.as_ptr().cast(),
                        key.len(),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0);
                assert_eq!(out, i32::from(ricemath_chem_props::is_inchikey(key)));
                assert_eq!(detail, RmChempropsErrorDetail::default());
                // Given invalid UTF-8, then the output stays unchanged and detail identifies key.
                let bad = [255_u8];
                out = -1;
                // SAFETY: bad is readable and outputs are writable.
                let code = unsafe {
                    $function(
                        bad.as_ptr().cast(),
                        bad.len(),
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 257);
                assert_eq!(out, -1);
                assert_eq!(text(&detail.field), "key");
                assert_eq!(text(&detail.reason), "must be UTF-8");
                assert_eq!(
                    // SAFETY: bad is readable, out writable, and null detail is permitted.
                    unsafe { $function(bad.as_ptr().cast(), 1, &raw mut out, ptr::null_mut()) },
                    code
                );
                assert_eq!(
                    // SAFETY: null pointers are rejected before access.
                    unsafe { $function(ptr::null(), 0, ptr::null_mut(), &raw mut detail) },
                    259
                );
                assert_eq!(text(&detail.field), "key");
                assert_eq!(text(&detail.reason), "the pointer is null");
                assert_eq!(
                    // SAFETY: key is readable and the null output is rejected before access.
                    unsafe {
                        $function(
                            key.as_ptr().cast(),
                            key.len(),
                            ptr::null_mut(),
                            &raw mut detail,
                        )
                    },
                    771
                );
                assert_eq!(text(&detail.field), "out");
            }
        };
    }
    fn text(bytes: &[c_char]) -> String {
        bytes
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| char::from(b.to_ne_bytes()[0]))
            .collect()
    }
    predicate_test!(predicate_f64, rm_chemprops_is_inchikey);
    predicate_test!(predicate_f32, rm_chemprops_is_inchikey_f32);
    #[test]
    fn detail_layout() {
        // Given the detail, when inspected, then its layout matches the C ABI.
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
        // Given core errors, when mapped, then names locate the first matching parameter.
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
        // Given long UTF-8, then truncation preserves whole characters and zero termination.
        assert_eq!(
            copy_text::<4>("éé"),
            [
                c_char::from_ne_bytes([195]),
                c_char::from_ne_bytes([169]),
                0,
                0
            ]
        );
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
        // Given an internal unwind, when run catches it, then it becomes a stateless fault.
        let result = run(&[], || std::panic::resume_unwind(Box::new(())));
        let fault = result.unwrap_err();
        assert_eq!(fault.code, RM_CHEMPROPS_PANIC);
        assert_eq!(
            text(&fault.detail().reason),
            "the library had an internal error"
        );
    }
}
