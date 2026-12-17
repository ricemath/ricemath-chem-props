//! NEON kernels: 2 lanes of `f64`, including for `f32` inputs. Round only at the end.

use core::arch::aarch64::{vaddq_f64, vdivq_f64, vdupq_n_f64, vld1q_f64, vmulq_f64, vst1q_f64};

use crate::batch::kernel::LANES;

/// Computes one chunk. NEON is part of the ARM64 target.
pub(super) fn eval(shomate: bool, k: &[f64; 5], t: &[f64; LANES]) -> [f64; LANES] {
    let mut out = [0.0; LANES];
    for (tc, oc) in t.chunks_exact(2).zip(out.chunks_exact_mut(2)) {
        if let ([t0, t1], [o0, o1]) = (tc, oc) {
            // SAFETY: NEON is part of the ARM64 target. Both lanes are initialized.
            let [r0, r1] = unsafe { two(shomate, k, [*t0, *t1]) };
            *o0 = r0;
            *o1 = r1;
        }
    }
    out
}

/// Two lanes with separate multiply and add, in scalar operation order.
#[target_feature(enable = "neon")]
fn two(shomate: bool, k: &[f64; 5], t: [f64; 2]) -> [f64; 2] {
    let [a, b, c, d, e] = k.map(|v| vdupq_n_f64(v));
    // SAFETY: `t` holds two initialized f64 values. The load needs no alignment.
    let tv = unsafe { vld1q_f64(t.as_ptr()) };
    let r = if shomate {
        let s = vdivq_f64(tv, vdupq_n_f64(1000.0));
        let h = vaddq_f64(c, vmulq_f64(s, d));
        let h = vaddq_f64(b, vmulq_f64(s, h));
        let head = vaddq_f64(a, vmulq_f64(s, h));
        vaddq_f64(head, vdivq_f64(e, vmulq_f64(s, s)))
    } else {
        let h = vaddq_f64(vmulq_f64(e, tv), d);
        let h = vaddq_f64(vmulq_f64(h, tv), c);
        let h = vaddq_f64(vmulq_f64(h, tv), b);
        vaddq_f64(vmulq_f64(h, tv), a)
    };
    let mut out = [0.0; 2];
    // SAFETY: `out` has room for two f64 values. The store needs no alignment.
    unsafe { vst1q_f64(out.as_mut_ptr(), r) };
    out
}
