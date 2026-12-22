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
        // SAFETY: input arrays are live and readable; output and detail are disjoint and writable.
        let code = {
            match f[0] {
                // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
                "kay_tc" => unsafe {
                    rm_chemprops_kay_tc(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                },
                // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
                "kay_pc" => unsafe {
                    rm_chemprops_kay_pc(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                },
                // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
                "kay_omega" => unsafe {
                    rm_chemprops_kay_omega(
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                },
                // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
                "lorentz_sigma" => unsafe {
                    rm_chemprops_lorentz_sigma(a[0], b[0], &raw mut out, &raw mut d)
                },
                // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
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
            }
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
    // SAFETY: arrays, output and detail satisfy each export's contract.
    {
        assert_eq!(
            // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
            unsafe { rm_chemprops_kay_tc(a.as_ptr(), 0, a.as_ptr(), 2, &raw mut out, &raw mut d) }
                & 255,
            1
        );
        assert_eq!(
            // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
            unsafe { rm_chemprops_kay_pc(a.as_ptr(), 0, a.as_ptr(), 2, &raw mut out, &raw mut d) }
                & 255,
            1
        );
        assert_eq!(
            // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
            unsafe {
                rm_chemprops_kay_omega(a.as_ptr(), 0, a.as_ptr(), 2, &raw mut out, &raw mut d)
            } & 255,
            1
        );
        assert_eq!(
            // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
            unsafe { rm_chemprops_lorentz_sigma(0.0, 1.0, &raw mut out, &raw mut d) } & 255,
            1
        );
        assert_eq!(
            // SAFETY: input arrays have the required lengths; output and detail are live and disjoint.
            unsafe { rm_chemprops_berthelot_epsilon(1.0, 1.0, 1.0, &raw mut out, &raw mut d) }
                & 255,
            1
        );
    }
    assert_eq!(out, -1.0);
}

#[test]
fn f32_wagner_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("wagner_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 4] = p[..4].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::wagner_temperature(
            &c,
            p[4],
            p[5],
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_wagner_temperature_f32(
                c.as_ptr(),
                p[4],
                p[5],
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_wagner36_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("wagner36_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 4] = p[..4].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::wagner36_temperature(
            &c,
            p[4],
            p[5],
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_wagner36_temperature_f32(
                c.as_ptr(),
                p[4],
                p[5],
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_dippr_100_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("dippr_100_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 5] = p[..5].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::dippr_100_temperature(
            &c,
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_dippr_100_temperature_f32(
                c.as_ptr(),
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_dippr_101_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("dippr_101_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 5] = p[..5].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::dippr_101_temperature(
            &c,
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_dippr_101_temperature_f32(
                c.as_ptr(),
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_dippr_102_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("dippr_102_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 4] = p[..4].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::dippr_102_temperature(
            &c,
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_dippr_102_temperature_f32(
                c.as_ptr(),
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_dippr_104_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("dippr_104_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 5] = p[..5].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::dippr_104_temperature(
            &c,
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_dippr_104_temperature_f32(
                c.as_ptr(),
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_dippr_105_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("dippr_105_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 4] = p[..4].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::dippr_105_temperature(
            &c,
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_dippr_105_temperature_f32(
                c.as_ptr(),
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_dippr_106_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("dippr_106_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 5] = p[..5].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::dippr_106_temperature(
            &c,
            p[5],
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_dippr_106_temperature_f32(
                c.as_ptr(),
                p[5],
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_dippr_107_temperature() {
    for line in include_str!("../../tests/data/inverse.tsv")
        .lines()
        .filter(|l| l.starts_with("dippr_107_temperature\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let p: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let c: [f32; 5] = p[..5].try_into().unwrap();
        let expected = ricemath_chem_props::inverse::dippr_107_temperature(
            &c,
            f[3].parse::<f32>().unwrap(),
            f[4].parse::<f32>().unwrap(),
            f[5].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_dippr_107_temperature_f32(
                c.as_ptr(),
                f[3].parse::<f32>().unwrap(),
                f[4].parse::<f32>().unwrap(),
                f[5].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_kay_tc() {
    for line in include_str!("../../tests/data/mixture.tsv")
        .lines()
        .filter(|l| l.starts_with("kay_tc\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let x: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let tc: Vec<f32> = f[2].split(' ').map(|v| v.parse().unwrap()).collect();
        let expected = ricemath_chem_props::mixture::kay_tc(&x, &tc);
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_kay_tc_f32(
                x.as_ptr(),
                x.len(),
                tc.as_ptr(),
                tc.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_kay_pc() {
    for line in include_str!("../../tests/data/mixture.tsv")
        .lines()
        .filter(|l| l.starts_with("kay_pc\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let x: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let pc: Vec<f32> = f[2].split(' ').map(|v| v.parse().unwrap()).collect();
        let expected = ricemath_chem_props::mixture::kay_pc(&x, &pc);
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_kay_pc_f32(
                x.as_ptr(),
                x.len(),
                pc.as_ptr(),
                pc.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_kay_omega() {
    for line in include_str!("../../tests/data/mixture.tsv")
        .lines()
        .filter(|l| l.starts_with("kay_omega\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let x: Vec<f32> = f[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let omega: Vec<f32> = f[2].split(' ').map(|v| v.parse().unwrap()).collect();
        let expected = ricemath_chem_props::mixture::kay_omega(&x, &omega);
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_kay_omega_f32(
                x.as_ptr(),
                x.len(),
                omega.as_ptr(),
                omega.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_lorentz_sigma() {
    for line in include_str!("../../tests/data/mixture.tsv")
        .lines()
        .filter(|l| l.starts_with("lorentz_sigma\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let expected = ricemath_chem_props::mixture::lorentz_sigma(
            f[1].parse::<f32>().unwrap(),
            f[2].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_lorentz_sigma_f32(
                f[1].parse::<f32>().unwrap(),
                f[2].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
#[test]
fn f32_berthelot_epsilon() {
    for line in include_str!("../../tests/data/mixture.tsv")
        .lines()
        .filter(|l| l.starts_with("berthelot_epsilon\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let expected = ricemath_chem_props::mixture::berthelot_epsilon(
            f[1].parse::<f32>().unwrap(),
            f[2].parse::<f32>().unwrap(),
            f[3].parse::<f32>().unwrap(),
        );
        let mut out = -1.0_f32;
        let mut d = RmChempropsErrorDetail::default();
        // SAFETY: inputs have the required lengths; output and detail are live and disjoint.
        let code = unsafe {
            rm_chemprops_berthelot_epsilon_f32(
                f[1].parse::<f32>().unwrap(),
                f[2].parse::<f32>().unwrap(),
                f[3].parse::<f32>().unwrap(),
                &raw mut out,
                &raw mut d,
            )
        };
        match expected {
            Ok(v) => {
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }
            Err(e) => {
                assert_ne!(code, 0);
                assert_eq!(out, -1.0);
                assert_eq!(d.code, code);
                assert!(!e.to_string().is_empty());
            }
        }
    }
}
