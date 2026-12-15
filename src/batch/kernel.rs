//! The scalar lane kernel: chunks of at most [`LANES`] lanes, each lane the scalar function.

use super::BatchError;
use crate::error::Error;
use crate::float::Float;

/// The most lanes in one chunk.
pub(crate) const LANES: usize = 64;

/// Runs `f` on every lane of `t`, one chunk of at most [`LANES`] lanes at a time.
pub(crate) fn run<T: Float>(
    t: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    if t.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            expected: t.len(),
            got: out.len(),
        });
    }
    for (tc, oc) in t.chunks(LANES).zip(out.chunks_mut(LANES)) {
        for (&ti, o) in tc.iter().zip(oc.iter_mut()) {
            *o = f(ti);
        }
    }
    Ok(())
}

/// [`run`] for a fixed polynomial form (`shomate`: the Shomate form, else the plain Horner form
/// of the first five coefficients). When a SIMD kernel is selected, each lane is the scalar
/// function: `finite_array`, `positive`, `value`, in that order.
#[cfg(feature = "simd")]
pub(crate) fn run_poly<T: Float, const N: usize>(
    name: &'static str,
    c: &[T; N],
    shomate: bool,
    t: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    use crate::error::{finite_array, positive, value};
    if !crate::simd::enabled() {
        return run(t, out, f);
    }
    if t.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            expected: t.len(),
            got: out.len(),
        });
    }
    let all = match finite_array(name, c) {
        Ok(all) => all,
        Err(e) => {
            for o in out.iter_mut() {
                *o = Err(e);
            }
            return Ok(());
        }
    };
    let mut it = all.iter().copied();
    let k: [f64; 5] = core::array::from_fn(|_| it.next().unwrap_or(0.0));
    for (tc, oc) in t.chunks(LANES).zip(out.chunks_mut(LANES)) {
        let mut tv = [0.0_f64; LANES];
        for (d, s) in tv.iter_mut().zip(tc) {
            *d = s.to_f64();
        }
        let pv = crate::simd::eval(shomate, &k, &tv);
        for ((&ti, o), p) in tc.iter().zip(oc.iter_mut()).zip(pv) {
            *o = positive("t", ti).and_then(|_| value(p));
        }
    }
    Ok(())
}

/// [`run`]: the scalar kernel, without the feature `simd`.
#[cfg(not(feature = "simd"))]
pub(crate) fn run_poly<T: Float, const N: usize>(
    _name: &'static str,
    _c: &[T; N],
    _shomate: bool,
    t: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    run(t, out, f)
}
