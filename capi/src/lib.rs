//! Stateless C boundary for chemical property functions.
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
                let record = include_str!("../../tests/fixtures/records.tsv").lines()
                    .find(|line| line.starts_with("1000\t")).unwrap();
                let key = record.split(';').nth(1).unwrap();
                let mut out = -1;
                let mut detail = RmChempropsErrorDetail::default();
                // SAFETY: key bytes and both writable outputs are valid for this call.
                let code = unsafe { $function(key.as_ptr().cast(), key.len(), &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!(out, i32::from(ricemath_chem_props::is_inchikey(key)));
                assert_eq!(detail, RmChempropsErrorDetail::default());
                // Given invalid UTF-8, then the output stays unchanged and detail identifies key.
                let bad = [255_u8];
                out = -1;
                // SAFETY: bad is readable and outputs are writable.
                let code = unsafe { $function(bad.as_ptr().cast(), bad.len(), &raw mut out, &raw mut detail) };
                assert_eq!(code, 257);
                assert_eq!(out, -1);
                assert_eq!(text(&detail.field), "key");
                assert_eq!(text(&detail.reason), "must be UTF-8");
                // SAFETY: bad is readable, out writable, and null detail is permitted.
                assert_eq!(unsafe { $function(bad.as_ptr().cast(), 1, &raw mut out, ptr::null_mut()) }, code);
                // SAFETY: null pointers are rejected before access.
                assert_eq!(unsafe { $function(ptr::null(), 0, ptr::null_mut(), &raw mut detail) }, 259);
                assert_eq!(text(&detail.field), "key");
                assert_eq!(text(&detail.reason), "the pointer is null");
                // SAFETY: key is readable and the null output is rejected before access.
                assert_eq!(unsafe { $function(key.as_ptr().cast(), key.len(), ptr::null_mut(), &raw mut detail) }, 771);
                assert_eq!(text(&detail.field), "out");
            }
        };
    }
    fn text(bytes: &[c_char]) -> std::string::String {
        bytes.iter().take_while(|&&b| b != 0).map(|&b| char::from(b.to_ne_bytes()[0])).collect()
    }
    predicate_test!(predicate_f64, rm_chemprops_is_inchikey);
    predicate_test!(predicate_f32, rm_chemprops_is_inchikey_f32);

    #[test]
    fn detail_layout() {
        // Given the C detail, when its layout is inspected, then offsets match the ABI.
        assert_eq!(size_of::<RmChempropsErrorDetail>(), 208);
        assert_eq!([offset_of!(RmChempropsErrorDetail, code), offset_of!(RmChempropsErrorDetail, set),
            offset_of!(RmChempropsErrorDetail, expected), offset_of!(RmChempropsErrorDetail, found),
            offset_of!(RmChempropsErrorDetail, index), offset_of!(RmChempropsErrorDetail, expected_value),
            offset_of!(RmChempropsErrorDetail, found_value), offset_of!(RmChempropsErrorDetail, field),
            offset_of!(RmChempropsErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
}
