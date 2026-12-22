//! Given reference rows, when called through C, then values and error details agree.
#![cfg(test)]
use ricemath_chem_props_capi::*;
fn nums(s: &str) -> Vec<f64> {
    s.split(' ').map(|v| v.parse().unwrap()).collect()
}
fn call(
    name: &str,
    p: &[f64],
    y: f64,
    lo: f64,
    hi: f64,
    out: &mut f64,
    detail: &mut RmChempropsErrorDetail,
) -> i32 {
    // SAFETY: the rows supply correctly sized arrays; output and detail are disjoint and writable.
    match name {
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "wagner_temperature" => unsafe {
            rm_chemprops_wagner_temperature(p.as_ptr(), p[4], p[5], y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "wagner36_temperature" => unsafe {
            rm_chemprops_wagner36_temperature(p.as_ptr(), p[4], p[5], y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "dippr_100_temperature" => unsafe {
            rm_chemprops_dippr_100_temperature(p.as_ptr(), y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "dippr_101_temperature" => unsafe {
            rm_chemprops_dippr_101_temperature(p.as_ptr(), y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "dippr_102_temperature" => unsafe {
            rm_chemprops_dippr_102_temperature(p.as_ptr(), y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "dippr_104_temperature" => unsafe {
            rm_chemprops_dippr_104_temperature(p.as_ptr(), y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "dippr_105_temperature" => unsafe {
            rm_chemprops_dippr_105_temperature(p.as_ptr(), y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "dippr_106_temperature" => unsafe {
            rm_chemprops_dippr_106_temperature(p.as_ptr(), p[5], y, lo, hi, out, detail)
        },
        // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
        "dippr_107_temperature" => unsafe {
            rm_chemprops_dippr_107_temperature(p.as_ptr(), y, lo, hi, out, detail)
        },
        _ => panic!("unknown inverse {name}"),
    }
}
#[test]
fn inverse_references_and_invalid_ranges() {
    let mut count = 0;
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p = nums(f[1]);
        let want: f64 = f[2].parse().unwrap();
        let y = f[3].parse().unwrap();
        let lo = f[4].parse().unwrap();
        let hi = f[5].parse().unwrap();
        let mut out = -1.0;
        let mut d = RmChempropsErrorDetail::default();
        assert_eq!(call(f[0], &p, y, lo, hi, &mut out, &mut d), 0, "{line}");
        assert!((out - want).abs() <= 1e-8 * want, "{line}: {out}");
        out = -1.0;
        assert_eq!(call(f[0], &p, y, 0.0, hi, &mut out, &mut d) & 255, 1);
        assert_eq!(out, -1.0);
        assert_eq!(d.field[0], i8::from_ne_bytes(*b"t"));
        count += 1;
    }
    assert_eq!(count, 48);
}
#[test]
fn mixture_references_and_invalid_inputs() {
    let mut count = 0;
    for line in include_str!("../../tests/data/mixture.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let a = nums(f[1]);
        let b = nums(f[2]);
        let want: f64 = f[4].parse().unwrap();
        let mut out = -1.0;
        let mut d = RmChempropsErrorDetail::default();
        let code = match f[0] {
            "kay_tc" | "kay_pc" | "kay_omega" => {
                let fun = match f[0] {
                    "kay_tc" => rm_chemprops_kay_tc,
                    "kay_pc" => rm_chemprops_kay_pc,
                    _ => rm_chemprops_kay_omega,
                };
                // SAFETY: slices are readable; output and detail are live and disjoint.
                unsafe {
                    fun(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                }
            }
            // SAFETY: output and detail are live and disjoint.
            "lorentz_sigma" => unsafe {
                rm_chemprops_lorentz_sigma(a[0], b[0], &raw mut out, &raw mut d)
            },
            // SAFETY: output and detail are live and disjoint.
            "berthelot_epsilon" => unsafe {
                rm_chemprops_berthelot_epsilon(
                    a[0],
                    b[0],
                    f[3].parse().unwrap(),
                    &raw mut out,
                    &raw mut d,
                )
            },
            _ => panic!("unknown mixture {}", f[0]),
        };
        assert_eq!(code, 0, "{line}");
        assert!(
            (out - want).abs() <= 4.0 * f64::EPSILON * want.abs().max(1e-300),
            "{line}: {out}"
        );
        count += 1;
    }
    assert_eq!(count, 19);
}
#[test]
fn invalid_mixture_inputs() {
    let a = [0.5_f64, 0.5];
    let mut out = -1.0;
    let mut d = RmChempropsErrorDetail::default();
    for fun in [
        rm_chemprops_kay_tc,
        rm_chemprops_kay_pc,
        rm_chemprops_kay_omega,
    ] {
        // SAFETY: slices are readable; output and detail are live and disjoint.
        assert_eq!(
            unsafe { fun(a.as_ptr(), 0, a.as_ptr(), 2, &raw mut out, &raw mut d) } & 255,
            1
        );
        assert_eq!(out, -1.0);
    }
    // SAFETY: output and detail are live and disjoint.
    assert_eq!(
        unsafe { rm_chemprops_lorentz_sigma(0.0, 1.0, &raw mut out, &raw mut d) } & 255,
        1
    );
    // SAFETY: output and detail are live and disjoint.
    assert_eq!(
        unsafe { rm_chemprops_berthelot_epsilon(1.0, 1.0, 1.0, &raw mut out, &raw mut d) } & 255,
        1
    );
    assert_eq!(out, -1.0);
}

/// Replay every matching row and compare the C float result with the core, including failures.
fn replay_f32(
    name: &str,
    data: &str,
    call: impl Fn(
        &[&str],
        &mut f32,
        &mut RmChempropsErrorDetail,
    ) -> (Result<f32, ricemath_chem_props::Error>, i32),
) {
    let mut count = 0;
    for line in data.lines().filter(|l| l.starts_with(&format!("{name}\t"))) {
        let fields: Vec<_> = line.split('\t').collect();
        let mut out = -1.0_f32;
        let mut detail = RmChempropsErrorDetail::default();
        let (expected, code) = call(&fields, &mut out, &mut detail);
        if let Ok(value) = expected {
            assert_eq!(code, 0, "{line}");
            assert_eq!(out.to_bits(), value.to_bits(), "{line}");
        } else {
            assert_ne!(code, 0, "{line}");
            assert_eq!(out, -1.0);
            assert_eq!(detail.code, code);
        }
        count += 1;
    }
    assert!(count > 0, "no rows for {name}");
}

macro_rules! inverse_f32 {
    ($($test:ident, $name:ident, $export:ident, $n:literal $(, $extra:literal)*;)*) => {$ (
        #[test]
        fn $test() {
            replay_f32(stringify!($name), include_str!("../../tests/data/inverse.tsv"), |f, out, detail| {
                let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
                let c: [f32; $n] = p[..$n].try_into().unwrap();
                let (y, lo, hi) = (f[3].parse().unwrap(), f[4].parse().unwrap(), f[5].parse().unwrap());
                let expected = ricemath_chem_props::inverse::$name(&c, $(p[$extra],)* y, lo, hi);
                // SAFETY: c has the required length; output and detail are live and disjoint.
                let code = unsafe { $export(c.as_ptr(), $(p[$extra],)* y, lo, hi, out, detail) };
                (expected, code)
            });
        }
    )*};
}
inverse_f32! {
    f32_wagner_temperature, wagner_temperature, rm_chemprops_wagner_temperature_f32, 4, 4, 5;
    f32_wagner36_temperature, wagner36_temperature, rm_chemprops_wagner36_temperature_f32, 4, 4, 5;
    f32_dippr_100_temperature, dippr_100_temperature, rm_chemprops_dippr_100_temperature_f32, 5;
    f32_dippr_101_temperature, dippr_101_temperature, rm_chemprops_dippr_101_temperature_f32, 5;
    f32_dippr_102_temperature, dippr_102_temperature, rm_chemprops_dippr_102_temperature_f32, 4;
    f32_dippr_104_temperature, dippr_104_temperature, rm_chemprops_dippr_104_temperature_f32, 5;
    f32_dippr_105_temperature, dippr_105_temperature, rm_chemprops_dippr_105_temperature_f32, 4;
    f32_dippr_106_temperature, dippr_106_temperature, rm_chemprops_dippr_106_temperature_f32, 5, 5;
    f32_dippr_107_temperature, dippr_107_temperature, rm_chemprops_dippr_107_temperature_f32, 5;
}

macro_rules! kay_f32 {
    ($($test:ident, $name:ident, $export:ident;)*) => {$ (
        #[test]
        fn $test() {
            replay_f32(stringify!($name), include_str!("../../tests/data/mixture.tsv"), |f, out, detail| {
                let x: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
                let values: Vec<f32> = f[2].split(' ').map(|v| v.parse().unwrap()).collect();
                let expected = ricemath_chem_props::mixture::$name(&x, &values);
                // SAFETY: slices are readable; output and detail are live and disjoint.
                let code = unsafe { $export(x.as_ptr(), x.len(), values.as_ptr(), values.len(), out, detail) };
                (expected, code)
            });
        }
    )*};
}
kay_f32! {
    f32_kay_tc, kay_tc, rm_chemprops_kay_tc_f32;
    f32_kay_pc, kay_pc, rm_chemprops_kay_pc_f32;
    f32_kay_omega, kay_omega, rm_chemprops_kay_omega_f32;
}

macro_rules! pair_f32 {
    ($($test:ident, $name:ident, $export:ident $(, $column:literal)*;)*) => {$ (
        #[test]
        fn $test() {
            replay_f32(stringify!($name), include_str!("../../tests/data/mixture.tsv"), |f, out, detail| {
                let expected = ricemath_chem_props::mixture::$name($(f[$column].parse().unwrap()),*);
                // SAFETY: output and detail are live and disjoint.
                let code = unsafe { $export($(f[$column].parse().unwrap(),)* out, detail) };
                (expected, code)
            });
        }
    )*};
}
pair_f32! {
    f32_lorentz_sigma, lorentz_sigma, rm_chemprops_lorentz_sigma_f32, 1, 2;
    f32_berthelot_epsilon, berthelot_epsilon, rm_chemprops_berthelot_epsilon_f32, 1, 2, 3;
}
