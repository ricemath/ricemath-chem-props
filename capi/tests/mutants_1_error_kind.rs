//! Exact kind codes and kind names through the exported C functions.
use core::ffi::{CStr, c_char};
use ricemath_chem_props_capi as capi;

fn name(code: i32) -> String {
    let p: *const c_char = capi::rm_chemprops_error_kind_name(code);
    assert!(!p.is_null());
    // SAFETY: the exported function returns a static zero-terminated string.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

#[test]
fn kind_codes_are_exact() {
    assert_eq!(capi::RM_CHEMPROPS_OK, 0);
    assert_eq!(capi::RM_CHEMPROPS_INVALID_INPUT, 1);
    assert_eq!(capi::RM_CHEMPROPS_NO_VALUE, 2);
    assert_eq!(capi::RM_CHEMPROPS_NULL_POINTER, 3);
    assert_eq!(capi::RM_CHEMPROPS_PANIC, 4);
    assert_eq!(capi::RM_CHEMPROPS_UNKNOWN_ERROR, 5);
}

#[test]
fn kind_is_low_byte() {
    for (code, kind) in [(0, 0), (1, 1), (255, 255), (256, 0), (0x305, 5), (-255, 1)] {
        assert_eq!(capi::rm_chemprops_error_kind(code), kind);
    }
}

#[test]
fn kind_names_are_exact_for_every_kind() {
    let expected = [
        (0, "ok"),
        (1, "invalid_input"),
        (2, "no_value"),
        (3, "null_pointer"),
        (4, "panic"),
        (5, "unknown_error"),
        (6, "unknown"),
        (255, "unknown"),
    ];
    for (kind, text) in expected {
        assert_eq!(name(kind), text, "kind {kind}");
        // A position in the upper bits must not change the name.
        assert_eq!(name((7 << 8) + kind), text, "located kind {kind}");
    }
}
