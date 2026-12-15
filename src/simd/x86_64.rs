//! AVX2 kernels: 4 lanes of `f64`; each lane does the operations of the scalar code in order.

use core::arch::x86_64::{
    _mm256_add_pd, _mm256_div_pd, _mm256_mul_pd, _mm256_set_pd, _mm256_set1_pd, _mm256_storeu_pd,
};

use crate::batch::kernel::LANES;

/// Computes one chunk. The caller has found AVX2 with the run-time check.
pub(super) fn eval(shomate: bool, k: &[f64; 5], t: &[f64; LANES]) -> [f64; LANES] {
    let mut out = [0.0; LANES];
    for (tc, oc) in t.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        if let ([t0, t1, t2, t3], [o0, o1, o2, o3]) = (tc, oc) {
            // SAFETY: the caller found AVX2 with `is_x86_feature_detected!` before this call.
            let [r0, r1, r2, r3] = unsafe { four(shomate, k, [*t0, *t1, *t2, *t3]) };
            *o0 = r0;
            *o1 = r1;
            *o2 = r2;
            *o3 = r3;
        }
    }
    out
}

/// Four lanes. The coefficients are the same in every lane; no fused multiply-add.
#[target_feature(enable = "avx2")]
fn four(shomate: bool, k: &[f64; 5], [t0, t1, t2, t3]: [f64; 4]) -> [f64; 4] {
    let [a, b, c, d, e] = k.map(|v| _mm256_set1_pd(v));
    let tv = _mm256_set_pd(t3, t2, t1, t0);
    let r = if shomate {
        let s = _mm256_div_pd(tv, _mm256_set1_pd(1000.0));
        let h = _mm256_add_pd(c, _mm256_mul_pd(s, d));
        let h = _mm256_add_pd(b, _mm256_mul_pd(s, h));
        let head = _mm256_add_pd(a, _mm256_mul_pd(s, h));
        _mm256_add_pd(head, _mm256_div_pd(e, _mm256_mul_pd(s, s)))
    } else {
        let h = _mm256_add_pd(_mm256_mul_pd(e, tv), d);
        let h = _mm256_add_pd(_mm256_mul_pd(h, tv), c);
        let h = _mm256_add_pd(_mm256_mul_pd(h, tv), b);
        _mm256_add_pd(_mm256_mul_pd(h, tv), a)
    };
    let mut out = [0.0; 4];
    // SAFETY: `out` holds 4 f64 (32 bytes); the unaligned store needs no alignment.
    unsafe { _mm256_storeu_pd(out.as_mut_ptr(), r) };
    out
}
