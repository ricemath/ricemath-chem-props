//! SIMD kernels of the batch functions. The scalar functions are the definition: each lane
//! does the operations of the scalar code in the same order, with no fused multiply-add.
//!
//! The kernels cover the fixed polynomials: `dippr_100`, `nasa7_cp_r` (plain Horner form) and
//! `shomate_cp`. The scalar functions compute in `f64` for both `f32` and `f64`, so `f64` lanes
//! serve both types (4 on AVX2, 2 on NEON).

use core::sync::atomic::{AtomicBool, Ordering};

use crate::batch::kernel::LANES;

#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86_64;

#[cfg(target_arch = "aarch64")]
mod aarch64;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`). Test hook.
///
/// # Usage
/// Compare the scalar kernel with the SIMD kernel in a test.
///
/// # Examples
/// ```
/// use ricemath_chem_props::simd_hook::force_scalar_kernel;
/// force_scalar_kernel(true);
/// assert_eq!(ricemath_chem_props::batch_kernel(), "scalar");
/// force_scalar_kernel(false);
/// ```
///
/// # See also
/// [`batch_kernel`](crate::batch_kernel) for the name of the kernel in use.
#[doc(hidden)]
pub(crate) fn force_scalar_kernel(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// The name of the kernel the run-time check selects.
pub(crate) fn kernel_name() -> &'static str {
    if !enabled() {
        return "scalar";
    }
    if cfg!(target_arch = "aarch64") {
        "neon"
    } else {
        "avx2"
    }
}

/// True when a SIMD kernel runs.
pub(crate) fn enabled() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && available()
}

#[cfg(all(target_arch = "x86_64", feature = "std"))]
fn available() -> bool {
    std::is_x86_feature_detected!("avx2")
}

#[cfg(target_arch = "aarch64")]
const fn available() -> bool {
    true
}

#[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
const fn available() -> bool {
    false
}

/// One lane of the polynomial forms, in the order of the scalar code.
#[cfg(not(target_arch = "aarch64"))]
fn lane(shomate: bool, k: &[f64; 5], t: f64) -> f64 {
    let [a, b, c, d, e] = *k;
    if shomate {
        let s = t / 1000.0;
        (a + s * (b + s * (c + s * d))) + e / (s * s)
    } else {
        (((e * t + d) * t + c) * t + b) * t + a
    }
}

/// The results of one chunk. The values of lanes with an invalid `t` are not used.
pub(crate) fn eval(shomate: bool, k: &[f64; 5], t: &[f64; LANES]) -> [f64; LANES] {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if available() {
        return x86_64::eval(shomate, k, t);
    }
    #[cfg(target_arch = "aarch64")]
    return aarch64::eval(shomate, k, t);
    #[cfg(not(target_arch = "aarch64"))]
    t.map(|ti| lane(shomate, k, ti))
}
